# src/run_executor.rs, lines 826 to 1637, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/run_executor.rs

```text
826:     fn prepare<'s>(
827:         &mut self,
828:         step: &'s Step,
829:         proposal: Option<&str>,
830:         window: &StepWindow<'_>,
831:     ) -> Result<Ready<'s>> {
832:         if let Some(error) = self.stop.take() {
833:             return Err(error);
834:         }
835:         let run = &mut self.grounding;
836:         if let Some(Expect::Region { r#box: area }) = step.expect {
837:             // Grounding may retire the publication. Freeze its no-input
838:             // history now, then bind it to the actual resolved box at input.
839:             let training = run
840:                 .binding
841:                 .visual
842:                 .as_ref()
843:                 .and_then(|v| v.publication.as_ref())
844:                 .and_then(|p| run.binding.raster_history.train(p, rect(area).ok()?))
845:                 .map(Box::new);
846:             let guard = run.visual(step, window)?;
847:             let frame = run.frame()?;
848:             let visual = run
849:                 .binding
850:                 .visual
851:                 .as_ref()
852:                 .ok_or_else(|| Fault::refuse("stale_target"))?;
853:             let proposal = visual_proposal(
854:                 step,
855:                 &guard,
856:                 frame,
857:                 &visual.run,
858:                 proposal.ok_or_else(|| Fault::refuse("invalid_proposal"))?,
859:             )?;
860:             Ok(Ready::Visual(Box::new(guard), proposal, training))
861:         } else if step.is_read()
862:             && matches!(
863:                 step.wait_until.as_ref().map(predicate_state),
864:                 Some(
865:                     Predicate::Region { .. }
866:                         | Predicate::Appears { .. }
867:                         | Predicate::TextStable { .. }
868:                 )
869:             )
870:         {
871:             Ok(Ready::Region)
872:         } else {
873:             // `standpoint_propose` refuses LF on the AT-SPI editable. Refuse it
874:             // before the live guards so caret paint cannot change the reason.
875:             require(
876:                 self.route != Route::Atspi
877:                     || !matches!(&step.action, Command::Type { text } if text.contains('\n')),
878:                 "multiline_text_use_one_key_visible_per_call",
879:             )?;
880:             Ok(Ready::Semantic(Box::new(run.semantic(step, window)?)))
881:         }
882:     }
883: }
884: 
885: impl StepExecutor for GuiExecutor<'_, '_> {
886:     fn execute(&mut self, index: u8, step: &Step, window: &mut StepWindow<'_>) -> Result<Receipt> {
887:         let start = Instant::now();
888:         #[cfg(test)]
889:         let altered = REWRITE_EXECUTOR_STEP
890:             .take()
891:             .map(|rewrite| -> Result<Step> {
892:                 let mut altered = serde_json::from_slice(&serde_json::to_vec(step)?)?;
893:                 rewrite(&mut altered);
894:                 Ok(altered)
895:             })
896:             .transpose()?;
897:         #[cfg(test)]
898:         let step = altered.as_ref().unwrap_or(step);
899:         let admitted = self
900:             .journal
901:             .plan()
902:             .steps
903:             .get(usize::from(index))
904:             .ok_or_else(|| Fault::refuse("invalid_step_index"))?;
905:         require(
906:             serde_json::to_vec(step)? == serde_json::to_vec(admitted)?,
907:             "run_body_changed",
908:         )?;
909:         let proposal = (!step.is_read()).then(token).transpose()?;
910:         let local = self.project(index, step);
911:         let keep_value = match (&step.action, &step.target) {
912:             (Command::Type { .. }, Some(Locator::Id { id })) => self.journal.plan().steps
913:                 [usize::from(index) + 1..]
914:                 .iter()
915:                 .flat_map(|s| s.precondition.iter().chain(&s.wait_until))
916:                 .any(|p| matches!(text_target(p), Some(Locator::Id { id: later }) if later == id)),
917:             _ => false,
918:         };
919:         let mut replacement = None;
920:         let mut raster = None;
921:         let ready = with_child_deadline(window.deadline(), || match local.as_ref() {
922:             Ok(mapped) => {
923:                 self.prepare(mapped.as_ref().unwrap_or(step), proposal.as_deref(), window)
924:             }
925:             Err(error) => Err(error.clone()),
926:         });
927:         let visual = matches!(step.expect, Some(Expect::Region { .. }));
928:         let region_read = matches!(ready, Ok(Ready::Region));
929:         let page_read = page_wait(step).is_some();
930:         let mut trace = StepTrace::new(
931:             index,
932:             if visual || region_read && !page_read {
933:                 Route::Visual
934:             } else {
935:                 self.route
936:             },
937:         );
938:         let run = &mut self.grounding;
939:         let (epoch, seq) = (run.binding.control, run.binding.sequence);
940:         trace.frame_id = run.binding.grant.as_ref().map(|g| g.0.clone());
941:         let review = self.review;
942:         let committed = self
943:             .journal
944:             .step(index, proposal.as_deref(), epoch, seq, |_, r| {
945:                 r.dispatch_count = Some(0);
946:                 let mut action = Attempt {
947:                     r,
948:                     trace: &mut trace,
949:                     window,
950:                     owner: self.owner,
951:                     subjects: &self.subjects,
952:                     raster: &mut raster,
953:                     document_frame: None,
954:                 };
955:                 let result = with_child_deadline(action.window.deadline(), || {
956:                     reserve(action.r)?;
957:                     action.window.check()?;
958:                     #[cfg(test)]
959:                     if let Some(gate) = self.trigger {
960:                         gate.check()?;
961:                     }
962:                     let _send = review.map(Review::handoff).transpose()?;
963:                     action.perform(run, step, ready?, keep_value)
964:                 });
965:                 if let Some(id) = action.document_frame.take() {
966:                     // A new document has no transferable old target set.
967:                     let b = &mut run.binding;
968:                     if b.grant.as_ref().is_some_and(|(issued, _)| id == *issued) {
969:                         b.grant.take();
970:                     }
971:                     b.credits.remove(&id);
972:                     if let Some(v) = b.visual.as_mut()
973:                         && v.publication.as_ref().is_some_and(|p| p.0.frame_id == id)
974:                     {
975:                         v.publication.take();
976:                     }
977:                 }
978:                 stamp(run.binding, r);
979:                 r.elapsed_ms = duration_ms(start.elapsed());
980:                 match result {
981:                     Ok(value) => {
982:                         replacement = value;
983:                         r.status = if step.is_read() { Passed } else { Settled };
984:                         r.custody = Custody::Released;
985:                         r.reason = "verified".into();
986:                     }
987:                     Err(fault) => {
988:                         stop(
989:                             r,
990:                             &fault,
991:                             run.binding.uncertain || r.dispatch_count.is_none(),
992:                         );
993:                     }
994:                 }
995:                 if let Some(review) = review
996:                     && (matches!(r.status, Unproved | Deviated | InputUncertain)
997:                         || matches!(
998:                             r.reason.as_str(),
999:                             "ambiguous_target"
1000:                                 | "stale_target"
1001:                                 | "stale_browser_target"
1002:                                 | "rotated_document"
1003:                                 | "stale_region"
1004:                         ))
1005:                 {
1006:                     review.quarantine();
1007:                 }
1008:                 if r.dispatch_count == Some(0) && !r.motion {
1009:                     trace.input_ns = None;
1010:                 }
1011:                 Ok(())
1012:             });
1013:         if committed.is_err()
1014:             && let Some(review) = review
1015:         {
1016:             review.quarantine();
1017:         }
1018:         if committed.is_ok() {
1019:             trace.commit_ns = Some(mono_ns());
1020:         }
1021:         self.trace.push(trace);
1022:         let receipt = match committed {
1023:             Err(error) => {
1024:                 self.failed_barrier = true;
1025:                 let _ = run.committed(Err(error.clone()), window);
1026:                 self.fence();
1027:                 return Err(error);
1028:             }
1029:             Ok(r) => Receipt::decode(&r.encode()?)?,
1030:         };
1031:         if receipt.status == InputUncertain {
1032:             self.fence();
1033:         }
1034:         if let Some(evidence) = raster
1035:             && receipt.dispatch_count == Some(1)
1036:             && receipt.ack == Some(true)
1037:             && receipt.custody == Custody::Released
1038:             && (receipt.status == Settled
1039:                 || cfg!(test)
1040:                     && receipt.status == Unproved
1041:                     && receipt.reason == "region_change_unproved"
1042:                     && step.wait_until.is_none())
1043:         {
1044:             self.raster.insert(index, evidence);
1045:         }
1046:         if matches!(step.expect, Some(Expect::Document {})) && receipt.status == Settled {
1047:             self.stop = Some(Fault::refuse("rotated_document"));
1048:         } else if !region_read && matches!(receipt.status, Settled | Passed) {
1049:             // Cancellation after a sync cannot erase its durable result.
1050:             // Retire J and stop the next ordinal without touching its target.
1051:             // Only project after Run::step has checked and sealed the
1052:             // original ordinal and both digests. No local ID is persisted.
1053:             let mut projected;
1054:             let slot = if self.slots.len() == usize::from(index) {
1055:                 &receipt
1056:             } else {
1057:                 projected = Receipt::decode(&receipt.encode()?)?;
1058:                 projected.index = self.slots.len() as u8;
1059:                 if let Ok(Some(mapped)) = &local {
1060:                     projected.action_digest = mapped.action_digest()?;
1061:                     projected.expectation_digest = mapped.expectation_digest()?;
1062:                 }
1063:                 &projected
1064:             };
1065:             #[cfg(test)]
1066:             if let Some(interpose) = BEFORE_HANDOFF.take() {
1067:                 interpose(self.grounding.binding);
1068:             }
1069:             match self.grounding.committed(Ok(slot), window) {
1070:                 Ok(()) => {
1071:                     self.slots.push(index);
1072:                     // This is an expected replacement, never an observation.
1073:                     // Publish it privately only after the terminal sync and
1074:                     // the target handoff. A new input retires the old one.
1075:                     if let Some(Locator::Id { id }) = &step.target
1076:                         && let Some(Subject::Field { value, .. }) = self.subjects.get_mut(id)
1077:                     {
1078:                         *value = replacement;
1079:                     }
1080:                 }
1081:                 Err(error) => self.stop = Some(error),
1082:             }
1083:         }
1084:         #[cfg(test)]
1085:         tests::interpose(&AFTER_STEP);
1086:         Ok(receipt)
1087:     }
1088: }
1089: 
1090: // ---------------------------------------------------------------------
1091: // Isolated Lab builds only. S1 stays off in release: the request fields
1092: // remain `unsupported` there and none of this is compiled. A Lab test opts
1093: // one admitted plan digest into an overlapped lane of depth 2 to 4.
1094: // ---------------------------------------------------------------------
1095: 
1096: /// What a lane ordinal is waiting for. The serial executor never returns one.
1097: #[cfg(test)]
1098: pub enum Overlapped {
1099:     /// Checked press and ACK. `anchored` is a validated F that still stands
1100:     /// on a step that entered the window with erratum 2 evidence.
1101:     Pending {
1102:         anchored: bool,
1103:         closed: Option<&'static str>,
1104:         end: Instant,
1105:     },
1106:     /// Its own terminal is durable. The public record waits for its turn.
1107:     Sealed,
1108:     /// Returned once, in ordinal order. `public` is false beyond a stop.
1109:     Terminal { receipt: Box<Receipt>, public: bool },
1110:     /// Nothing was sent: a proved no-send or no input at all. Only the
1111:     /// ordinary serial route may attempt this ordinal again.
1112:     Withdrawn,
1113:     /// H2: this ordinal's one checked motion is recorded and nothing is
1114:     /// pressed. Its press waits for the predecessor's public terminal,
1115:     /// inside this original deadline.
1116:     Staged { end: Instant },
1117: }
1118: 
1119: #[cfg(test)]
1120: #[derive(Clone, Copy, Debug, PartialEq, Eq)]
1121: pub(super) enum Admit {
1122:     Lane,
1123:     Serial,
1124:     Wait(&'static str),
1125:     /// H2: motion only, next to the one open predecessor.
1126:     Stage,
1127: }
1128: 
1129: #[cfg(test)]
1130: #[derive(Clone, Copy, Debug)]
1131: pub(super) struct InLane {
1132:     pub index: usize,
1133:     /// False for an ordinal whose own terminal is already durable.
1134:     pub open: bool,
1135:     pub anchored: bool,
1136:     pub end: Option<Instant>,
1137: }
1138: 
1139: /// An independent raster click on a declared point with a region proof and
1140: /// no dependency on any other result.
1141: #[cfg(test)]
1142: pub(super) fn overlap_shape(step: &Step) -> Option<((u32, u32), Rect)> {
1143:     match (&step.action, &step.target, &step.expect) {
1144:         (Command::ClickAt {}, Some(Locator::Point { x, y }), Some(Expect::Region { r#box }))
1145:             if step.independent == Some(true)
1146:                 && step.precondition.is_none()
1147:                 && step.wait_until.is_none() =>
1148:         {
1149:             Some(((*x, *y), *r#box))
1150:         }
1151:         _ => None,
1152:     }
1153: }
1154: 
1155: /// Lane admission for the next ordinal, in the order the brief names the
1156: /// conditions. Reads and dependent steps are barriers: they wait for an
1157: /// empty lane and then run on the serial route.
1158: #[cfg(test)]
1159: pub(super) fn admit(
1160:     plan: &Plan,
1161:     next: usize,
1162:     lane: &[InLane],
1163:     max_in_flight: u8,
1164:     serial: bool,
1165:     closed: Option<&'static str>,
1166: ) -> Admit {
1167:     let shape = (!serial && closed.is_none())
1168:         .then(|| overlap_shape(&plan.steps[next]))
1169:         .flatten();
1170:     if lane.is_empty() {
1171:         return if shape.is_some() {
1172:             Admit::Lane
1173:         } else {
1174:             Admit::Serial
1175:         };
1176:     }
1177:     let Some((point, region)) = shape else {
1178:         return Admit::Wait(if closed.is_some() {
1179:             "overlap_closed"
1180:         } else {
1181:             "overlap_barrier"
1182:         });
1183:     };
1184:     let depth = usize::from(max_in_flight);
1185:     let open = || lane.iter().filter(|o| o.open);
1186:     if open().any(|o| !o.anchored) {
1187:         return Admit::Wait("overlap_unanchored");
1188:     }
1189:     if open().count() >= depth {
1190:         return Admit::Wait("overlap_occupancy");
1191:     }
1192:     // A newer completed slot frees capacity, never distance.
1193:     if open()
1194:         .next()
1195:         .is_some_and(|oldest| next - oldest.index >= depth)
1196:     {
1197:         return Admit::Wait("overlap_distance");
1198:     }
1199:     for other in open() {
1200:         let Some((at, held)) = overlap_shape(&plan.steps[other.index]) else {
1201:             return Admit::Wait("overlap_barrier");
1202:         };
1203:         if region.x < held.x + held.w
1204:             && held.x < region.x + region.w
1205:             && region.y < held.y + held.h
1206:             && held.y < region.y + region.h
1207:         {
1208:             return Admit::Wait("overlap_region");
1209:         }
1210:         if point.0.abs_diff(at.0) < overlap::POINT_GAP
1211:             && point.1.abs_diff(at.1) < overlap::POINT_GAP
1212:         {
1213:             return Admit::Wait("overlap_point_gap");
1214:         }
1215:     }
1216:     Admit::Lane
1217: }
1218: 
1219: /// The Lab record's depth under H2: the open predecessor and the staged
1220: /// successor. No second press is ever in flight.
1221: #[cfg(test)]
1222: pub(super) const H2_DEPTH: u8 = 2;
1223: 
1224: /// H2 admission for the next ordinal. With nothing open the head takes the
1225: /// ordinary guarded dispatch. Next to one open predecessor whose validated F
1226: /// stands, an independent raster click may take its motion and nothing
1227: /// else. Everything else waits for the predecessor's public terminal.
1228: #[cfg(test)]
1229: pub(super) fn h2_admit(
1230:     plan: &Plan,
1231:     next: usize,
1232:     head: Option<InLane>,
1233:     serial: bool,
1234:     closed: Option<&'static str>,
1235: ) -> Admit {
1236:     let shape = (!serial && closed.is_none())
1237:         .then(|| overlap_shape(&plan.steps[next]))
1238:         .flatten();
1239:     let Some(head) = head else {
1240:         return if shape.is_some() {
1241:             Admit::Lane
1242:         } else {
1243:             Admit::Serial
1244:         };
1245:     };
1246:     let Some((point, region)) = shape else {
1247:         return Admit::Wait(if closed.is_some() {
1248:             "overlap_closed"
1249:         } else {
1250:             "overlap_barrier"
1251:         });
1252:     };
1253:     if !head.open || next != head.index + 1 {
1254:         return Admit::Wait("h2_predecessor");
1255:     }
1256:     if !head.anchored {
1257:         return Admit::Wait("overlap_unanchored");
1258:     }
1259:     let Some((at, held)) = overlap_shape(&plan.steps[head.index]) else {
1260:         return Admit::Wait("overlap_barrier");
1261:     };
1262:     if region.x < held.x + held.w
1263:         && held.x < region.x + region.w
1264:         && region.y < held.y + held.h
1265:         && held.y < region.y + region.h
1266:     {
1267:         return Admit::Wait("overlap_region");
1268:     }
1269:     if point.0.abs_diff(at.0) < overlap::POINT_GAP && point.1.abs_diff(at.1) < overlap::POINT_GAP {
1270:         return Admit::Wait("overlap_point_gap");
1271:     }
1272:     Admit::Stage
1273: }
1274: 
1275: #[cfg(test)]
1276: pub(super) struct OverlapScheduler<'a> {
1277:     pub claim: &'a run_protocol::Claim,
1278:     pub observation_end: Instant,
1279:     pub provider_end: Instant,
1280:     pub first_end: Instant,
1281:     pub max_in_flight: u8,
1282:     /// The H2-only schedule: one press in flight, one staged motion.
1283:     pub h2: bool,
1284:     /// Every change of the admission decision, witnessed in order.
1285:     pub decisions: Vec<Value>,
1286: }
1287: 
1288: #[cfg(test)]
1289: impl OverlapScheduler<'_> {
1290:     // The window in which an ordinal is dispatched, as the serial schedule
1291:     // cuts it.
1292:     fn dispatch_cut(&self, index: usize) -> Instant {
1293:         if index == 0 {
1294:             self.first_end.min(self.provider_end)
1295:         } else {
1296:             self.provider_end
1297:         }
1298:     }
1299: 
1300:     // A later window for an ordinal already sent. Keep its original deadline
1301:     // while that is ahead. At or past it the executor still needs one live
1302:     // window to seal the factual outcome. That window carries a fresh local
1303:     // timeout, so lane_poll never samples, asks the application or settles
1304:     // in it: see the ordinal's own deadline there.
1305:     fn poll_cut(&self, end: Option<Instant>) -> Instant {
1306:         match end {
1307:             Some(end) if Instant::now() + Duration::from_millis(20) < end => {
1308:                 self.provider_end.min(end)
1309:             }
1310:             _ => self.provider_end,
1311:         }
1312:     }
1313: 
1314:     fn note(&mut self, next: usize, decision: Admit, lane: &[InLane]) {
1315:         let decision = match decision {
1316:             Admit::Lane => "lane",
1317:             Admit::Serial => "serial",
1318:             Admit::Wait(reason) => reason,
1319:             Admit::Stage => "stage",
1320:         };
1321:         if self
1322:             .decisions
1323:             .last()
1324:             .is_some_and(|last| last["index"] == next && last["decision"] == decision)
1325:         {
1326:             return;
1327:         }
1328:         let open: Vec<_> = lane.iter().filter(|o| o.open).map(|o| o.index).collect();
1329:         let sealed: Vec<_> = lane.iter().filter(|o| !o.open).map(|o| o.index).collect();
1330:         self.decisions
1331:             .push(json!({"event":"admit","index":next,"decision":decision,
1332:             "open":open,"sealed":sealed,"max_in_flight":self.max_in_flight,"mono_ns":mono_ns()}));
1333:     }
1334: 
1335:     fn accept(
1336:         &self,
1337:         plan: &Plan,
1338:         index: usize,
1339:         receipt: Receipt,
1340:         out: &mut Vec<Receipt>,
1341:     ) -> Result<bool> {
1342:         let step = &plan.steps[index];
1343:         receipt.encode()?;
1344:         require(
1345:             usize::from(receipt.index) == index
1346:                 && index == out.len()
1347:                 && receipt.plan_digest == self.claim.plan_digest
1348:                 && receipt.action_digest == step.action_digest()?
1349:                 && receipt.expectation_digest == step.expectation_digest()?
1350:                 && receipt.evidence_policy == plan.evidence_policy,
1351:             "receipt_mismatch",
1352:         )?;
1353:         let success = matches!(receipt.status, Settled | Passed);
1354:         if success {
1355:             require(
1356:                 (receipt.status == Passed) == step.is_read()
1357:                     && out.last().is_none_or(|prior| {
1358:                         prior.epoch[1] == receipt.epoch[0]
1359:                             && prior.sequence[1] <= receipt.sequence[0]
1360:                     })
1361:                     && receipt
1362:                         .proposal_id
1363:                         .as_ref()
1364:                         .is_none_or(|id| !out.iter().any(|r| r.proposal_id.as_ref() == Some(id)))
1365:                     && (step.wait_until.is_none()
1366:                         || receipt.wait_outcome.as_deref() == Some("verified")),
1367:                 "receipt_mismatch",
1368:             )?;
1369:         }
1370:         out.push(receipt);
1371:         Ok(success)
1372:     }
1373: }
1374: 
1375: #[cfg(test)]
1376: impl SettlementScheduler<Overlapped> for OverlapScheduler<'_> {
1377:     fn run(
1378:         &mut self,
1379:         writer: &mut Writer,
1380:         plan: &Plan,
1381:         executor: &mut dyn StepExecutor<Overlapped>,
1382:     ) -> Result<Vec<Receipt>> {
1383:         let mut request = serde_json::to_value(plan)?;
1384:         request["mode"] = json!("execute");
1385:         run_protocol::admit(
1386:             &serde_json::to_vec(&request)?,
1387:             &self.claim.binding,
1388:             Some(self.claim),
1389:             None,
1390:         )?;
1391:         if self.h2 {
1392:             return self.run_h2(writer, plan, executor);
1393:         }
1394:         let steps = &plan.steps;
1395:         let mut out: Vec<Receipt> = Vec::with_capacity(steps.len());
1396:         let mut lane: Vec<InLane> = Vec::new();
1397:         let mut serial = HashSet::new();
1398:         let (mut next, mut stopped, mut closed) = (0, false, None);
1399:         loop {
1400:             // One pass over the lane in ordinal order. The oldest open
1401:             // ordinal takes the shared whole-window sample. Only the front
1402:             // can reach the public record.
1403:             let mut at = 0;
1404:             while at < lane.len() {
1405:                 let slot = lane[at];
1406:                 let step = &steps[slot.index];
1407:                 let mut window =
1408:                     writer.step(step, self.observation_end, self.poll_cut(slot.end))?;
1409:                 match executor.execute(slot.index as u8, step, &mut window)? {
1410:                     Overlapped::Pending {
1411:                         anchored,
1412:                         closed: reason,
1413:                         end,
1414:                     } => {
1415:                         lane[at] = InLane {
1416:                             anchored,
1417:                             end: Some(end),
1418:                             ..slot
1419:                         };
1420:                         closed = closed.or(reason);
1421:                         at += 1;
1422:                     }
1423:                     Overlapped::Sealed => {
1424:                         lane[at].open = false;
1425:                         at += 1;
1426:                     }
1427:                     Overlapped::Terminal { receipt, public } => {
1428:                         require(at == 0, "event_order")?;
1429:                         lane.remove(0);
1430:                         if public {
1431:                             stopped |= !self.accept(plan, slot.index, *receipt, &mut out)?;
1432:                         }
1433:                     }
1434:                     Overlapped::Withdrawn | Overlapped::Staged { .. } => {
1435:                         return Err(Fault::refuse("event_order"));
1436:                     }
1437:                 }
1438:             }
1439:             // A stop closes admission at once. What was sent still drains.
1440:             if stopped || next == steps.len() {
1441:                 if lane.is_empty() {
1442:                     break;
1443:                 }
1444:                 continue;
1445:             }
1446:             let decision = admit(
1447:                 plan,
1448:                 next,
1449:                 &lane,
1450:                 self.max_in_flight,
1451:                 serial.contains(&next),
1452:                 closed,
1453:             );
1454:             self.note(next, decision, &lane);
1455:             if let Admit::Wait(_) = decision {
1456:                 continue;
1457:             }
1458:             let step = &steps[next];
1459:             let mut window = writer.step(step, self.observation_end, self.dispatch_cut(next))?;
1460:             match executor.execute(next as u8, step, &mut window)? {
1461:                 Overlapped::Pending {
1462:                     anchored,
1463:                     closed: reason,
1464:                     end,
1465:                 } => {
1466:                     lane.push(InLane {
1467:                         index: next,
1468:                         open: true,
1469:                         anchored,
1470:                         end: Some(end),
1471:                     });
1472:                     closed = closed.or(reason);
1473:                     next += 1;
1474:                 }
1475:                 Overlapped::Sealed => {
1476:                     lane.push(InLane {
1477:                         index: next,
1478:                         open: false,
1479:                         anchored: false,
1480:                         end: None,
1481:                     });
1482:                     next += 1;
1483:                 }
1484:                 Overlapped::Terminal { receipt, public } => {
1485:                     require(public && lane.is_empty(), "event_order")?;
1486:                     stopped |= !self.accept(plan, next, *receipt, &mut out)?;
1487:                     next += 1;
1488:                 }
1489:                 Overlapped::Withdrawn => require(serial.insert(next), "event_order")?,
1490:                 Overlapped::Staged { .. } => return Err(Fault::refuse("event_order")),
1491:             }
1492:         }
1493:         Ok(out)
1494:     }
1495: }
1496: 
1497: #[cfg(test)]
1498: impl OverlapScheduler<'_> {
1499:     /// H2 only. One ordinal's proof is open at a time. Once its validated F
1500:     /// stands the next ordinal may take its motion, and that is all it
1501:     /// takes: the executor presses it only after the predecessor's verified
1502:     /// terminal is in the public record, or retires the move.
1503:     fn run_h2(
1504:         &mut self,
1505:         writer: &mut Writer,
1506:         plan: &Plan,
1507:         executor: &mut dyn StepExecutor<Overlapped>,
1508:     ) -> Result<Vec<Receipt>> {
1509:         let steps = &plan.steps;
1510:         let mut out: Vec<Receipt> = Vec::with_capacity(steps.len());
1511:         let mut head: Option<InLane> = None;
1512:         let mut staged: Option<(usize, Instant)> = None;
1513:         let mut serial = HashSet::new();
1514:         let (mut next, mut stopped, mut closed) = (0, false, None);
1515:         loop {
1516:             if let Some(slot) = head {
1517:                 let step = &steps[slot.index];
1518:                 let mut window =
1519:                     writer.step(step, self.observation_end, self.poll_cut(slot.end))?;
1520:                 match executor.execute(slot.index as u8, step, &mut window)? {
1521:                     Overlapped::Pending {
1522:                         anchored,
1523:                         closed: reason,
1524:                         end,
1525:                     } => {
1526:                         head = Some(InLane {
1527:                             anchored,
1528:                             end: Some(end),
1529:                             ..slot
1530:                         });
1531:                         closed = closed.or(reason);
1532:                     }
1533:                     Overlapped::Terminal { receipt, public } => {
1534:                         head = None;
1535:                         if public {
1536:                             stopped |= !self.accept(plan, slot.index, *receipt, &mut out)?;
1537:                         }
1538:                     }
1539:                     _ => return Err(Fault::refuse("event_order")),
1540:                 }
1541:             }
1542:             if let Some((index, end)) = staged {
1543:                 // Its original deadline stays the cut of every later window.
1544:                 let step = &steps[index];
1545:                 let mut window =
1546:                     writer.step(step, self.observation_end, self.poll_cut(Some(end)))?;
1547:                 match executor.execute(index as u8, step, &mut window)? {
1548:                     Overlapped::Staged { .. } => continue,
1549:                     Overlapped::Pending {
1550:                         anchored,
1551:                         closed: reason,
1552:                         end,
1553:                     } => {
1554:                         require(head.is_none(), "event_order")?;
1555:                         head = Some(InLane {
1556:                             index,
1557:                             open: true,
1558:                             anchored,
1559:                             end: Some(end),
1560:                         });
1561:                         closed = closed.or(reason);
1562:                         next = index + 1;
1563:                     }
1564:                     Overlapped::Terminal { receipt, public } => {
1565:                         require(public && head.is_none(), "event_order")?;
1566:                         stopped |= !self.accept(plan, index, *receipt, &mut out)?;
1567:                         next = index + 1;
1568:                     }
1569:                     // Retired unsent. Only the serial route may attempt it.
1570:                     Overlapped::Withdrawn => require(serial.insert(index), "event_order")?,
1571:                     Overlapped::Sealed => return Err(Fault::refuse("event_order")),
1572:                 }
1573:                 staged = None;
1574:                 continue;
1575:             }
1576:             if stopped || next == steps.len() {
1577:                 if head.is_none() {
1578:                     break;
1579:                 }
1580:                 continue;
1581:             }
1582:             let decision = h2_admit(plan, next, head, serial.contains(&next), closed);
1583:             self.note(next, decision, head.as_slice());
1584:             if let Admit::Wait(_) = decision {
1585:                 continue;
1586:             }
1587:             let step = &steps[next];
1588:             let mut window = writer.step(step, self.observation_end, self.dispatch_cut(next))?;
1589:             match executor.execute(next as u8, step, &mut window)? {
1590:                 Overlapped::Staged { end } => {
1591:                     require(decision == Admit::Stage, "event_order")?;
1592:                     staged = Some((next, end));
1593:                 }
1594:                 Overlapped::Pending {
1595:                     anchored,
1596:                     closed: reason,
1597:                     end,
1598:                 } => {
1599:                     require(head.is_none(), "event_order")?;
1600:                     head = Some(InLane {
1601:                         index: next,
1602:                         open: true,
1603:                         anchored,
1604:                         end: Some(end),
1605:                     });
1606:                     closed = closed.or(reason);
1607:                     next += 1;
1608:                 }
1609:                 Overlapped::Terminal { receipt, public } => {
1610:                     require(public && head.is_none(), "event_order")?;
1611:                     stopped |= !self.accept(plan, next, *receipt, &mut out)?;
1612:                     next += 1;
1613:                 }
1614:                 Overlapped::Withdrawn => require(serial.insert(next), "event_order")?,
1615:                 Overlapped::Sealed => return Err(Fault::refuse("event_order")),
1616:             }
1617:         }
1618:         Ok(out)
1619:     }
1620: }
1621: 
1622: #[cfg(test)]
1623: struct Sent<'a> {
1624:     index: u8,
1625:     proposal: String,
1626:     region: Rect,
1627:     receipt: Receipt,
1628:     trace: StepTrace,
1629:     start: Instant,
1630:     // The public record's intent, when this ordinal opened it before input.
1631:     flight: Option<InFlight<'a>>,
1632:     sealed: bool,
1633: }
1634: 
1635: /// One writer and one Lab record for the whole run. `sent` holds every lane
1636: /// ordinal that is pressed or sealed, in ordinal order.
1637: #[cfg(test)]
```
