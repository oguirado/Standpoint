# src/authority.rs, lines 6695 to 7365, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
6695:     fn profile_open(&mut self, q: crate::profile::Open) -> Result<Output> {
6696:         require(!q.proof_page, "invalid_arguments")?;
6697:         let mut p =
6698:             crate::profile::select(&q.app, q.profile_id.as_deref(), q.user_data_dir.as_deref())?;
6699:         require(q.viewer == "none", "viewer_unavailable")?;
6700:         let cdp = q.route == "cdp";
6701:         require(cdp || q.route == "observe", "route_unavailable")?;
6702:         if cdp {
6703:             p.portable()?;
6704:         }
6705:         let mut view = ProfileView::default();
6706:         let n = x11::display_number(&q.display)?;
6707:         self.require_display_available(n)?;
6708:         let private = self
6709:             .live
6710:             .values()
6711:             .any(|entry| entry.display == n && entry.private_display);
6712:         let desktop = match (q.placement.as_deref(), q.mode.as_str()) {
6713:             (Some("desktop"), _) if !private => true,
6714:             (Some("private"), _) | (None, "launch") => false,
6715:             _ => return Err(Fault::refuse("placement_unavailable")),
6716:         };
6717:         require(self.live.len() < 8, "session_limit")?;
6718:         let id = token()?;
6719:         let (x, w, mut info, owned) = match q.mode.as_str() {
6720:             "attach" => {
6721:                 require(desktop || private, "placement_unavailable")?;
6722:                 let (Some(a), Some(xid), Some(pid), Some(start)) =
6723:                     (&q.xauthority, q.xid, q.pid, q.start_time)
6724:                 else {
6725:                     return Err(Fault::refuse("missing_witness"));
6726:                 };
6727:                 let (x, w) = environment::attach(n, a, xid, pid, start)?;
6728:                 self.admit_attachment(n, &w, false, false)?;
6729:                 watch(&x, xid)?;
6730:                 let mut known = false;
6731:                 for entry in self.live.values().filter(|e| {
6732:                     e.owned && (e.display, e.xid, e.pid, e.start_time) == (n, xid, pid, start)
6733:                 }) {
6734:                     let mut b = entry.binding.try_lock().map_err(try_lock_fault)?;
6735:                     if let Some(candidate) = &b.profile {
6736:                         candidate.recheck()?;
6737:                         require(candidate.same_profile(&p), "window_profile_unproved")?;
6738:                         p = candidate.clone();
6739:                         b.refresh()?;
6740:                         if cdp {
6741:                             view.reader = b.view.reader.clone();
6742:                         }
6743:                         known = true;
6744:                         break;
6745:                     }
6746:                 }
6747:                 let mut info = json!({"display":q.display});
6748:                 if !known {
6749:                     let clients = environment::profile_clients(&x, pid, start)?;
6750:                     require(clients.len() <= 1, "ambiguous_window")?;
6751:                     require(clients.first() == Some(&w), "window_profile_unproved")?;
6752:                     let seal = p.native_seal(&w)?;
6753:                     require_child_room(Duration::from_secs(2))?;
6754:                     let mut port = ProfilePort::connect(&p, &w).map_err(|e| {
6755:                         if !cdp
6756:                             && matches!(
6757:                                 e.code.as_str(),
6758:                                 "missing_endpoint" | "chrome_debugging_policy"
6759:                             )
6760:                         {
6761:                             Fault::refuse("window_profile_unproved")
6762:                         } else {
6763:                             e
6764:                         }
6765:                     })?;
6766:                     require_child_room(Duration::from_secs(2))?;
6767:                     let proof = port.read(&p, &x, &w)?;
6768:                     if cdp {
6769:                         info["cdp"] = proof;
6770:                         view = ProfileView::own(port);
6771:                     }
6772:                     p.seal(seal);
6773:                 } else if cdp {
6774:                     info["cdp"] = view.read(&p, &x, &w)?;
6775:                 }
6776:                 p.confirm(&x, &w, !known || cdp)?;
6777:                 authority_live()?;
6778:                 (x, w, info, None)
6779:             }
6780:             "launch" => {
6781:                 require(
6782:                     q.xid.is_none()
6783:                         && q.pid.is_none()
6784:                         && q.start_time.is_none()
6785:                         && desktop == q.xauthority.is_some(),
6786:                     "invalid_launch",
6787:                 )?;
6788:                 require(!private, "display_occupied")?;
6789:                 self.admit_owned()?;
6790:                 let lease = if desktop {
6791:                     Some(p.lease()?)
6792:                 } else {
6793:                     p.clone_allowed(&self.work)?;
6794:                     None
6795:                 };
6796:                 p.prepare()?;
6797:                 let mut owned = Owned::new(&self.work, n)?;
6798:                 let mut port = None;
6799:                 let outcome = match owned.open_profile(
6800:                     &mut p,
6801:                     lease,
6802:                     q.xauthority.as_deref(),
6803:                     cdp,
6804:                     &mut port,
6805:                     None,
6806:                 ) {
6807:                     Err(e) => {
6808:                         drop(port.take());
6809:                         let e = open_fault(e);
6810:                         let _cleanup = open_cleanup_scope();
6811:                         Err((e, owned.rollback(), "browser_launch"))
6812:                     }
6813:                     Ok((x, w, mut info)) => {
6814:                         let check = (|| {
6815:                             watch(&x, w.xid)?;
6816:                             if let Some(port) = port {
6817:                                 view = ProfileView::own(port);
6818:                                 info["cdp"] = view.read(&p, &x, &w)?;
6819:                             }
6820:                             p.confirm(&x, &w, cdp)?;
6821:                             authority_live()
6822:                         })();
6823:                         match check {
6824:                             Ok(()) => Ok((x, w, info)),
6825:                             Err(e) => {
6826:                                 let e = open_fault(e);
6827:                                 let view_owner = view.owner.take();
6828:                                 let cleanup =
6829:                                     cleanup_failed_open_with(&mut owned, &x, &w, &e, || {
6830:                                         drop(view_owner);
6831:                                     });
6832:                                 Err((e, cleanup, "cdp_attach"))
6833:                             }
6834:                         }
6835:                     }
6836:                 };
6837:                 match outcome {
6838:                     Ok((x, w, info)) => (x, w, info, Some(owned)),
6839:                     Err((mut e, Ok(_), stage)) => {
6840:                         if e.code == "deadline" {
6841:                             e.detail = json!({
6842:                                 "stage": stage,
6843:                                 "reason": e.code,
6844:                                 "exit_status": null,
6845:                                 "rollback_proved": true,
6846:                             })
6847:                             .to_string();
6848:                         }
6849:                         return Err(e);
6850:                     }
6851:                     Err((e, Err(clean), _)) => {
6852:                         self.keep_custody(id, owned, true, None);
6853:                         return Err(Fault::cleanup(format!("{e}; {clean}")));
6854:                     }
6855:                 }
6856:             }
6857:             _ => return Err(Fault::refuse("invalid_mode")),
6858:         };
6859:         info["profile_id"] = json!(p.id);
6860:         info["placement"] = json!(if desktop { "desktop" } else { "private" });
6861:         info["viewer"] = json!(q.viewer);
6862:         info["route"] = json!(q.route);
6863:         let mut binding = Binding::new(x, w, owned);
6864:         binding.profile = Some(p);
6865:         binding.view = view;
6866:         Ok(self.publish(n, binding, info, id))
6867:     }
6868:     fn open_owned_browser(&mut self, q: OwnedBrowserOpen) -> Result<Output> {
6869:         require(crate::action::valid_id(&q.run), "invalid_run")?;
6870:         require(q.browser_family == "chrome", "unsupported_browser_family")?;
6871:         let local = q.initial_url.starts_with("file:");
6872:         if local {
6873:             require(q.profile_mode == "fresh", "unsupported_browser_url")?;
6874:         } else {
6875:             crate::cdp::browser_url(&q.initial_url)?;
6876:         }
6877:         require(
6878:             crate::profile::browser_identity("google-chrome")? == q.executable_identity,
6879:             "executable_replaced",
6880:         )?;
6881:         let caps: HashSet<_> = q
6882:             .requested_capabilities
6883:             .iter()
6884:             .map(String::as_str)
6885:             .collect();
6886:         require(
6887:             caps.len() == q.requested_capabilities.len()
6888:                 && caps.contains("observe")
6889:                 && caps
6890:                     .iter()
6891:                     .all(|cap| matches!(*cap, "observe" | "click" | "type" | "key")),
6892:             "unsupported_capability",
6893:         )?;
6894:         let Placement::New { display, screen } = &q.placement else {
6895:             return Err(Fault::refuse("placement_unavailable"));
6896:         };
6897:         let n = x11::display_number(display)?;
6898:         let screen = environment::screen(screen)?;
6899:         require(n > 0, "invalid_display")?;
6900:         self.require_display_available(n)?;
6901:         require(
6902:             !self.live.values().any(|e| e.display == n),
6903:             "display_occupied",
6904:         )?;
6905:         let (mode, id, root, label) = (
6906:             q.profile_mode.as_str(),
6907:             q.source_profile_identity.as_deref(),
6908:             q.user_data_dir.as_deref(),
6909:             q.profile_label.as_deref(),
6910:         );
6911:         let mut persistent = None;
6912:         let (source, seeded) = match (mode, id, root, label) {
6913:             ("fresh", None, None, None) => Ok((None, false)),
6914:             // The path names the profile in Standpoint's own store. Any other one is refused.
6915:             ("persistent", None, Some(path), None) if q.secrets_bus.is_none() => {
6916:                 crate::profile::Persistent::open(path, &self.work).map(|profile| {
6917:                     persistent = Some(profile);
6918:                     (None, false)
6919:                 })
6920:             }
6921:             // The handle names a profile seeded at an explicit root, which is not one of the
6922:             // account's own: its clone is never given the account's keyring.
6923:             ("private_clone", Some(handle), None, None) => {
6924:                 crate::profile::Candidate::owned_source(handle, &self.work)
6925:                     .map(|source| (Some(source), true))
6926:             }
6927:             // A named root clones the profile its label selects, or the one an identity selects.
6928:             ("private_clone", _, Some(root), label) if id.is_some() || label.is_some() => {
6929:                 crate::profile::Candidate::owned_profile(id, root, label, &self.work)
6930:                     .map(|source| (Some(source), false))
6931:             }
6932:             _ => Err(Fault::refuse("invalid_arguments")),
6933:         }
6934:         .map_err(|e| environment::browser_open_stage(e, "profile_source", None))?;
6935:         self.admit_owned()?;
6936:         require(self.live.len() < 8, "session_limit")?;
6937:         let local_document = local
6938:             .then(|| crate::cdp::LocalDocument::open(&q.initial_url))
6939:             .transpose()?;
6940:         let initial_url = if local { "about:blank" } else { &q.initial_url };
6941:         let id = token()?;
6942:         let mut owned = Owned::new(&self.work, n)?;
6943:         let mut port = None;
6944:         let profile_name = persistent.as_ref().map(|profile| profile.name.clone());
6945:         let outcome = match timed("launch", || {
6946:             if let Some(profile) = persistent {
6947:                 return owned
6948:                     .open_persistent_browser(
6949:                         profile,
6950:                         initial_url,
6951:                         &screen,
6952:                         &q.executable_identity,
6953:                         &mut port,
6954:                     )
6955:                     .map(|(x, w, profile, info)| (x, w, profile, info, None));
6956:             }
6957:             owned.open_owned_browser(
6958:                 source,
6959:                 initial_url,
6960:                 &screen,
6961:                 &q.executable_identity,
6962:                 &mut port,
6963:                 q.secrets_access.unwrap_or(true),
6964:                 // The session bus a caller named is not passed on for a seeded profile.
6965:                 q.secrets_bus.filter(|_| !seeded),
6966:                 seeded,
6967:             )
6968:         })
6969:         .map_err(open_fault)
6970:         {
6971:             Err(e) => {
6972:                 drop(port.take());
6973:                 let _cleanup = open_cleanup_scope();
6974:                 Err((e, owned.rollback()))
6975:             }
6976:             Ok((x, w, profile, mut info, mut clone)) => {
6977:                 let check = (|| {
6978:                     watch(&x, w.xid)?;
6979:                     require_child_room(crate::cdp::OWNED_READY_ROOM)?;
6980:                     x.set_input_focus(InputFocus::PARENT, w.xid, x11rb::CURRENT_TIME)?
6981:                         .check()?;
6982:                     let mut port = port.ok_or_else(|| Fault::runtime("missing CDP pipe"))?;
6983:                     timed("cdp", || {
6984:                         port.owned_ready(&profile, &x, &w, initial_url)?;
6985:                         if let Some(document) = local_document {
6986:                             port.open_local_document((&profile, &x, &w), document)?;
6987:                         }
6988:                         Ok::<_, Fault>(())
6989:                     })?;
6990:                     authority_live()?;
6991:                     info["cdp"] = json!({"status":"verified"});
6992:                     info["profile_id"] = json!(profile.id);
6993:                     info["profile_mode"] = json!(q.profile_mode);
6994:                     if let Some(name) = &profile_name {
6995:                         info["profile_name"] = json!(name);
6996:                     }
6997:                     // The caller receives the copy's receipt.
6998:                     if let Some(copy) = &mut clone {
6999:                         owned.confirm_clone_argv();
7000:                         if let Some(sample) = owned.sample_source_access() {
7001:                             for (key, value) in sample.as_object().unwrap() {
7002:                                 copy["source_access"][key] = value.clone();
7003:                             }
7004:                         }
7005:                         info["clone"] = copy.clone();
7006:                     }
7007:                     info["secrets"] = owned.secrets_receipt();
7008:                     #[cfg(test)]
7009:                     if let Some(ready) = AUDISS39_BROWSER_READY.take() {
7010:                         ready();
7011:                     }
7012:                     if open_deadline().is_some() {
7013:                         authority_live()?;
7014:                     }
7015:                     Ok(port)
7016:                 })()
7017:                 .map_err(open_fault);
7018:                 match check {
7019:                     Ok(port) => Ok((
7020:                         x,
7021:                         w,
7022:                         info,
7023:                         OwnedBrowser {
7024:                             profile,
7025:                             port,
7026:                             publication: None,
7027:                             _clone_receipt: clone,
7028:                             click: caps.contains("click"),
7029:                             type_text: caps.contains("type"),
7030:                             key: caps.contains("key"),
7031:                             identity: id.clone(),
7032:                             serial: 0,
7033:                             current_document: None,
7034:                         },
7035:                     )),
7036:                     Err(e) => {
7037:                         let cleanup = cleanup_failed_open(&mut owned, &x, &w, &e);
7038:                         Err((
7039:                             environment::browser_open_stage(e, "cdp_attach", None),
7040:                             cleanup,
7041:                         ))
7042:                     }
7043:                 }
7044:             }
7045:         };
7046:         let (x, w, info, browser) = match outcome {
7047:             Ok(opened) => opened,
7048:             Err((mut e, Ok(_))) => {
7049:                 if let Ok(mut attempt) = serde_json::from_str::<Value>(&e.detail)
7050:                     && attempt.is_object()
7051:                 {
7052:                     attempt["rollback_proved"] = json!(true);
7053:                     e.detail = attempt.to_string();
7054:                 }
7055:                 return Err(e);
7056:             }
7057:             Err((e, Err(clean))) => {
7058:                 self.keep_custody(id, owned, true, None);
7059:                 let mut fault = Fault::cleanup(format!("{e}; {clean}"));
7060:                 if let Ok(mut attempt) = serde_json::from_str::<Value>(&e.detail)
7061:                     && attempt.is_object()
7062:                 {
7063:                     attempt["cleanup_reason"] = json!(clean.code);
7064:                     fault.detail = attempt.to_string();
7065:                 }
7066:                 return Err(fault);
7067:             }
7068:         };
7069:         let mut binding = Binding::new(x, w, Some(owned));
7070:         binding.owned_browser = Some(browser);
7071:         binding.visual = Some(Visual {
7072:             run: q.run,
7073:             publication: None,
7074:         });
7075:         Ok(self.publish(n, binding, info, id))
7076:     }
7077: 
7078:     fn open_program(&mut self, q: ProgramOpen) -> Result<Output> {
7079:         let _scope = AuthorityDeadline::admit(Kind::Ordinary).enter();
7080:         require(crate::action::valid_id(&q.run), "invalid_run")?;
7081:         require(
7082:             q.executable_identity.is_none()
7083:                 || (matches!(&q.placement, Placement::New { .. }) && q.seeds.is_none()),
7084:             "invalid_arguments",
7085:         )?;
7086:         let n = x11::display_number(q.display())?;
7087:         self.require_display_available(n)?;
7088:         let seat = match &q.placement {
7089:             Placement::New { screen, .. } => {
7090:                 require(
7091:                     !self.live.values().any(|e| e.display == n),
7092:                     "display_occupied",
7093:                 )?;
7094:                 environment::Seat::New(environment::screen(screen)?)
7095:             }
7096:             Placement::Join {
7097:                 host,
7098:                 session,
7099:                 screen,
7100:                 ..
7101:             } => {
7102:                 require(host == &self.incarnation, "foreign_host")?;
7103:                 let b = self
7104:                     .live
7105:                     .get(session)
7106:                     .filter(|e| e.display == n && e.owned)
7107:                     .ok_or_else(|| Fault::refuse("not_program"))?
7108:                     .binding
7109:                     .try_lock()
7110:                     .map_err(try_lock_fault)?;
7111:                 let p = b
7112:                     .program
7113:                     .as_ref()
7114:                     .ok_or_else(|| Fault::refuse("not_program"))?;
7115:                 environment::Seat::Join(p.display.clone(), screen.as_deref())
7116:             }
7117:         };
7118:         self.admit_owned()?;
7119:         let id = token()?;
7120:         let mut owned = Owned::new(&self.work, n)?;
7121:         let opened = timed("launch", || {
7122:             let mut enrolled = None;
7123:             let mut enroll =
7124:                 |seat: &environment::OpeningSeat<'_>,
7125:                  ready: &mut dyn FnMut() -> Result<environment::Opening>| {
7126:                     let (opening, program, dead) = enroll_opening(seat, ready)?;
7127:                     enrolled = Some((program, dead));
7128:                     Ok(opening)
7129:                 };
7130:             owned
7131:                 .open_program_enrolled(
7132:                     seat,
7133:                     &q.launch,
7134:                     q.seeds.as_ref(),
7135:                     q.executable_identity.as_ref(),
7136:                     &mut enroll,
7137:                 )
7138:                 .and_then(|opened| {
7139:                     let (x, main, _, group, info) = &opened;
7140:                     let mut dead = WatchedWindows::default();
7141:                     let program = if let Some((program, watched)) = enrolled {
7142:                         require(
7143:                             program.process_root.is_some_and(|(pid, birth)| {
7144:                                 info["app"]["pid"] == pid && info["app"]["start_time"] == birth
7145:                             }),
7146:                             "stale_process",
7147:                         )?;
7148:                         dead = watched;
7149:                         program
7150:                     } else {
7151:                         watch(x, main.xid)?;
7152:                         let d = deadline_display_lock(&opened.2)?;
7153:                         Program {
7154:                             display: opened.2.clone(),
7155:                             group: *group,
7156:                             process_root: None,
7157:                             main: main.clone(),
7158:                             focus: (d.revision, d.focus),
7159:                             path: vec![],
7160:                         }
7161:                     };
7162:                     let (x, w, _, _, info) = opened;
7163:                     authority_live()?;
7164:                     Ok((x, w, program, dead, info))
7165:                 })
7166:         })
7167:         .map_err(open_fault);
7168:         let (x, w, program, dead, mut info) = match opened {
7169:             Ok(opened) => opened,
7170:             Err(e) => {
7171:                 let _cleanup = open_cleanup_scope();
7172:                 return match owned.rollback() {
7173:                     Ok(_) => Err(e),
7174:                     Err(clean) => {
7175:                         self.keep_custody(id, owned, true, None);
7176:                         Err(Fault::cleanup(format!("{e}; {clean}")))
7177:                     }
7178:                 };
7179:             }
7180:         };
7181:         let program_edit = q.executable_identity.is_some().then(|| {
7182:             let access = owned.take_program_access();
7183:             let raster_access = access
7184:                 .as_ref()
7185:                 .and_then(|service| raster_ax::Access::new(service).ok());
7186:             let reader = access.map_or_else(
7187:                 || {
7188:                     Err(Fault::refuse(
7189:                         info["accessibility"]["reason"]
7190:                             .as_str()
7191:                             .unwrap_or("ax_bridge_unavailable"),
7192:                     ))
7193:                 },
7194:                 ProgramReader::new,
7195:             );
7196:             let edit = ProgramEdit {
7197:                 reader,
7198:                 startup_read: true,
7199:                 raster_access,
7200:                 publication: None,
7201:                 history: None,
7202:                 last_insert: None,
7203:             };
7204:             edit.opening().project(&mut info);
7205:             edit
7206:         });
7207:         let mut b = Binding::new(x, w, Some(owned));
7208:         b.dead = dead;
7209:         b.program_edit = program_edit;
7210:         b.program = Some(program);
7211:         b.visual = Some(Visual {
7212:             run: q.run.clone(),
7213:             publication: None,
7214:         });
7215:         let mut out = self.publish(n, b, info, id.clone());
7216:         out.0["instance"] = json!(id);
7217:         if let Err(e) = authority_live().and_then(|()| self.start_run(&q.run, &id)) {
7218:             self.close(&id, true, None).map_err(Fault::cleanup)?;
7219:             return Err(e);
7220:         }
7221:         Ok(out)
7222:     }
7223:     fn admit_attachment(
7224:         &self,
7225:         display: u16,
7226:         w: &Witness,
7227:         provider: bool,
7228:         receiver: bool,
7229:     ) -> Result<()> {
7230:         let process = self
7231:             .live
7232:             .values()
7233:             .filter(|e| (e.pid, e.start_time) == (w.pid, w.start_time));
7234:         for e in process.clone() {
7235:             let same_surface = (e.display, e.xid) == (display, w.xid);
7236:             require(
7237:                 !((same_surface && (provider || e.provider)) || (e.owned && receiver)),
7238:                 "target_already_bound",
7239:             )?;
7240:         }
7241:         // Every window of an owned program, dialogs included, belongs to its instance.
7242:         require(
7243:             !receiver
7244:                 || !self
7245:                     .live
7246:                     .values()
7247:                     .any(|e| e.group.is_some_and(|g| environment::member(w.pid, g))),
7248:             "target_already_bound",
7249:         )?;
7250:         if receiver {
7251:             for e in process {
7252:                 e.binding.try_lock().map_err(try_lock_fault)?.holder.ai()?;
7253:             }
7254:         }
7255:         Ok(())
7256:     }
7257:     fn attach(
7258:         &mut self,
7259:         surface: Surface,
7260:         browser: Option<Box<Registration>>,
7261:         ax: Option<Box<AxRegistration>>,
7262:         provider: Option<Agreement>,
7263:         viewer: Option<crate::vm::Registration>,
7264:     ) -> Result<Output> {
7265:         let Surface {
7266:             display,
7267:             xauthority,
7268:             xid,
7269:             pid,
7270:             start_time,
7271:         } = surface;
7272:         require(browser.is_none() || ax.is_none(), "ambiguous_receiver")?;
7273:         if let Some(registration) = &browser {
7274:             self.ledger.check_unused(&registration.run)?;
7275:         }
7276:         require(self.live.len() < 8, "session_limit")?;
7277:         let n = if browser.is_some() {
7278:             x11::local_display(&display)?
7279:         } else {
7280:             x11::display_number(&display)?
7281:         };
7282:         if let Some(r) = &viewer {
7283:             r.validate_pin()?;
7284:         }
7285:         let (x, w) = environment::attach(n, &xauthority, xid, pid, start_time)?;
7286:         let receiver = browser.is_some() || ax.is_some() || viewer.is_some();
7287:         self.admit_attachment(n, &w, provider.is_some(), receiver)?;
7288:         let id = token()?;
7289:         let mut ax = ax
7290:             .map(|r| {
7291:                 require_child_room(Duration::from_secs(3))?;
7292:                 Checkbox::new(*r, &x, &w)
7293:             })
7294:             .transpose()?;
7295:         let (browser, mut info) = if let Some(registration) = browser {
7296:             require_child_room(Duration::from_secs(3))?;
7297:             let browser = Browser::open(*registration, &x, &w)?;
7298:             authority_live()?;
7299:             self.start_run(&browser.run, &id)?;
7300:             (
7301:                 Some(browser),
7302:                 json!({"display":display,"receiver":"browser"}),
7303:             )
7304:         } else {
7305:             watch(&x, w.xid)?;
7306:             if ax.is_some() {
7307:                 (None, json!({"display":display,"receiver":"atspi"}))
7308:             } else {
7309:                 (None, json!({"display":display}))
7310:             }
7311:         };
7312:         let mut b = Binding::new(x, w, None);
7313:         let mut provider = provider;
7314:         if let Some(viewer) = viewer {
7315:             b.refresh()?;
7316:             let epoch = (b.geometry, b.control);
7317:             require_child_room(viewer_observe_cap(&viewer))?;
7318:             let viewer = crate::vm::Viewer::new(viewer, &b.x, &b.w, epoch)?;
7319:             b.refresh()?;
7320:             same_publication(epoch, (b.geometry, b.control))?;
7321:             authority_live()?;
7322:             self.start_run(&viewer.registration.run, &id)?;
7323:             b.viewer = Some(viewer);
7324:             info["receiver"] = json!("remote_viewer");
7325:         }
7326:         if let Some(ax) = &mut ax {
7327:             if let Some(agreement) = &mut provider {
7328:                 b.refresh()?;
7329:                 let epoch = (b.geometry, b.control);
7330:                 require_child_room(Duration::from_secs(3))?;
7331:                 let proof = ax.observe(&b.x, &b.w, epoch)?;
7332:                 ax.revoke();
7333:                 b.refresh()?;
7334:                 same_publication(epoch, (b.geometry, b.control))?;
7335:                 agreement.check_action(proof["node"]["action"].is_number())?;
7336:             }
7337:             authority_live()?;
7338:             self.start_run(&ax.registration.run, &id)?;
7339:         }
7340:         if let Some(agreement) = provider {
7341:             info["provider"] = json!(agreement);
7342:             b.provider = Some(agreement);
7343:         }
7344:         if browser.is_none() && ax.is_none() && b.provider.is_none() && b.viewer.is_none() {
7345:             b.receiver = custody::Receiver::take(&format!(":{n}"), &xauthority, &b)?;
7346:         }
7347:         b.browser = browser;
7348:         b.ax = ax;
7349:         Ok(self.publish(n, b, info, id))
7350:     }
7351:     #[cfg(test)]
7352:     pub(crate) fn browser_fixture<T>(
7353:         &self,
7354:         id: &str,
7355:         work: impl FnOnce(&mut ProfilePort) -> T,
7356:     ) -> Result<(T, bool, bool)> {
7357:         let mut b = self.binding(id)?;
7358:         let port = &mut b
7359:             .owned_browser
7360:             .as_mut()
7361:             .expect("owned browser fixture")
7362:             .port;
7363:         Ok((work(port), b.uncertain, b.grant.is_some()))
7364:     }
7365: 
```
