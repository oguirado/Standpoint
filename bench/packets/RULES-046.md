# src/run_executor.rs, lines 4720 to 5483, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_executor.rs

```text
4720:     fn browser_transition(
4721:         &mut self,
4722:         step: &Step,
4723:         input: BrowserInput,
4724:     ) -> Result<(Value, Feedback)> {
4725:         let b = &mut *self.b;
4726:         let issued = current(b)?;
4727:         let (id, session, host) = (
4728:             issued.frame_id.clone(),
4729:             issued.session.clone(),
4730:             issued.host.clone(),
4731:         );
4732:         let witness = b.w.clone();
4733:         let geometry = b.geometry;
4734:         b.browser_publication(&id)?;
4735:         let browser = b
4736:             .owned_browser
4737:             .as_mut()
4738:             .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
4739:         let at = browser
4740:             .publication
4741:             .as_ref()
4742:             .filter(|v| v.frame == id)
4743:             .ok_or_else(|| Fault::refuse("stale_frame"))?;
4744:         let before_doc = at.document_id.clone();
4745:         let field = at.field(input.target())?;
4746:         // A form step requires an explicit postcondition on the same
4747:         // receiver. Plain selects still refuse before dispatch. A handled
4748:         // submit can prove state only via the native trusted submit witness.
4749:         let select = field.row.get("select").is_some();
4750:         let same_target = matches!(&step.wait_until,Some(Predicate::Node{target:Locator::Id{id},..}) if matches!(&step.target,Some(Locator::Id{id:t}) if t==id));
4751:         let form = same_target
4752:             && matches!(step.expect, Some(Expect::State {}))
4753:             && match (&input, &step.wait_until) {
4754:                 (
4755:                     BrowserInput::Click { .. },
4756:                     Some(Predicate::Node {
4757:                         property,
4758:                         equals: PropertyValue::Flag(true),
4759:                         ..
4760:                     }),
4761:                 ) => {
4762:                     property == "focused"
4763:                         && (select
4764:                             || (!field.editable()
4765:                                 && field.handles_submit()
4766:                                 && field.row["role"] == "button"))
4767:                 }
4768:                 (
4769:                     BrowserInput::Key { keysym, .. },
4770:                     Some(Predicate::Node {
4771:                         property,
4772:                         equals: PropertyValue::Text(value),
4773:                         ..
4774:                     }),
4775:                 ) => {
4776:                     select
4777:                         && property == "value"
4778:                         && matches!(keysym.as_str(), "Down" | "Up" | "Home" | "End")
4779:                         && field.row["select"]["text_omitted"] == false
4780:                         && field.row["select"]["value"] != *value
4781:                         && field.row["select"]["options"]
4782:                             .as_array()
4783:                             .is_some_and(|rows| {
4784:                                 rows.iter()
4785:                                     .filter(|r| r["value"] == *value && r["disabled"] == false)
4786:                                     .count()
4787:                                     == 1
4788:                             })
4789:                 }
4790:                 _ => false,
4791:             };
4792:         require(
4793:             browser_actions(browser.click, browser.type_text, browser.key, field)
4794:                 .contains(&input.kind())
4795:                 && (!select || form),
4796:             "unsupported_capability",
4797:         )?;
4798:         let navigation = browser_input_cap(&input, Some(field)) == Input::Navigation.room();
4799:         let document = matches!(step.expect, Some(Expect::Document {}));
4800:         let supported = if document {
4801:             navigation && field.navigates()
4802:         } else {
4803:             !navigation || form
4804:         };
4805:         require(supported, "unsupported_expectation")?;
4806:         let kind = if navigation {
4807:             Input::Navigation
4808:         } else {
4809:             Input::Browser
4810:         };
4811:         self.window.prepare_input(kind)?;
4812:         let gesture = match &input {
4813:             BrowserInput::Key { keysym, .. } => {
4814:                 let keys = key(keysym)?;
4815:                 require(
4816:                     !matches!(keys.as_slice(), [0xffe3, 0x63 | 0x76]),
4817:                     "unsupported_capability",
4818:                 )?;
4819:                 Gesture::Chord(keys)
4820:             }
4821:             BrowserInput::Click { .. } => {
4822:                 let [x, y] = field.center();
4823:                 Gesture::Click(
4824:                     u16::try_from(x).map_err(Fault::runtime)?,
4825:                     u16::try_from(y).map_err(Fault::runtime)?,
4826:                 )
4827:             }
4828:             _ => return Err(Fault::refuse("unsupported_action")),
4829:         };
4830:         let mut area = field_area(field)?;
4831:         let form_witness = if form {
4832:             // Editable focus uses the same eight-pixel perimeter as
4833:             // Grounding::join_edit. Include nearby submit feedback as well.
4834:             let pad = if select { 8 } else { 64 };
4835:             let x = area.x.saturating_sub(pad);
4836:             let y = area.y.saturating_sub(pad);
4837:             area = Rect {
4838:                 x,
4839:                 y,
4840:                 w: (area.x + area.w + pad).min(u32::from(b.w.width)) - x,
4841:                 h: (area.y + area.h + pad).min(u32::from(b.w.height)) - y,
4842:             };
4843:             Some(Witnessed::Form {
4844:                 document: before_doc.clone(),
4845:                 frame: id.clone(),
4846:                 target: input.target().to_owned(),
4847:                 original: Box::new(field.row.clone()),
4848:                 selection: match &step.wait_until {
4849:                     Some(Predicate::Node {
4850:                         equals: PropertyValue::Text(s),
4851:                         ..
4852:                     }) => Some(s.clone()),
4853:                     _ => None,
4854:                 },
4855:             })
4856:         } else {
4857:             None
4858:         };
4859:         let readback = if form {
4860:             None
4861:         } else {
4862:             let fields = at
4863:                 .fields
4864:                 .as_deref()
4865:                 .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
4866:             owned_cdp_deadline(&mut browser.port)?;
4867:             let readback = browser.port.prepare_raster_readback(
4868:                 &at.document,
4869:                 &b.w,
4870:                 fields,
4871:                 Some(fields),
4872:                 &gesture,
4873:                 rect(area)?,
4874:             )?;
4875:             // A link or form readback is its hit-tested activation.
4876:             require(
4877:                 readback.is_some(),
4878:                 if navigation {
4879:                     "stale_browser_target"
4880:                 } else {
4881:                     "unsupported_expectation"
4882:                 },
4883:             )?;
4884:             readback
4885:         };
4886:         let cold = capture(b, area)?;
4887:         let mut pressed = Vec::new();
4888:         let press = BrowserPress {
4889:             window: self.window,
4890:             kind,
4891:             area,
4892:             pressed: &mut pressed,
4893:             moved: &mut self.r.motion,
4894:             condition: step.precondition.as_ref(),
4895:         };
4896:         self.trace.input_ns = Some(mono_ns());
4897:         let result = b.browser_input_checked(&id, input, Some(press));
4898:         if b.uncertain {
4899:             self.r.dispatch_count = None;
4900:         }
4901:         let (ack, _) = result?;
4902:         if ack["frame_id"] != id
4903:             || ack["control_epoch"].as_u64() != self.r.epoch[0].checked_add(1)
4904:             || ack["sequence"] != self.r.sequence[0]
4905:         {
4906:             self.r.dispatch_count = None;
4907:             b.uncertain = true;
4908:             return Err(Fault::refuse("delivery_uncertain"));
4909:         }
4910:         self.trace.acknowledged(self.r);
4911:         #[cfg(test)]
4912:         if let Some(interpose) = AFTER_BROWSER_TRANSITION_ACK.take() {
4913:             interpose();
4914:         }
4915:         if self.window.check().is_err() {
4916:             b.uncertain = true;
4917:             return Err(Fault::refuse("delivery_uncertain"));
4918:         }
4919:         let effect = ack["effect"].clone();
4920:         if effect["kind"] == "unproved" {
4921:             return Err(Fault::refuse(
4922:                 effect["reason"].as_str().unwrap_or("unjoined_effect"),
4923:             ));
4924:         }
4925:         if let Some(witness) = form_witness {
4926:             let verified = match &step.action {
4927:                 Command::Click {} if select => effect["kind"] == "focused_control",
4928:                 Command::Key { .. } => {
4929:                     effect["kind"] == "select_value"
4930:                         && effect["selected"]["events"] == json!(["input", "change"])
4931:                         && matches!(&step.wait_until,Some(Predicate::Node{equals:PropertyValue::Text(v),..}) if effect["selected"]["value"]==*v)
4932:                 }
4933:                 Command::Click {} => {
4934:                     effect["kind"] == "form_submitted"
4935:                         && effect["trusted"] == true
4936:                         && effect["default_prevented"] == true
4937:                 }
4938:                 _ => false,
4939:             };
4940:             require(verified && effect["reresolved"] != true, "unjoined_effect")?;
4941:             let proof = Visible::verify(b, area, &cold, &pressed, witness, self.window)?;
4942:             let mut effect = effect;
4943:             effect["visible_sha256"] = json!(proof.digest);
4944:             return Ok((effect, Feedback::Stable(proof)));
4945:         }
4946:         let readback = readback.ok_or_else(|| Fault::refuse("unjoined_effect"))?;
4947:         if navigation {
4948:             require(
4949:                 effect["kind"] == "document_changed"
4950:                     && effect["before_document_id"] == before_doc
4951:                     && effect["after_document_id"].is_string()
4952:                     && effect["after_document_id"] != before_doc,
4953:                 "unjoined_effect",
4954:             )?;
4955:             let nav = Navigation {
4956:                 session,
4957:                 host,
4958:                 geometry,
4959:                 before: witness,
4960:                 effect: effect.clone(),
4961:                 area,
4962:                 cold,
4963:                 pressed,
4964:                 readback,
4965:             };
4966:             return Ok((effect, Feedback::Navigation(Box::new(nav))));
4967:         }
4968:         require(
4969:             matches!(effect["kind"].as_str(), Some("field_key" | "modal_closed")),
4970:             "unjoined_effect",
4971:         )?;
4972:         let witness = Witnessed::Browser(Box::new(readback));
4973:         let proof = Visible::verify(b, area, &cold, &pressed, witness, self.window)?;
4974:         Ok((effect, Feedback::Stable(proof)))
4975:     }
4976: }
4977: 
4978: /// Retain the reader's pre-input watermark as well as the independently
4979: /// verified state. A scoped signal may have arrived before the post-ACK
4980: /// probe was armed. A successful silent fallback alone proves no event.
4981: struct ControlProbe<'w, 'a>(&'w mut ax::Watch<'a>);
4982: 
4983: impl Source for ControlProbe<'_, '_> {
4984:     type Output = (ax::Proof, Stamp);
4985:     fn arm(&mut self, w: &StepWindow<'_>) -> Result<()> {
4986:         self.0.arm(w)
4987:     }
4988:     fn drain(&mut self, w: &StepWindow<'_>) -> Result<()> {
4989:         self.0.drain(w)
4990:     }
4991:     fn fence(&mut self, w: &StepWindow<'_>) -> Result<()> {
4992:         self.0.fence(w)
4993:     }
4994:     fn probe(&mut self, baseline: &Watermark, w: &StepWindow<'_>) -> Result<Probe<Self::Output>> {
4995:         let at = baseline
4996:             .stamp(Transport::Atspi)
4997:             .ok_or_else(|| Fault::refuse("event_order"))?;
4998:         Ok(match self.0.probe(baseline, w)? {
4999:             Probe::Ready(proof) => Probe::Ready((proof, at)),
5000:             Probe::Silent => Probe::Silent,
5001:             Probe::At(end) => Probe::At(end),
5002:         })
5003:     }
5004: }
5005: 
5006: /// Private Lab issuer. A resident owns the operator and its live grants. The
5007: /// durable book contains only scoped digests and ordinals. Losing a grant or
5008: /// restarting the reviewer cannot reconstruct authority from the book.
5009: #[cfg(test)]
5010: pub mod standing {
5011:     use super::*;
5012:     use run_protocol::standing::Consent;
5013:     use serde::Deserialize;
5014:     use std::{
5015:         collections::BTreeMap,
5016:         fs::{File, OpenOptions},
5017:         io::{Read, Seek, Write},
5018:         os::unix::fs::{MetadataExt, OpenOptionsExt},
5019:         sync::{Condvar, Mutex},
5020:     };
5021: 
5022:     thread_local! {
5023:         /// One-shot Lab interruption between the two independent syncs.
5024:         pub static AFTER_RESERVE: std::cell::Cell<Option<fn() -> Result<()>>> = const {std::cell::Cell::new(None)};
5025:     }
5026: 
5027:     #[derive(Serialize, Deserialize)]
5028:     #[serde(deny_unknown_fields)]
5029:     struct Use {
5030:         consent: String,
5031:         plan: String,
5032:         ordinal: u32,
5033:     }
5034: 
5035:     #[derive(Serialize, Deserialize)]
5036:     #[serde(deny_unknown_fields)]
5037:     struct Book {
5038:         issuer: String,
5039:         uses: BTreeMap<String, Use>,
5040:     }
5041: 
5042:     impl Book {
5043:         fn count(&self, consent: &Consent) -> Result<u32> {
5044:             let count = self
5045:                 .uses
5046:                 .values()
5047:                 .filter(|u| u.consent == consent.id)
5048:                 .count();
5049:             require(count <= consent.limit as usize, "consent_storage")?;
5050:             Ok(count as u32)
5051:         }
5052: 
5053:         // A torn in-place update invalidates the entire book. Never repair it
5054:         // from the ordinary journal: reservation can precede journal creation.
5055:         fn save(&self, file: &mut File) -> Result<()> {
5056:             let seal = frame::digest(&serde_json::to_vec(self)?);
5057:             let bytes = serde_json::to_vec(&(self, seal))?;
5058:             file.rewind()?;
5059:             file.write_all(&bytes)?;
5060:             file.set_len(bytes.len() as u64)?;
5061:             file.sync_all()?;
5062:             Ok(())
5063:         }
5064:     }
5065: 
5066:     #[derive(Clone, Debug)]
5067:     pub struct Audit {
5068:         pub decision: String,
5069:         pub ordinal: Option<u32>,
5070:         pub plan: Option<String>,
5071:         pub consent: Option<String>,
5072:         pub qualification: Option<String>,
5073:         pub claim: Option<String>,
5074:         pub outcome: Option<String>,
5075:         pub admission_ns: Option<u128>,
5076:     }
5077: 
5078:     pub struct Issuer {
5079:         path: PathBuf,
5080:         id: String,
5081:         inode: (u64, u64),
5082:         log: Mutex<Vec<Audit>>,
5083:     }
5084: 
5085:     fn storage() -> Fault {
5086:         Fault::refuse("consent_storage")
5087:     }
5088: 
5089:     impl Issuer {
5090:         pub fn create(service: &Service) -> Result<Self> {
5091:             let path = service.work.join("pk1-uses.json");
5092:             let mut file = OpenOptions::new()
5093:                 .create_new(true)
5094:                 .mode(0o600)
5095:                 .write(true)
5096:                 .open(path)?;
5097:             Book {
5098:                 issuer: token()?,
5099:                 uses: BTreeMap::new(),
5100:             }
5101:             .save(&mut file)?;
5102:             File::open(&service.work)?.sync_all()?;
5103:             Self::open(service)
5104:         }
5105: 
5106:         pub fn open(service: &Service) -> Result<Self> {
5107:             let path = service.work.join("pk1-uses.json");
5108:             let (file, book) = Self::load(&path).map_err(|_| storage())?;
5109:             let m = file.metadata()?;
5110:             Ok(Self {
5111:                 path,
5112:                 id: book.issuer,
5113:                 inode: (m.dev(), m.ino()),
5114:                 log: Mutex::default(),
5115:             })
5116:         }
5117: 
5118:         fn load(path: &Path) -> Result<(File, Book)> {
5119:             let mut file = OpenOptions::new()
5120:                 .read(true)
5121:                 .write(true)
5122:                 .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
5123:                 .open(path)?;
5124:             let m = file.metadata()?;
5125:             require(
5126:                 m.is_file()
5127:                     && m.nlink() == 1
5128:                     && m.mode() & 0o777 == 0o600
5129:                     && m.uid() == rustix::process::getuid().as_raw(),
5130:                 "consent_storage",
5131:             )?;
5132:             file.lock()?;
5133:             let mut bytes = Vec::new();
5134:             file.read_to_end(&mut bytes)?;
5135:             let (book, seal): (Book, String) = serde_json::from_slice(&bytes)?;
5136:             require(
5137:                 frame::digest(&serde_json::to_vec(&book)?) == seal,
5138:                 "consent_storage",
5139:             )?;
5140:             Ok((file, book))
5141:         }
5142: 
5143:         fn locked(&self) -> Result<(File, Book)> {
5144:             let (file, book) = Self::load(&self.path).map_err(|_| storage())?;
5145:             self.verify(&file)?;
5146:             require(book.issuer == self.id, "consent_storage")?;
5147:             Ok((file, book))
5148:         }
5149: 
5150:         fn verify(&self, file: &File) -> Result<()> {
5151:             let m = file.metadata().map_err(|_| storage())?;
5152:             let p = self.path.symlink_metadata().map_err(|_| storage())?;
5153:             require(
5154:                 self.inode == (m.dev(), m.ino()) && self.inode == (p.dev(), p.ino()),
5155:                 "consent_storage",
5156:             )
5157:         }
5158: 
5159:         pub fn issue(
5160:             &self,
5161:             job: &RunJob,
5162:             identity: &str,
5163:             review: &Review,
5164:             scope: &SkillScope,
5165:             limit: u32,
5166:             ttl: Duration,
5167:         ) -> Result<Grant> {
5168:             self.locked()?;
5169:             let consent = Consent::issue(
5170:                 &self.id,
5171:                 &binding(job)?,
5172:                 identity,
5173:                 review,
5174:                 scope,
5175:                 limit,
5176:                 ttl,
5177:             )?;
5178:             Ok(Grant {
5179:                 consent,
5180:                 state: Mutex::default(),
5181:                 drained: Condvar::new(),
5182:             })
5183:         }
5184: 
5185:         pub fn used(&self, grant: &Grant) -> Result<u32> {
5186:             self.locked()?.1.count(&grant.consent)
5187:         }
5188: 
5189:         pub fn audit(&self) -> Vec<Audit> {
5190:             self.log.lock().unwrap().clone()
5191:         }
5192: 
5193:         pub fn trigger(
5194:             &self,
5195:             job: &RunJob,
5196:             call: Trigger<'_>,
5197:             bytes: &[u8],
5198:             published: Option<Published<'_>>,
5199:             queued: impl FnOnce(Control),
5200:         ) -> Result<Report> {
5201:             let start = Instant::now();
5202:             let mut audit = Audit {
5203:                 decision: String::new(),
5204:                 ordinal: None,
5205:                 plan: None,
5206:                 claim: None,
5207:                 consent: call.grant.map(|g| g.consent.id.clone()),
5208:                 qualification: call.grant.map(|g| g.consent.qualification.clone()),
5209:                 outcome: None,
5210:                 admission_ns: None,
5211:             };
5212:             let result = (|| {
5213:                 let grant = call
5214:                     .grant
5215:                     .ok_or_else(|| Fault::refuse("consent_required"))?;
5216:                 let key = binding(job)?;
5217:                 grant.consent.authenticate(&self.id, &key, call.identity)?;
5218:                 let invocation = Invocation::decode(bytes)?;
5219:                 let query = invocation.rejoin()?;
5220:                 let prior = match job.lookup(&query) {
5221:                     Ok(reply) => Some(reply),
5222:                     Err(e) if e.code == "unknown_run" => None,
5223:                     Err(e) => return Err(e),
5224:                 };
5225:                 let original = invocation.context().to_owned();
5226:                 // Only R19 can interpret slots. Re-encode with Run's own
5227:                 // normalization before joining the two durable identities.
5228:                 let (body, context) = call.review.expand(invocation).map_err(|e| {
5229:                     if prior.is_some() {
5230:                         Fault::refuse("run_body_changed")
5231:                     } else {
5232:                         e
5233:                     }
5234:                 })?;
5235:                 let request = Request::decode(&body)?;
5236:                 let Request::Execute(plan) = &request else {
5237:                     return Err(Fault::refuse("invalid_request"));
5238:                 };
5239:                 let canonical = request.encode()?;
5240:                 // This is the exact key of Ledger::admit_run, including the
5241:                 // authenticated principal, incarnation and session.
5242:                 audit.claim = Some(frame::digest(&serde_json::to_vec(&(&key, &plan.run_id))?));
5243:                 audit.plan = Some(frame::digest(&canonical));
5244:                 let gate = Gate {
5245:                     issuer: self,
5246:                     grant,
5247:                     review: call.review,
5248:                     scope: call.scope,
5249:                     claim: audit.claim.as_deref().unwrap(),
5250:                     plan: audit.plan.as_deref().unwrap(),
5251:                     reservation: std::cell::Cell::new(None),
5252:                     start,
5253:                 };
5254:                 let run = (|| {
5255:                     if prior.is_some() {
5256:                         return job.lookup(&canonical).map(Report::replay);
5257:                     }
5258:                     // If the journal appeared between the two reads, use its
5259:                     // factual replay. Never turn a reservation into a retry.
5260:                     // Read the ID and count under the same file lock so a
5261:                     // racing duplicate cannot look like an exhausted new ID.
5262:                     let (existing, count) = gate.usage()?;
5263:                     if existing.is_some() {
5264:                         return job.lookup(&canonical).map(Report::replay).map_err(|e| {
5265:                             if e.code == "invalid_context" {
5266:                                 Fault::refuse("consent_unresolved")
5267:                             } else {
5268:                                 e
5269:                             }
5270:                         });
5271:                     }
5272:                     gate.check()?;
5273:                     require(count < grant.consent.limit, "consent_exhausted")?;
5274:                     let mut live = published.ok_or_else(|| Fault::refuse("invalid_context"))?;
5275:                     require(
5276:                         original == live.frame_id && original == live.observed.context,
5277:                         "invalid_context",
5278:                     )?;
5279:                     live.observed.context = &context;
5280:                     // RunClock carries the consent cutoff into every window,
5281:                     // including the checks before motion and after dwell.
5282:                     // Review::attach and Grant::revoke interrupt that same
5283:                     // ticket when qualification or standing consent changes.
5284:                     live.lease_end = live.lease_end.min(grant.consent.expires);
5285:                     job.execute_inner(
5286:                         &canonical,
5287:                         Some(live),
5288:                         queued,
5289:                         Some((call.review, call.scope)),
5290:                         Some(&gate),
5291:                     )
5292:                 })();
5293:                 if let Some((ordinal, ns)) = gate.reservation.get() {
5294:                     audit.ordinal = Some(ordinal);
5295:                     audit.admission_ns = Some(ns);
5296:                 }
5297:                 let report = run?;
5298:                 if audit.ordinal.is_none() {
5299:                     require(gate.usage()?.0.is_some(), "consent_unbound")?;
5300:                     audit.decision = "replay".into();
5301:                 } else {
5302:                     audit.decision = if grant.revoked() {
5303:                         "consent_revoked"
5304:                     } else if Instant::now() >= grant.consent.expires
5305:                         && report.reply.status != run_protocol::RunStatus::Completed
5306:                     {
5307:                         "consent_expired"
5308:                     } else {
5309:                         "permit"
5310:                     }
5311:                     .into();
5312:                 }
5313:                 if report
5314:                     .reply
5315:                     .receipts
5316:                     .iter()
5317:                     .any(|r| matches!(r.status, Unproved | Deviated | InputUncertain))
5318:                 {
5319:                     call.review.quarantine();
5320:                 }
5321:                 audit.outcome = Some(frame::digest(&serde_json::to_vec(&(
5322:                     report.reply.status,
5323:                     &report.reply.receipts,
5324:                 ))?));
5325:                 Ok(report)
5326:             })();
5327:             if let Err(e) = &result {
5328:                 audit.decision = e.code.clone();
5329:             }
5330:             self.log.lock().unwrap().push(audit);
5331:             result
5332:         }
5333:     }
5334: 
5335:     fn binding(job: &RunJob) -> Result<String> {
5336:         Ok(frame::digest(&serde_json::to_vec(&[
5337:             &job.principal,
5338:             &job.incarnation,
5339:             &job.session,
5340:         ])?))
5341:     }
5342: 
5343:     #[derive(Clone, Copy)]
5344:     pub struct Trigger<'a> {
5345:         pub grant: Option<&'a Grant>,
5346:         pub identity: &'a str,
5347:         pub review: &'a Review,
5348:         pub scope: &'a SkillScope,
5349:     }
5350: 
5351:     #[derive(Default)]
5352:     struct State {
5353:         revoked: bool,
5354:         active: Option<Control>,
5355:         spent: u32,
5356:     }
5357: 
5358:     pub struct Grant {
5359:         consent: Consent,
5360:         state: Mutex<State>,
5361:         drained: Condvar,
5362:     }
5363: 
5364:     impl Grant {
5365:         // Cancellation shares the reactor's send lock. A native call which
5366:         // already won the handoff must drain before revocation is acknowledged.
5367:         pub fn revoke(&self) {
5368:             let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
5369:             state.revoked = true;
5370:             if let Some(control) = &state.active {
5371:                 control.cancel();
5372:             }
5373:         }
5374: 
5375:         fn revoked(&self) -> bool {
5376:             self.state.lock().is_ok_and(|s| s.revoked)
5377:         }
5378: 
5379:         pub fn wait_fenced(&self) {
5380:             let state = self.state.lock().unwrap();
5381:             assert!(state.revoked);
5382:             drop(
5383:                 self.drained
5384:                     .wait_while(state, |s| s.active.is_some())
5385:                     .unwrap(),
5386:             );
5387:         }
5388:     }
5389: 
5390:     pub(super) struct Active<'a>(&'a Grant);
5391:     impl Drop for Active<'_> {
5392:         fn drop(&mut self) {
5393:             self.0
5394:                 .state
5395:                 .lock()
5396:                 .unwrap_or_else(|e| e.into_inner())
5397:                 .active = None;
5398:             self.0.drained.notify_all();
5399:         }
5400:     }
5401: 
5402:     pub(super) struct Gate<'a> {
5403:         issuer: &'a Issuer,
5404:         grant: &'a Grant,
5405:         review: &'a Review,
5406:         scope: &'a SkillScope,
5407:         claim: &'a str,
5408:         plan: &'a str,
5409:         reservation: std::cell::Cell<Option<(u32, u128)>>,
5410:         start: Instant,
5411:     }
5412: 
5413:     impl Gate<'_> {
5414:         pub(super) fn check(&self) -> Result<()> {
5415:             if let Some((ordinal, _)) = self.reservation.get() {
5416:                 require(self.usage()?.0 == Some(ordinal), "consent_storage")?;
5417:             }
5418:             let state = self.grant.state.lock().map_err(|_| storage())?;
5419:             require(!state.revoked, "consent_revoked")?;
5420:             self.grant.consent.check(self.review, self.scope)
5421:         }
5422: 
5423:         pub(super) fn attach(&self, control: Control) -> Result<Active<'_>> {
5424:             self.check()?;
5425:             require(
5426:                 self.issuer.used(self.grant)? < self.grant.consent.limit,
5427:                 "consent_exhausted",
5428:             )?;
5429:             let mut state = self.grant.state.lock().map_err(|_| storage())?;
5430:             require(!state.revoked, "consent_revoked")?;
5431:             require(state.active.is_none(), "consent_busy")?;
5432:             state.active = Some(control);
5433:             Ok(Active(self.grant))
5434:         }
5435: 
5436:         fn usage(&self) -> Result<(Option<u32>, u32)> {
5437:             let (_file, book) = self.issuer.locked()?;
5438:             let count = book.count(&self.grant.consent)?;
5439:             let state = self.grant.state.lock().map_err(|_| storage())?;
5440:             require(count >= state.spent, "consent_storage")?;
5441:             if let Some(row) = book.uses.get(self.claim) {
5442:                 require(row.plan == self.plan, "run_body_changed")?;
5443:                 require(row.consent == self.grant.consent.id, "consent_unbound")?;
5444:                 return Ok((Some(row.ordinal), count));
5445:             }
5446:             Ok((None, count))
5447:         }
5448: 
5449:         pub(super) fn reserve(&self, claim: &run_protocol::Claim) -> Result<()> {
5450:             require(
5451:                 self.plan == claim.plan_digest
5452:                     && self.claim
5453:                         == frame::digest(&serde_json::to_vec(&(&claim.binding, &claim.run_id))?),
5454:                 "run_body_changed",
5455:             )?;
5456:             let (mut file, mut book) = self.issuer.locked()?;
5457:             let mut state = self.grant.state.lock().map_err(|_| storage())?;
5458:             require(!state.revoked, "consent_revoked")?;
5459:             let consent = &self.grant.consent;
5460:             consent.check(self.review, self.scope)?;
5461:             require(!book.uses.contains_key(self.claim), "consent_unresolved")?;
5462:             let count = book.count(consent)?;
5463:             require(count >= state.spent, "consent_storage")?;
5464:             require(count < consent.limit, "consent_exhausted")?;
5465:             let ordinal = count + 1;
5466:             book.uses.insert(
5467:                 self.claim.into(),
5468:                 Use {
5469:                     consent: consent.id.clone(),
5470:                     plan: self.plan.into(),
5471:                     ordinal,
5472:                 },
5473:             );
5474:             // Never refund, including a sync error or a crash before claim.
5475:             state.spent = ordinal;
5476:             book.save(&mut file).map_err(|_| storage())?;
5477:             self.issuer.verify(&file)?;
5478:             self.reservation
5479:                 .set(Some((ordinal, self.start.elapsed().as_nanos())));
5480:             Ok(())
5481:         }
5482:     }
5483: }
```
