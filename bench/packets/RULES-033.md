# src/atspi.rs, lines 2573 to 3227, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/atspi.rs

```text
2573:     fn program_insert_join_reports_deadline_and_checks_focus() {
2574:         let issued = Editable {
2575:             application: ":1.2".into(),
2576:             window: "/window".into(),
2577:             object: "/edit".into(),
2578:             bounds: (0, 0, 500, 300),
2579:             viewport: (0, 0, 500, 300),
2580:             focused: true,
2581:             text: String::new(),
2582:             caret: 0,
2583:             needs_insert_scope: false,
2584:             selection: None,
2585:         };
2586:         let read = |window: &str, focus: Option<&str>| {
2587:             let mut window = ProgramWindow::limited(window, AX_DEADLINE);
2588:             if let Some(path) = focus {
2589:                 window.focused = Some(vec![path.into()]);
2590:                 window.snapshot.editable = Ok(Editable {
2591:                     window: window.path.clone(),
2592:                     focused: path == issued.object,
2593:                     ..issued.clone()
2594:                 });
2595:             }
2596:             ProgramSample {
2597:                 receiver: ProgramReceiver {
2598:                     registry: ":1.1".into(),
2599:                     app: issued.application.clone(),
2600:                     window: window.path,
2601:                     focused: window.focused,
2602:                     spreadsheet: window.spreadsheet,
2603:                 },
2604:                 snapshot: window.snapshot,
2605:                 retained: false,
2606:                 _control_wake: None,
2607:             }
2608:         };
2609:         let focused = || read(&issued.window, Some(&issued.object));
2610:         let deadline = || read(&issued.window, None);
2611:         let other_window = || read("/other-window", None);
2612:         let moved = || read(&issued.window, Some("/other"));
2613:         for expects_editor in [false, true] {
2614:             let joined = ProgramSample::join(deadline(), deadline(), expects_editor).unwrap();
2615:             assert!(!joined.receiver.tree_complete());
2616:             assert_eq!(joined.snapshot.editable, Err(AX_DEADLINE.into()));
2617:             assert!(joined.insert_candidate(&issued).unwrap().is_none());
2618:         }
2619:         let joined = ProgramSample::join(focused(), focused(), true).unwrap();
2620:         assert_eq!(joined.insert_candidate(&issued).unwrap(), Some(&issued));
2621: 
2622:         let mut other_registry = deadline();
2623:         other_registry.receiver.registry = ":1.3".into();
2624:         let mut other_app = deadline();
2625:         other_app.receiver.app = ":1.4".into();
2626:         let mut changed_editable = focused();
2627:         changed_editable
2628:             .snapshot
2629:             .editable
2630:             .as_mut()
2631:             .unwrap()
2632:             .text
2633:             .push('x');
2634:         for (before, after, reason) in [
2635:             (focused(), deadline(), AX_DEADLINE),
2636:             (deadline(), focused(), AX_DEADLINE),
2637:             (deadline(), deadline().refused_tree(), AX_DEADLINE),
2638:             (deadline().refused_tree(), deadline(), AX_DEADLINE),
2639:             (focused(), other_window(), "ax_receiver_changed"),
2640:             (deadline(), other_window(), "ax_receiver_changed"),
2641:             (deadline(), other_registry, "ax_receiver_changed"),
2642:             (deadline(), other_app, "ax_receiver_changed"),
2643:             (focused(), moved(), "ax_receiver_changed"),
2644:             (focused(), changed_editable, "ax_editable_changed"),
2645:         ] {
2646:             let error = ProgramSample::join(before, after, false).err().unwrap();
2647:             assert_eq!(error.code, reason);
2648:         }
2649: 
2650:         for (before, after) in [(moved(), moved()), (other_window(), other_window())] {
2651:             let joined = ProgramSample::join(before, after, false).unwrap();
2652:             assert_eq!(
2653:                 joined.insert_candidate(&issued).unwrap_err().code,
2654:                 "ax_edit_receiver_changed"
2655:             );
2656:         }
2657:     }
2658: 
2659:     #[test]
2660:     fn program_edit_endpoint_at_a_wrapped_viewport_edge() {
2661:         let bounds = (5, 51, 474, 128);
2662:         assert!(endpoint_in_view(bounds, (203, 165, 10, 19)));
2663:         assert!(!endpoint_in_view(bounds, (203, 175, 10, 19)));
2664:         assert!(!endpoint_in_view(bounds, (475, 165, 10, 19)));
2665:         assert!(!endpoint_in_view(bounds, (203, 165, 10, 0)));
2666:     }
2667: 
2668:     #[test]
2669:     fn program_edit_requires_exact_visible_text_on_the_same_focused_target() {
2670:         let before = Editable {
2671:             application: ":1.2".into(),
2672:             window: "/window".into(),
2673:             object: "/edit".into(),
2674:             bounds: (6, 12, 500, 300),
2675:             viewport: (4, 10, 510, 310),
2676:             focused: true,
2677:             text: "é!".into(),
2678:             caret: 1,
2679:             needs_insert_scope: false,
2680:             selection: None,
2681:         };
2682:         let mut after = before.clone();
2683:         after.text = "éQuartz 742!".into();
2684:         after.caret = 11;
2685:         assert!(before.proves_insert(&after, "Quartz 742"));
2686:         for altered in [
2687:             Editable {
2688:                 focused: false,
2689:                 ..after.clone()
2690:             },
2691:             Editable {
2692:                 application: ":1.3".into(),
2693:                 ..after.clone()
2694:             },
2695:             Editable {
2696:                 window: "/dialog".into(),
2697:                 ..after.clone()
2698:             },
2699:             Editable {
2700:                 object: "/unrelated".into(),
2701:                 ..after.clone()
2702:             },
2703:             Editable {
2704:                 caret: 12,
2705:                 ..after.clone()
2706:             },
2707:             Editable {
2708:                 selection: Some((0, 1)),
2709:                 ..after.clone()
2710:             },
2711:             Editable {
2712:                 text: before.text.clone(),
2713:                 ..after.clone()
2714:             },
2715:             Editable {
2716:                 text: "éQuartz 742!?".into(),
2717:                 ..after.clone()
2718:             },
2719:         ] {
2720:             assert!(!before.proves_insert(&altered, "Quartz 742"));
2721:         }
2722:         assert!(!before.check_insert(&before, "Quartz 742").unwrap());
2723:         let progress = Editable {
2724:             text: "éQua!".into(),
2725:             caret: 4,
2726:             ..after.clone()
2727:         };
2728:         assert!(!before.check_insert(&progress, "Quartz 742").unwrap());
2729:         assert_eq!(
2730:             before
2731:                 .check_insert(
2732:                     &Editable {
2733:                         caret: 3,
2734:                         ..progress.clone()
2735:                     },
2736:                     "Quartz 742"
2737:                 )
2738:                 .unwrap_err()
2739:                 .code,
2740:             "ax_edit_caret_mismatch"
2741:         );
2742:         assert_eq!(
2743:             before
2744:                 .check_insert(
2745:                     &Editable {
2746:                         text: "éQuo!".into(),
2747:                         ..progress
2748:                     },
2749:                     "Quartz 742"
2750:                 )
2751:                 .unwrap_err()
2752:                 .code,
2753:             "ax_edit_value_mismatch"
2754:         );
2755:         assert!(
2756:             !Editable {
2757:                 selection: Some((0, 1)),
2758:                 ..before.clone()
2759:             }
2760:             .proves_insert(&after, "Quartz 742")
2761:         );
2762:         assert!(!contains((0, 0, 600, 400), (-1, 0, 20, 20)));
2763:         assert!(!contains((0, 0, 600, 400), (590, 390, 20, 20)));
2764:     }
2765: }
2766: 
2767: #[derive(Serialize, Deserialize)]
2768: #[serde(deny_unknown_fields)]
2769: pub struct Registration {
2770:     pub run: String,
2771:     socket: PathBuf,
2772:     bus_id: String,
2773:     app: String,
2774:     title: String,
2775:     name: String,
2776:     actionable: bool,
2777:     sentinel: u32,
2778: }
2779: 
2780: pub(crate) struct Checkbox {
2781:     pub registration: Registration,
2782:     runtime: Runtime,
2783:     connection: Option<Connection>,
2784:     events: Option<ControlRegistration>,
2785:     grant: Option<Grant>,
2786: }
2787: 
2788: struct Grant {
2789:     frame: String,
2790:     target: String,
2791:     node: Node,
2792:     epoch: (u64, u64),
2793: }
2794: 
2795: #[derive(PartialEq, Serialize)]
2796: struct Node {
2797:     window: String,
2798:     path: String,
2799:     checked: bool,
2800:     action: Option<i32>,
2801: }
2802: 
2803: pub(crate) fn bounded_for<T>(
2804:     rt: &Runtime,
2805:     limit: Duration,
2806:     work: impl Future<Output = Result<T>>,
2807: ) -> Result<T> {
2808:     rt.block_on(async { timeout(limit, work).await })
2809:         .map_err(|_| Fault::refuse(AX_DEADLINE))?
2810: }
2811: 
2812: pub(crate) fn bounded<T>(rt: &Runtime, work: impl Future<Output = Result<T>>) -> Result<T> {
2813:     bounded_for(rt, Duration::from_secs(3), work)
2814: }
2815: 
2816: pub(crate) async fn connect(socket: &Path) -> Result<Connection> {
2817:     connect_peer(socket, None).await
2818: }
2819: 
2820: fn ax_socket_identity(socket: &Path) -> Result<(u64, u64)> {
2821:     ipc::endpoint(socket)?;
2822:     let m = fs::symlink_metadata(socket)?;
2823:     require(
2824:         m.file_type().is_socket() && m.uid() == getuid().as_raw(),
2825:         "invalid_ax_socket",
2826:     )?;
2827:     Ok((m.dev(), m.ino()))
2828: }
2829: 
2830: async fn connect_peer(socket: &Path, pid: Option<u32>) -> Result<Connection> {
2831:     ax_socket_identity(socket)?;
2832:     let stream = UnixStream::connect(socket).await?;
2833:     let peer = stream.peer_cred()?;
2834:     require(
2835:         peer.uid() == getuid().as_raw()
2836:             && pid.is_none_or(|pid| peer.pid().and_then(|p| u32::try_from(p).ok()) == Some(pid)),
2837:         "ax_peer_mismatch",
2838:     )?;
2839:     zbus::connection::Builder::unix_stream(stream)
2840:         .auth_mechanism(AuthMechanism::External)
2841:         .build()
2842:         .await
2843:         .map_err(Fault::runtime)
2844: }
2845: 
2846: pub(crate) async fn call<T: for<'de> DynamicDeserialize<'de>, B: Serialize + DynamicType>(
2847:     bus: &Connection,
2848:     owner: &str,
2849:     path: &str,
2850:     interface: &str,
2851:     method: &str,
2852:     body: &B,
2853: ) -> Result<T> {
2854:     bus.call_method(Some(owner), path, Some(interface), method, body)
2855:         .await
2856:         .and_then(|reply| reply.body().deserialize())
2857:         .map_err(Fault::runtime)
2858: }
2859: 
2860: pub(crate) async fn identity(bus: &Connection, bus_id: &str, app: &str, pid: u32) -> Result<()> {
2861:     let id: String = call(bus, DB, DB_PATH, DB, "GetId", &()).await?;
2862:     require(id == bus_id, "ax_bus_mismatch")?;
2863:     let app_pid: u32 = call(bus, DB, DB_PATH, DB, "GetConnectionUnixProcessID", &app).await?;
2864:     let uid: u32 = call(bus, DB, DB_PATH, DB, "GetConnectionUnixUser", &app).await?;
2865:     require(
2866:         app_pid == pid && uid == getuid().as_raw(),
2867:         "ax_owner_mismatch",
2868:     )
2869: }
2870: 
2871: pub(crate) async fn children(
2872:     bus: &Connection,
2873:     app: &str,
2874:     path: &str,
2875: ) -> Result<Vec<ObjectRefOwned>> {
2876:     let nodes: Vec<ObjectRefOwned> = call(bus, app, path, ACC, "GetChildren", &()).await?;
2877:     require(
2878:         nodes.len() <= PROGRAM_TREE_CHILDREN
2879:             && nodes
2880:                 .iter()
2881:                 .all(|n| n.name_as_str() == Some(app) && !n.is_null()),
2882:         TREE_INCOMPLETE,
2883:     )?;
2884:     Ok(nodes)
2885: }
2886: 
2887: impl Registration {
2888:     async fn name(&self, bus: &Connection, path: &str) -> Result<String> {
2889:         let v: OwnedValue = call(
2890:             bus,
2891:             &self.app,
2892:             path,
2893:             "org.freedesktop.DBus.Properties",
2894:             "Get",
2895:             &(ACC, "Name"),
2896:         )
2897:         .await?;
2898:         let name = String::try_from(v).map_err(Fault::runtime)?;
2899:         require(name.len() <= 4096, "ax_tree_incomplete")?;
2900:         Ok(name)
2901:     }
2902: 
2903:     async fn snapshot(&self, bus: &Connection, pid: u32) -> Result<Node> {
2904:         identity(bus, &self.bus_id, &self.app, pid).await?;
2905:         let apps: Vec<ObjectRefOwned> = call(
2906:             bus,
2907:             "org.a11y.atspi.Registry",
2908:             ROOT,
2909:             ACC,
2910:             "GetChildren",
2911:             &(),
2912:         )
2913:         .await?;
2914:         require(apps.len() <= 128, "ax_tree_incomplete")?;
2915:         let mut matched = false;
2916:         for app in apps {
2917:             let owner = app
2918:                 .name_as_str()
2919:                 .ok_or_else(|| Fault::refuse("ax_tree_incomplete"))?;
2920:             if owner == self.app {
2921:                 require(!matched && app.path_as_str() == ROOT, "ax_ambiguous_app")?;
2922:                 matched = true;
2923:             } else {
2924:                 let other: u32 =
2925:                     call(bus, DB, DB_PATH, DB, "GetConnectionUnixProcessID", &owner).await?;
2926:                 require(other != pid, "ax_ambiguous_app")?;
2927:             }
2928:         }
2929:         require(matched, "ax_app_unregistered")?;
2930:         let windows = children(bus, &self.app, ROOT).await?;
2931:         let [window] = windows.as_slice() else {
2932:             return Err(Fault::refuse("ax_ambiguous_window"));
2933:         };
2934:         require(
2935:             self.name(bus, window.path_as_str()).await? == self.title,
2936:             "ax_window_mismatch",
2937:         )?;
2938:         let mut stack = vec![(window.clone(), 0)];
2939:         let mut seen = HashSet::new();
2940:         let mut found = None;
2941:         let mut window_showing = false;
2942:         while let Some((node, depth)) = stack.pop() {
2943:             let path = node.path_as_str();
2944:             require(
2945:                 seen.len() < 128 && depth <= 16 && seen.insert(node.clone()),
2946:                 "ax_tree_incomplete",
2947:             )?;
2948:             let states: StateSet = call(bus, &self.app, path, ACC, "GetState", &()).await?;
2949:             require(!states.contains(State::Defunct), "ax_defunct")?;
2950:             let role: u32 = call(bus, &self.app, path, ACC, "GetRole", &()).await?;
2951:             let showing = states.contains(State::Visible) && states.contains(State::Showing);
2952:             if depth == 0 {
2953:                 require(
2954:                     [Role::Frame, Role::Window, Role::Dialog]
2955:                         .iter()
2956:                         .any(|r| *r as u32 == role),
2957:                     "ax_window_mismatch",
2958:                 )?;
2959:                 window_showing = showing;
2960:             }
2961:             if role == Role::CheckBox as u32 && self.name(bus, path).await? == self.name {
2962:                 require(
2963:                     found.is_none() && !states.contains(State::Indeterminate),
2964:                     "ax_ambiguous_checkbox",
2965:                 )?;
2966:                 let interfaces: Vec<String> =
2967:                     call(bus, &self.app, path, ACC, "GetInterfaces", &()).await?;
2968:                 let mut action = None;
2969:                 if self.actionable
2970:                     && window_showing
2971:                     && showing
2972:                     && states.contains(State::Enabled)
2973:                     && states.contains(State::Sensitive)
2974:                     && interfaces.iter().any(|i| i == ACT)
2975:                 {
2976:                     let actions: Vec<(String, String, String)> =
2977:                         call(bus, &self.app, path, ACT, "GetActions", &()).await?;
2978:                     require(actions.len() <= 32, "ax_action_limit")?;
2979:                     for (i, _) in actions.iter().enumerate().filter(|(_, a)| a.0 == "Click") {
2980:                         require(action.replace(i as i32).is_none(), "ax_ambiguous_action")?;
2981:                     }
2982:                 }
2983:                 found = Some(Node {
2984:                     window: window.path_as_str().into(),
2985:                     path: path.into(),
2986:                     checked: states.contains(State::Checked),
2987:                     action,
2988:                 });
2989:             }
2990:             let children = children(bus, &self.app, path).await?;
2991:             require(
2992:                 seen.len() + stack.len() + children.len() <= 128,
2993:                 "ax_tree_incomplete",
2994:             )?;
2995:             stack.extend(children.into_iter().map(|n| (n, depth + 1)));
2996:         }
2997:         found.ok_or_else(|| Fault::refuse("ax_checkbox_missing"))
2998:     }
2999: 
3000:     // One visible X toplevel owned by the registered process and one AX window
3001:     // with its exact title. Shared app names or PIDs alone cannot bind a window.
3002:     pub(crate) fn window(&self, x: &X, w: &Witness) -> Result<()> {
3003:         require(
3004:             w.parent == x11::root(x)
3005:                 && self.sentinel != w.xid
3006:                 && self.sentinel > 1
3007:                 && self.sentinel != w.parent,
3008:             "ax_window_mismatch",
3009:         )?;
3010:         require(
3011:             x11::focus(x, self.sentinel)? == self.sentinel,
3012:             "ax_focus_changed",
3013:         )?;
3014:         let name = x.intern_atom(true, b"_NET_WM_NAME")?.reply()?.atom;
3015:         let utf8 = x.intern_atom(true, b"UTF8_STRING")?.reply()?.atom;
3016:         require(
3017:             name != u32::from(AtomEnum::NONE) && utf8 != u32::from(AtomEnum::NONE),
3018:             "ax_window_mismatch",
3019:         )?;
3020:         let title = x
3021:             .get_property(false, w.xid, name, utf8, 0, 256)?
3022:             .reply()
3023:             .map_err(|e| x11::target_error(w.xid, e))?;
3024:         require(
3025:             title.bytes_after == 0 && title.value == self.title.as_bytes(),
3026:             "ax_window_mismatch",
3027:         )?;
3028:         let windows = x.query_tree(w.parent)?.reply()?.children;
3029:         require(windows.len() <= 256, "ax_window_limit")?;
3030:         for id in windows.into_iter().filter(|id| *id != w.xid) {
3031:             if x11::sibling_reply(id, x.get_window_attributes(id)?.reply())?.is_some_and(|a| {
3032:                 a.map_state == MapState::VIEWABLE && a.class == WindowClass::INPUT_OUTPUT
3033:             }) {
3034:                 let Some(ids) = x11::xres_sibling_reply(
3035:                     x,
3036:                     id,
3037:                     res::query_client_ids(
3038:                         x,
3039:                         &[res::ClientIdSpec {
3040:                             client: id,
3041:                             mask: res::ClientIdMask::LOCAL_CLIENT_PID,
3042:                         }],
3043:                     )?
3044:                     .reply(),
3045:                 )?
3046:                 else {
3047:                     continue;
3048:                 };
3049:                 require(
3050:                     ids.ids.iter().all(|i| i.value != [w.pid]),
3051:                     "ax_ambiguous_window",
3052:                 )?;
3053:             }
3054:         }
3055:         Ok(())
3056:     }
3057: }
3058: 
3059: impl Checkbox {
3060:     pub(crate) fn new(r: Registration, x: &X, w: &Witness) -> Result<Self> {
3061:         require(
3062:             crate::action::valid_id(&r.run)
3063:                 && zbus::names::UniqueName::try_from(r.app.as_str()).is_ok()
3064:                 && r.bus_id.len() == 32
3065:                 && r.bus_id.bytes().all(|b| b.is_ascii_hexdigit())
3066:                 && [&r.name, &r.title]
3067:                     .iter()
3068:                     .all(|s| !s.is_empty() && s.len() <= 256),
3069:             "invalid_ax_registration",
3070:         )?;
3071:         r.window(x, w)?;
3072:         x.change_window_attributes(
3073:             r.sentinel,
3074:             &ChangeWindowAttributesAux::new().event_mask(EventMask::FOCUS_CHANGE),
3075:         )?
3076:         .check()?;
3077:         Ok(Self {
3078:             registration: r,
3079:             runtime: Builder::new_current_thread().enable_all().build()?,
3080:             connection: None,
3081:             events: None,
3082:             grant: None,
3083:         })
3084:     }
3085: 
3086:     pub(crate) fn revoke(&mut self) {
3087:         self.grant = None;
3088:     }
3089: 
3090:     fn close_connection(&self, bus: Option<Connection>) {
3091:         if let Some(bus) = bus {
3092:             let _ = self
3093:                 .runtime
3094:                 .block_on(async { timeout(Duration::from_millis(200), bus.close()).await });
3095:         }
3096:     }
3097: 
3098:     pub(crate) fn observe(&mut self, x: &X, w: &Witness, epoch: (u64, u64)) -> Result<Value> {
3099:         self.revoke();
3100:         let r = &self.registration;
3101:         let mut slot = self.connection.take();
3102:         let result = (|| {
3103:             r.window(x, w)?;
3104:             let node = bounded(&self.runtime, async {
3105:                 let bus = match slot.as_ref() {
3106:                     Some(bus) => bus,
3107:                     None => slot.insert(connect(&r.socket).await?),
3108:                 };
3109:                 r.snapshot(bus, w.pid).await
3110:             })?;
3111:             r.window(x, w)?;
3112:             Ok(node)
3113:         })();
3114:         let node = match result {
3115:             Ok(node) => node,
3116:             Err(error) => {
3117:                 self.events = None;
3118:                 self.close_connection(slot);
3119:                 return Err(error);
3120:             }
3121:         };
3122:         self.connection = slot;
3123:         let frame = token()?;
3124:         let mut view = json!({"frame":frame,"role":"checkbox","name":r.name,"node":node,"target":null,"element_id":null});
3125:         if !node.checked && node.action.is_some() {
3126:             let target = token()?;
3127:             view["target"] = json!(target);
3128:             view["element_id"] = json!("checkbox");
3129:             self.grant = Some(Grant {
3130:                 frame,
3131:                 target,
3132:                 node,
3133:                 epoch,
3134:             });
3135:         }
3136:         Ok(view)
3137:     }
3138: 
3139:     pub(crate) fn execute(
3140:         &mut self,
3141:         p: &Proposal,
3142:         record: &mut Value,
3143:         pid: u32,
3144:         mut guard: impl FnMut(&Registration) -> Result<(u64, u64)>,
3145:     ) -> Result<()> {
3146:         let g = self
3147:             .grant
3148:             .take()
3149:             .ok_or_else(|| Fault::refuse("target_not_issued"))?;
3150:         require(
3151:             g.frame == p.frame
3152:                 && g.target == p.target
3153:                 && p.decision.action.element_id.as_deref() == Some("checkbox"),
3154:             "invalid_target",
3155:         )?;
3156:         let r = &self.registration;
3157:         let bus = self
3158:             .connection
3159:             .take()
3160:             .ok_or_else(|| Fault::refuse("ax_disconnected"))?;
3161:         let registration = &mut self.events;
3162:         let mut interrupted = false;
3163:         let result = bounded(&self.runtime, async {
3164:             let registry_owner =
3165:                 || call::<String, _>(&bus, DB, DB_PATH, DB, "GetNameOwner", &REGISTRY);
3166:             let registry = registry_owner().await?;
3167:             let before = r.snapshot(&bus, pid).await?;
3168:             let index = before
3169:                 .action
3170:                 .ok_or_else(|| Fault::refuse("ax_action_disabled"))?;
3171:             require(before == g.node, "ax_target_changed")?;
3172:             let setup = timeout(CONTROL_SUBSCRIBE_BUDGET, async {
3173:                 ControlRegistration::ensure(&bus, registration, &registry, &r.app, false).await?;
3174:                 ControlEvents::subscribe(&bus, &r.app, &before.path, None).await
3175:             })
3176:             .await;
3177:             interrupted = setup.is_err();
3178:             let events = setup.ok().and_then(Result::ok);
3179:             require(r.snapshot(&bus, pid).await? == before, "ax_target_changed")?;
3180:             require(registry_owner().await? == registry, "ax_registry_mismatch")?;
3181:             identity(&bus, &r.bus_id, &r.app, pid).await?;
3182:             require(guard(r)? == g.epoch, "ax_stale_grant")?;
3183:             record["before"] = json!(before);
3184:             record["dispatch_begin_mono_ns"] = json!(mono_ns());
3185:             record["dispatch_count"] = Value::Null;
3186:             let ack: bool = call(&bus, &r.app, &before.path, ACT, "DoAction", &index).await?;
3187:             record["dispatch_count"] = json!(1);
3188:             record["dispatch_end_mono_ns"] = json!(mono_ns());
3189:             record["ack"] = json!(ack);
3190:             require(ack, "ax_action_unconfirmed")?;
3191:             let until = std::time::Instant::now() + Duration::from_millis(400);
3192:             let mut polls = 0;
3193:             let after = loop {
3194:                 let after = r.snapshot(&bus, pid).await?;
3195:                 polls += 1;
3196:                 require(
3197:                     after.window == before.window && after.path == before.path,
3198:                     "ax_target_changed",
3199:                 )?;
3200:                 if after.checked {
3201:                     break after;
3202:                 }
3203:                 require(std::time::Instant::now() < until, "ax_effect_missing")?;
3204:                 let next_probe = until.min(Instant::now() + Duration::from_millis(20));
3205:                 if wait_for_control(events.as_ref(), next_probe).await {
3206:                     crate::authority::timed("ax_control_event", || ());
3207:                 }
3208:             };
3209:             require(registry_owner().await? == registry, "ax_registry_mismatch")?;
3210:             require(guard(r)? == g.epoch, "ax_stale_grant")?;
3211:             record["effect"] = json!({"node":after,"polls":polls,"name":r.name,"app":r.app,"bus_id":r.bus_id,"focus":r.sentinel,"verified_mono_ns":mono_ns()});
3212:             Ok(())
3213:         });
3214:         if let Err(error) = result {
3215:             self.events = None;
3216:             self.close_connection(Some(bus));
3217:             return Err(error);
3218:         }
3219:         if interrupted {
3220:             self.events = None;
3221:             self.close_connection(Some(bus));
3222:         } else {
3223:             self.connection = Some(bus);
3224:         }
3225:         Ok(())
3226:     }
3227: }
```
