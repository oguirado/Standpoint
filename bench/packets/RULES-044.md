# src/run_executor.rs, lines 3127 to 3988, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_executor.rs

```text
3127:     pub(super) fn check(&self, x: &X, w: &Witness) -> Result<()> {
3128:         require(
3129:             frame::digest(&x11::captured_region(x, w, rect(self.0)?)?) == self.1,
3130:             "precondition_failed",
3131:         )
3132:     }
3133: }
3134: 
3135: fn predicate_state(mut p: &Predicate) -> &Predicate {
3136:     if let Predicate::Event { state, .. } = p {
3137:         p = state;
3138:     }
3139:     p
3140: }
3141: 
3142: fn scoped_change(p: &Predicate) -> bool {
3143:     matches!(p,Predicate::Event{source,r#type:kind,scope,..} if source=="app" && kind=="changed" && scope=="owned")
3144: }
3145: 
3146: fn text_target(p: &Predicate) -> Option<&Locator> {
3147:     match p {
3148:         Predicate::Text { target, .. } => Some(target),
3149:         Predicate::Node {
3150:             target,
3151:             property,
3152:             equals: PropertyValue::Text(_),
3153:         } if matches!(property.as_str(), "text" | "value") => Some(target),
3154:         _ => None,
3155:     }
3156: }
3157: 
3158: fn predicate_target<'a>(
3159:     step: &Step,
3160:     p: &Predicate,
3161:     selected: Option<&'a Subject>,
3162:     issued: &'a HashMap<String, Subject>,
3163: ) -> Result<Option<&'a Subject>> {
3164:     match predicate_state(p) {
3165:         Predicate::Region { .. } => Ok(None),
3166:         Predicate::Text { target, .. } | Predicate::Node { target, .. } => {
3167:             let resolved = if step.is_read()
3168:                 || serde_json::to_vec(&step.target)? == serde_json::to_vec(target)?
3169:             {
3170:                 selected
3171:             } else if let Locator::Id { id } = target {
3172:                 issued.get(id)
3173:             } else {
3174:                 None
3175:             };
3176:             // A read or precondition can refer to an earlier committed edit.
3177:             // Recheck the original salted backend and current document, then
3178:             // compare the live value and both offsets in sample(). An edit's
3179:             // own postcondition always uses its new replacement first.
3180:             if matches!(resolved, Some(Subject::Field { value: None, .. }))
3181:                 && let Some(Locator::Id { id }) = text_target(p)
3182:                 && let Some(prior @ Subject::Field { value: Some(_), .. }) = issued.get(id)
3183:             {
3184:                 return Ok(Some(prior));
3185:             }
3186:             resolved
3187:                 .map(Some)
3188:                 .ok_or_else(|| Fault::refuse("unsupported_target"))
3189:         }
3190:         _ => Err(Fault::refuse("invalid_event")),
3191:     }
3192: }
3193: 
3194: fn precondition(
3195:     b: &mut Binding,
3196:     step: &Step,
3197:     selected: Option<&Subject>,
3198:     issued: &HashMap<String, Subject>,
3199:     w: &StepWindow<'_>,
3200: ) -> Result<()> {
3201:     if let Some(predicate) = &step.precondition {
3202:         let target = predicate_target(step, predicate, selected, issued)?;
3203:         require(sample(b, predicate, target, w)?, "precondition_failed")?;
3204:     }
3205:     w.check()
3206: }
3207: 
3208: /// The issued ID of a page wait's container.
3209: fn page_wait(step: &Step) -> Option<&str> {
3210:     match step.wait_until.as_ref()?.container()? {
3211:         Locator::Id { id } => Some(id),
3212:         _ => None,
3213:     }
3214: }
3215: 
3216: /// A plan can name one issued ID as a control and as a container. Issued IDs
3217: /// have no colon, so the two never collide.
3218: fn container_key(id: &str) -> String {
3219:     format!("container:{id}")
3220: }
3221: 
3222: enum Subject {
3223:     Container(Anchor),
3224:     Field {
3225:         frame: String,
3226:         id: String,
3227:         row: Value,
3228:         value: Option<Box<BrowserRasterReadback>>,
3229:     },
3230:     Control(ax::Target),
3231:     Editor(String),
3232: }
3233: 
3234: impl Subject {
3235:     /// Keep only identities actually named by predicates, never a copy of
3236:     /// the editor contents. A foreign ID cannot be rebound to a later row.
3237:     fn issued(b: &Binding, plan: &Plan) -> HashMap<String, Subject> {
3238:         plan.steps
3239:             .iter()
3240:             .flat_map(|s| s.precondition.iter().chain(&s.wait_until))
3241:             .filter_map(|p| match predicate_state(p) {
3242:                 Predicate::Node {
3243:                     target: Locator::Id { id },
3244:                     ..
3245:                 }
3246:                 | Predicate::Text {
3247:                     target: Locator::Id { id },
3248:                     ..
3249:                 } => Self::from_binding(b, id).ok().map(|s| (id.clone(), s)),
3250:                 Predicate::Appears {
3251:                     container: Locator::Id { id },
3252:                     ..
3253:                 }
3254:                 | Predicate::TextStable {
3255:                     container: Locator::Id { id },
3256:                     ..
3257:                 } => {
3258:                     let frame = &current(b).ok()?.frame_id;
3259:                     let at = b.owned_browser.as_ref()?.publication.as_ref()?;
3260:                     let field = at.field(id).ok().filter(|_| at.frame == *frame);
3261:                     Some((container_key(id), Self::Container(Anchor::new(id, field))))
3262:                 }
3263:                 _ => None,
3264:             })
3265:             .collect()
3266:     }
3267: 
3268:     fn from_binding(b: &Binding, id: &str) -> Result<Self> {
3269:         let frame = &current(b)?.frame_id;
3270:         if let Some(browser) = &b.owned_browser {
3271:             let field = browser
3272:                 .publication
3273:                 .as_ref()
3274:                 .filter(|at| at.frame == *frame)
3275:                 .ok_or_else(|| Fault::refuse("stale_frame"))?
3276:                 .field(id)?;
3277:             return Ok(Self::Field {
3278:                 frame: frame.clone(),
3279:                 id: id.into(),
3280:                 row: field.row.clone(),
3281:                 value: None,
3282:             });
3283:         }
3284:         let edit = b
3285:             .program_edit
3286:             .as_ref()
3287:             .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
3288:         if let Some(control) = edit.click(frame, &b.w, id) {
3289:             return Ok(Self::Control(control.into()));
3290:         }
3291:         let e = edit
3292:             .published(frame)
3293:             .and_then(|r| r.as_ref().ok())
3294:             .filter(|_| id == Editable::element_id(frame))
3295:             .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
3296:         Ok(Self::Editor(e.object().into()))
3297:     }
3298: 
3299:     // CDP rows intentionally expose a length, never the editable value.
3300:     // Keep a native replacement oracle only for requested comparisons on
3301:     // this field. It never leaves this run or enters the durable reply.
3302:     fn arm_value_wait(&mut self, b: &mut Binding, step: &Step, keep_value: bool) -> Result<()> {
3303:         let (
3304:             Self::Field {
3305:                 frame, id, value, ..
3306:             },
3307:             Command::Type { text },
3308:         ) = (self, &step.action)
3309:         else {
3310:             return Ok(());
3311:         };
3312:         if !keep_value {
3313:             let Some(target) = step.wait_until.as_ref().and_then(text_target) else {
3314:                 return Ok(());
3315:             };
3316:             if serde_json::to_vec(target)? != serde_json::to_vec(&step.target)? {
3317:                 return Ok(());
3318:             }
3319:         }
3320:         let browser = b
3321:             .owned_browser
3322:             .as_mut()
3323:             .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
3324:         let at = browser
3325:             .publication
3326:             .as_ref()
3327:             .filter(|at| at.frame == *frame)
3328:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
3329:         let field = at.field(id)?;
3330:         let fields = at
3331:             .fields
3332:             .as_deref()
3333:             .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
3334:         owned_cdp_deadline(&mut browser.port)?;
3335:         let proof = browser
3336:             .port
3337:             .prepare_raster_readback(
3338:                 &at.document,
3339:                 &b.w,
3340:                 fields,
3341:                 Some(fields),
3342:                 &Gesture::VisualText(text.clone()),
3343:                 rect(field_area(field)?)?,
3344:             )?
3345:             .ok_or_else(|| Fault::refuse("unsupported_expectation"))?;
3346:         require(proof.text_field() == Some(field), "stale_browser_target")?;
3347:         *value = Some(Box::new(proof));
3348:         Ok(())
3349:     }
3350: }
3351: 
3352: fn field_area(field: &BrowserField) -> Result<Rect> {
3353:     let [x, y, w, h] = serde_json::from_value::<[u32; 4]>(field.row["box"].clone())?;
3354:     Ok(Rect { x, y, w, h })
3355: }
3356: 
3357: fn ax_scope(b: &Binding) -> Result<ax::Scope> {
3358:     Ok(ax::Scope {
3359:         witness: b.w.clone(),
3360:         title: x11::title(&b.x, b.w.xid)?,
3361:     })
3362: }
3363: 
3364: fn reader(b: &Binding) -> Result<ax::Reader> {
3365:     b.program_edit
3366:         .as_ref()
3367:         .and_then(|edit| edit.raster_access.as_ref())
3368:         .ok_or_else(|| Fault::refuse("ax_target_missing"))?
3369:         .run_reader()
3370: }
3371: 
3372: fn editable(b: &mut Binding, w: &StepWindow<'_>) -> Result<Editable> {
3373:     let main = b.main();
3374:     let multiple = b.dead.program.as_ref().is_some_and(|p| p.live.len() > 1);
3375:     // Retry only while the next probe keeps its post-probe reserve.
3376:     let end = DEADLINE
3377:         .get()
3378:         .map_or(w.deadline(), |d| w.deadline().min(d.end()));
3379:     let room = end.checked_sub(PROGRAM_POST_PROBE_RESERVE).unwrap_or(end);
3380:     let mut mismatch = None;
3381:     loop {
3382:         // Cancellation and transport faults win. A lapsed window keeps the mismatch.
3383:         w.check().map_err(|e| match mismatch.take() {
3384:             Some(m) if e.code == "deadline" => m,
3385:             _ => e,
3386:         })?;
3387:         let title = x11::title(&b.x, b.w.xid)?;
3388:         let edit = b
3389:             .program_edit
3390:             .as_mut()
3391:             .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
3392:         match edit.probe(
3393:             &b.w,
3394:             Some(&title),
3395:             main,
3396:             multiple,
3397:             ProgramRead::Recheck(None),
3398:         ) {
3399:             // An edit can retitle the window (gedit marks it modified). X and
3400:             // AT-SPI publish the new title separately, so poll until they join.
3401:             Err(e) if e.code == WINDOW_MISMATCH && retry_poll(room) => mismatch = Some(e),
3402:             // Running out of probe room keeps the concrete mismatch.
3403:             Err(e) if e.code == "ax_deadline" => return Err(mismatch.unwrap_or(e)),
3404:             sample => {
3405:                 return sample?
3406:                     .snapshot
3407:                     .editable
3408:                     .map_err(|reason| Fault::refuse(&reason));
3409:             }
3410:         }
3411:     }
3412: }
3413: 
3414: // A region can remain byte-identical across navigation. Bracket the X
3415: // capture with the same document pin as the semantic reader, outside grabs.
3416: fn check_document(b: &mut Binding) -> Result<()> {
3417:     if b.owned_browser.is_some() {
3418:         let id = current(b)?.frame_id.clone();
3419:         b.browser_publication(&id)?;
3420:         let browser = b.owned_browser.as_mut().expect("checked above");
3421:         let at = browser
3422:             .publication
3423:             .as_ref()
3424:             .filter(|at| at.frame == id)
3425:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
3426:         owned_cdp_deadline(&mut browser.port)?;
3427:         browser
3428:             .port
3429:             .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
3430:     }
3431:     Ok(())
3432: }
3433: 
3434: #[cfg(test)]
3435: type PredicateHook = Box<dyn FnOnce(&mut Binding)>;
3436: 
3437: #[cfg(test)]
3438: thread_local! {
3439:     // Test readback for the latest fresh run on this thread. Replay leaves it intact.
3440:     pub(super) static RUN_EVIDENCE: RefCell<std::collections::BTreeMap<u8, Evidence>> = const { RefCell::new(std::collections::BTreeMap::new()) };
3441:     pub(super) static AFTER_STEP: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
3442:     // The Lab lane's ordered boundaries, measurements and durable facts for
3443:     // the latest fresh overlapped run on this thread.
3444:     pub(super) static OVERLAP_REPORT: RefCell<Option<Value>> = const { RefCell::new(None) };
3445:     // The H0 lane's decisions and tracker audit for the latest fresh run
3446:     // on this thread that opted in.
3447:     pub(super) static H0_REPORT: RefCell<Option<Value>> = const { RefCell::new(None) };
3448:     // Named cuts of the lane, for the Lab to interrupt: "intent" after both
3449:     // intents and before any motion, "terminal" before an ordinal's own
3450:     // terminal and "publish" between it and the public record. H2 adds
3451:     // "staging" between a checked motion and its record as a staged move.
3452:     pub(super) static OVERLAP_CUT: RefCell<Option<CutHook>> = const { RefCell::new(None) };
3453:     pub(super) static AFTER_BROWSER_EDIT_PROOF: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
3454:     pub(super) static AFTER_BROWSER_TRANSITION_ACK: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
3455:     pub(super) static BEFORE_HANDOFF: RefCell<Option<PredicateHook>> = const { RefCell::new(None) };
3456:     pub(super) static REWRITE_EXECUTOR_STEP: RefCell<Option<StepHook>> = const { RefCell::new(None) };
3457:     pub(super) static BEFORE_PREDICATE: RefCell<Option<PredicateHook>> = const { RefCell::new(None) };
3458:     pub(super) static REWRITE_VISUAL_ACK: RefCell<Option<AckHook>> = const { RefCell::new(None) };
3459:     pub(super) static AFTER_REGION_SAMPLE: RefCell<Option<PredicateHook>> = const { RefCell::new(None) };
3460:     pub(super) static BEFORE_VISIBLE_RECAPTURE: RefCell<Option<PredicateHook>> = const { RefCell::new(None) };
3461: }
3462: #[cfg(test)]
3463: type AckHook = Box<dyn FnOnce(&mut Value)>;
3464: #[cfg(test)]
3465: type CutHook = Box<dyn FnMut(&str, u8)>;
3466: 
3467: #[cfg(test)]
3468: fn overlap_cut(point: &str, index: u8) {
3469:     // Run it outside the borrow: a cut may unwind.
3470:     if let Some(mut hook) = OVERLAP_CUT.take() {
3471:         hook(point, index);
3472:         OVERLAP_CUT.with_borrow_mut(|slot| {
3473:             slot.get_or_insert(hook);
3474:         });
3475:     }
3476: }
3477: #[cfg(test)]
3478: type StepHook = Box<dyn FnOnce(&mut Step)>;
3479: 
3480: /// H0 (Lab only): one run's lane and rest tracker on the binding. Leaving
3481: /// the run by any path, a refusal or an unwind included, takes the lane,
3482: /// retires the tracker on its reader and publishes the lane's report.
3483: #[cfg(test)]
3484: struct H0Scope<'a>(&'a mut Binding);
3485: 
3486: #[cfg(test)]
3487: impl<'a> H0Scope<'a> {
3488:     /// `exclusive` is false when the overlap or H2 lane was selected: the
3489:     /// one-shot opt-in is spent and no H0 lane opens beside it.
3490:     fn enter(b: &'a mut Binding, exclusive: bool, plan_digest: &str) -> Self {
3491:         let chosen = b.dead.h0_select.take().as_deref() == Some(plan_digest);
3492:         let mut scope = Self(b);
3493:         // Nothing an earlier run left behind is credited to this one.
3494:         scope.0.dead.h0 = None;
3495:         scope.end();
3496:         scope.0.dead.h0 = (chosen && exclusive).then(Default::default);
3497:         scope
3498:     }
3499: 
3500:     /// Every decision of the lane and what its last tracker saw.
3501:     fn end(&mut self) {
3502:         let b = &mut *self.0;
3503:         let audit = b.dead.rest.take().map(|mut rest| rest.retire(&b.x));
3504:         if let Some(lane) = b.dead.h0.take() {
3505:             H0_REPORT.set(Some(json!({"decisions":lane.log,"audit":audit})));
3506:         }
3507:     }
3508: }
3509: 
3510: #[cfg(test)]
3511: impl std::ops::Deref for H0Scope<'_> {
3512:     type Target = Binding;
3513: 
3514:     fn deref(&self) -> &Binding {
3515:         self.0
3516:     }
3517: }
3518: 
3519: #[cfg(test)]
3520: impl std::ops::DerefMut for H0Scope<'_> {
3521:     fn deref_mut(&mut self) -> &mut Binding {
3522:         self.0
3523:     }
3524: }
3525: 
3526: #[cfg(test)]
3527: impl Drop for H0Scope<'_> {
3528:     fn drop(&mut self) {
3529:         self.end();
3530:     }
3531: }
3532: 
3533: /// H0 (Lab only): whether a visual ACK attests the no-motion path for this
3534: /// proposal. It needs a `click_at`, the frame, both epochs of the grant and
3535: /// the drawable they were issued for, the action's own point and region, a
3536: /// live tracker generation and receiver, the full rest interval in order, a
3537: /// released button and the server's record of exactly one press and one
3538: /// release between its markers.
3539: #[cfg(test)]
3540: pub(super) fn rest_ack(
3541:     proposal: &Proposal,
3542:     ack: &Value,
3543:     (geometry, control, drawable): (u64, u64, u32),
3544: ) -> bool {
3545:     let rest = &ack["rest"];
3546:     let certificate = &rest["certificate"];
3547:     let action = &proposal.decision.action;
3548:     let (Some(point), Ok(region)) = (action.point(), proposal.raster_region()) else {
3549:         return false;
3550:     };
3551:     let rested = x11::rest::REST.as_nanos() as u64;
3552:     let nonzero = |value: &Value| value.as_u64().is_some_and(|id| id != 0);
3553:     let ns = |name: &str| certificate[name].as_u64();
3554:     action.kind == "click_at"
3555:         && ack["native"] == "checked_xtest"
3556:         && ack["events"].as_u64() == Some(2)
3557:         && ack["frame_id"] == proposal.frame
3558:         && ack["control_epoch"].as_u64() == control.checked_add(1)
3559:         && rest["frame_id"] == proposal.frame
3560:         && rest["issued"][0].as_u64() == Some(geometry)
3561:         && rest["issued"][1].as_u64() == Some(control)
3562:         && rest["motion"] == false
3563:         && rest["released"] == true
3564:         && rest["record"]["requests"].as_u64() == Some(2)
3565:         && rest["record"]["enclosed"].as_u64() == Some(5)
3566:         && rest["record"]["delivered"].as_u64() == Some(2)
3567:         && certificate["button"] == 1
3568:         && certificate["geometry_epoch"].as_u64() == Some(geometry)
3569:         && certificate["drawable"].as_u64() == Some(u64::from(drawable))
3570:         && nonzero(&certificate["generation"])
3571:         && nonzero(&certificate["receiver"])
3572:         && certificate["pixel"] == json!(point)
3573:         && certificate["region"] == json!(region)
3574:         && ns("rested_ns").is_some_and(|ns| ns >= rested)
3575:         && ns("armed_ns")
3576:             .zip(ns("since_ns"))
3577:             .is_some_and(|(armed, since)| armed <= since)
3578:         && ns("since_ns")
3579:             .zip(ns("sealed_ns"))
3580:             .is_some_and(|(since, sealed)| since < sealed)
3581: }
3582: 
3583: fn sample(
3584:     b: &mut Binding,
3585:     p: &Predicate,
3586:     selected: Option<&Subject>,
3587:     w: &StepWindow<'_>,
3588: ) -> Result<bool> {
3589:     w.check()?;
3590:     #[cfg(test)]
3591:     if let Some(interpose) = BEFORE_PREDICATE.take() {
3592:         interpose(b);
3593:     }
3594:     b.refresh()?;
3595:     current(b)?;
3596:     let (property, expected) = match p {
3597:         Predicate::Region {
3598:             r#box: area,
3599:             sha256,
3600:         } => {
3601:             check_document(b)?;
3602:             let bytes = capture(b, *area)?;
3603:             #[cfg(test)]
3604:             if let Some(interpose) = AFTER_REGION_SAMPLE.take() {
3605:                 interpose(b);
3606:             }
3607:             check_document(b)?;
3608:             w.check()?;
3609:             return Ok(frame::digest(&bytes) == *sha256);
3610:         }
3611:         Predicate::Node {
3612:             property, equals, ..
3613:         } => {
3614:             let value = match equals {
3615:                 PropertyValue::Flag(v) => json!(v),
3616:                 PropertyValue::Text(v) => json!(v),
3617:             };
3618:             (property.as_str(), value)
3619:         }
3620:         Predicate::Text { exact, .. } => ("text", json!(exact)),
3621:         Predicate::Event { .. } | Predicate::Appears { .. } | Predicate::TextStable { .. } => {
3622:             return Ok(false);
3623:         }
3624:     };
3625:     let value = match selected.ok_or_else(|| Fault::refuse("unsupported_target"))? {
3626:         Subject::Container(_) => return Err(Fault::refuse("unsupported_target")),
3627:         Subject::Control(t) => {
3628:             use atspi_common::{State, StateSet};
3629:             let scope = ax_scope(b)?;
3630:             let walk = reader(b)?.read(&scope, Some(t), w.deadline())?;
3631:             let row = walk.control(t)?;
3632:             let flag = |state| json!(row.states & StateSet::new(state).bits() != 0);
3633:             match property {
3634:                 "name" | "text" => json!(row.name),
3635:                 "checked" => flag(State::Checked),
3636:                 "selected" => flag(State::Selected),
3637:                 "expanded" => flag(State::Expanded),
3638:                 "focused" => flag(State::Focused),
3639:                 "enabled" => flag(State::Enabled),
3640:                 _ => Value::Null,
3641:             }
3642:         }
3643:         Subject::Editor(object) => {
3644:             let e = editable(b, w)?;
3645:             require(e.object() == object, "ax_target_changed")?;
3646:             e.view("")[property].clone()
3647:         }
3648:         Subject::Field {
3649:             frame,
3650:             id,
3651:             row,
3652:             value,
3653:         } => {
3654:             let browser = b
3655:                 .owned_browser
3656:                 .as_mut()
3657:                 .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
3658:             let at = browser
3659:                 .publication
3660:                 .as_ref()
3661:                 .ok_or_else(|| Fault::refuse("stale_frame"))?;
3662:             owned_cdp_deadline(&mut browser.port)?;
3663:             browser
3664:                 .port
3665:                 .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
3666:             let rows = browser
3667:                 .port
3668:                 .owned_fields(&at.document, &b.w, frame, b.sequence)?;
3669:             let field = rows
3670:                 .iter()
3671:                 .find(|f| f.row["id"] == *id)
3672:                 .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
3673:             require(
3674:                 ["name", "role", "editable", "box"]
3675:                     .iter()
3676:                     .all(|key| row[*key] == field.row[*key]),
3677:                 "stale_browser_target",
3678:             )?;
3679:             browser
3680:                 .port
3681:                 .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
3682:             match property {
3683:                 "name" | "role" | "focused" | "editable" | "enabled" => field.row[property].clone(),
3684:                 "value" if field.row["select"]["text_omitted"] == false => {
3685:                     field.row["select"]["value"].clone()
3686:                 }
3687:                 "text" if !field.editable() => field.row["name"].clone(),
3688:                 "text" | "value" if field.editable() => {
3689:                     let proof = value
3690:                         .as_ref()
3691:                         .ok_or_else(|| Fault::refuse("invalid_property"))?;
3692:                     let exact = expected
3693:                         .as_str()
3694:                         .ok_or_else(|| Fault::refuse("invalid_property"))?;
3695:                     let wanted = proof
3696:                         .text_value_sha256()
3697:                         .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
3698:                     let id = at.frame.clone();
3699:                     let live = browser.proves_raster(&b.x, &b.w, &id, proof)?;
3700:                     w.check()?;
3701:                     return Ok(live && wanted == frame::digest(exact.as_bytes()));
3702:                 }
3703:                 "checked" | "selected" | "expanded" => field.row["states"][property].clone(),
3704:                 _ => Value::Null,
3705:             }
3706:         }
3707:     };
3708:     w.check()?;
3709:     require(
3710:         !value.is_null() && (value.is_string() == expected.is_string()),
3711:         "invalid_property",
3712:     )?;
3713:     Ok(value == expected)
3714: }
3715: 
3716: struct PredicateProbe<'a> {
3717:     b: &'a mut Binding,
3718:     predicate: &'a Predicate,
3719:     selected: Option<&'a Subject>,
3720:     once: bool,
3721:     last_read: Duration,
3722: }
3723: 
3724: impl Source for PredicateProbe<'_> {
3725:     type Output = Value;
3726:     fn arm(&mut self, w: &StepWindow<'_>) -> Result<()> {
3727:         w.check()
3728:     }
3729:     fn drain(&mut self, w: &StepWindow<'_>) -> Result<()> {
3730:         w.check()
3731:     }
3732:     fn fence(&mut self, w: &StepWindow<'_>) -> Result<()> {
3733:         w.check()
3734:     }
3735:     fn probe(&mut self, _: &Watermark, w: &StepWindow<'_>) -> Result<Probe<Value>> {
3736:         // Avoid starting a multi-RPC inventory with less room than its
3737:         // preceding round trip. A timed-out partial CDP batch loses the
3738:         // attachment, even though no more input is being attempted.
3739:         let start = Instant::now();
3740:         if self.b.owned_browser.is_some()
3741:             && w.deadline().saturating_duration_since(start) <= self.last_read.saturating_mul(2)
3742:         {
3743:             return Ok(Probe::At(w.deadline()));
3744:         }
3745:         let hit = sample(self.b, self.predicate, self.selected, w)?;
3746:         self.last_read = self.last_read.max(start.elapsed());
3747:         if hit {
3748:             Ok(Probe::Ready(
3749:                 json!({"predicate":frame::digest(&serde_json::to_vec(self.predicate)?)}),
3750:             ))
3751:         } else if self.once {
3752:             Err(Fault::refuse("assertion_failed"))
3753:         } else {
3754:             Ok(Probe::Silent)
3755:         }
3756:     }
3757: }
3758: 
3759: // Observe the reader's authenticated event sequence without treating a
3760: // signal as a native effect. A wait has no press for Watch::round_trip.
3761: struct EventMark<'a, 'r> {
3762:     watch: &'a mut ax::Watch<'r>,
3763:     armed: bool,
3764: }
3765: 
3766: impl Source for EventMark<'_, '_> {
3767:     type Output = Stamp;
3768:     fn arm(&mut self, w: &StepWindow<'_>) -> Result<()> {
3769:         if !self.armed {
3770:             self.watch.arm(w)?;
3771:             self.armed = true;
3772:         }
3773:         w.check()
3774:     }
3775:     fn drain(&mut self, w: &StepWindow<'_>) -> Result<()> {
3776:         self.watch.drain(w)
3777:     }
3778:     fn fence(&mut self, w: &StepWindow<'_>) -> Result<()> {
3779:         self.watch.fence(w)
3780:     }
3781:     fn probe(&mut self, baseline: &Watermark, _: &StepWindow<'_>) -> Result<Probe<Stamp>> {
3782:         baseline
3783:             .stamp(Transport::Atspi)
3784:             .map(Probe::Ready)
3785:             .ok_or_else(|| Fault::refuse("event_order"))
3786:     }
3787: }
3788: 
3789: fn changed(
3790:     b: &mut Binding,
3791:     target: &ax::Target,
3792:     owner: &Owner,
3793:     w: &mut StepWindow<'_>,
3794:     once: bool,
3795: ) -> Result<Value> {
3796:     let mut independent = reader(b)?;
3797:     let scope = ax_scope(b)?;
3798:     let issued = independent.read(&scope, Some(target), w.deadline())?;
3799:     let mut watch = independent.watch(owner, scope, target.clone(), issued)?;
3800:     let mut source = EventMark {
3801:         watch: &mut watch,
3802:         armed: false,
3803:     };
3804:     let before = w.observe(&mut source)?;
3805:     #[cfg(test)]
3806:     if let Some(interpose) = BEFORE_PREDICATE.take() {
3807:         interpose(b);
3808:     }
3809:     loop {
3810:         let after = w.observe(&mut source)?;
3811:         require(
3812:             before.generation == after.generation && after.sequence >= before.sequence,
3813:             "event_order",
3814:         )?;
3815:         if after.sequence > before.sequence {
3816:             return Ok(json!([before.generation, before.sequence, after.sequence]));
3817:         }
3818:         require(!once, "assertion_failed")?;
3819:         require(retry_poll(w.deadline()), "wait_unmet")?;
3820:     }
3821: }
3822: 
3823: fn wait(
3824:     b: &mut Binding,
3825:     predicate: &Predicate,
3826:     selected: Option<&Subject>,
3827:     owner: &Owner,
3828:     window: &mut StepWindow<'_>,
3829:     once: bool,
3830: ) -> Result<Value> {
3831:     let result = (|| {
3832:         let (predicate, event) = if let Some(Subject::Control(target)) = selected
3833:             && scoped_change(predicate)
3834:         {
3835:             let stamp = changed(b, target, owner, window, once)?;
3836:             (predicate_state(predicate), Some(stamp))
3837:         } else {
3838:             (predicate, None)
3839:         };
3840:         let mut proof = window.observe(&mut PredicateProbe {
3841:             b,
3842:             predicate,
3843:             selected,
3844:             once,
3845:             last_read: Duration::ZERO,
3846:         })?;
3847:         if let Some(mark) = event {
3848:             proof["event"] = mark;
3849:         }
3850:         Ok(proof)
3851:     })();
3852:     result.map_err(|e: Fault| {
3853:         if matches!(
3854:             e.code.as_str(),
3855:             "deadline" | "child_deadline" | "ax_deadline"
3856:         ) {
3857:             Fault::refuse("wait_unmet")
3858:         } else {
3859:             e
3860:         }
3861:     })
3862: }
3863: 
3864: /// One wait on an issued container. The page's own events wake each probe.
3865: struct PageProbe<'a> {
3866:     b: &'a mut Binding,
3867:     document: crate::cdp::OwnedDocument,
3868:     progress: Progress,
3869: }
3870: 
3871: impl PageProbe<'_> {
3872:     /// Custody, window and document as `sample` checks them for a field.
3873:     fn document(b: &mut Binding, w: &StepWindow<'_>) -> Result<crate::cdp::OwnedDocument> {
3874:         w.check()?;
3875:         check_document(b)?;
3876:         let at = b
3877:             .owned_browser
3878:             .as_ref()
3879:             .and_then(|browser| browser.publication.as_ref())
3880:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
3881:         Ok(at.document.clone())
3882:     }
3883: 
3884:     fn read(&mut self, w: &StepWindow<'_>) -> Result<Option<run_protocol::Matched>> {
3885:         w.check()?;
3886:         self.b.refresh()?;
3887:         current(self.b)?;
3888:         let browser = self
3889:             .b
3890:             .owned_browser
3891:             .as_mut()
3892:             .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
3893:         owned_cdp_deadline(&mut browser.port)?;
3894:         let found =
3895:             browser
3896:                 .port
3897:                 .poll_wait(&self.document, &self.b.w, &mut self.progress, w.deadline())?;
3898:         if found.is_some() {
3899:             Self::document(self.b, w)?;
3900:         }
3901:         Ok(found)
3902:     }
3903: }
3904: 
3905: impl Source for PageProbe<'_> {
3906:     type Output = run_protocol::Matched;
3907:     fn arm(&mut self, w: &StepWindow<'_>) -> Result<()> {
3908:         w.check()
3909:     }
3910:     fn drain(&mut self, w: &StepWindow<'_>) -> Result<()> {
3911:         w.check()
3912:     }
3913:     fn fence(&mut self, w: &StepWindow<'_>) -> Result<()> {
3914:         w.check()
3915:     }
3916:     fn probe(&mut self, _: &Watermark, w: &StepWindow<'_>) -> Result<Probe<Self::Output>> {
3917:         // As in PredicateProbe, a read cut by the deadline would lose the attachment.
3918:         let room = w.deadline().saturating_duration_since(Instant::now());
3919:         if room <= (3 * self.progress.cost).max(Duration::from_millis(100)) {
3920:             return Ok(Probe::At(w.deadline()));
3921:         }
3922:         let found = self.read(w)?;
3923:         // The page already waited for its next event.
3924:         Ok(found.map_or_else(|| Probe::At(Instant::now()), Probe::Ready))
3925:     }
3926: }
3927: 
3928: fn wait_page(
3929:     b: &mut Binding,
3930:     predicate: &Predicate,
3931:     anchor: &Anchor,
3932:     window: &mut StepWindow<'_>,
3933: ) -> Result<run_protocol::Matched> {
3934:     let want = match predicate {
3935:         Predicate::Appears { role, name, .. } => Want::Appears {
3936:             role: role.clone(),
3937:             name: name.clone(),
3938:         },
3939:         Predicate::TextStable { for_ms, .. } => Want::TextStable {
3940:             hold: Duration::from_millis(u64::from(*for_ms)),
3941:         },
3942:         _ => return Err(Fault::refuse("invalid_read_step")),
3943:     };
3944:     b.refresh()?;
3945:     current(b)?;
3946:     let document = PageProbe::document(b, window)?;
3947:     let control = b.control;
3948:     let port = |b: &mut Binding| -> Result<()> {
3949:         let browser = b
3950:             .owned_browser
3951:             .as_mut()
3952:             .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
3953:         owned_cdp_deadline(&mut browser.port)
3954:     };
3955:     port(b)?;
3956:     let life = window.deadline().saturating_duration_since(Instant::now());
3957:     let browser = b.owned_browser.as_mut().expect("checked above");
3958:     let result = browser
3959:         .port
3960:         .begin_wait(&document, anchor, want, control, life)
3961:         .and_then(|progress| {
3962:             window.observe(&mut PageProbe {
3963:                 b: &mut *b,
3964:                 document: document.clone(),
3965:                 progress,
3966:             })
3967:         });
3968:     let result = result.map_err(|e| match e.code.as_str() {
3969:         "deadline" | "child_deadline" => Fault::refuse("wait_unmet"),
3970:         // The renderer drops the isolated world with its document. The
3971:         // navigation event can arrive after the failed read.
3972:         "foreign_or_failed_reply" | "stale_target"
3973:             if port(b).is_ok() && check_document(b).is_err() =>
3974:         {
3975:             Fault::refuse("rotated_document")
3976:         }
3977:         _ => e,
3978:     });
3979:     // The next Run of a chain continues an unmet or interrupted wait.
3980:     if !matches!(&result, Err(e) if matches!(e.code.as_str(), "wait_unmet" | "cancelled" | "disconnected"))
3981:         && port(b).is_ok()
3982:         && let Some(browser) = b.owned_browser.as_mut()
3983:     {
3984:         browser.port.end_wait(&document);
3985:     }
3986:     result
3987: }
3988: 
```
