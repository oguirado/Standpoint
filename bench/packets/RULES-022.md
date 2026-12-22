# src/authority.rs, lines 15814 to 16599, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
15814:     mod inventory {
15815:         use super::{
15816:             Choice, Json, Observation,
15817:             json::dump,
15818:             privacy,
15819:             targets::{FLAGS, Rect, Target, lane_flags},
15820:             unicode,
15821:         };
15822:         use crate::{Fault, Result, frame, require};
15823:         use std::collections::{BTreeMap, HashMap, HashSet};
15824: 
15825:         const SCHEMA: &str = "vqa.element-table/v1";
15826:         const MAX_ROWS: usize = 30;
15827:         const MAX_BYTES: usize = 1200;
15828:         const MAX_SEB_TARGETS: usize = 19;
15829:         const MAX_RECENCY: usize = 15;
15830:         const ABSTAIN: &str = "No safely grounded visible option; hand off for reasoning.";
15831:         const INPUTS: &[&str] = &[
15832:             "textbox",
15833:             "searchbox",
15834:             "combobox",
15835:             "input",
15836:             "textarea",
15837:             "password",
15838:         ];
15839:         const ACTIONS: &[&str] = &[
15840:             "click", "type", "key", "scroll", "select", "toggle", "focus",
15841:         ];
15842:         const BLOCKED: &[&str] = &[
15843:             "upgrade",
15844:             "mejorar",
15845:             "plan",
15846:             "billing",
15847:             "facturacion",
15848:             "facturación",
15849:             "try pro",
15850:             "subscribe",
15851:             "suscribirse",
15852:             "account",
15853:             "cuenta",
15854:             "settings",
15855:             "ajustes",
15856:             "configuracion",
15857:             "configuración",
15858:             "logout",
15859:             "log out",
15860:             "cerrar sesion",
15861:             "cerrar sesión",
15862:         ];
15863: 
15864:         pub(super) struct Inventory {
15865:             pub elements: Vec<Json>,
15866:             pub table: Json,
15867:             pub recency: Vec<Json>,
15868:         }
15869: 
15870:         /// Project the fitted lane to records with exactly one eligible, bounded target.
15871:         /// The legacy table and its receipt retain their original encoding.
15872:         pub(super) fn public_records(
15873:             elements: &[Json],
15874:             targets: &[Target],
15875:         ) -> Result<(serde_json::Value, HashSet<String>)> {
15876:             let mut counts = HashMap::new();
15877:             for target in targets {
15878:                 *counts.entry(target.id.as_str()).or_insert(0) += 1;
15879:             }
15880:             let publishable: HashSet<_> = targets
15881:                 .iter()
15882:                 .filter(|t| t.rect.is_some() && t.eligible() && counts[t.id.as_str()] == 1)
15883:                 .map(|t| t.id.as_str())
15884:                 .collect();
15885:             let mut ids = HashSet::new();
15886:             let records = elements
15887:                 .iter()
15888:                 .filter_map(|row| {
15889:                     let id = row.string("id").filter(|id| publishable.contains(id))?;
15890:                     ids.insert(id.to_owned()).then(|| row.clone())
15891:                 })
15892:                 .collect();
15893:             let mut records = serde_json::to_value(privacy::project(Json::Array(records)))?;
15894:             records.sort_all_objects();
15895:             Ok((records, ids))
15896:         }
15897: 
15898:         struct Row {
15899:             option: String,
15900:             stable: String,
15901:             target: usize,
15902:             role: String,
15903:             name: String,
15904:             canon: String,
15905:             region: usize,
15906:             scope: Option<String>,
15907:             header: Option<Json>,
15908:             anchor: Option<String>,
15909:             flags: [Option<bool>; FLAGS.len()],
15910:             value_len: Option<usize>,
15911:             actions: String,
15912:             rect: Option<Rect>,
15913:             change: Option<Json>,
15914:             priority: usize,
15915:             ordinal: Option<(usize, usize)>,
15916:             line: String,
15917:             tail: Option<usize>,
15918:         }
15919: 
15920:         impl Row {
15921:             fn key(&self) -> (usize, i64, i64, &str, &str) {
15922:                 (
15923:                     self.region,
15924:                     self.rect.map_or(i64::MAX, |r| r.1),
15925:                     self.rect.map_or(i64::MAX, |r| r.0),
15926:                     &self.stable,
15927:                     &self.option,
15928:                 )
15929:             }
15930: 
15931:             fn location(&self) -> String {
15932:                 self.rect.map_or_else(
15933:                     || " absent".into(),
15934:                     |r| {
15935:                         let (x, y) = r.center();
15936:                         format!(" @({x},{y})")
15937:                     },
15938:                 )
15939:             }
15940: 
15941:             fn render(&mut self) {
15942:                 use std::fmt::Write as _;
15943:                 let mut line = format!("{}: ", self.option);
15944:                 let name = if self.name.is_empty() {
15945:                     "absent"
15946:                 } else {
15947:                     &self.name
15948:                 };
15949:                 write!(
15950:                     &mut line,
15951:                     "{} {}",
15952:                     self.role,
15953:                     encoded(&Json::from(name), false, false)
15954:                 )
15955:                 .unwrap();
15956:                 if let Some((k, n)) = self.ordinal {
15957:                     write!(&mut line, " [{k}-of-{n}]").unwrap();
15958:                     if let Some(scope) = &self.scope
15959:                         && !scope.is_empty()
15960:                     {
15961:                         write!(&mut line, " scope={scope}").unwrap();
15962:                     }
15963:                     if let Some(header) = &self.header
15964:                         && let Some(fields) = header.fields()
15965:                     {
15966:                         for (key, value) in fields {
15967:                             write!(
15968:                                 &mut line,
15969:                                 " {key}={}",
15970:                                 value
15971:                                     .text()
15972:                                     .map_or_else(|| encoded(value, false, false), str::to_owned)
15973:                             )
15974:                             .unwrap();
15975:                         }
15976:                     }
15977:                     for (i, flag) in self.flags.iter().enumerate() {
15978:                         if *flag == Some(true) && FLAGS[i] != "visible" {
15979:                             write!(&mut line, " [{}]", FLAGS[i]).unwrap();
15980:                         }
15981:                     }
15982:                     let wl = Json::Array(vec![
15983:                         self.role.clone().into(),
15984:                         self.canon.clone().into(),
15985:                         self.scope.clone().map_or(Json::Null, Json::from),
15986:                         self.header.clone().unwrap_or(Json::Null),
15987:                         k.into(),
15988:                     ]);
15989:                     let digest = frame::digest(encoded(&wl, false, true).as_bytes());
15990:                     write!(&mut line, " wl={}", &digest[..8]).unwrap();
15991:                 }
15992:                 write!(&mut line, " {}", self.actions).unwrap();
15993:                 line.push_str(&self.location());
15994:                 let head_len = line.len();
15995:                 if let Some(Rect(x, y, w, h)) = self.rect {
15996:                     write!(&mut line, " [bbox={x},{y},{w},{h}]").unwrap();
15997:                 }
15998:                 if let Some(change) = &self.change
15999:                     && change.fields().is_some_and(|fields| !fields.is_empty())
16000:                 {
16001:                     write!(&mut line, " {}", encoded(change, true, true)).unwrap();
16002:                 }
16003:                 self.tail = (head_len != line.len()).then_some(head_len);
16004:                 self.line = line;
16005:             }
16006:         }
16007: 
16008:         fn encoded(value: &Json, compact: bool, ascii: bool) -> String {
16009:             let mut bytes = Vec::new();
16010:             dump(value, &mut bytes, compact, ascii).expect("write to vector");
16011:             String::from_utf8(bytes).unwrap()
16012:         }
16013: 
16014:         fn rank(region: &str) -> usize {
16015:             match region {
16016:                 "composer" => 0,
16017:                 "answer:last" => 1,
16018:                 "main" => 2,
16019:                 "dialog" => 3,
16020:                 "menu" => 4,
16021:                 "toolbar" => 6,
16022:                 "nav" | "navigation" => 7,
16023:                 "sidebar" => 8,
16024:                 "footer" => 9,
16025:                 _ => 5,
16026:             }
16027:         }
16028: 
16029:         fn reject_blend(value: &Json) -> Result<()> {
16030:             match value {
16031:                 Json::Object(fields) => {
16032:                     require(
16033:                         !matches!(value.get("confidence"), Some(Json::Number(n)) if n.is_f64()),
16034:                         "blended_confidence_prohibited",
16035:                     )?;
16036:                     for (key, v) in fields {
16037:                         if !matches!(key.as_str(), "raw_ax" | "value") {
16038:                             reject_blend(v)?;
16039:                         }
16040:                     }
16041:                 }
16042:                 Json::Array(values) => {
16043:                     for value in values {
16044:                         reject_blend(value)?;
16045:                     }
16046:                 }
16047:                 _ => {}
16048:             }
16049:             Ok(())
16050:         }
16051: 
16052:         fn sort_object(mut value: Json) -> Json {
16053:             match &mut value {
16054:                 Json::Object(fields) => {
16055:                     fields.sort_by(|a, b| a.0.cmp(&b.0));
16056:                     for (_, v) in fields {
16057:                         *v = sort_object(std::mem::replace(v, Json::Null));
16058:                     }
16059:                 }
16060:                 Json::Array(values) => {
16061:                     for v in values {
16062:                         *v = sort_object(std::mem::replace(v, Json::Null));
16063:                     }
16064:                 }
16065:                 _ => {}
16066:             }
16067:             value
16068:         }
16069: 
16070:         fn no_float(value: &Json) -> bool {
16071:             match value {
16072:                 Json::Number(n) => !n.is_f64(),
16073:                 Json::Object(fields) => fields.iter().all(|(_, v)| no_float(v)),
16074:                 Json::Array(v) => v.iter().all(no_float),
16075:                 _ => true,
16076:             }
16077:         }
16078: 
16079:         fn richer_fields(source: &Json) -> Result<(Option<String>, Option<Json>, Option<Json>)> {
16080:             let scope = source
16081:                 .string("container_scope")
16082:                 .map(privacy::clean)
16083:                 .or_else(|| {
16084:                     source
16085:                         .get("container")
16086:                         .and_then(|v| v.get("ordinal"))
16087:                         .and_then(Json::i64)
16088:                         .map(|i| format!("container:{i}_actions"))
16089:                 });
16090:             let header = source
16091:                 .get("row_col_header")
16092:                 .filter(|v| **v != Json::Null)
16093:                 .map(|v| {
16094:                     let fields = v
16095:                         .fields()
16096:                         .ok_or_else(|| Fault::refuse("invalid_row_header"))?;
16097:                     Ok::<_, Fault>(sort_object(Json::Object(
16098:                         fields
16099:                             .iter()
16100:                             .filter(|(k, _)| {
16101:                                 matches!(k.as_str(), "row" | "col" | "row_key" | "header")
16102:                             })
16103:                             .map(|(key, value)| {
16104:                                 let value = if value.i64().is_some() {
16105:                                     value.clone()
16106:                                 } else {
16107:                                     privacy::clean(
16108:                                         value.text().unwrap_or(&encoded(value, false, false)),
16109:                                     )
16110:                                     .into()
16111:                                 };
16112:                                 (key.clone(), value)
16113:                             })
16114:                             .collect(),
16115:                     )))
16116:                 })
16117:                 .transpose()?;
16118:             let change = source
16119:                 .get("change_tag")
16120:                 .filter(|v| **v != Json::Null)
16121:                 .map(|v| {
16122:                     require(no_float(v), "invalid_change_tag")?;
16123:                     let fields = v
16124:                         .fields()
16125:                         .ok_or_else(|| Fault::refuse("invalid_change_tag"))?;
16126:                     Ok::<_, Fault>(sort_object(Json::Object(
16127:                         fields
16128:                             .iter()
16129:                             .filter(|(k, _)| {
16130:                                 matches!(k.as_str(), "cls" | "kind" | "mv" | "edge_ppm" | "novelty")
16131:                             })
16132:                             .map(|(k, v)| {
16133:                                 (
16134:                                     k.clone(),
16135:                                     v.text().map_or_else(
16136:                                         || privacy::project(v.clone()),
16137:                                         |s| privacy::clean(s).into(),
16138:                                     ),
16139:                                 )
16140:                             })
16141:                             .collect(),
16142:                     )))
16143:                 })
16144:                 .transpose()?;
16145:             Ok((scope, header, change))
16146:         }
16147: 
16148:         fn canonical_name(name: &str) -> String {
16149:             let mut canon = unicode::fold(name);
16150:             let label = "investigando";
16151:             let mut from = 0;
16152:             while let Some(relative) = canon[from..].find(label) {
16153:                 let i = from + relative;
16154:                 from = i + label.len();
16155:                 if canon[..i].chars().next_back().is_some_and(unicode::word) {
16156:                     continue;
16157:                 }
16158:                 let tail = &canon[from..];
16159:                 let number = tail.trim_start_matches(unicode::space);
16160:                 let end = number.find(|c| !unicode::digit(c)).unwrap_or(number.len());
16161:                 let Some(suffix) = number[end..]
16162:                     .trim_start_matches(unicode::space)
16163:                     .strip_prefix('s')
16164:                 else {
16165:                     continue;
16166:                 };
16167:                 if number.len() == tail.len()
16168:                     || end == 0
16169:                     || suffix.chars().next().is_some_and(unicode::word)
16170:                 {
16171:                     continue;
16172:                 }
16173:                 let stop = canon.len() - suffix.len();
16174:                 canon.replace_range(from..stop, " <n>");
16175:                 from += " <n>".len();
16176:             }
16177:             canon
16178:         }
16179: 
16180:         fn semantic_rows<'a>(
16181:             sources: impl IntoIterator<Item = (&'a Json, &'a Target)>,
16182:             stripped: bool,
16183:             goal_words: &HashSet<&str>,
16184:         ) -> Result<(Vec<Row>, usize, usize)> {
16185:             let mut rows = Vec::new();
16186:             let mut hidden = 0;
16187:             let mut blocked = 0;
16188:             for (index, (source, target)) in sources.into_iter().enumerate() {
16189:                 reject_blend(source)?;
16190:                 let name = if stripped {
16191:                     source.string("name").unwrap_or("").to_owned()
16192:                 } else {
16193:                     privacy::clean(&target.name)
16194:                 };
16195:                 let region = privacy::clean(
16196:                     source
16197:                         .string("region_landmark")
16198:                         .or_else(|| source.string("region"))
16199:                         .unwrap_or("main"),
16200:                 );
16201:                 let folded = unicode::fold(&name);
16202:                 if matches!(region.as_str(), "navigation" | "sidebar" | "nav")
16203:                     && !matches!(folded.as_str(), "nuevo" | "new" | "new thread" | "new chat")
16204:                 {
16205:                     hidden += 1;
16206:                     continue;
16207:                 }
16208:                 if BLOCKED
16209:                     .iter()
16210:                     .any(|label| unicode::whole_word(&folded, label))
16211:                 {
16212:                     blocked += 1;
16213:                     continue;
16214:                 }
16215:                 if !target.eligible()
16216:                     || privacy::project(target.id.as_str().into()).text() != Some(&target.id)
16217:                 {
16218:                     continue;
16219:                 }
16220:                 let mut flags = if stripped {
16221:                     lane_flags(source.get("states"))
16222:                 } else {
16223:                     target.flags
16224:                 };
16225:                 let role = source
16226:                     .string("role")
16227:                     .filter(|s| !s.is_empty())
16228:                     .unwrap_or("visual_unknown");
16229:                 let role = privacy::project(role.into()).text().unwrap().to_owned();
16230:                 let canon = canonical_name(&name);
16231:                 if canon.contains("investigando <n>") {
16232:                     flags[0] = Some(true);
16233:                 }
16234:                 let ordinal = source
16235:                     .get("ordinal")
16236:                     .map_or(Some(0), Json::u64)
16237:                     .ok_or_else(|| Fault::refuse("invalid_ordinal"))?;
16238:                 let original_id = source
16239:                     .string("stable_id")
16240:                     .filter(|s| !s.is_empty())
16241:                     .unwrap_or(&target.id);
16242:                 let stable = if original_id.len() == 16
16243:                     && original_id.bytes().all(|b| b.is_ascii_hexdigit())
16244:                 {
16245:                     original_id.to_owned()
16246:                 } else {
16247:                     frame::digest(format!("{role}\0{canon}\0{ordinal}").as_bytes())[..16].into()
16248:                 };
16249:                 let input = INPUTS.contains(&role.as_str());
16250:                 let mut actions = match source
16251:                     .get("action_kind")
16252:                     .and_then(Json::array)
16253:                     .filter(|a| !a.is_empty())
16254:                 {
16255:                     Some(a) => a
16256:                         .iter()
16257:                         .filter_map(Json::text)
16258:                         .filter(|k| ACTIONS.contains(k))
16259:                         .collect::<Vec<_>>(),
16260:                     None if input => vec!["type", "focus"],
16261:                     None => vec!["click"],
16262:                 };
16263:                 actions.sort_unstable();
16264:                 actions.dedup();
16265:                 let length = source
16266:                     .get("value_len")
16267:                     .filter(|v| **v != Json::Null)
16268:                     .map(|v| {
16269:                         v.u64()
16270:                             .and_then(|n| usize::try_from(n).ok())
16271:                             .ok_or_else(|| Fault::refuse("invalid_value_len"))
16272:                     })
16273:                     .transpose()?;
16274:                 let value_len = if input {
16275:                     length.or_else(|| {
16276:                         source.get("value").filter(|v| **v != Json::Null).map(|v| {
16277:                             v.text().map_or_else(
16278:                                 || encoded(v, false, false).encode_utf16().count(),
16279:                                 |s| s.encode_utf16().count(),
16280:                             )
16281:                         })
16282:                     })
16283:                 } else {
16284:                     None
16285:                 };
16286:                 let (scope, header, change) = richer_fields(source)?;
16287:                 let priority = if matches!(region.as_str(), "composer" | "answer:last")
16288:                     || unicode::words(&canon).any(|word| goal_words.contains(word))
16289:                 {
16290:                     0
16291:                 } else if region == "main" {
16292:                     1
16293:                 } else {
16294:                     2
16295:                 };
16296:                 rows.push(Row {
16297:                     option: privacy::clean(&target.id),
16298:                     stable,
16299:                     target: index,
16300:                     role,
16301:                     name,
16302:                     canon,
16303:                     region: rank(&region),
16304:                     scope,
16305:                     header,
16306:                     anchor: source.string("anchor_id").map(str::to_owned),
16307:                     flags,
16308:                     value_len,
16309:                     actions: actions.join("/"),
16310:                     rect: target.rect,
16311:                     change,
16312:                     priority,
16313:                     ordinal: None,
16314:                     line: String::new(),
16315:                     tail: None,
16316:                 });
16317:             }
16318:             rows.sort_by(|a, b| a.key().cmp(&b.key()));
16319:             for (index, row) in rows.iter_mut().enumerate() {
16320:                 row.option = format!("e{index}");
16321:             }
16322:             Ok((rows, hidden, blocked))
16323:         }
16324: 
16325:         fn root(parents: &mut [usize], mut i: usize) -> usize {
16326:             while parents[i] != i {
16327:                 parents[i] = parents[parents[i]];
16328:                 i = parents[i];
16329:             }
16330:             i
16331:         }
16332: 
16333:         fn prefix_collision(rows: &[Row], group: &[usize]) -> bool {
16334:             [48, 8].into_iter().any(|limit| {
16335:                 let mut seen = HashSet::new();
16336:                 group.iter().any(|i| {
16337:                     let head = head(&rows[*i]).as_bytes();
16338:                     !seen.insert(&head[..limit.min(head.len())])
16339:                 })
16340:             })
16341:         }
16342: 
16343:         fn head(row: &Row) -> &str {
16344:             row.line.split_once(": ").map_or("", |(_, head)| head)
16345:         }
16346: 
16347:         fn render_rows(rows: &mut [Row]) -> bool {
16348:             let mut parents: Vec<_> = (0..rows.len()).collect();
16349:             let mut labels = HashMap::new();
16350:             for (i, a) in rows.iter().enumerate().filter(|(_, a)| !a.canon.is_empty()) {
16351:                 if let Some(previous) = labels.insert((&a.role, &a.canon), i) {
16352:                     let p = root(&mut parents, i);
16353:                     parents[p] = root(&mut parents, previous);
16354:                 }
16355:                 for (j, b) in rows[..i]
16356:                     .iter()
16357:                     .enumerate()
16358:                     .filter(|(_, b)| !b.canon.is_empty())
16359:                 {
16360:                     let nested_anchor =
16361:                         a.anchor
16362:                             .as_ref()
16363:                             .zip(b.anchor.as_ref())
16364:                             .is_some_and(|(x, y)| {
16365:                                 x.strip_prefix(y).is_some_and(|s| s.starts_with('.'))
16366:                                     || y.strip_prefix(x).is_some_and(|s| s.starts_with('.'))
16367:                             });
16368:                     let nested_bounds = a.rect.zip(b.rect).is_some_and(|(x, y)| {
16369:                         let smaller = x.area().min(y.area());
16370:                         x.area().max(y.area()) >= 2 * smaller
16371:                             && x.intersection(y) * 1000 >= 850 * smaller
16372:                             && (a.canon.contains(&b.canon) || b.canon.contains(&a.canon))
16373:                     });
16374:                     if nested_anchor || nested_bounds {
16375:                         let p = root(&mut parents, i);
16376:                         parents[p] = root(&mut parents, j);
16377:                     }
16378:                 }
16379:             }
16380:             let mut groups = BTreeMap::<_, Vec<usize>>::new();
16381:             for i in 0..rows.len() {
16382:                 groups.entry(root(&mut parents, i)).or_default().push(i);
16383:             }
16384:             groups.retain(|_, group| {
16385:                 group.len() > 1 || {
16386:                     let row = &rows[group[0]];
16387:                     row.role == "gridcell"
16388:                         && !row.canon.is_empty()
16389:                         && row.canon.chars().all(unicode::digit)
16390:                 }
16391:             });
16392:             for group in groups.values_mut() {
16393:                 group.sort_by(|&a, &b| rows[a].key().cmp(&rows[b].key()));
16394:                 for (index, &i) in group.iter().enumerate() {
16395:                     rows[i].ordinal = Some((index + 1, group.len()));
16396:                 }
16397:             }
16398:             for row in rows.iter_mut() {
16399:                 row.render();
16400:             }
16401:             let mut unresolved = false;
16402:             for group in groups.values() {
16403:                 if prefix_collision(rows, group) {
16404:                     for &i in group {
16405:                         let row = &mut rows[i];
16406:                         let (k, n) = row.ordinal.unwrap();
16407:                         let ordinal = format!("[{k}-of-{n}] ");
16408:                         row.line.insert_str(row.option.len() + 2, &ordinal);
16409:                         if let Some(tail) = &mut row.tail {
16410:                             *tail += ordinal.len();
16411:                         }
16412:                     }
16413:                 }
16414:                 unresolved |= prefix_collision(rows, group);
16415:             }
16416:             unresolved
16417:         }
16418: 
16419:         fn line_cost(rows: &[Row]) -> usize {
16420:             rows.iter().map(|r| r.line.len()).sum::<usize>() + rows.len().saturating_sub(1)
16421:         }
16422: 
16423:         fn lane(row: &Row, target: &Target, source: &Json, choices: &[Choice]) -> Json {
16424:             let mut fields = vec![
16425:                 ("id".into(), target.id.clone().into()),
16426:                 ("role".into(), row.role.clone().into()),
16427:                 (
16428:                     "name".into(),
16429:                     if row.name.is_empty() {
16430:                         Json::Null
16431:                     } else {
16432:                         row.name.clone().into()
16433:                     },
16434:                 ),
16435:             ];
16436:             if let Some(rect) = row.rect {
16437:                 fields.push(("bbox".into(), rect.json()));
16438:             }
16439:             if let Some(length) = row.value_len {
16440:                 fields.push(("value_len".into(), length.into()));
16441:             }
16442:             let input_states = source.get("states");
16443:             if input_states.is_some()
16444:                 || (row.role == "combobox" && source.string("purpose") == Some("form-choice"))
16445:             {
16446:                 let mut states: Vec<(String, Json)> = input_states
16447:                     .and_then(Json::fields)
16448:                     .unwrap_or_default()
16449:                     .iter()
16450:                     .filter(|(k, _)| k != "choice_label")
16451:                     .cloned()
16452:                     .collect();
16453:                 if row.role == "combobox" && source.string("purpose") == Some("form-choice") {
16454:                     let label = choices
16455:                         .iter()
16456:                         .find(|c| c.element_id == target.id)
16457:                         .map_or("unverified", |c| &c.label);
16458:                     states.push(("choice_label".into(), label.into()));
16459:                 }
16460:                 fields.push(("states".into(), Json::Object(states)));
16461:             }
16462:             for key in ["actionable", "parent"] {
16463:                 if let Some(v) = source.get(key) {
16464:                     fields.push((key.into(), v.clone()));
16465:                 }
16466:             }
16467:             Json::Object(fields)
16468:         }
16469: 
16470:         pub(super) fn build(
16471:             observation: &Observation,
16472:             targets: &[Target],
16473:             choices: &[Choice],
16474:         ) -> Result<Inventory> {
16475:             let goal = unicode::fold(&privacy::clean(&observation.task));
16476:             let goal_words = unicode::words(&goal).collect::<HashSet<_>>();
16477:             let (mut rows, hidden, blocked) =
16478:                 semantic_rows(observation.targets.iter().zip(targets), false, &goal_words)?;
16479:             let eligible = rows.len();
16480:             let (unresolved, cost, downgraded) = render_and_fit(&mut rows);
16481:             let mut canonical: Vec<_> = rows.iter().collect();
16482:             canonical.sort_by(|a, b| a.key().cmp(&b.key()));
16483:             let mut selected: Vec<_> = rows.iter().take(MAX_SEB_TARGETS).collect();
16484:             selected.sort_by(|a, b| a.key().cmp(&b.key()));
16485:             if unresolved {
16486:                 selected.clear();
16487:             }
16488:             let mut seb: Vec<_> = selected
16489:                 .iter()
16490:                 .enumerate()
16491:                 .map(|(i, r)| (char::from(b'A' + i as u8).to_string(), head(r).into()))
16492:                 .collect();
16493:             seb.push((
16494:                 char::from(b'A' + selected.len() as u8).to_string(),
16495:                 ABSTAIN.into(),
16496:             ));
16497:             let canonical_targets = canonical
16498:                 .iter()
16499:                 .map(|r| {
16500:                     let target =
16501:                         Json::object([("element_id", targets[r.target].id.clone().into())]);
16502:                     (r.option.clone(), target)
16503:                 })
16504:                 .collect();
16505:             let options = canonical.iter().map(|r| r.line.clone().into()).collect();
16506:             let receipt = Json::object([
16507:                 ("total_nodes", targets.len().into()),
16508:                 ("eligible_nodes", eligible.into()),
16509:                 ("retained_options", rows.len().into()),
16510:                 ("omitted_count", (eligible - rows.len()).into()),
16511:                 ("marks_count", 0_usize.into()),
16512:                 ("unmatched_marks", 0_usize.into()),
16513:                 ("sidebar_hidden", hidden.into()),
16514:                 ("blocked_control_present", blocked.into()),
16515:                 ("tokenizer_id", "byte_bound_v1".into()),
16516:                 ("head_tokens", cost.into()),
16517:                 ("truncated", (rows.len() < eligible).into()),
16518:                 ("downgraded_count", downgraded.into()),
16519:                 ("collision_unresolved", unresolved.into()),
16520:                 ("seb_omitted_count", (rows.len() - selected.len()).into()),
16521:             ]);
16522:             let table = privacy::project(Json::object([
16523:                 ("schema", SCHEMA.into()),
16524:                 ("targets", Json::Object(canonical_targets)),
16525:                 ("options", Json::Array(options)),
16526:                 ("seb_options", Json::Object(seb)),
16527:                 ("inventory_receipt", receipt),
16528:                 ("image_worthy", false.into()),
16529:             ]));
16530:             let recency = rows
16531:                 .iter()
16532:                 .filter(|r| r.priority == 0)
16533:                 .take(MAX_RECENCY)
16534:                 .map(|r| r.line.clone().into())
16535:                 .collect();
16536: 
16537:             // Wender renders the stripped lane with its own order and row budget.
16538:             // Reuse the same table mechanics against its safe projected fields.
16539:             let retained_by_index: HashMap<_, _> =
16540:                 canonical.iter().map(|r| (r.target, r)).collect();
16541:             let mut lane_sources: Vec<_> = targets
16542:                 .iter()
16543:                 .enumerate()
16544:                 .filter_map(|(i, target)| {
16545:                     retained_by_index
16546:                         .get(&i)
16547:                         .map(|row| (lane(row, target, &observation.targets[i], choices), target))
16548:                 })
16549:                 .collect();
16550:             let (mut render_rows_lane, _, _) = semantic_rows(
16551:                 lane_sources
16552:                     .iter()
16553:                     .map(|(source, target)| (source, *target)),
16554:                 true,
16555:                 &goal_words,
16556:             )?;
16557:             render_and_fit(&mut render_rows_lane);
16558:             render_rows_lane.sort_by(|a, b| a.key().cmp(&b.key()));
16559:             let elements = render_rows_lane
16560:                 .iter()
16561:                 .map(|r| std::mem::replace(&mut lane_sources[r.target].0, Json::Null))
16562:                 .collect();
16563:             Ok(Inventory {
16564:                 elements,
16565:                 table,
16566:                 recency,
16567:             })
16568:         }
16569: 
16570:         fn render_and_fit(rows: &mut Vec<Row>) -> (bool, usize, usize) {
16571:             let unresolved = render_rows(rows);
16572:             rows.sort_by(|a, b| {
16573:                 a.priority
16574:                     .cmp(&b.priority)
16575:                     .then_with(|| a.key().cmp(&b.key()))
16576:             });
16577:             rows.truncate(MAX_ROWS);
16578:             let mut cost = line_cost(rows);
16579:             for row in rows.iter_mut().rev() {
16580:                 if cost <= MAX_BYTES {
16581:                     break;
16582:                 }
16583:                 if let Some(index) = row.tail {
16584:                     cost -= row.line.len() - index;
16585:                     row.line.truncate(index);
16586:                 }
16587:             }
16588:             while cost > MAX_BYTES {
16589:                 cost -= rows.pop().expect("positive row cost").line.len()
16590:                     + usize::from(!rows.is_empty());
16591:             }
16592:             let downgraded = rows
16593:                 .iter()
16594:                 .filter(|row| row.tail == Some(row.line.len()))
16595:                 .count();
16596:             (unresolved, cost, downgraded)
16597:         }
16598:     }
16599: 
```
