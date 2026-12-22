# src/action.rs, lines 894 to 1186, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/action.rs

```text
894:     pub fn write(&self, h: &History, create: bool) -> Result<()> {
895:         let _guard = self.transaction()?;
896:         let name = self.name(&h.run)?;
897:         require(h.entries.len() <= MAX_ENTRIES, "proposal_limit")?;
898:         let segment = h.segment()?;
899:         if let Some(intent) = h.entries.last().filter(|e| e.terminal.is_none()) {
900:             let id = spent_proposal(&h.run, &intent.proposal.proposal_id)?;
901:             require(!self.spent()?.contains(&self.dir, id)?, "proposal_retired")?;
902:         }
903:         if create {
904:             require(segment == 0, "journal_unavailable")?;
905:             self.reserve(1)?;
906:         } else {
907:             // A replacement may not silently mint a fresh, unreserved claim.
908:             statat(&self.dir, name.as_str(), AtFlags::SYMLINK_NOFOLLOW)
909:                 .map_err(|_| Fault::refuse("journal_unavailable"))?;
910:         }
911:         let bytes = sealed(h)?;
912:         let opened = segment > 0 && h.entries.len() == 1 && self.close_segment(h, segment)?;
913:         self.install(&name, &bytes, create)?;
914:         if let Some(old) = segment.checked_sub(CLOSED_SEGMENTS + 1).filter(|_| opened) {
915:             // Its identities are already spent, so a leftover is only disk space.
916:             let _ = unlinkat(
917:                 &self.dir,
918:                 history_name(&h.run, Some(old)).as_str(),
919:                 AtFlags::empty(),
920:             );
921:         }
922:         Ok(())
923:     }
924:     fn install(&self, name: &str, bytes: &[u8], create: bool) -> Result<()> {
925:         let mut stage = Stage::new(self, 0)?;
926:         let result = stage.install(name, bytes, create);
927:         stage.discard()?;
928:         result
929:     }
930:     /// Keep the full durable segment under its own name and spend its
931:     /// identities before `next` replaces it. A crash in between leaves the full
932:     /// segment live, and the same steps run again. False if `next` is already
933:     /// durable. The caller has sent nothing for the proposal that opens `next`,
934:     /// so a segment that cannot be closed is a refusal, never an uncertainty.
935:     fn close_segment(&self, next: &History, segment: u32) -> Result<bool> {
936:         let (_, bytes) = self
937:             .read_file(&history_name(&next.run, None))?
938:             .ok_or_else(|| Fault::refuse("journal_unavailable"))?;
939:         let full: History = unseal(&bytes)?;
940:         require(
941:             (&full.run, &full.host, &full.session) == (&next.run, &next.host, &next.session),
942:             "corrupt_journal",
943:         )?;
944:         if full.segment()? == segment {
945:             return Ok(false);
946:         }
947:         require(
948:             full.segment()?.checked_add(1) == Some(segment) && !full.entries.is_empty(),
949:             "corrupt_journal",
950:         )?;
951:         full.settled()?;
952:         let ids = full
953:             .entries
954:             .iter()
955:             .map(|e| spent_proposal(&full.run, &e.proposal.proposal_id))
956:             .collect::<Result<Vec<_>>>()?;
957:         // Two entries: the closed segment and, the first time, the spent file.
958:         self.reserve(2)
959:             .and_then(|()| self.install(&history_name(&full.run, Some(segment - 1)), &bytes, false))
960:             .and_then(|()| self.spent()?.record(self, &ids))
961:             .map_err(|cause| Fault {
962:                 rc: 2,
963:                 code: "proposal_limit".into(),
964:                 detail: if cause.rc == 2 {
965:                     cause.code
966:                 } else {
967:                     cause.detail
968:                 },
969:             })?;
970:         Ok(true)
971:     }
972: }
973: 
974: fn read_private(dir: &File, name: &str, limit: usize) -> Result<Option<(File, Vec<u8>)>> {
975:     let file = match openat(
976:         dir,
977:         name,
978:         OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
979:         FileMode::empty(),
980:     ) {
981:         Ok(fd) => File::from(fd),
982:         Err(rustix::io::Errno::NOENT) => return Ok(None),
983:         Err(_) => return Err(Fault::refuse("journal_unavailable")),
984:     };
985:     let m = file.metadata()?;
986:     require(
987:         m.is_file()
988:             && m.uid() == rustix::process::getuid().as_raw()
989:             && m.mode() & 0o777 == 0o600
990:             && m.nlink() == 1
991:             && m.len() <= limit as u64,
992:         "invalid_journal",
993:     )?;
994:     let mut bytes = Vec::with_capacity(m.len() as usize);
995:     (&file).take(limit as u64 + 1).read_to_end(&mut bytes)?;
996:     require(bytes.len() as u64 == m.len(), "corrupt_journal")?;
997:     dir.sync_all()?;
998:     Ok(Some((file, bytes)))
999: }
1000: 
1001: fn unseal<T: serde::de::DeserializeOwned + Serialize>(bytes: &[u8]) -> Result<T> {
1002:     let (sha, value): (String, T) = serde_json::from_slice(bytes)?;
1003:     require(
1004:         sha == digest(&serde_json::to_vec(&value)?),
1005:         "corrupt_journal",
1006:     )?;
1007:     Ok(value)
1008: }
1009: 
1010: fn sealed(value: &impl Serialize) -> Result<Vec<u8>> {
1011:     let bytes = serde_json::to_vec(&(digest(&serde_json::to_vec(value)?), value))?;
1012:     require(bytes.len() <= MAX_JOURNAL_BYTES, "journal_capacity")?;
1013:     Ok(bytes)
1014: }
1015: 
1016: /// A private inode prepared before publication. A run keeps a second one
1017: /// reserved so even the last terminal can be written at the directory quota.
1018: struct Stage<'a> {
1019:     ledger: &'a Ledger,
1020:     name: String,
1021:     file: File,
1022:     temporary: bool,
1023: }
1024: 
1025: impl<'a> Stage<'a> {
1026:     fn new(ledger: &'a Ledger, reserve: usize) -> Result<Self> {
1027:         Self::at(ledger, format!(".stage-{}", token()?), reserve)
1028:     }
1029:     fn at(ledger: &'a Ledger, name: String, reserve: usize) -> Result<Self> {
1030:         let file = File::from(openat(
1031:             &ledger.dir,
1032:             name.as_str(),
1033:             OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW,
1034:             FileMode::RUSR | FileMode::WUSR,
1035:         )?);
1036:         let stage = Self {
1037:             ledger,
1038:             name,
1039:             file,
1040:             temporary: true,
1041:         };
1042:         if reserve > 0 {
1043:             fallocate(&stage.file, FallocateFlags::KEEP_SIZE, 0, reserve as u64)?;
1044:         }
1045:         Ok(stage)
1046:     }
1047:     fn check_inode(&self) -> Result<()> {
1048:         let named = statat(
1049:             &self.ledger.dir,
1050:             self.name.as_str(),
1051:             AtFlags::SYMLINK_NOFOLLOW,
1052:         )?;
1053:         let pinned = self.file.metadata()?;
1054:         require(
1055:             (named.st_dev, named.st_ino) == (pinned.dev(), pinned.ino())
1056:                 && pinned.nlink() == 1
1057:                 && pinned.mode() & 0o777 == 0o600
1058:                 && pinned.uid() == rustix::process::getuid().as_raw(),
1059:             "invalid_journal",
1060:         )
1061:     }
1062:     fn discard(&mut self) -> Result<()> {
1063:         if self.temporary {
1064:             self.temporary = false;
1065:             self.check_inode().map_err(Fault::cleanup)?;
1066:             unlinkat(&self.ledger.dir, self.name.as_str(), AtFlags::empty())
1067:                 .map_err(Fault::cleanup)?;
1068:         }
1069:         Ok(())
1070:     }
1071:     fn prepare(&self, bytes: &[u8]) -> Result<()> {
1072:         self.file.write_all_at(bytes, 0)?;
1073:         if self.file.metadata()?.len() > bytes.len() as u64 {
1074:             self.file.set_len(bytes.len() as u64)?;
1075:         }
1076:         self.ledger.sync(&self.file)?;
1077:         self.check_inode()
1078:     }
1079:     fn install(&mut self, name: &str, bytes: &[u8], create: bool) -> Result<()> {
1080:         self.prepare(bytes)?;
1081:         let dir = &self.ledger.dir;
1082:         if create {
1083:             renameat_with(dir, self.name.as_str(), dir, name, RenameFlags::NOREPLACE).map_err(
1084:                 |e| match e {
1085:                     rustix::io::Errno::EXIST => Fault::refuse("run_exists"),
1086:                     _ => Fault::runtime(e),
1087:                 },
1088:             )?;
1089:         } else {
1090:             renameat(dir, self.name.as_str(), dir, name)?;
1091:         }
1092:         self.temporary = false;
1093:         self.name = name.into();
1094:         self.ledger.sync(dir)
1095:     }
1096: }
1097: 
1098: impl Drop for Stage<'_> {
1099:     fn drop(&mut self) {
1100:         let _ = self.discard();
1101:     }
1102: }
1103: #[cfg(test)]
1104: mod tests {
1105:     use super::*;
1106: 
1107:     pub(super) fn proposal(kind: &str, fields: Value, expectation: Value) -> Proposal {
1108:         let mut action = json!({"kind":kind,"x":null,"y":null,"keysym":null,"text":null,"ms":null,"element_id":null,"mark_id":null});
1109:         for (k, v) in fields.as_object().unwrap() {
1110:             action[k] = v.clone();
1111:         }
1112:         let body = json!({"run":"run-1","proposal_id":"step-1","host":"h","session":"s","frame":"f","target":"f",
1113:             "decision":{"schema":"cu.action/v1","observation":"o","action":action,"expectation":expectation,
1114:                 "confidence":0.5,"need_reasoning":null}});
1115:         *Proposal::decode(&body.to_string()).unwrap()
1116:     }
1117: 
1118:     #[test]
1119:     fn normalize_explicit_raster_requires_a_closed_action_and_region() {
1120:         let changed = json!({"kind":"changed_region","region":{"x":0,"y":0,"w":8,"h":8}});
1121:         for (kind, fields) in [
1122:             ("click_at", json!({"x":3,"y":4})),
1123:             ("type_visible", json!({"text":"Hi\n"})),
1124:             ("key_visible", json!({"keysym":"BackSpace"})),
1125:         ] {
1126:             let mut p = proposal(kind, fields, changed.clone());
1127:             assert!(p.clone().normalize().is_err());
1128:             let digest = p.normalize_visual().unwrap();
1129:             assert_eq!(p.decision.action.kind, kind);
1130:             assert_eq!(p.normalize_visual().unwrap(), digest);
1131:             assert!(p.check_extent(4, 8).is_err());
1132:         }
1133:         for (kind, fields, expectation) in [
1134:             ("click_at", json!({"x":3}), changed.clone()),
1135:             (
1136:                 "click_at",
1137:                 json!({"x":3,"y":4,"element_id":"click-another-0"}),
1138:                 changed.clone(),
1139:             ),
1140:             (
1141:                 "type_visible",
1142:                 json!({"text":"Hi","x":0,"y":1}),
1143:                 changed.clone(),
1144:             ),
1145:             ("key_visible", json!({"keysym":"ctrl+ctrl+f4"}), changed),
1146:             (
1147:                 "type_visible",
1148:                 json!({"text":"Hi"}),
1149:                 json!({"kind":"changed_region","region":null}),
1150:             ),
1151:             (
1152:                 "key_visible",
1153:                 json!({"keysym":"tab"}),
1154:                 json!({"kind":"none","region":{"x":0,"y":0,"w":1,"h":1}}),
1155:             ),
1156:             (
1157:                 "click_at",
1158:                 json!({"x":3,"y":4}),
1159:                 json!({"kind":"changed_region","region":{"x":0,"y":0,"w":0,"h":8}}),
1160:             ),
1161:         ] {
1162:             assert!(
1163:                 proposal(kind, fields, expectation)
1164:                     .normalize_visual()
1165:                     .is_err(),
1166:                 "{kind}"
1167:             );
1168:         }
1169:     }
1170: 
1171:     #[test]
1172:     fn issue_32_semantic_enter_uses_return_keysym() {
1173:         for (key, expected) in [
1174:             ("Enter", &[0xff0d][..]),
1175:             ("Ctrl+Enter", &[0xffe3, 0xff0d][..]),
1176:         ] {
1177:             let mut p = proposal(
1178:                 "key",
1179:                 json!({"keysym":key}),
1180:                 json!({"kind":"state_change","region":null}),
1181:             );
1182:             p.normalize_visual().unwrap();
1183:             assert_eq!(p.decision.action.chord().unwrap(), expected, "{key}");
1184:         }
1185:     }
1186: }
```
