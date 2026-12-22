# src/custody.rs, lines 1 to 816, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/custody.rs

```text
1: //! A control stream owns exactly one private target until return or disconnect.
2: use super::*;
3: use crate::x11::{inject, position};
4: 
5: #[derive(Debug, Serialize, Deserialize)]
6: #[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
7: pub enum Input {
8:     Key {
9:         code: u8,
10:         symbols: Vec<u32>,
11:         down: bool,
12:     },
13:     Button {
14:         button: u8,
15:         down: bool,
16:         x: u16,
17:         y: u16,
18:     },
19:     Motion {
20:         x: u16,
21:         y: u16,
22:     },
23:     Return,
24: }
25: 
26: #[derive(Default)]
27: pub(super) enum Holder {
28:     #[default]
29:     Ai,
30:     Taking(String),
31:     Human {
32:         lease: String,
33:         geometry: u64,
34:         epoch: u64,
35:         /// The drawable proved at take: input and releases go only to it.
36:         target: Witness,
37:         keys: HashSet<u8>,
38:         buttons: HashSet<u8>,
39:     },
40:     Fenced,
41: }
42: impl Holder {
43:     pub(super) fn name(&self) -> &'static str {
44:         match self {
45:             Self::Taking(_) => "draining",
46:             Self::Ai => "ai",
47:             Self::Human { .. } => "human",
48:             Self::Fenced => "fenced",
49:         }
50:     }
51:     pub(super) fn ai(&self) -> Result<()> {
52:         require(matches!(self, Self::Ai), "custody_unavailable")
53:     }
54: }
55: 
56: pub fn retryable_delivery(e: &Fault) -> bool {
57:     e.rc == 2
58:         && matches!(
59:             e.code.as_str(),
60:             "held_input"
61:                 | "invalid_key_transition"
62:                 | "invalid_button_transition"
63:                 | "outside_viewport"
64:         )
65: }
66: pub fn retryable_reconciliation(e: &Fault) -> bool {
67:     e.rc == 2
68:         && matches!(
69:             e.code.as_str(),
70:             "invalid_document"
71:                 | "human_edit_unreconciled"
72:                 | "unstable_document"
73:                 | "buffer_mismatch"
74:         )
75: }
76: 
77: fn server_keys(x: &X) -> Result<HashSet<u8>> {
78:     let keys = x.query_keymap()?.reply()?.keys;
79:     Ok((0..=u8::MAX)
80:         .filter(|k| keys[usize::from(*k / 8)] & (1 << (*k % 8)) != 0)
81:         .collect())
82: }
83: fn server_buttons(x: &X) -> Result<HashSet<u8>> {
84:     let mask = u16::from(x.query_pointer(x11::root(x))?.reply()?.mask);
85:     Ok((1..=5).filter(|b| mask & (1 << (7 + b)) != 0).collect())
86: }
87: fn neutral(x: &X) -> Result<bool> {
88:     Ok(server_keys(x)?.is_empty() && u16::from(x.query_pointer(x11::root(x))?.reply()?.mask) == 0)
89: }
90: pub(crate) struct Lease {
91:     ledger: Arc<Ledger>,
92:     binding: Arc<Mutex<Binding>>,
93:     id: String,
94:     session: String,
95:     host: String,
96: }
97: impl Service {
98:     pub(crate) fn reserve(&self, session: &str, host: &str) -> Result<Lease> {
99:         require(host == self.incarnation, "foreign_host")?;
100:         let handle = self
101:             .live
102:             .get(session)
103:             .map(|entry| &entry.binding)
104:             .ok_or_else(|| Fault::refuse("retired_session"))?;
105:         let mut b = handle.try_lock().map_err(try_lock_fault)?;
106:         require(
107:             b.owned.is_some() && b.profile.is_none(),
108:             "private_target_required",
109:         )?;
110:         for other in self
111:             .live
112:             .values()
113:             .filter(|e| e.pid == b.w.pid && !Arc::ptr_eq(&e.binding, handle))
114:         {
115:             let other = other.binding.try_lock().map_err(try_lock_fault)?;
116:             require(
117:                 other.w.pid != b.w.pid || (other.browser.is_none() && other.ax.is_none()),
118:                 "shared_input_receiver",
119:             )?;
120:         }
121:         b.holder.ai()?;
122:         require(!b.uncertain, "delivery_uncertain")?;
123:         let id = token()?;
124:         // A program's HUMAN custody holds input for its whole display, blocking siblings.
125:         if let Some(p) = &b.program {
126:             p.display.try_lock().map_err(try_lock_fault)?.take(&id)?;
127:         }
128:         b.holder = Holder::Taking(id.clone());
129:         Ok(Lease {
130:             binding: handle.clone(),
131:             id,
132:             session: session.into(),
133:             host: host.into(),
134:             ledger: self.ledger.clone(),
135:         })
136:     }
137: }
138: impl Lease {
139:     pub(crate) fn acquire(self, geometry: u64, epoch: u64) -> Result<(Self, u64)> {
140:         let mut b = self.binding.lock().map_err(Fault::runtime)?;
141:         require(
142:             matches!(&b.holder,Holder::Taking(id) if *id==self.id),
143:             "invalid_lease",
144:         )?;
145:         if let Some(editor) = &b.editor {
146:             self.ledger.read(&editor.run)?.settled()?;
147:         }
148:         b.refresh()?;
149:         require((b.control, b.geometry) == (epoch, geometry), "stale_view")?;
150:         let next = epoch
151:             .checked_add(1)
152:             .ok_or_else(|| Fault::refuse("epoch_exhausted"))?;
153:         x11::grabbed(&b.x, || {
154:             validate_target(&b.x, &b.w)?;
155:             require(neutral(&b.x)?, "held_input")
156:         })?;
157:         b.refresh()?;
158:         require((b.control, b.geometry) == (epoch, geometry), "stale_view")?;
159:         b.revoke();
160:         b.control = next;
161:         b.holder = Holder::Human {
162:             lease: self.id.clone(),
163:             geometry,
164:             epoch: next,
165:             target: b.w.clone(),
166:             keys: HashSet::new(),
167:             buttons: HashSet::new(),
168:         };
169:         drop(b);
170:         Ok((self, next))
171:     }
172: }
173: fn validate_target(x: &X, w: &Witness) -> Result<()> {
174:     let class = !w.class.is_empty();
175:     require(
176:         x11::witness_with(x, w.xid, w.pid, w.start_time, class)? == *w,
177:         "stale_geometry",
178:     )?;
179:     x11::unobscured(x, w)?;
180:     x11::focus(x, w.xid)?;
181:     Ok(())
182: }
183: 
184: impl Lease {
185:     pub(crate) fn reply(
186:         &self,
187:         epoch: u64,
188:         input: Input,
189:         send: impl FnOnce(Result<Output>) -> Result<()>,
190:     ) -> Result<bool> {
191:         let mut b = self.binding.lock().map_err(Fault::runtime)?;
192:         let returning = matches!(input, Input::Return);
193:         let result = self.apply(&mut b, epoch, input);
194:         let done = returning && result.is_ok();
195:         if let Err(e) = send(result) {
196:             if done {
197:                 b.holder = Holder::Fenced;
198:                 b.revoke();
199:             }
200:             return Err(e);
201:         }
202:         if done {
203:             b.human_return = Some((epoch, b.control));
204:         }
205:         Ok(done)
206:     }
207:     fn apply(&self, b: &mut Binding, epoch: u64, input: Input) -> Result<Output> {
208:         if let Err(e) = b.refresh() {
209:             self.fence(b);
210:             return Err(e);
211:         }
212:         let (geometry, expected, target) = match &b.holder {
213:             Holder::Human {
214:                 lease,
215:                 geometry,
216:                 epoch,
217:                 target,
218:                 ..
219:             } if lease == &self.id => (*geometry, *epoch, target.clone()),
220:             _ => return Err(Fault::refuse("invalid_lease")),
221:         };
222:         // A dialog opening or closing moves the active drawable off the pinned target.
223:         if b.control != expected || geometry != b.geometry || b.w != target {
224:             self.fence(b);
225:             return Err(Fault::refuse("stale_lease"));
226:         }
227:         require(epoch == expected, "stale_lease")?;
228:         let returning = matches!(input, Input::Return);
229:         // Keep the receiver fenced through every checked request, including partial delivery.
230:         let mut holder = std::mem::replace(&mut b.holder, Holder::Fenced);
231:         let Holder::Human { keys, buttons, .. } = &mut holder else {
232:             unreachable!()
233:         };
234:         let main = b.main();
235:         let x = &b.x;
236:         let w = &target;
237:         let delivery = x11::grabbed(x, || {
238:             validate_target(x, w)?;
239:             drain(x, main, &mut b.geometry, &mut b.control, &mut b.dead)?;
240:             require(epoch == b.control && geometry == b.geometry, "stale_lease")?;
241:             require(
242:                 server_keys(x)? == *keys && server_buttons(x)? == *buttons,
243:                 "input_state_changed",
244:             )?;
245:             match input {
246:                 Input::Return => require(
247:                     keys.is_empty() && buttons.is_empty() && neutral(x)?,
248:                     "held_input",
249:                 ),
250:                 Input::Motion { x, y } => position(&b.x, w, x, y),
251:                 Input::Key {
252:                     code,
253:                     down,
254:                     symbols,
255:                 } => {
256:                     let setup = b.x.setup();
257:                     require(
258:                         b.x.get_keyboard_mapping(code, 1)?.reply()?.keysyms == symbols,
259:                         "keyboard_layout_mismatch",
260:                     )?;
261:                     require(
262:                         (setup.min_keycode..=setup.max_keycode).contains(&code)
263:                             && keys.contains(&code) != down,
264:                         "invalid_key_transition",
265:                     )?;
266:                     if down {
267:                         keys.insert(code);
268:                     }
269:                     inject(
270:                         &b.x,
271:                         if down {
272:                             KEY_PRESS_EVENT
273:                         } else {
274:                             KEY_RELEASE_EVENT
275:                         },
276:                         code,
277:                         (0, 0),
278:                     )?;
279:                     if !down {
280:                         keys.remove(&code);
281:                     }
282:                     Ok(())
283:                 }
284:                 Input::Button { button, down, x, y } => {
285:                     require(
286:                         (1..=5).contains(&button) && buttons.contains(&button) != down,
287:                         "invalid_button_transition",
288:                     )?;
289:                     position(&b.x, w, x, y)?;
290:                     if down {
291:                         buttons.insert(button);
292:                     }
293:                     inject(
294:                         &b.x,
295:                         if down {
296:                             BUTTON_PRESS_EVENT
297:                         } else {
298:                             BUTTON_RELEASE_EVENT
299:                         },
300:                         button,
301:                         (0, 0),
302:                     )?;
303:                     if !down {
304:                         buttons.remove(&button);
305:                     }
306:                     Ok(())
307:                 }
308:             }
309:         });
310:         b.holder = holder;
311:         if let Err(e) = delivery {
312:             if !retryable_delivery(&e) {
313:                 self.fence(b);
314:             }
315:             return Err(e);
316:         }
317:         if returning {
318:             let document = if b.editor.is_some() {
319:                 let sample = match b.sample(&self.session, &self.host, true) {
320:                     Ok(sample) => sample,
321:                     Err(e) => {
322:                         self.fence(b);
323:                         return Err(e);
324:                     }
325:                 };
326:                 b.editor.as_ref().unwrap().reconcile(sample).map(Some)
327:             } else {
328:                 Ok(None)
329:             };
330:             // OCR and document I/O ran without the server grab. Recheck even on
331:             // a repairable document refusal before allowing another human input.
332:             let main = b.main();
333:             let current = b.refresh().and_then(|()| {
334:                 x11::grabbed(&b.x, || {
335:                     drain(&b.x, main, &mut b.geometry, &mut b.control, &mut b.dead)?;
336:                     require(
337:                         (epoch, geometry, &target) == (b.control, b.geometry, &b.w),
338:                         "stale_lease",
339:                     )?;
340:                     validate_target(&b.x, &target)?;
341:                     require(neutral(&b.x)?, "input_state_changed")
342:                 })
343:             });
344:             if let Err(e) = current {
345:                 self.fence(b);
346:                 return Err(e);
347:             }
348:             let edit = document.inspect_err(|e| {
349:                 if !retryable_reconciliation(e) {
350:                     self.fence(b);
351:                 }
352:             })?;
353:             let Some(next) = epoch.checked_add(1) else {
354:                 self.fence(b);
355:                 return Err(Fault::refuse("epoch_exhausted"));
356:             };
357:             if let Some((saved, expected, proof)) = edit {
358:                 let e = b.editor.as_mut().unwrap();
359:                 e.doc.saved = (expected == saved).then_some(proof);
360:                 e.doc.expected = expected;
361:                 e.disk = saved;
362:                 e.projection = None;
363:                 e.publication = None;
364:             }
365:             b.control = next;
366:             b.revoke();
367:             b.holder = Holder::Ai;
368:             b.release_input(&self.id);
369:         }
370:         Ok((
371:             json!({"holder":if returning {"ai"} else {"human"},"control_epoch":b.control}),
372:             vec![],
373:         ))
374:     }
375:     fn fence(&self, b: &mut Binding) {
376:         if !matches!(&b.holder,Holder::Human{lease,..} if lease==&self.id) {
377:             return;
378:         }
379:         let Holder::Human {
380:             keys,
381:             buttons,
382:             target,
383:             ..
384:         } = std::mem::replace(&mut b.holder, Holder::Fenced)
385:         else {
386:             unreachable!()
387:         };
388:         b.release_input(&self.id);
389:         b.revoke();
390:         b.control = b.control.saturating_add(1);
391:         // Never send releases to a different or already retired target.
392:         if !b.retired {
393:             let _ = x11::grabbed(&b.x, || {
394:                 validate_target(&b.x, &target)?;
395:                 for key in keys {
396:                     inject(&b.x, KEY_RELEASE_EVENT, key, (0, 0))?;
397:                 }
398:                 for button in buttons {
399:                     inject(&b.x, BUTTON_RELEASE_EVENT, button, (0, 0))?;
400:                 }
401:                 require(neutral(&b.x)?, "drain_unproved")
402:             });
403:         }
404:     }
405: }
406: impl Drop for Lease {
407:     fn drop(&mut self) {
408:         x11::deadline(Instant::now() + Duration::from_secs(2));
409:         let mut b = match self.binding.lock() {
410:             Ok(b) => b,
411:             Err(error) => {
412:                 // Release only this lease's reservation. The poisoned binding
413:                 // cannot prove a receiver for X11 input releases.
414:                 error.into_inner().release_input(&self.id);
415:                 return;
416:             }
417:         };
418:         if matches!(&b.holder,Holder::Taking(id) if id==&self.id) {
419:             b.holder = Holder::Ai;
420:             b.release_input(&self.id);
421:         } else {
422:             self.fence(&mut b);
423:         }
424:     }
425: }
426: impl Editor {
427:     fn reconcile(&self, (meta, rgb): Output) -> Result<(String, String, Value)> {
428:         let frame = serde_json::from_value(meta)?;
429:         let (bytes, proof) = self.doc.read()?;
430:         let saved = String::from_utf8(bytes).map_err(|_| Fault::refuse("invalid_document"))?;
431:         let expected = match Document::buffer(&frame, &rgb, &saved) {
432:             Ok(_) => saved.clone(),
433:             Err(e) if e.code == "buffer_mismatch" => {
434:                 require(saved == self.disk, "human_edit_unreconciled")?;
435:                 if saved == self.doc.expected {
436:                     return Err(e);
437:                 }
438:                 Document::buffer(&frame, &rgb, &self.doc.expected)?;
439:                 self.doc.expected.clone()
440:             }
441:             Err(e) => return Err(e),
442:         };
443:         require(self.doc.read()?.1 == proof, "unstable_document")?;
444:         Ok((saved, expected, proof))
445:     }
446: }
447: 
448: // A dedicated resident may receive one operator selection at startup. The
449: // tool request carries only its public id. Ordinary attachments have no pin.
450: #[derive(Deserialize)]
451: #[serde(deny_unknown_fields)]
452: struct Selection {
453:     id: String,
454:     display: String,
455:     xauthority: PathBuf,
456:     pid: u32,
457:     start_time: u64,
458:     executable: PathBuf,
459:     xid: u32,
460:     expires_ns: u64,
461:     tab: Option<crate::cdp::TabLink>,
462: }
463: 
464: #[derive(Deserialize)]
465: #[serde(deny_unknown_fields)]
466: struct Pin {
467:     path: PathBuf,
468:     dev: u64,
469:     ino: u64,
470:     ctime_ns: i128,
471:     sha256: String,
472: }
473: 
474: impl Pin {
475:     fn check(&self) -> Result<Vec<u8>> {
476:         use std::{
477:             fs::OpenOptions,
478:             io::Read,
479:             os::unix::fs::{MetadataExt, OpenOptionsExt},
480:         };
481:         require(self.path.is_absolute(), "receiver_revoked")?;
482:         let f = OpenOptions::new()
483:             .read(true)
484:             .custom_flags(
485:                 (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32,
486:             )
487:             .open(&self.path)
488:             .map_err(|_| Fault::refuse("receiver_revoked"))?;
489:         let m = f.metadata()?;
490:         require(
491:             m.is_file()
492:                 && m.nlink() == 1
493:                 && m.mode() & 0o077 == 0
494:                 && m.uid() == rustix::process::getuid().as_raw()
495:                 && m.dev() == self.dev
496:                 && m.ino() == self.ino
497:                 && i128::from(m.ctime()) * 1_000_000_000 + i128::from(m.ctime_nsec())
498:                     == self.ctime_ns,
499:             "receiver_revoked",
500:         )?;
501:         let mut bytes = Vec::new();
502:         f.take(4097).read_to_end(&mut bytes)?;
503:         require(
504:             bytes.len() <= 4096 && frame::digest(&bytes) == self.sha256,
505:             "receiver_revoked",
506:         )?;
507:         Ok(bytes)
508:     }
509: }
510: 
511: pub(super) struct Receiver {
512:     pin: Pin,
513:     id: String,
514:     expires: u64,
515:     target: Witness,
516:     tab: Option<crate::cdp::LinkedTab>,
517:     issued: Option<(String, u32, u64)>,
518:     // Drop releases the seat even on resident loss. Serialize across transports.
519:     _seat: std::os::unix::net::UnixDatagram,
520: }
521: 
522: impl Receiver {
523:     pub(super) fn take(display: &str, auth: &Path, b: &Binding) -> Result<Option<Box<Self>>> {
524:         use std::io::Read;
525:         use std::os::{
526:             linux::net::SocketAddrExt,
527:             unix::net::{SocketAddr, UnixDatagram},
528:         };
529:         // Never consult a file in a borrowed application's directory. Only
530:         // the launching operator can pass the private resident this descriptor.
531:         if std::fs::read_link("/proc/self/fd/0").as_deref().ok()
532:             != Some(Path::new("/memfd:standpoint-receiver (deleted)"))
533:         {
534:             return Ok(None);
535:         }
536:         let mut bytes = Vec::new();
537:         std::io::stdin()
538:             .lock()
539:             .take(16385)
540:             .read_to_end(&mut bytes)?;
541:         require(bytes.len() <= 16384, "invalid_receiver")?;
542:         let pin: Pin = serde_json::from_slice(&bytes)?;
543:         let s: Selection = serde_json::from_slice(&pin.check()?)?;
544:         let w = &b.w;
545:         let now = crate::action::mono_ns();
546:         require(
547:             s.display == display
548:                 && s.xauthority == auth
549:                 && s.xauthority.is_absolute()
550:                 && s.executable.is_absolute()
551:                 && s.pid == w.pid
552:                 && s.start_time == w.start_time
553:                 && s.xid == w.xid
554:                 && s.executable == w.executable
555:                 && s.id.len() == 32
556:                 && s.id.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
557:                 && s.expires_ns > now
558:                 && s.expires_ns - now <= 300_000_000_000,
559:             "invalid_receiver",
560:         )?;
561:         let addr =
562:             SocketAddr::from_abstract_name(format!("standpoint.receiver.{display}").as_bytes())?;
563:         let seat =
564:             UnixDatagram::bind_addr(&addr).map_err(|_| Fault::refuse("shared_input_receiver"))?;
565:         validate_target(&b.x, w)?;
566:         let tab = s.tab.map(|link| link.open(w, &s.id)).transpose()?;
567:         let mut receiver = Self {
568:             pin,
569:             id: s.id,
570:             expires: s.expires_ns,
571:             target: w.clone(),
572:             tab,
573:             issued: None,
574:             _seat: seat,
575:         };
576:         receiver.index(&b.x)?;
577:         Ok(Some(Box::new(receiver)))
578:     }
579: 
580:     fn live(&self) -> Result<()> {
581:         self.pin.check()?;
582:         require(crate::action::mono_ns() < self.expires, "receiver_expired")?;
583:         authority_live()
584:     }
585: 
586:     fn check_title(x: &X, xid: u32) -> Result<()> {
587:         let title = x11::title(x, xid)?.to_lowercase();
588:         require(
589:             ![
590:                 "sign in",
591:                 "sign-in",
592:                 "log in",
593:                 "login",
594:                 "password",
595:                 "challenge",
596:                 "captcha",
597:                 "verification code",
598:                 "verify you are human",
599:                 "human verification",
600:                 "not a robot",
601:                 "two-factor",
602:                 "2fa",
603:                 "security check",
604:                 "passcode",
605:                 "iniciar sesión",
606:                 "iniciar sesion",
607:                 "contraseña",
608:                 "contrasena",
609:                 "verificación humana",
610:                 "verifica que eres humano",
611:             ]
612:             .iter()
613:             .any(|marker| title.contains(marker)),
614:             "receiver_unavailable",
615:         )
616:     }
617: 
618:     fn window(&self, x: &X) -> Result<u32> {
619:         validate_target(x, &self.target)?;
620:         require(
621:             x11::transient(x, self.target.xid)?.is_none() && neutral(x)?,
622:             "receiver_busy",
623:         )?;
624:         Self::check_title(x, self.target.xid)?;
625:         let property = x.intern_atom(true, b"_STANDPOINT_SELECTION")?.reply()?.atom;
626:         require(property != 0, "receiver_unavailable")?;
627:         let value = x
628:             .get_property(false, self.target.xid, property, AtomEnum::STRING, 0, 16)?
629:             .reply()?;
630:         require(
631:             value.format == 8 && value.bytes_after == 0,
632:             "receiver_unavailable",
633:         )?;
634:         std::str::from_utf8(&value.value)
635:             .ok()
636:             .and_then(|v| v.strip_prefix(&self.id)?.strip_prefix(':')?.parse().ok())
637:             .ok_or_else(|| Fault::refuse("receiver_unavailable"))
638:     }
639: 
640:     fn index(&mut self, x: &X) -> Result<u32> {
641:         self.live()?;
642:         if let Some(tab) = &mut self.tab {
643:             validate_target(x, &self.target)?;
644:             require(
645:                 neutral(x)? && x11::transient(x, self.target.xid)?.is_none(),
646:                 "receiver_busy",
647:             )?;
648:             Self::check_title(x, self.target.xid)?;
649:             tab.index()
650:         } else {
651:             self.window(x)
652:         }
653:     }
654: 
655:     pub(super) fn status(&mut self, x: &X, epoch: u64) -> Result<Value> {
656:         let index = self.index(x)?;
657:         if self
658:             .issued
659:             .as_ref()
660:             .is_none_or(|(_, i, e)| (*i, *e) != (index, epoch))
661:         {
662:             self.issued = Some((token()?, index, epoch));
663:         }
664:         let kind = if self.tab.is_some() {
665:             "browser"
666:         } else {
667:             "program"
668:         };
669:         Ok(
670:             json!({"id":self.id,"kind":kind,"index":index,"expires_ns":self.expires,
671:             "frame_id":self.issued.as_ref().unwrap().0,"xid":self.target.xid}),
672:         )
673:     }
674: 
675:     // Send to the exact client. XTEST could be redirected by a focus or grab change.
676:     fn send(&self, x: &X, before: u32, down: bool, attempted: &mut bool) -> Result<()> {
677:         let setup = x.setup();
678:         let first = setup.min_keycode;
679:         let map = x
680:             .get_keyboard_mapping(first, setup.max_keycode - first + 1)?
681:             .reply()?;
682:         let sym = if down { 0xff54 } else { 0xff52 };
683:         require(map.keysyms_per_keycode != 0, "unsupported_key")?;
684:         let code = map
685:             .keysyms
686:             .chunks(usize::from(map.keysyms_per_keycode))
687:             .position(|row| row[0] == sym)
688:             .ok_or_else(|| Fault::refuse("unsupported_key"))?;
689:         x11::grabbed(x, || {
690:             require(self.window(x)? == before, "stale_frame")?;
691:             let id = self.target.xid;
692:             require(x11::focus(x, id)? == id, "focus_mismatch")?;
693:             self.live()?;
694:             *attempted = true;
695:             for (ty, mask) in [
696:                 (KEY_PRESS_EVENT, EventMask::KEY_PRESS),
697:                 (KEY_RELEASE_EVENT, EventMask::KEY_RELEASE),
698:             ] {
699:                 x.send_event(
700:                     false,
701:                     id,
702:                     mask,
703:                     KeyPressEvent {
704:                         response_type: ty,
705:                         detail: first + code as u8,
706:                         sequence: 0,
707:                         time: 0,
708:                         root: x11::root(x),
709:                         event: id,
710:                         child: 0,
711:                         root_x: 0,
712:                         root_y: 0,
713:                         event_x: 0,
714:                         event_y: 0,
715:                         state: KeyButMask::default(),
716:                         same_screen: true,
717:                     },
718:                 )?
719:                 .check()?;
720:             }
721:             Ok(())
722:         })
723:     }
724: 
725:     fn step(
726:         &mut self,
727:         x: &X,
728:         epoch: u64,
729:         frame: &str,
730:         down: bool,
731:         attempted: &mut bool,
732:     ) -> Result<(u32, u32)> {
733:         let (id, before, at) = self
734:             .issued
735:             .take()
736:             .ok_or_else(|| Fault::refuse("invalid_grant"))?;
737:         require(
738:             id == frame && at == epoch && self.index(x)? == before,
739:             "stale_frame",
740:         )?;
741:         let after = before
742:             .checked_add_signed(if down { 1 } else { -1 })
743:             .ok_or_else(|| Fault::refuse("selection_limit"))?;
744:         self.live()?;
745:         if let Some(tab) = &mut self.tab {
746:             tab.select(before, after, attempted)?;
747:         } else {
748:             self.send(x, before, down, attempted)?;
749:         }
750:         let end = child_deadline(0.5, Duration::from_millis(500));
751:         loop {
752:             let current = self.index(x)?;
753:             if current == after {
754:                 return Ok((before, after));
755:             }
756:             require(
757:                 current == before && Instant::now() < end,
758:                 "receiver_unproved",
759:             )?;
760:             std::thread::sleep(Duration::from_millis(10));
761:         }
762:     }
763: }
764: 
765: impl Binding {
766:     pub(super) fn receiver_status(&mut self) -> Result<Value> {
767:         self.holder.ai()?;
768:         self.refresh()?;
769:         require(!self.uncertain && self.geometry == 1, "receiver_revoked")?;
770:         self.receiver
771:             .as_mut()
772:             .ok_or_else(|| Fault::refuse("borrowed_read_only"))?
773:             .status(&self.x, self.control)
774:     }
775: 
776:     pub(super) fn receiver_key(&mut self, frame: &str, down: bool) -> Result<Output> {
777:         self.holder.ai()?;
778:         self.refresh()?;
779:         require(!self.uncertain && self.geometry == 1, "receiver_revoked")?;
780:         let receiver = self
781:             .receiver
782:             .as_mut()
783:             .ok_or_else(|| Fault::refuse("borrowed_read_only"))?;
784:         let mut attempted = false;
785:         let result = receiver.step(&self.x, self.control, frame, down, &mut attempted);
786:         if attempted {
787:             self.control += 1;
788:         }
789:         match result {
790:             Ok((before, after)) => Ok(json_output(
791:                 json!({"frame_id":frame,"before":before,"after":after,
792:                 "control_epoch":self.control,"id":receiver.id}),
793:             )),
794:             Err(_) if attempted => {
795:                 self.uncertain = true;
796:                 Err(Fault::runtime("delivery_uncertain"))
797:             }
798:             Err(e) => Err(e),
799:         }
800:     }
801: }
802: 
803: impl Receiver {
804:     pub(super) fn revoke(&mut self) {
805:         self.issued = None;
806:     }
807: 
808:     pub(super) fn cancel(&mut self, frame: &str) -> Result<Output> {
809:         require(
810:             self.issued.as_ref().is_some_and(|(id, _, _)| id == frame),
811:             "already_terminal",
812:         )?;
813:         self.issued = None;
814:         Ok(json_output(json!({"cancelled":frame})))
815:     }
816: }
```
