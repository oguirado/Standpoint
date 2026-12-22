# src/authority.rs, lines 14719 to 15368, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
14719: fn save_as_focus(b: &Binding, p: &Proposal) -> Option<FocusProgram> {
14720:     let action = &p.decision.action;
14721:     if b.program_edit.is_none()
14722:         || b.program.is_none()
14723:         || b.w.executable.file_name()?.to_str()? != "gedit"
14724:         || action.kind != "key"
14725:         || action.element_id.is_some()
14726:         || !p.expects_state_change()
14727:     {
14728:         return None;
14729:     }
14730:     let title = x11::title(&b.x, b.w.xid).ok()?;
14731:     match (action.keysym.as_deref(), b.w.xid == b.main()) {
14732:         (Some("ctrl+shift+s"), true) => Some(FocusProgram::Dialog),
14733:         (Some("ctrl+s"), true)
14734:             if title
14735:                 .trim_start_matches('*')
14736:                 .starts_with("Untitled Document ") =>
14737:         {
14738:             Some(FocusProgram::Dialog)
14739:         }
14740:         (Some("return" | "escape"), false) if title == "Save As" => Some(FocusProgram::Main),
14741:         _ => None,
14742:     }
14743: }
14744: #[cfg(test)]
14745: #[allow(unused_macros)]
14746: macro_rules! authority_unit_tests {
14747:     () => {};
14748: }
14749: 
14750: #[cfg(test)]
14751: mod tests {
14752:     use super::*;
14753:     use std::{
14754:         cell::{Cell, RefCell},
14755:         thread::LocalKey,
14756:     };
14757:     use x11::tests::{TestDisplay, window};
14758:     use x11rb::wrapper::ConnectionExt as _;
14759: 
14760:     type Interposition = RefCell<Option<Box<dyn FnOnce()>>>;
14761:     type CanvasVote = RefCell<Option<Box<dyn FnOnce(bool)>>>;
14762:     type HoverDocumentCheck = RefCell<Option<Box<dyn FnMut(bool) -> Result<()>>>>;
14763:     type ProbeObserver = RefCell<Option<Box<dyn FnMut(&str, Instant, Option<Instant>)>>>;
14764:     type ProgramPreProbe = RefCell<Option<Box<dyn FnOnce(&ProgramSample)>>>;
14765:     type FinalCapture = RefCell<Option<Box<dyn FnOnce(&Binding) -> Option<(Frame, Vec<u8>)>>>>;
14766:     type RasterJoin = RefCell<Option<Box<dyn FnOnce(&RasterTrial, &Frame, Instant)>>>;
14767: 
14768:     thread_local! {
14769:         pub(super) static CANVAS_VOTE: CanvasVote = const { RefCell::new(None) };
14770:         pub(super) static CANVAS_AUDIT: RefCell<Option<x11::canvas::Audit>> = const { RefCell::new(None) };
14771:         pub(super) static AFTER_CALIBRATION: Interposition = const { RefCell::new(None) };
14772:         pub(super) static AFTER_CANVAS_MOTION: Interposition = const { RefCell::new(None) };
14773:         pub(super) static CANVAS_LEG_END: Interposition = const { RefCell::new(None) };
14774:         pub(super) static AFTER_CAPTURE_REFRESH: Interposition = const { RefCell::new(None) };
14775:         pub(super) static AFTER_PROGRAM_PRE_PROBE: ProgramPreProbe = const { RefCell::new(None) };
14776:         pub(super) static RASTER_LEARNED: Cell<Option<(usize, u64)>> = const { Cell::new(None) };
14777:         pub(super) static RASTER_EVAL_NS: Cell<u64> = const { Cell::new(0) };
14778:         pub(super) static RASTER_JOIN: RasterJoin = const { RefCell::new(None) };
14779:         pub(super) static RASTER_FINAL: FinalCapture = const { RefCell::new(None) };
14780:         pub(super) static RASTER_PROBE: ProbeObserver = const { RefCell::new(None) };
14781:         pub(super) static RASTER_WAKE: Cell<Option<Instant>> = const { Cell::new(None) };
14782:         pub(super) static BEFORE_AUTHORITY_WAIT: Interposition = const { RefCell::new(None) };
14783:         pub(super) static AFTER_JOB_LOCK: Interposition = const { RefCell::new(None) };
14784:         pub(super) static BEFORE_PROGRAM_PUBLICATION: Interposition = const { RefCell::new(None) };
14785:         pub(super) static BEFORE_RUN_FINAL: Interposition = const { RefCell::new(None) };
14786:         pub(super) static AFTER_PROGRAM_FOCUS: Interposition = const { RefCell::new(None) };
14787:         pub(super) static BEFORE_DISPATCH_CUSTODY: Interposition = const { RefCell::new(None) };
14788:         pub(super) static BEFORE_DELIVERY_PROOF: Interposition = const { RefCell::new(None) };
14789:         pub(super) static AFTER_RASTER_HOVER: Interposition = const { RefCell::new(None) };
14790:         // A Lab veto for the overlapped lane: withhold the application reply
14791:         // (None) or one ordinal's final join until an instant. It can only
14792:         // keep a proof open, never supply one.
14793:         pub(super) static OVERLAP_HOLD: Cell<Option<(Option<u8>, Instant)>> = const { Cell::new(None) };
14794:         pub(super) static HOVER_DOCUMENT_CHECK: HoverDocumentCheck = const { RefCell::new(None) };
14795:         pub(super) static HOVER_WAIT_RESULT: RefCell<Option<(Event, Result<()>)>> = const { RefCell::new(None) };
14796:         pub(super) static BEFORE_SETTLE: Interposition = const { RefCell::new(None) };
14797:         pub(super) static BEFORE_BROWSER_POPUP_RECHECK: Interposition = const { RefCell::new(None) };
14798:         pub(super) static ROTATE_BROWSER_AFTER_PIXELS: Cell<bool> = const { Cell::new(false) };
14799:         pub(super) static BEFORE_ACTIVATION_RESTORE: Interposition = const { RefCell::new(None) };
14800:         pub(super) static LOSE_WATCH_CONNECTION: Cell<bool> = const { Cell::new(false) };
14801:         pub(super) static BEFORE_XTEST_ACK: Interposition = const { RefCell::new(None) };
14802:         pub(super) static FAIL_XTEST_ACK: Cell<bool> = const { Cell::new(false) };
14803:         pub(super) static FAIL_PROGRAM_RAISE: Cell<bool> = const { Cell::new(false) };
14804:         pub(super) static DROP_SETTLE_FRAME: Cell<bool> = const { Cell::new(false) };
14805:     }
14806: 
14807:     pub(super) fn interpose(hook: &'static LocalKey<Interposition>) {
14808:         if let Some(after) = hook.take() {
14809:             after();
14810:         }
14811:     }
14812: 
14813:     pub(super) fn check_hover_document(early: bool) -> Result<()> {
14814:         HOVER_DOCUMENT_CHECK.with_borrow_mut(|hook| match hook {
14815:             Some(check) => check(early),
14816:             None => Ok(()),
14817:         })
14818:     }
14819: 
14820:     pub(super) fn action(kind: &str, fields: Value) -> Action {
14821:         let mut action = json!({"kind":kind,"x":null,"y":null,"keysym":null,"text":null,"ms":null,"element_id":null,"mark_id":null});
14822:         for (k, v) in fields.as_object().unwrap() {
14823:             action[k] = v.clone();
14824:         }
14825:         let body = json!({"run":"run-1","proposal_id":"step-1","host":"h","session":"s","frame":"f","target":"f",
14826:             "decision":{"schema":"cu.action/v1","observation":"o","action":action,
14827:                 "expectation":{"kind":"state_change","region":null},"confidence":0.5,"need_reasoning":null}});
14828:         Proposal::decode(&body.to_string()).unwrap().decision.action
14829:     }
14830: 
14831:     #[test]
14832:     #[ignore = "GB10 A/A and AB/BA timing fixture"]
14833:     fn perf14_authority_timing() {
14834:         use crate::action::mono_ns;
14835:         use std::{rc::Rc, sync::mpsc, thread};
14836: 
14837:         let display = TestDisplay::new();
14838:         let actor = display.connect();
14839:         let mut service = Service::new(&display.work).unwrap();
14840:         service.incarnation = "h".into();
14841:         service.start_run("run-1", "s").unwrap();
14842:         let mut binding = program_fixture(&display, &actor);
14843:         actor
14844:             .change_window_attributes(
14845:                 binding.w.xid,
14846:                 &ChangeWindowAttributesAux::new()
14847:                     .event_mask(EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE),
14848:             )
14849:             .unwrap()
14850:             .check()
14851:             .unwrap();
14852:         let frame = binding.capture("s", "h").unwrap().0;
14853:         service.publish(display.identity().0, binding, json!({}), "s".into());
14854:         let binding = &service.live["s"].binding;
14855:         let mut body = modal_proposal(&frame, "perf14-replay", "");
14856:         body["decision"]["expectation"] = json!({"kind":"none","region":null});
14857:         let proposal = *Proposal::decode(&body.to_string()).unwrap();
14858:         let terminal = service
14859:             .job(&proposal)
14860:             .run(proposal.clone(), false)
14861:             .unwrap()
14862:             .0;
14863:         assert_eq!(terminal["terminal"]["status"], "settled");
14864:         assert_eq!(terminal["terminal"]["dispatch_count"], 1);
14865:         assert_eq!(raster_events(&actor).len(), 2);
14866: 
14867:         let measure = |job: Job, proposal: Proposal| {
14868:             let acquire = Rc::new(Cell::new(0));
14869:             let stamp = acquire.clone();
14870:             AFTER_JOB_LOCK.set(Some(Box::new(move || stamp.set(mono_ns()))));
14871:             let _timing = TimingRequest::start();
14872:             let start = mono_ns();
14873:             let reply = job.run(proposal, false).unwrap().0;
14874:             let wall = mono_ns() - start;
14875:             assert_eq!(reply, terminal);
14876:             let queue = native_timing().and_then(|timing| {
14877:                 timing["stages"]
14878:                     .as_array()?
14879:                     .iter()
14880:                     .find(|row| row[0] == "queue_wait")?[2]
14881:                     .as_u64()
14882:             });
14883:             (acquire.get(), queue, wall)
14884:         };
14885:         for sample in 0..20 {
14886:             let held = binding.lock().unwrap();
14887:             let job = service.job(&proposal);
14888:             let queued = proposal.clone();
14889:             let (ready, waiting) = mpsc::channel();
14890:             let (wait, release, (acquire, queue, wall)) = thread::scope(|scope| {
14891:                 let flight = scope.spawn(|| {
14892:                     BEFORE_AUTHORITY_WAIT
14893:                         .set(Some(Box::new(move || ready.send(mono_ns()).unwrap())));
14894:                     measure(job, queued)
14895:                 });
14896:                 let wait = waiting.recv_timeout(Duration::from_secs(2)).unwrap();
14897:                 thread::sleep(Duration::from_millis(5));
14898:                 let release = mono_ns();
14899:                 drop(held);
14900:                 (wait, release, flight.join().unwrap())
14901:             });
14902:             println!(
14903:                 "PERF14 {}",
14904:                 json!({
14905:                     "sample":sample, "route":"contended", "wait_ns":wait, "release_ns":release,
14906:                     "acquire_ns":acquire, "queue_wait_ns":queue, "wall_ns":wall,
14907:                 })
14908:             );
14909:             let (_, queue, wall) = measure(service.job(&proposal), proposal.clone());
14910:             assert!(queue.is_none());
14911:             println!(
14912:                 "PERF14 {}",
14913:                 json!({
14914:                     "sample":sample, "route":"sequential", "queue_wait_ns":queue, "wall_ns":wall,
14915:                 })
14916:             );
14917:         }
14918:         assert!(raster_events(&actor).is_empty());
14919:         assert_eq!(service.ledger.read("run-1").unwrap().entries.len(), 1);
14920:     }
14921: 
14922:     pub(super) fn program_fixture(display: &TestDisplay, actor: &X) -> Binding {
14923:         let main = window(actor, x11::root(actor), 10, WindowClass::INPUT_OUTPUT);
14924:         actor
14925:             .set_input_focus(InputFocus::PARENT, main, 0u32)
14926:             .unwrap()
14927:             .check()
14928:             .unwrap();
14929:         let pid = std::process::id();
14930:         let x = display.connect();
14931:         let initial = x11::witness_with(&x, main, pid, x11::start(pid).unwrap(), false).unwrap();
14932:         watch(&x, main).unwrap();
14933:         let env = Owned::new(&display.work, 200).unwrap();
14934:         let mut b = Binding::new(x, initial.clone(), Some(env));
14935:         b.program = Some(Program {
14936:             display: environment::tests::authenticated_custody(display),
14937:             group: rustix::process::getpgrp(),
14938:             process_root: None,
14939:             main: initial,
14940:             focus: (0, 0),
14941:             path: vec![],
14942:         });
14943:         b.visual = Some(Visual {
14944:             run: "run-1".into(),
14945:             publication: None,
14946:         });
14947:         b
14948:     }
14949: 
14950:     pub(super) fn mw1_binding(display: &TestDisplay, actor: &X) -> Binding {
14951:         let mut b = program_fixture(display, actor);
14952:         let p = b.program.as_mut().unwrap();
14953:         p.focus = b.dead.start_program(&b.x, p).unwrap();
14954:         b
14955:     }
14956: 
14957:     pub(super) struct RasterFixture {
14958:         pub(super) actor: Arc<X>,
14959:         pub(super) binding: Arc<AuthorityLock<Binding>>,
14960:         ledger: Arc<Ledger>,
14961:         pub(super) drawable: u32,
14962:         pub(super) _display: TestDisplay,
14963:     }
14964: 
14965:     impl RasterFixture {
14966:         pub(super) fn new() -> Self {
14967:             let display = TestDisplay::raster();
14968:             let actor = Arc::new(display.connect());
14969:             let binding = program_fixture(&display, &actor);
14970:             let drawable = binding.main();
14971:             actor
14972:                 .change_window_attributes(
14973:                     drawable,
14974:                     &ChangeWindowAttributesAux::new().event_mask(
14975:                         EventMask::BUTTON_PRESS
14976:                             | EventMask::BUTTON_RELEASE
14977:                             | EventMask::KEY_PRESS
14978:                             | EventMask::KEY_RELEASE,
14979:                     ),
14980:                 )
14981:                 .unwrap()
14982:                 .check()
14983:                 .unwrap();
14984:             Self {
14985:                 actor,
14986:                 binding: Arc::new(AuthorityLock::new(binding)),
14987:                 ledger: modal_ledger(&display),
14988:                 drawable,
14989:                 _display: display,
14990:             }
14991:         }
14992: 
14993:         pub(super) fn frame(&self) -> Value {
14994:             let mut b = self.binding.lock().unwrap();
14995:             let (f, _) = b.capture("s", "h").unwrap();
14996:             release(&mut b.credits, f["frame_id"].as_str().unwrap()).unwrap();
14997:             f
14998:         }
14999: 
15000:         pub(super) fn proposal(&self, frame: &Value, id: &str, kind: &str, fields: Value) -> Value {
15001:             let mut p = modal_proposal(frame, id, "");
15002:             p["decision"]["action"] = json!(action(kind, fields));
15003:             p["decision"]["expectation"] =
15004:                 json!({"kind":"changed_region","region":{"x":8,"y":8,"w":32,"h":32}});
15005:             p
15006:         }
15007: 
15008:         pub(super) fn run(&self, proposal: &Value, rejoin: bool) -> Result<Value> {
15009:             let job = modal_job(&self.ledger, (!rejoin).then_some(&self.binding));
15010:             Ok(job
15011:                 .run(*Proposal::decode(&proposal.to_string()).unwrap(), rejoin)?
15012:                 .0)
15013:         }
15014: 
15015:         pub(super) fn click(&self, frame: &Value, id: &str) -> Value {
15016:             self.proposal(frame, id, "click_at", json!({"x":12,"y":12}))
15017:         }
15018:     }
15019: 
15020:     pub(super) fn raster_events(x: &X) -> Vec<Event> {
15021:         x.get_input_focus().unwrap().reply().unwrap();
15022:         std::iter::from_fn(|| x.poll_for_event().unwrap())
15023:             .filter(|e| {
15024:                 matches!(
15025:                     e,
15026:                     Event::ButtonPress(_)
15027:                         | Event::ButtonRelease(_)
15028:                         | Event::KeyPress(_)
15029:                         | Event::KeyRelease(_)
15030:                 )
15031:             })
15032:             .collect()
15033:     }
15034: 
15035:     pub(super) fn assert_clipboard_empty(x: &X) {
15036:         let atom = x
15037:             .intern_atom(false, b"CLIPBOARD")
15038:             .unwrap()
15039:             .reply()
15040:             .unwrap()
15041:             .atom;
15042:         assert_eq!(
15043:             x.get_selection_owner(atom).unwrap().reply().unwrap().owner,
15044:             0
15045:         );
15046:     }
15047: 
15048:     pub(super) fn modal_proposal(frame: &Value, id: &str, focus: &str) -> Value {
15049:         let frame = &frame["frame_id"];
15050:         let mut body = json!({"run":"run-1","proposal_id":id,"host":"h","session":"s","frame":frame,"target":frame,
15051:             "decision":{"schema":"cu.action/v1","observation":"o",
15052:                 "action":action("click", json!({"x":12,"y":12})),
15053:                 "expectation":{"kind":"state_change","region":null},"confidence":0.5,"need_reasoning":null}});
15054:         if !focus.is_empty() {
15055:             body["focus_program"] = json!(focus);
15056:         }
15057:         body
15058:     }
15059: 
15060:     pub(super) fn modal_ledger(display: &TestDisplay) -> Arc<Ledger> {
15061:         let ledger = Arc::new(Ledger::new(&display.work).unwrap());
15062:         ledger
15063:             .write(
15064:                 &History {
15065:                     run: "run-1".into(),
15066:                     session: "s".into(),
15067:                     host: "h".into(),
15068:                     entries: vec![],
15069:                 },
15070:                 true,
15071:             )
15072:             .unwrap();
15073:         ledger
15074:     }
15075: 
15076:     pub(super) fn modal_job(
15077:         ledger: &Arc<Ledger>,
15078:         binding: Option<&Arc<AuthorityLock<Binding>>>,
15079:     ) -> Job {
15080:         Job {
15081:             ledger: ledger.clone(),
15082:             binding: binding.cloned(),
15083:             host: "h".into(),
15084:             deadline: AuthorityDeadline::admit(Kind::Ordinary),
15085:         }
15086:     }
15087: 
15088:     pub(super) fn focus_window(x: &X, id: u32) {
15089:         x.set_input_focus(InputFocus::PARENT, id, 0u32)
15090:             .unwrap()
15091:             .check()
15092:             .unwrap();
15093:     }
15094: 
15095:     pub(super) fn set_parent(x: &X, dialog: u32, main: u32) -> Result<()> {
15096:         x.change_property32(
15097:             PropMode::REPLACE,
15098:             dialog,
15099:             AtomEnum::WM_TRANSIENT_FOR,
15100:             AtomEnum::WINDOW,
15101:             &[main],
15102:         )?
15103:         .check()?;
15104:         Ok(())
15105:     }
15106: 
15107:     authority_unit_tests!();
15108: }
15109: 
15110: pub mod grounding {
15111:     //! Retained decisions from an authenticated resident frame publication.
15112:     pub use json::{Json, parse_json};
15113: 
15114:     use crate::{Fault, Result, frame, require};
15115:     use serde::{Deserialize, Serialize};
15116:     use std::collections::HashSet;
15117: 
15118:     pub const MAX_METADATA: usize = 4 * 1024 * 1024;
15119:     const MAX_REPLY: usize = 256 * 1024;
15120: 
15121:     #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
15122:     #[serde(deny_unknown_fields)]
15123:     pub struct Binding {
15124:         pub run_id: String,
15125:         pub surface_id: String,
15126:         pub window_id: String,
15127:         pub generation: u64,
15128:         pub control_epoch: u64,
15129:         pub capsule_generation: String,
15130:     }
15131: 
15132:     impl Binding {
15133:         fn admits(&self, publication: &Self) -> bool {
15134:             self.generation > 0
15135:                 && self.generation <= publication.generation
15136:                 && self.control_epoch > 0
15137:                 && self.control_epoch == publication.control_epoch
15138:                 && self.run_id == publication.run_id
15139:                 && self.surface_id == publication.surface_id
15140:                 && self.window_id == publication.window_id
15141:                 && self.capsule_generation == publication.capsule_generation
15142:                 && [
15143:                     &self.run_id,
15144:                     &self.surface_id,
15145:                     &self.window_id,
15146:                     &self.capsule_generation,
15147:                 ]
15148:                 .into_iter()
15149:                 .all(|id| valid_id(id))
15150:         }
15151:     }
15152: 
15153:     #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
15154:     #[serde(deny_unknown_fields)]
15155:     pub struct FrameIdentity {
15156:         pub binding: Binding,
15157:         pub frame_id: String,
15158:         pub seq: u64,
15159:         pub sha256_rgb24: String,
15160:         pub width: u16,
15161:         pub height: u16,
15162:         pub stride: usize,
15163:     }
15164: 
15165:     #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
15166:     #[serde(deny_unknown_fields)]
15167:     pub struct Identity {
15168:         pub attempt_id: String,
15169:         pub observation_id: String,
15170:         pub lease_id: String,
15171:         pub publication: Binding,
15172:         pub frame: FrameIdentity,
15173:     }
15174: 
15175:     #[derive(Clone, Debug, Deserialize, Serialize)]
15176:     #[serde(deny_unknown_fields)]
15177:     pub struct Choice {
15178:         pub element_id: String,
15179:         pub label: String,
15180:     }
15181: 
15182:     #[derive(Deserialize, Serialize)]
15183:     #[serde(deny_unknown_fields)]
15184:     struct Observation {
15185:         task: String,
15186:         identity: Identity,
15187:         view_publication: Binding,
15188:         describe: Json,
15189:         targets: Vec<Json>,
15190:         #[serde(default)]
15191:         trace_steps: Vec<Json>,
15192:         #[serde(default)]
15193:         marks: Vec<Json>,
15194:         #[serde(default = "empty_object")]
15195:         lane_status: Json,
15196:         feedback: Option<Json>,
15197:     }
15198: 
15199:     fn empty_object() -> Json {
15200:         Json::Object(Vec::new())
15201:     }
15202: 
15203:     fn valid_id(id: &str) -> bool {
15204:         !id.is_empty()
15205:             && id.len() <= 256
15206:             && id.chars().all(|c| !c.is_control())
15207:             && !id.trim().is_empty()
15208:     }
15209: 
15210:     pub fn prepare_retained(
15211:         task: String,
15212:         identity: Identity,
15213:         describe: Json,
15214:         rgb: &[u8],
15215:         targets: Vec<Json>,
15216:         choices: Vec<Choice>,
15217:     ) -> Result<Retained> {
15218:         let metadata = serde_json::to_vec(&Observation {
15219:             task,
15220:             view_publication: identity.publication.clone(),
15221:             identity: identity.clone(),
15222:             describe,
15223:             targets,
15224:             trace_steps: vec![],
15225:             marks: vec![],
15226:             lane_status: empty_object(),
15227:             feedback: None,
15228:         })?;
15229: 
15230:         require(metadata.len() <= MAX_METADATA, "metadata_limit")?;
15231:         let mut observation: Observation =
15232:             serde_json::from_slice(&metadata).map_err(|_| Fault::refuse("invalid_observation"))?;
15233:         let id = &observation.identity;
15234:         let f = &id.frame;
15235:         require(
15236:             id == &identity
15237:                 && [
15238:                     &id.attempt_id,
15239:                     &id.observation_id,
15240:                     &id.lease_id,
15241:                     &f.frame_id,
15242:                 ]
15243:                 .into_iter()
15244:                 .all(|id| valid_id(id))
15245:                 && f.seq > 0
15246:                 && f.binding.admits(&id.publication)
15247:                 && observation.view_publication == id.publication,
15248:             "unbound_observation",
15249:         )?;
15250:         require(
15251:             f.stride == usize::from(f.width) * 3 && frame::extent(f.width, f.height)? == rgb.len(),
15252:             "unbound_rgb_extent",
15253:         )?;
15254:         require(frame::digest(rgb) == f.sha256_rgb24, "unbound_rgb_digest")?;
15255:         require(
15256:             observation.describe.string("schema") == Some("ve.cu_describe/v1")
15257:                 && observation.describe.get("width").and_then(Json::u64)
15258:                     == Some(u64::from(f.width))
15259:                 && observation.describe.get("height").and_then(Json::u64)
15260:                     == Some(u64::from(f.height))
15261:                 && observation.describe.string("frame_sha256") == Some(f.sha256_rgb24.as_str())
15262:                 && observation
15263:                     .describe
15264:                     .get("sha256_rgb24")
15265:                     .is_none_or(|v| v.text() == Some(&f.sha256_rgb24)),
15266:             "unbound_describe",
15267:         )?;
15268:         let mut choice_ids = HashSet::new();
15269:         require(
15270:             choices
15271:                 .iter()
15272:                 .all(|c| valid_id(&c.element_id) && choice_ids.insert(&c.element_id)),
15273:             "invalid_verified_choices",
15274:         )?;
15275:         drop(observation.describe.take("timing_us"));
15276:         let targets = targets::targets(&observation.targets, (f.width, f.height))?;
15277:         let fitted = inventory::build(&observation, &targets, &choices)?;
15278:         check_output_size(observation, &fitted)?;
15279:         let (inventory, published_ids) = inventory::public_records(&fitted.elements, &targets)?;
15280:         let sha256 = frame::digest(&serde_json::to_vec(&inventory)?);
15281:         Ok(Retained {
15282:             identity,
15283:             targets,
15284:             inventory,
15285:             published_ids,
15286:             sha256,
15287:         })
15288:     }
15289: 
15290:     fn check_output_size(observation: Observation, inventory: &inventory::Inventory) -> Result<()> {
15291:         // The former text lane capped the encoded request at 2 MiB. Keep its exact
15292:         // fixed framing cost, including the schema and text suffix, and count the
15293:         // escaped JSON without retaining a model prompt.
15294:         const FRAMING_BYTES: usize = 2255;
15295:         const MAX_OUTPUT: usize = 2 * 1024 * 1024;
15296: 
15297:         struct Size(usize);
15298:         impl std::io::Write for Size {
15299:             fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
15300:                 self.0 += bytes.len() + 3 * bytes.iter().filter(|&&b| b == b'@').count();
15301:                 if self.0 > MAX_OUTPUT {
15302:                     return Err(std::io::Error::other("prompt_limit"));
15303:                 }
15304:                 Ok(bytes.len())
15305:             }
15306: 
15307:             fn flush(&mut self) -> std::io::Result<()> {
15308:                 Ok(())
15309:             }
15310:         }
15311: 
15312:         let view = Json::object([
15313:             ("describe", privacy::project(observation.describe)),
15314:             (
15315:                 "elements",
15316:                 privacy::project(Json::Array(inventory.elements.clone())),
15317:             ),
15318:             ("trace_steps", Json::Array(vec![])),
15319:             ("lane_status", empty_object()),
15320:             ("element_table", inventory.table.clone()),
15321:         ]);
15322:         let mut goal = vec![("goal".into(), observation.task.into())];
15323:         if !inventory.recency.is_empty() {
15324:             goal.push((
15325:                 "top_candidates".into(),
15326:                 Json::Array(inventory.recency.clone()),
15327:             ));
15328:         }
15329:         let mut size = Size(FRAMING_BYTES);
15330:         json::dump(&view, &mut size, false, false)
15331:             .and_then(|_| {
15332:                 json::dump(
15333:                     &privacy::project(Json::Object(goal)),
15334:                     &mut size,
15335:                     false,
15336:                     false,
15337:                 )
15338:             })
15339:             .map_err(|_| Fault::refuse("prompt_limit"))
15340:     }
15341: 
15342:     /// Public inventory and the frame-bound authority that can decode its decisions.
15343:     pub struct Retained {
15344:         identity: Identity,
15345:         targets: Vec<targets::Target>,
15346:         inventory: serde_json::Value,
15347:         published_ids: HashSet<String>,
15348:         sha256: String,
15349:     }
15350: 
15351:     impl Retained {
15352:         pub fn identity(&self) -> &Identity {
15353:             &self.identity
15354:         }
15355: 
15356:         pub fn inventory(&self) -> &serde_json::Value {
15357:             &self.inventory
15358:         }
15359: 
15360:         pub fn inventory_sha256(&self) -> &str {
15361:             &self.sha256
15362:         }
15363: 
15364:         pub fn decode_live(&self, reply: &[u8]) -> Result<Json> {
15365:             decision::decode(self, reply)
15366:         }
15367:     }
15368: 
```
