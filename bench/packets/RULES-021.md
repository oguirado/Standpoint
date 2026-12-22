# src/authority.rs, lines 15369 to 15813, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
15369:     mod targets {
15370:         use super::{Json, valid_id};
15371:         use crate::{Fault, Result, require};
15372: 
15373:         pub(super) const FLAGS: [&str; 12] = [
15374:             "busy", "checked", "current", "disabled", "expanded", "hidden", "pressed", "selected",
15375:             "visible", "focused", "read", "acked",
15376:         ];
15377:         const AX_FLAGS: [&str; 13] = [
15378:             "busy",
15379:             "checked",
15380:             "current",
15381:             "disabled",
15382:             "expanded",
15383:             "hidden",
15384:             "pressed",
15385:             "selected",
15386:             "focused",
15387:             "actionable",
15388:             "visible",
15389:             "enabled",
15390:             "value_nonempty",
15391:         ];
15392:         const DISABLED: usize = 3;
15393:         const HIDDEN: usize = 5;
15394:         const VISIBLE: usize = 8;
15395: 
15396:         #[derive(Clone, Copy, Debug, Eq, PartialEq)]
15397:         pub(super) struct Rect(pub i64, pub i64, pub i64, pub i64);
15398: 
15399:         impl Rect {
15400:             pub fn parse(value: &Json, extent: (u16, u16)) -> Result<Self> {
15401:                 let invalid = || Fault::refuse("invalid_bounds");
15402:                 let v = ["x", "y", "w", "h"].map(|key| value.get(key).and_then(Json::i64));
15403:                 let [Some(x), Some(y), Some(w), Some(h)] = v else {
15404:                     return Err(invalid());
15405:                 };
15406:                 Self::checked(x, y, w, h, extent)
15407:             }
15408: 
15409:             fn from_box(value: &Json, extent: (u16, u16)) -> Result<Self> {
15410:                 if let Some([x, y, w, h]) = value.array()
15411:                     && let (Some(x), Some(y), Some(w), Some(h)) =
15412:                         (x.i64(), y.i64(), w.i64(), h.i64())
15413:                 {
15414:                     return Self::checked(x, y, w, h, extent);
15415:                 }
15416:                 Self::parse(value, extent)
15417:             }
15418: 
15419:             fn checked(
15420:                 x: i64,
15421:                 y: i64,
15422:                 w: i64,
15423:                 h: i64,
15424:                 (width, height): (u16, u16),
15425:             ) -> Result<Self> {
15426:                 require(
15427:                     x >= 0
15428:                         && y >= 0
15429:                         && x < i64::from(width)
15430:                         && y < i64::from(height)
15431:                         && w > 0
15432:                         && h > 0
15433:                         && w <= i64::from(width) - x
15434:                         && h <= i64::from(height) - y,
15435:                     "invalid_bounds",
15436:                 )?;
15437:                 Ok(Self(x, y, w, h))
15438:             }
15439: 
15440:             pub fn center(self) -> (i64, i64) {
15441:                 (self.0 + self.2 / 2, self.1 + self.3 / 2)
15442:             }
15443: 
15444:             pub fn area(self) -> i64 {
15445:                 self.2 * self.3
15446:             }
15447: 
15448:             pub fn intersection(self, other: Self) -> i64 {
15449:                 let width = (self.0 + self.2).min(other.0 + other.2) - self.0.max(other.0);
15450:                 let height = (self.1 + self.3).min(other.1 + other.3) - self.1.max(other.1);
15451:                 width.max(0) * height.max(0)
15452:             }
15453: 
15454:             pub fn json(self) -> Json {
15455:                 Json::object([
15456:                     ("x", self.0.into()),
15457:                     ("y", self.1.into()),
15458:                     ("w", self.2.into()),
15459:                     ("h", self.3.into()),
15460:                 ])
15461:             }
15462:         }
15463: 
15464:         #[derive(Debug)]
15465:         pub(super) struct Target {
15466:             pub id: String,
15467:             pub name: String,
15468:             pub rect: Option<Rect>,
15469:             pub actionable: bool,
15470:             pub flags: [Option<bool>; FLAGS.len()],
15471:         }
15472: 
15473:         impl Target {
15474:             pub fn eligible(&self) -> bool {
15475:                 self.actionable
15476:                     && self.flags[VISIBLE] == Some(true)
15477:                     && self.flags[DISABLED] != Some(true)
15478:                     && self.flags[HIDDEN] != Some(true)
15479:             }
15480:         }
15481: 
15482:         fn bool_flag(value: &Json) -> Option<bool> {
15483:             match value {
15484:                 Json::Bool(value) => Some(*value),
15485:                 _ => None,
15486:             }
15487:         }
15488: 
15489:         fn flag(value: Option<&Json>) -> Option<bool> {
15490:             match value? {
15491:                 Json::String(value) if value == "false" => Some(false),
15492:                 Json::String(value) if matches!(value.as_str(), "true" | "mixed") => Some(true),
15493:                 value => bool_flag(value),
15494:             }
15495:         }
15496: 
15497:         pub(super) fn lane_flags(states: Option<&Json>) -> [Option<bool>; FLAGS.len()] {
15498:             FLAGS.map(|key| {
15499:                 states
15500:                     .and_then(|v| v.get(key))
15501:                     .map_or_else(|| (key == "visible").then_some(true), bool_flag)
15502:             })
15503:         }
15504: 
15505:         fn state(source: &Json) -> Result<[Option<bool>; FLAGS.len()]> {
15506:             let container = |key| -> Result<Option<&Json>> {
15507:                 let value = source.get(key).filter(|v| **v != Json::Null);
15508:                 require(
15509:                     value.is_none_or(|v| v.fields().is_some()),
15510:                     "invalid_target_states",
15511:                 )?;
15512:                 Ok(value)
15513:             };
15514:             let states = container("states")?;
15515:             let flags = container("state_flags")?;
15516:             let props = container("props")?;
15517:             let layout = if props.is_some() {
15518:                 &AX_FLAGS[..]
15519:             } else {
15520:                 &FLAGS[..]
15521:             };
15522:             let word = source
15523:                 .get("state_word")
15524:                 .map(|w| {
15525:                     w.u64()
15526:                         .filter(|w| *w < (1 << layout.len()))
15527:                         .ok_or_else(|| Fault::refuse("invalid_state_word"))
15528:                 })
15529:                 .transpose()?;
15530:             let bit = |key| {
15531:                 word.zip(layout.iter().position(|k| *k == key))
15532:                     .map(|(w, i)| w & (1 << i) != 0)
15533:             };
15534:             let reports = |key| {
15535:                 [Some(source), flags, states, props]
15536:                     .into_iter()
15537:                     .map(move |record| flag(record.and_then(|v| v.get(key))))
15538:                     .chain(std::iter::once(bit(key)))
15539:             };
15540:             let mut projected = FLAGS.map(|key| {
15541:                 if let Some(value) = source.get(key).and_then(bool_flag) {
15542:                     return Some(value);
15543:                 }
15544:                 if let Some(value) = flags
15545:                     .and_then(|v| v.get(key))
15546:                     .or_else(|| states.and_then(|v| v.get(key)))
15547:                 {
15548:                     return bool_flag(value);
15549:                 }
15550:                 bit(key)
15551:                     .or_else(|| {
15552:                         props
15553:                             .and_then(|v| v.get(key))
15554:                             .map(|v| flag(Some(v)) == Some(true))
15555:                     })
15556:                     .or_else(|| (key == "visible" && source.get(key).is_none()).then_some(true))
15557:             });
15558:             if reports("enabled").any(|v| v == Some(false))
15559:                 || reports("disabled").any(|v| v == Some(true))
15560:             {
15561:                 projected[DISABLED] = Some(true);
15562:             }
15563:             if reports("hidden").any(|v| v == Some(true)) {
15564:                 projected[HIDDEN] = Some(true);
15565:             }
15566:             if reports("visible").any(|v| v == Some(false)) {
15567:                 projected[VISIBLE] = Some(false);
15568:             }
15569:             Ok(projected)
15570:         }
15571: 
15572:         fn target_name(value: &Json) -> &str {
15573:             match value.get("accessible_name") {
15574:                 Some(Json::Null) => "",
15575:                 accessible => accessible
15576:                     .and_then(Json::text)
15577:                     .or_else(|| value.string("name"))
15578:                     .unwrap_or(""),
15579:             }
15580:         }
15581: 
15582:         pub(super) fn targets(values: &[Json], extent: (u16, u16)) -> Result<Vec<Target>> {
15583:             values
15584:                 .iter()
15585:                 .map(|value| {
15586:                     let id = value
15587:                         .string("id")
15588:                         .filter(|id| valid_id(id))
15589:                         .ok_or_else(|| Fault::refuse("invalid_target"))?;
15590:                     let mut rect = None;
15591:                     for key in ["bbox_px", "bbox", "box"] {
15592:                         if let Some(v) = value.get(key).filter(|v| **v != Json::Null) {
15593:                             let found = Rect::from_box(v, extent)?;
15594:                             require(
15595:                                 rect.is_none_or(|previous| previous == found),
15596:                                 "inconsistent_target_bounds",
15597:                             )?;
15598:                             rect = Some(found);
15599:                         }
15600:                     }
15601:                     if ["x", "y", "w", "h"]
15602:                         .into_iter()
15603:                         .any(|key| value.get(key).is_some())
15604:                     {
15605:                         let found = Rect::parse(value, extent)?;
15606:                         require(
15607:                             rect.is_none_or(|previous| previous == found),
15608:                             "inconsistent_target_bounds",
15609:                         )?;
15610:                         rect = Some(found);
15611:                     }
15612:                     let actionable = match value.get("actionable") {
15613:                         None | Some(Json::Bool(true)) => true,
15614:                         Some(Json::Bool(false)) => false,
15615:                         _ => return Err(Fault::refuse("invalid_target")),
15616:                     };
15617:                     Ok(Target {
15618:                         id: id.into(),
15619:                         name: target_name(value).into(),
15620:                         rect,
15621:                         actionable,
15622:                         flags: state(value)?,
15623:                     })
15624:                 })
15625:                 .collect()
15626:         }
15627:     }
15628: 
15629:     mod decision {
15630:         use super::{Json, MAX_REPLY, Retained, parse_json, targets::Rect};
15631:         use crate::{Fault, Result, require};
15632:         use std::sync::OnceLock;
15633: 
15634:         pub(super) fn schema() -> &'static Json {
15635:             static SCHEMA: OnceLock<Json> = OnceLock::new();
15636:             SCHEMA.get_or_init(|| {
15637:                 parse_json(include_bytes!("../contracts/cu_action.schema.json"))
15638:                     .expect("valid shipped C3 schema")
15639:             })
15640:         }
15641: 
15642:         fn type_matches(value: &Json, kind: &str) -> bool {
15643:             match kind {
15644:                 "object" => value.fields().is_some(),
15645:                 "string" => value.text().is_some(),
15646:                 "integer" => value.i64().is_some() || value.u64().is_some(),
15647:                 "number" => value.number().is_some_and(f64::is_finite),
15648:                 "boolean" => matches!(value, Json::Bool(_)),
15649:                 "null" => *value == Json::Null,
15650:                 _ => false,
15651:             }
15652:         }
15653: 
15654:         fn check(value: &Json, rule: &Json) -> Result<()> {
15655:             for (name, argument) in rule.fields().expect("C3 schema object") {
15656:                 let ok = match name.as_str() {
15657:                     "$schema" | "title" | "properties" => true,
15658:                     "type" => match argument {
15659:                         Json::String(kind) => type_matches(value, kind),
15660:                         Json::Array(kinds) => kinds
15661:                             .iter()
15662:                             .any(|k| k.text().is_some_and(|k| type_matches(value, k))),
15663:                         _ => false,
15664:                     },
15665:                     "const" => value == argument,
15666:                     "enum" => argument.array().unwrap().contains(value),
15667:                     "minimum" => {
15668:                         *value == Json::Null
15669:                             || value
15670:                                 .number()
15671:                                 .zip(argument.number())
15672:                                 .is_some_and(|(x, n)| x >= n)
15673:                     }
15674:                     "maximum" => {
15675:                         *value == Json::Null
15676:                             || value
15677:                                 .number()
15678:                                 .zip(argument.number())
15679:                                 .is_some_and(|(x, n)| x <= n)
15680:                     }
15681:                     "minLength" => {
15682:                         *value == Json::Null
15683:                             || value.text().is_some_and(|s| {
15684:                                 s.chars().count() as u64 >= argument.u64().unwrap()
15685:                             })
15686:                     }
15687:                     "required" => {
15688:                         *value == Json::Null
15689:                             || argument
15690:                                 .array()
15691:                                 .unwrap()
15692:                                 .iter()
15693:                                 .all(|k| value.get(k.text().unwrap()).is_some())
15694:                     }
15695:                     "additionalProperties" => {
15696:                         *value == Json::Null
15697:                             || *argument != Json::Bool(false)
15698:                             || value.fields().is_some_and(|fields| {
15699:                                 fields.iter().all(|(key, _)| {
15700:                                     rule.get("properties").and_then(|p| p.get(key)).is_some()
15701:                                 })
15702:                             })
15703:                     }
15704:                     _ => false,
15705:                 };
15706:                 require(ok, "invalid_c3_schema")?;
15707:             }
15708:             if let Some(fields) = value.fields()
15709:                 && let Some(properties) = rule.get("properties")
15710:             {
15711:                 for (key, value) in fields {
15712:                     if let Some(property) = properties.get(key) {
15713:                         check(value, property)?;
15714:                     }
15715:                 }
15716:             }
15717:             Ok(())
15718:         }
15719: 
15720:         pub(super) fn decode(prepared: &Retained, bytes: &[u8]) -> Result<Json> {
15721:             require(bytes.len() <= MAX_REPLY, "reply_limit")?;
15722:             let mut reply = parse_json(bytes)?;
15723:             require(
15724:                 reply.string("observation") == Some(&prepared.identity.observation_id),
15725:                 "unbound_observation",
15726:             )?;
15727:             let allowed: &[&str] = match reply.get("action").and_then(|a| a.string("kind")) {
15728:                 Some("click") => &["x", "y", "element_id", "mark_id"],
15729:                 Some("key") => &["keysym"],
15730:                 Some("type") => &["text"],
15731:                 Some("wait") => &["ms"],
15732:                 Some("done") => &[],
15733:                 _ => return Err(Fault::refuse("invalid_c3_kind")),
15734:             };
15735:             check(&reply, schema())?;
15736: 
15737:             let fields = match &mut reply {
15738:                 Json::Object(fields) => fields,
15739:                 _ => unreachable!(),
15740:             };
15741:             fields.retain(|(_, v)| *v != Json::Null);
15742:             let extent = (
15743:                 prepared.identity.frame.width,
15744:                 prepared.identity.frame.height,
15745:             );
15746:             for (key, value) in fields {
15747:                 let kind = value.string("kind").unwrap_or("");
15748:                 match key.as_str() {
15749:                     "action" => {
15750:                         let point = match kind {
15751:                             "click" => Some(resolve_click(prepared, value)?),
15752:                             "key" | "type" | "wait" => {
15753:                                 require(kind != "wait", "action_outside_capabilities")?;
15754:                                 require(
15755:                                     value.get(allowed[0]).is_some_and(|v| *v != Json::Null),
15756:                                     "missing_c3_payload",
15757:                                 )?;
15758:                                 None
15759:                             }
15760:                             _ => None,
15761:                         };
15762:                         let Json::Object(slots) = value else {
15763:                             unreachable!()
15764:                         };
15765:                         slots.retain(|(_, v)| *v != Json::Null);
15766:                         require(
15767:                             slots
15768:                                 .iter()
15769:                                 .all(|(key, _)| key == "kind" || allowed.contains(&key.as_str())),
15770:                             "unrelated_c3_payload",
15771:                         )?;
15772:                         if let Some((x, y)) = point {
15773:                             slots.extend([("x".into(), x.into()), ("y".into(), y.into())]);
15774:                         }
15775:                     }
15776:                     "expectation" => {
15777:                         if let Some(region) = value.get("region").filter(|v| **v != Json::Null) {
15778:                             Rect::parse(region, extent)?;
15779:                         } else {
15780:                             require(kind != "changed_region", "missing_changed_region")?;
15781:                             value.take("region");
15782:                         }
15783:                     }
15784:                     _ => {}
15785:                 }
15786:             }
15787:             Ok(reply)
15788:         }
15789: 
15790:         fn resolve_click(prepared: &Retained, action: &Json) -> Result<(i64, i64)> {
15791:             let get = |key| action.get(key).filter(|v| **v != Json::Null);
15792:             let (x, y, element, mark) = (get("x"), get("y"), get("element_id"), get("mark_id"));
15793:             require(
15794:                 x.is_some() == y.is_some() && [x, element, mark].into_iter().flatten().count() == 1,
15795:                 "invalid_click_grounding",
15796:             )?;
15797:             let id = element
15798:                 .and_then(Json::text)
15799:                 .ok_or_else(|| Fault::refuse("live_click_requires_element"))?;
15800:             let mut matches = prepared.targets.iter().filter(|target| target.id == id);
15801:             let target = matches
15802:                 .next()
15803:                 .ok_or_else(|| Fault::refuse("unknown_element"))?;
15804:             require(matches.next().is_none(), "ambiguous_element")?;
15805:             require(target.eligible(), "ineligible_element")?;
15806:             let rect = target
15807:                 .rect
15808:                 .ok_or_else(|| Fault::refuse("unbound_element"))?;
15809:             require(prepared.published_ids.contains(id), "unpublished_element")?;
15810:             Ok(rect.center())
15811:         }
15812:     }
15813: 
```
