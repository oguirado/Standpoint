# src/x11.rs, lines 1 to 814, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/x11.rs

```text
1: use crate::{
2:     Fault, Result,
3:     action::PointerAction,
4:     frame, require,
5:     run_reactor::{AppLiveness, HoverQualifier, Stamp, StepWindow},
6: };
7: use rustix::event::{PollFd, PollFlags, poll};
8: use rustix::{
9:     io::Errno,
10:     net::sockopt::socket_peercred,
11:     process::{PidfdFlags, Signal, getuid, pidfd_open, pidfd_send_signal},
12: };
13: use serde::Serialize;
14: use std::{
15:     fs,
16:     os::unix::fs::MetadataExt,
17:     path::{Path, PathBuf},
18:     sync::atomic::{AtomicBool, Ordering},
19:     time::{Duration, Instant},
20: };
21: use std::{
22:     io,
23:     os::fd::{AsFd, OwnedFd},
24: };
25: use x11rb::{
26:     connection::{Connection, RequestConnection, SequenceNumber},
27:     cookie::{Cookie, VoidCookie},
28:     errors::{ConnectionError, ReplyError},
29:     protocol::{Event, res, xinput, xproto::*, xtest},
30:     rust_connection::{DefaultStream, RustConnection},
31: };
32: use x11rb::{
33:     rust_connection::{PollMode, Stream},
34:     utils::RawFdContainer,
35:     wrapper::ConnectionExt as _,
36: };
37: pub type X = RustConnection<TimedStream>;
38: pub struct TimedStream(DefaultStream, AtomicBool);
39: thread_local! { static END:std::cell::Cell<Option<Instant>>=const{std::cell::Cell::new(None)}; }
40: // All X work for one operation executes on its receiving thread.
41: pub fn deadline(end: Instant) {
42:     END.set(Some(end));
43: }
44: impl TimedStream {
45:     fn remaining(&self) -> io::Result<std::time::Duration> {
46:         END.get()
47:             .and_then(|end| end.checked_duration_since(Instant::now()))
48:             .ok_or_else(|| io::ErrorKind::TimedOut.into())
49:     }
50: }
51: impl Stream for TimedStream {
52:     fn poll(&self, mode: PollMode) -> io::Result<()> {
53:         let mut flags = PollFlags::empty();
54:         if mode.readable() {
55:             flags |= PollFlags::IN;
56:         }
57:         if mode.writable() {
58:             flags |= PollFlags::OUT;
59:         }
60:         let mut fds = [PollFd::from_borrowed_fd(self.0.as_fd(), flags)];
61:         loop {
62:             match poll(
63:                 &mut fds,
64:                 Some(&self.remaining()?.try_into().map_err(io::Error::other)?),
65:             ) {
66:                 Ok(0) => return Err(io::ErrorKind::TimedOut.into()),
67:                 Ok(_) => return Ok(()),
68:                 Err(rustix::io::Errno::INTR) => continue,
69:                 Err(e) => return Err(e.into()),
70:             }
71:         }
72:     }
73:     fn read(&self, buf: &mut [u8], fds: &mut Vec<RawFdContainer>) -> io::Result<usize> {
74:         self.remaining()?;
75:         self.0.read(buf, fds)
76:     }
77:     fn write(&self, buf: &[u8], fds: &mut Vec<RawFdContainer>) -> io::Result<usize> {
78:         self.remaining()?;
79:         self.0.write(buf, fds)
80:     }
81:     fn write_vectored(
82:         &self,
83:         buf: &[io::IoSlice<'_>],
84:         fds: &mut Vec<RawFdContainer>,
85:     ) -> io::Result<usize> {
86:         self.remaining()?;
87:         self.0.write_vectored(buf, fds)
88:     }
89: }
90: impl From<x11rb::errors::ConnectionError> for Fault {
91:     fn from(e: x11rb::errors::ConnectionError) -> Self {
92:         Self::runtime(e)
93:     }
94: }
95: impl From<x11rb::errors::ReplyError> for Fault {
96:     fn from(e: x11rb::errors::ReplyError) -> Self {
97:         Self::runtime(e)
98:     }
99: }
100: 
101: pub fn display_number(display: &str) -> Result<u16> {
102:     let n = local_display(display)?;
103:     require(n >= 121, "invalid_display")?;
104:     Ok(n)
105: }
106: pub(crate) fn local_display(display: &str) -> Result<u16> {
107:     let n = display
108:         .strip_prefix(':')
109:         .and_then(|n| n.parse::<u16>().ok())
110:         .ok_or_else(|| Fault::refuse("invalid_display"))?;
111:     require(display == format!(":{n}"), "invalid_display")?;
112:     Ok(n)
113: }
114: pub fn xsocket(n: u16) -> PathBuf {
115:     format!("/tmp/.X11-unix/X{n}").into()
116: }
117: fn proc_error(e: io::Error) -> Fault {
118:     if e.kind() == io::ErrorKind::NotFound
119:         || e.raw_os_error() == Some(rustix::io::Errno::SRCH.raw_os_error())
120:     {
121:         Fault::refuse("stale_process")
122:     } else {
123:         Fault::runtime(e)
124:     }
125: }
126: pub(crate) fn target_error(id: u32, e: x11rb::errors::ReplyError) -> Fault {
127:     use x11rb::{errors::ReplyError, protocol::ErrorKind};
128:     match e {
129:         ReplyError::X11Error(ref err)
130:             if err.bad_value == id
131:                 && matches!(err.error_kind, ErrorKind::Window | ErrorKind::Drawable) =>
132:         {
133:             Fault::refuse("stale_target")
134:         }
135:         other => other.into(),
136:     }
137: }
138: pub(crate) fn xres_error_with(
139:     id: u32,
140:     e: x11rb::errors::ReplyError,
141:     vanished: impl FnOnce() -> Result<bool>,
142: ) -> Fault {
143:     use x11rb::{errors::ReplyError, protocol::ErrorKind};
144:     match &e {
145:         ReplyError::X11Error(err)
146:             if err.bad_value == id
147:                 && matches!(
148:                     err.error_kind,
149:                     ErrorKind::Window | ErrorKind::Drawable | ErrorKind::Value
150:                 ) =>
151:         {
152:             Fault::refuse("stale_target")
153:         }
154:         ReplyError::X11Error(err) if err.error_kind == ErrorKind::Value && err.bad_value == 0 => {
155:             match vanished() {
156:                 Ok(true) => Fault::refuse("stale_target"),
157:                 Ok(false) => e.into(),
158:                 Err(err) => err,
159:             }
160:         }
161:         _ => e.into(),
162:     }
163: }
164: fn xres_vanished(x: &X, id: u32) -> Result<bool> {
165:     Ok(sibling_reply(id, x.get_window_attributes(id)?.reply())?.is_none())
166: }
167: pub(crate) fn xres_reply<T>(
168:     x: &X,
169:     id: u32,
170:     reply: std::result::Result<T, x11rb::errors::ReplyError>,
171: ) -> Result<T> {
172:     reply.map_err(|e| xres_error_with(id, e, || xres_vanished(x, id)))
173: }
174: pub(crate) fn xres_sibling_reply<T>(
175:     x: &X,
176:     id: u32,
177:     reply: std::result::Result<T, x11rb::errors::ReplyError>,
178: ) -> Result<Option<T>> {
179:     match xres_reply(x, id, reply) {
180:         Ok(value) => Ok(Some(value)),
181:         Err(e) if e.code == "stale_target" => Ok(None),
182:         Err(e) => Err(e),
183:     }
184: }
185: #[derive(Clone, Copy, Debug, PartialEq, Eq)]
186: pub(crate) enum ImageProbe {
187:     NotViewable,
188:     StaleGeometry,
189:     Unchanged,
190: }
191: pub(crate) fn image_error_with(
192:     id: u32,
193:     e: x11rb::errors::ReplyError,
194:     probe: impl FnOnce() -> Result<ImageProbe>,
195: ) -> Fault {
196:     use x11rb::{errors::ReplyError, protocol::ErrorKind};
197:     match &e {
198:         ReplyError::X11Error(err)
199:             if err.bad_value == id
200:                 && matches!(err.error_kind, ErrorKind::Window | ErrorKind::Drawable) =>
201:         {
202:             Fault::refuse("stale_target")
203:         }
204:         ReplyError::X11Error(err)
205:             if err.error_kind == ErrorKind::Match
206:                 && (err.bad_value == 0 || err.bad_value == id) =>
207:         {
208:             match probe() {
209:                 Ok(ImageProbe::NotViewable | ImageProbe::Unchanged) => {
210:                     Fault::refuse("window_not_viewable")
211:                 }
212:                 Ok(ImageProbe::StaleGeometry) => Fault::refuse("stale_geometry"),
213:                 Err(err) => err,
214:             }
215:         }
216:         _ => e.into(),
217:     }
218: }
219: fn probe_image_match(x: &X, w: &Witness) -> Result<ImageProbe> {
220:     let a = x
221:         .get_window_attributes(w.xid)?
222:         .reply()
223:         .map_err(|e| target_error(w.xid, e))?;
224:     if a.map_state != MapState::VIEWABLE || a.class != WindowClass::INPUT_OUTPUT {
225:         return Ok(ImageProbe::NotViewable);
226:     }
227:     let g = x
228:         .get_geometry(w.xid)?
229:         .reply()
230:         .map_err(|e| target_error(w.xid, e))?;
231:     if (g.width, g.height, g.depth) != (w.width, w.height, w.depth) {
232:         return Ok(ImageProbe::StaleGeometry);
233:     }
234:     let pos = x
235:         .translate_coordinates(w.xid, root(x), 0, 0)?
236:         .reply()
237:         .map_err(|e| target_error(w.xid, e))?;
238:     let screen = &x.setup().roots[0];
239:     let (left, top) = (i32::from(pos.dst_x), i32::from(pos.dst_y));
240:     let right = left + i32::from(w.width);
241:     let bottom = top + i32::from(w.height);
242:     if (pos.dst_x, pos.dst_y) != (w.x, w.y)
243:         || left < 0
244:         || top < 0
245:         || right > i32::from(screen.width_in_pixels)
246:         || bottom > i32::from(screen.height_in_pixels)
247:     {
248:         return Ok(ImageProbe::StaleGeometry);
249:     }
250:     Ok(ImageProbe::Unchanged)
251: }
252: pub fn start(pid: u32) -> Result<u64> {
253:     process_lineage(pid).map(|(_, start)| start)
254: }
255: 
256: fn process_lineage(pid: u32) -> Result<(u32, u64)> {
257:     require(pid > 1, "stale_process")?;
258:     let path = format!("/proc/{pid}");
259:     require(
260:         fs::metadata(&path).map_err(proc_error)?.uid() == getuid().as_raw(),
261:         "target_mismatch",
262:     )?;
263:     fs::read_to_string(format!("{path}/stat"))
264:         .map_err(proc_error)?
265:         .rsplit_once(')')
266:         .and_then(|(_, s)| {
267:             let mut fields = s.split_whitespace();
268:             let parent = fields.nth(1)?.parse().ok()?;
269:             let start = fields.nth(17)?.parse().ok()?;
270:             Some((parent, start))
271:         })
272:         .ok_or_else(|| Fault::refuse("stale_process"))
273: }
274: 
275: pub(crate) fn descends_from(mut pid: u32, root: (u32, u64)) -> bool {
276:     let mut youngest = u64::MAX;
277:     for _ in 0..128 {
278:         let Ok((parent, start)) = process_lineage(pid) else {
279:             return false;
280:         };
281:         if start > youngest || start < root.1 {
282:             return false;
283:         }
284:         if pid == root.0 {
285:             return start == root.1;
286:         }
287:         youngest = start;
288:         pid = parent;
289:     }
290:     false
291: }
292: 
293: const AUTH: &[u8] = b"MIT-MAGIC-COOKIE-1";
294: pub fn write_auth(path: &Path, n: u16, cookie: &[u8]) -> Result<()> {
295:     use rustix::fs as fd;
296:     use std::io::Write;
297: 
298:     let name = path
299:         .file_name()
300:         .ok_or_else(|| Fault::refuse("invalid_authority"))?;
301:     let parent = path
302:         .parent()
303:         .filter(|parent| !parent.as_os_str().is_empty())
304:         .unwrap_or_else(|| Path::new("."));
305:     let dir = fd::openat2(
306:         fd::CWD,
307:         parent,
308:         fd::OFlags::PATH | fd::OFlags::DIRECTORY | fd::OFlags::CLOEXEC,
309:         fd::Mode::empty(),
310:         fd::ResolveFlags::NO_SYMLINKS,
311:     )
312:     .map_err(|e| match e {
313:         rustix::io::Errno::LOOP => Fault::refuse("invalid_authority"),
314:         _ => e.into(),
315:     })?;
316:     match fd::statat(&dir, name, fd::AtFlags::SYMLINK_NOFOLLOW) {
317:         Ok(old) => require(
318:             fd::FileType::from_raw_mode(old.st_mode) == fd::FileType::RegularFile
319:                 && old.st_uid == getuid().as_raw()
320:                 && old.st_nlink == 1,
321:             "invalid_authority",
322:         )?,
323:         Err(rustix::io::Errno::NOENT) => (),
324:         Err(e) => return Err(e.into()),
325:     }
326: 
327:     let mut b = vec![255, 255];
328:     for f in [&[][..], n.to_string().as_bytes(), AUTH, cookie] {
329:         b.extend((f.len() as u16).to_be_bytes());
330:         b.extend(f);
331:     }
332:     let temporary = format!(".xauthority-{}", crate::token()?);
333:     let private = fd::Mode::RUSR | fd::Mode::WUSR;
334:     let mut file = fs::File::from(fd::openat(
335:         &dir,
336:         &temporary,
337:         fd::OFlags::WRONLY | fd::OFlags::CREATE | fd::OFlags::EXCL | fd::OFlags::CLOEXEC,
338:         private,
339:     )?);
340:     // Replace the directory entry atomically and never write through an existing inode.
341:     let result = (|| {
342:         fd::fchmod(&file, private)?;
343:         file.write_all(&b)?;
344:         fd::renameat(&dir, &temporary, &dir, name)?;
345:         Ok(())
346:     })();
347:     if result.is_err() {
348:         let _ = fd::unlinkat(&dir, &temporary, fd::AtFlags::empty());
349:     }
350:     result
351: }
352: pub fn cookie(path: &Path, n: u16) -> Result<Vec<u8>> {
353:     use std::io::Read;
354:     use std::os::unix::fs::OpenOptionsExt;
355:     let f = fs::OpenOptions::new()
356:         .read(true)
357:         .custom_flags(
358:             rustix::fs::OFlags::NOFOLLOW.bits() as i32 | rustix::fs::OFlags::NONBLOCK.bits() as i32,
359:         )
360:         .open(path)?;
361:     let meta = f.metadata()?;
362:     require(
363:         meta.is_file()
364:             && meta.uid() == getuid().as_raw()
365:             && meta.mode() & 0o077 == 0
366:             && meta.len() <= 65536,
367:         "invalid_authority",
368:     )?;
369:     let mut bytes = Vec::new();
370:     f.take(65537).read_to_end(&mut bytes)?;
371:     require(bytes.len() <= 65536, "invalid_authority")?;
372:     let mut s = &bytes[..];
373:     fn take<'a>(s: &mut &'a [u8], n: usize) -> Result<&'a [u8]> {
374:         let (p, q) = s
375:             .split_at_checked(n)
376:             .ok_or_else(|| Fault::refuse("invalid_authority"))?;
377:         *s = q;
378:         Ok(p)
379:     }
380:     while !s.is_empty() {
381:         let family = take(&mut s, 2)?;
382:         let mut fields = Vec::new();
383:         for _ in 0..4 {
384:             let size = u16::from_be_bytes(take(&mut s, 2)?.try_into().unwrap());
385:             fields.push(take(&mut s, size.into())?);
386:         }
387:         if (family == [1, 0] || family == [255, 255])
388:             && fields[1] == n.to_string().as_bytes()
389:             && fields[2] == AUTH
390:             && fields[3].len() == 16
391:         {
392:             return Ok(fields[3].into());
393:         }
394:     }
395:     Err(Fault::refuse("invalid_authority"))
396: }
397: pub fn connect(n: u16, auth: &[u8], server: Option<u32>) -> Result<X> {
398:     let stream = crate::ipc::connect_local(&xsocket(n))?;
399:     let cred = socket_peercred(&stream).map_err(Fault::runtime)?;
400:     require(
401:         cred.uid == getuid() && server.is_none_or(|pid| cred.pid.as_raw_pid() as u32 == pid),
402:         "display_peer_mismatch",
403:     )?;
404:     if server.is_none() {
405:         let exe = fs::read_link(format!("/proc/{}/exe", cred.pid.as_raw_pid()))?;
406:         require(
407:             ["/usr/bin/Xvfb", "/usr/bin/Xwayland", "/usr/lib/xorg/Xorg"]
408:                 .iter()
409:                 .any(|p| Path::new(p) == exe),
410:             "display_peer_mismatch",
411:         )?;
412:     }
413:     let (stream, _) = DefaultStream::from_unix_stream(stream)?;
414:     let stream = TimedStream(stream, AtomicBool::new(false));
415:     let x = X::connect_to_stream_with_auth_info(stream, 0, AUTH.into(), auth.into())
416:         .map_err(Fault::runtime)?;
417:     let version = res::query_version(&x, 1, 2)?.reply()?;
418:     require(
419:         (version.server_major, version.server_minor) >= (1, 2),
420:         "xres_unavailable",
421:     )?;
422:     Ok(x)
423: }
424: pub fn root(x: &X) -> u32 {
425:     x.setup().roots[0].root
426: }
427: #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
428: pub struct Witness {
429:     pub xid: u32,
430:     pub pid: u32,
431:     pub start_time: u64,
432:     pub executable: PathBuf,
433:     pub class: String,
434:     pub parent: u32,
435:     pub x: i16,
436:     pub y: i16,
437:     pub width: u16,
438:     pub height: u16,
439:     pub depth: u8,
440:     pub visual: u32,
441: }
442: /// The local client PID XRes reports for the window's owner, if any.
443: pub(crate) fn client_pid(x: &X, id: u32) -> Result<Option<u32>> {
444:     Ok(client_pids(x, id)?.next())
445: }
446: /// An XRes client spec of zero reports all local client PIDs.
447: pub(crate) fn client_pids(x: &X, id: u32) -> Result<impl Iterator<Item = u32>> {
448:     let clients = xres_reply(
449:         x,
450:         id,
451:         res::query_client_ids(
452:             x,
453:             &[res::ClientIdSpec {
454:                 client: id,
455:                 mask: res::ClientIdMask::LOCAL_CLIENT_PID,
456:             }],
457:         )?
458:         .reply(),
459:     )?;
460:     if id != 0 && clients.ids.is_empty() {
461:         x.get_window_attributes(id)?
462:             .reply()
463:             .map_err(|e| target_error(id, e))?;
464:     }
465:     Ok(clients
466:         .ids
467:         .into_iter()
468:         .filter(|c| c.spec.mask == res::ClientIdMask::LOCAL_CLIENT_PID && c.value.len() == 1)
469:         .map(|c| c.value[0]))
470: }
471: pub fn witness(x: &X, id: u32, pid: u32, since: u64) -> Result<Witness> {
472:     witness_with(x, id, pid, since, true)
473: }
474: pub(crate) fn process_identity(pid: u32) -> Result<(u64, PathBuf)> {
475:     let since = start(pid)?;
476:     let exe = fs::read_link(format!("/proc/{pid}/exe")).map_err(proc_error)?;
477:     require(start(pid)? == since, "stale_process")?;
478:     Ok((since, exe))
479: }
480: /// Witness a window; only an owned program window may omit WM_CLASS.
481: pub(crate) fn witness_with(x: &X, id: u32, pid: u32, since: u64, class: bool) -> Result<Witness> {
482:     let identity = process_identity(pid)?;
483:     require(id != root(x) && identity.0 == since, "stale_process")?;
484:     let exe = identity.1;
485:     let w = drawable(x, id, (pid, since, exe), class, false)?;
486:     require(start(pid)? == since, "stale_process")?;
487:     Ok(w)
488: }
489: pub(crate) fn live(x: &X, w: &Witness, program: bool) -> Result<()> {
490:     let owner = (w.pid, w.start_time, w.executable.clone());
491:     require(
492:         drawable(x, w.xid, owner, !w.class.is_empty(), program)? == *w,
493:         "stale_geometry",
494:     )
495: }
496: pub(crate) fn drawable(
497:     x: &X,
498:     id: u32,
499:     owner: (u32, u64, PathBuf),
500:     class: bool,
501:     program: bool,
502: ) -> Result<Witness> {
503:     window_witness(x, id, owner, class, program, true)
504: }
505: /// Witness a Program root child that may still be unmapped. It proves identity
506: /// only. Capture and input require `drawable`.
507: pub(crate) fn structural(x: &X, id: u32, owner: (u32, u64, PathBuf)) -> Result<Witness> {
508:     window_witness(x, id, owner, false, true, false)
509: }
510: fn window_witness(
511:     x: &X,
512:     id: u32,
513:     (pid, since, executable): (u32, u64, PathBuf),
514:     class: bool,
515:     program: bool,
516:     mapped: bool,
517: ) -> Result<Witness> {
518:     let a = x
519:         .get_window_attributes(id)?
520:         .reply()
521:         .map_err(|e| target_error(id, e))?;
522:     require(
523:         (!mapped || a.map_state == MapState::VIEWABLE)
524:             && a.class == WindowClass::INPUT_OUTPUT
525:             && (!program || !a.override_redirect),
526:         "window_not_viewable",
527:     )?;
528:     require(client_pid(x, id)? == Some(pid), "target_mismatch")?;
529:     let name = x
530:         .get_property(false, id, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)?
531:         .reply()
532:         .map_err(|e| target_error(id, e))?
533:         .value;
534:     require(!class || !name.is_empty(), "target_mismatch")?;
535:     let class = name;
536:     let g = x
537:         .get_geometry(id)?
538:         .reply()
539:         .map_err(|e| target_error(id, e))?;
540:     let pos = x
541:         .translate_coordinates(id, root(x), 0, 0)?
542:         .reply()
543:         .map_err(|e| target_error(id, e))?;
544:     let parent = parent(x, id)?;
545:     require(!program || parent == root(x), "target_mismatch")?;
546:     Ok(Witness {
547:         xid: id,
548:         pid,
549:         start_time: since,
550:         executable,
551:         class: String::from_utf8_lossy(&class).into_owned(),
552:         parent,
553:         x: pos.dst_x,
554:         y: pos.dst_y,
555:         width: g.width,
556:         height: g.height,
557:         depth: g.depth,
558:         visual: a.visual,
559:     })
560: }
561: pub fn focus(x: &X, id: u32) -> Result<u32> {
562:     let focus = x.get_input_focus()?.reply()?.focus;
563:     let mut f = focus;
564:     for _ in 0..32 {
565:         if f == id {
566:             return Ok(focus);
567:         }
568:         if f <= 1 || f == root(x) {
569:             break;
570:         }
571:         f = parent(x, f)?;
572:     }
573:     Err(Fault::refuse("focus_mismatch"))
574: }
575: /// The concrete WM_TRANSIENT_FOR parent, if any.
576: pub(crate) fn transient(x: &X, id: u32) -> Result<Option<u32>> {
577:     let (parent_atom, window) = (AtomEnum::WM_TRANSIENT_FOR, AtomEnum::WINDOW);
578:     let property = x.get_property(false, id, parent_atom, window, 0, 1)?;
579:     let v = property.reply().map_err(|e| target_error(id, e))?;
580:     if v.type_ == 0 {
581:         return Ok(None);
582:     }
583:     let parent = v
584:         .value32()
585:         .and_then(|mut ids| ids.next())
586:         .filter(|&id| id != 0);
587:     let valid = v.type_ == u32::from(window) && v.value_len == 1 && v.bytes_after == 0;
588:     require(valid && parent.is_some(), "invalid_transient")?;
589:     // SDL can mark a normal root child transient for the window group.
590:     // The root sentinel is never a concrete dialog parent or proof of ownership.
591:     if parent == Some(root(x)) && window_type_normal(x, id)? == Some(true) && top(x, id)? == id {
592:         return Ok(None);
593:     }
594:     Ok(parent)
595: }
596: fn window_type_normal(x: &X, id: u32) -> Result<Option<bool>> {
597:     window_type(x, id, b"_NET_WM_WINDOW_TYPE_NORMAL")
598: }
599: /// Whether a typed window declares `name`, or None if it is untyped.
600: fn window_type(x: &X, id: u32, name: &[u8]) -> Result<Option<bool>> {
601:     let kind = x.intern_atom(true, b"_NET_WM_WINDOW_TYPE")?.reply()?.atom;
602:     if kind == 0 {
603:         return Ok(None);
604:     }
605:     let named = x.intern_atom(false, name)?.reply()?.atom;
606:     let v = x
607:         .get_property(false, id, kind, AtomEnum::ATOM, 0, 16)?
608:         .reply()
609:         .map_err(|e| target_error(id, e))?;
610:     if v.type_ == 0 {
611:         return Ok(None);
612:     }
613:     Ok(Some(
614:         v.type_ == u32::from(AtomEnum::ATOM)
615:             && v.bytes_after == 0
616:             && v.value32()
617:                 .is_some_and(|mut kinds| kinds.any(|k| k == named)),
618:     ))
619: }
620: 
621: /// A primary top-level has no concrete transient parent and is untyped or typed normal.
622: pub(crate) fn primary(x: &X, id: u32) -> Result<bool> {
623:     Ok(transient(x, id)?.is_none() && window_type_normal(x, id)?.unwrap_or(true))
624: }
625: /// Whether a live window is mapped along with its ancestors.
626: pub(crate) fn viewable(x: &X, id: u32) -> Result<bool> {
627:     let attributes = sibling_reply(id, x.get_window_attributes(id)?.reply())?;
628:     Ok(attributes.is_some_and(|a| a.map_state == MapState::VIEWABLE))
629: }
630: /// A window typed as a dialog. An untyped window is never one.
631: pub(crate) fn dialog(x: &X, id: u32) -> Result<bool> {
632:     Ok(window_type(x, id, b"_NET_WM_WINDOW_TYPE_DIALOG")? == Some(true))
633: }
634: /// Follow a typed dialog's concrete WM_TRANSIENT_FOR links to the primary behind it, which
635: /// may be unmapped. `link` proves that a window belongs to the program. The path starts at
636: /// the dialog and ends at its primary. A dialog without a parent is its own startup anchor.
637: pub(crate) fn startup_chain(
638:     x: &X,
639:     mut id: u32,
640:     mut link: impl FnMut(u32) -> Result<Option<Witness>>,
641: ) -> Result<Vec<Witness>> {
642:     let mut path: Vec<Witness> = vec![];
643:     loop {
644:         let window = link(id)?.ok_or_else(|| Fault::refuse("foreign_transient"))?;
645:         path.push(window);
646:         let Some(parent) = transient(x, id)? else {
647:             let root = if path.len() == 1 {
648:                 dialog(x, id)?
649:             } else {
650:                 primary(x, id)?
651:             };
652:             require(root, "foreign_transient")?;
653:             return Ok(path);
654:         };
655:         require(
656:             dialog(x, id)?
657:                 && path.len() < 8
658:                 && parent != root(x)
659:                 && path.iter().all(|window| window.xid != parent),
660:             "foreign_transient",
661:         )?;
662:         id = parent;
663:     }
664: }
665: /// The window title: UTF-8 `_NET_WM_NAME`, else `WM_NAME`, bounded to 1 KiB.
666: pub(crate) fn title(x: &X, id: u32) -> Result<String> {
667:     let net = x.intern_atom(true, b"_NET_WM_NAME")?.reply()?.atom;
668:     for name in [net, AtomEnum::WM_NAME.into()] {
669:         if name == 0 {
670:             continue;
671:         }
672:         let v = x
673:             .get_property(false, id, name, AtomEnum::ANY, 0, 256)?
674:             .reply()
675:             .map_err(|e| target_error(id, e))?;
676:         if v.format == 8 && !v.value.is_empty() {
677:             return Ok(String::from_utf8_lossy(&v.value).into_owned());
678:         }
679:     }
680:     Ok(String::new())
681: }
682: /// The parent of a live window.
683: fn parent(x: &X, id: u32) -> Result<u32> {
684:     let tree = x.query_tree(id)?.reply().map_err(|e| target_error(id, e))?;
685:     Ok(tree.parent)
686: }
687: /// The root child that contains `id`.
688: pub(crate) fn top(x: &X, mut id: u32) -> Result<u32> {
689:     for _ in 0..32 {
690:         let parent = parent(x, id)?;
691:         if parent == root(x) {
692:             return Ok(id);
693:         }
694:         id = parent;
695:     }
696:     Err(Fault::refuse("focus_mismatch"))
697: }
698: /// Follow WM_TRANSIENT_FOR from `top`, the top-level holding `focus`, to `main`. Every window
699: /// on the way and the focus window itself must belong to the instance (`link` gives ownership
700: /// and transient parent). Returns the transient path, focused top-level first; it is empty
701: /// when `main` holds focus.
702: pub(crate) fn chain(
703:     main: u32,
704:     focus: u32,
705:     top: u32,
706:     mut link: impl FnMut(u32) -> Result<(bool, Option<u32>)>,
707: ) -> Result<Vec<u32>> {
708:     let mut path = vec![];
709:     let mut id = top;
710:     for _ in 0..8 {
711:         let (owned, parent) = link(id)?;
712:         if !owned {
713:             return Err(Fault::refuse(if path.is_empty() {
714:                 "focus_mismatch"
715:             } else {
716:                 "foreign_transient"
717:             }));
718:         }
719:         if id == main {
720:             // A foreign client's window embedded in an owned one never holds owned focus.
721:             require(parent.is_none(), "foreign_transient")?;
722:             require(focus == top || link(focus)?.0, "foreign_focus")?;
723:             return Ok(path);
724:         }
725:         path.push(id);
726:         id = parent.ok_or_else(|| Fault::refuse("focus_mismatch"))?;
727:         require(!path.contains(&id), "foreign_transient")?;
728:     }
729:     Err(Fault::refuse("foreign_transient"))
730: }
731: pub(crate) type FocusPath = Vec<(u32, u32, Option<u32>)>;
732: /// Resolve the owned top-level, transient ancestry, and exact focus receiver.
733: /// `owned` proves a window-owning PID belongs to the instance.
734: pub(crate) fn owned_focus(x: &X, main: u32, owned: impl Fn(u32) -> bool) -> Result<FocusPath> {
735:     let focus = x.get_input_focus()?.reply()?.focus;
736:     require(focus > 1 && focus != root(x), "focus_mismatch")?;
737:     let mut proof = Vec::new();
738:     chain(main, focus, top(x, focus)?, |id| {
739:         let Some(pid) = client_pid(x, id)?.filter(|&pid| owned(pid)) else {
740:             return Ok((false, None));
741:         };
742:         let parent = transient(x, id)?;
743:         proof.push((id, pid, parent));
744:         Ok((true, parent))
745:     })?;
746:     Ok(proof)
747: }
748: /// Find the owned transient ancestry of a top-level candidate.
749: fn modal_path(
750:     x: &X,
751:     main: u32,
752:     id: u32,
753:     link: impl FnMut(u32) -> Result<(bool, Option<u32>)>,
754: ) -> Result<Vec<u32>> {
755:     let path = chain(main, id, id, link)?;
756:     for &window in &path {
757:         let a = x
758:             .get_window_attributes(window)?
759:             .reply()
760:             .map_err(|e| target_error(window, e))?;
761:         require(
762:             viewable_modal(&a) && top(x, window)? == window,
763:             "focus_mismatch",
764:         )?;
765:     }
766:     Ok(path)
767: }
768: 
769: fn viewable_modal(a: &GetWindowAttributesReply) -> bool {
770:     a.map_state == MapState::VIEWABLE
771:         && a.class == WindowClass::INPUT_OUTPUT
772:         && !a.override_redirect
773: }
774: pub(crate) fn modal_above(
775:     x: &X,
776:     main: u32,
777:     target: u32,
778:     id: u32,
779:     owned: impl Fn(u32) -> bool,
780: ) -> Result<bool> {
781:     let path = match modal_path(x, main, id, |id| {
782:         let owned = client_pid(x, id)?.is_some_and(&owned);
783:         Ok((owned, if owned { transient(x, id)? } else { None }))
784:     }) {
785:         Ok(path) => path,
786:         Err(e) if ["focus_mismatch", "foreign_transient"].contains(&e.code.as_str()) => {
787:             return Ok(false);
788:         }
789:         Err(e) => return Err(e),
790:     };
791:     Ok(!path.is_empty() && (target == main || path[1..].contains(&target)))
792: }
793: /// The deepest live modal chained to `main` through owned WM_TRANSIENT_FOR links: a viewable
794: /// InputOutput root child that is not override-redirect, topmost among equals; else `main`.
795: pub(crate) fn owned_modal(x: &X, main: u32, owned: impl Fn(u32) -> bool) -> Result<u32> {
796:     modal(x, main, owned, false)
797: }
798: 
799: /// The explicit transfer has a single direct, owned dialog endpoint.
800: pub(crate) fn direct_modal(x: &X, main: u32, owned: impl Fn(u32) -> bool) -> Result<Option<u32>> {
801:     let id = modal(x, main, owned, true)?;
802:     Ok((id != main).then_some(id))
803: }
804: 
805: fn modal(x: &X, main: u32, owned: impl Fn(u32) -> bool, direct: bool) -> Result<u32> {
806:     use std::collections::{HashMap, HashSet};
807: 
808:     #[derive(PartialEq, Eq)]
809:     enum Hint {
810:         Absent,
811:         Parent(u32),
812:         MalformedForeign,
813:     }
814: 
```
