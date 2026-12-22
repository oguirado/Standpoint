# src/authority.rs, lines 2620 to 3427, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
2620: fn drain_pending(
2621:     x: &X,
2622:     main: u32,
2623:     (geometry, control, windows): (&mut u64, &mut u64, &mut WatchedWindows),
2624:     pending: Vec<Event>,
2625:     mut observe: impl FnMut(&Event) -> bool,
2626: ) -> Result<()> {
2627:     if windows.program.is_none() && !windows.main_lost {
2628:         windows.enroll(x, main)?;
2629:     }
2630:     let mut pending = pending.into_iter();
2631:     #[cfg(test)]
2632:     let mut drained = 0;
2633:     loop {
2634:         let event = match pending.next() {
2635:             Some(event) => event,
2636:             None => match x.poll_for_event()? {
2637:                 Some(event) => event,
2638:                 None => break,
2639:             },
2640:         };
2641:         if let (Event::FocusIn(e) | Event::FocusOut(e), Some(program)) =
2642:             (&event, &mut windows.program)
2643:             && program.foreign.contains(&e.event)
2644:         {
2645:             // PointerRoot focus only notifies the window under the pointer.
2646:             let taken = matches!(event, Event::FocusIn(_))
2647:                 && !matches!(
2648:                     e.detail,
2649:                     NotifyDetail::POINTER | NotifyDetail::POINTER_ROOT | NotifyDetail::NONE
2650:                 );
2651:             if let Some(input) = &mut program.input {
2652:                 input.foreign |= taken;
2653:             }
2654:             continue;
2655:         }
2656:         // The limit bounds a drain. An exact-limit replay over an empty queue
2657:         // is complete; only a further event loses ordered coverage.
2658:         #[cfg(test)]
2659:         if drained >= RASTER_PENDING_LIMIT
2660:             && let Some(canvas) = &mut windows.canvas
2661:         {
2662:             canvas.invalidate("overflow");
2663:             return Err(Fault::refuse("event_overflow"));
2664:         }
2665:         #[cfg(test)]
2666:         {
2667:             drained += 1;
2668:             if event.raw_response_type() & 0x80 != 0
2669:                 && let Some(canvas) = &mut windows.canvas
2670:             {
2671:                 canvas.invalidate("synthetic");
2672:             }
2673:             if let Some(rest) = &mut windows.rest {
2674:                 // One drain is a bounded, ordered read. A flood or a
2675:                 // synthetic event is not accounted for.
2676:                 if drained > RASTER_PENDING_LIMIT {
2677:                     rest.invalidate("overflow");
2678:                 }
2679:                 if event.raw_response_type() & 0x80 != 0 {
2680:                     rest.invalidate("synthetic");
2681:                 }
2682:             }
2683:         }
2684:         if event.raw_response_type() & 0x80 != 0 || !observe(&event) {
2685:             continue;
2686:         }
2687:         #[cfg(test)]
2688:         if let Some(canvas) = &mut windows.canvas {
2689:             canvas.note(&event);
2690:         }
2691:         #[cfg(test)]
2692:         if let Some(rest) = &mut windows.rest {
2693:             rest.note(&event);
2694:         }
2695:         if let Some(fence) = &mut windows.raster {
2696:             let hit = fence.note(&event);
2697:             if let Some(trial) = &windows.raster_trial
2698:                 && (!fence.known_extent(&event, trial.mask.size())
2699:                     || hit && trial.first.is_some() && !trial.mask.excludes_damage(fence, &event))
2700:             {
2701:                 windows.lose_raster_coverage();
2702:             }
2703:         }
2704:         if let Some(search) = &mut windows.search {
2705:             search.note(&event);
2706:         }
2707:         #[cfg(test)]
2708:         if let Some(lane) = &mut windows.overlap_damage {
2709:             lane.note(&event);
2710:         }
2711:         *control += u64::from(windows.program_event(&event, x11::root(x), main));
2712:         let window = match event {
2713:             Event::DestroyNotify(e) if e.event == e.window || e.event == x11::root(x) => {
2714:                 if windows.transient.is_some_and(|(id, _)| id == e.window) {
2715:                     windows.transient = None;
2716:                 }
2717:                 if windows.observed.remove(&e.window).is_some() {
2718:                     windows.main_lost |= windows.program.is_none() && e.window == main;
2719:                     *control +=
2720:                         u64::from(e.window != main && windows.affects_active(e.window, main));
2721:                 }
2722:                 continue;
2723:             }
2724:             Event::ReparentNotify(e) if e.event == e.window => e.window,
2725:             Event::UnmapNotify(e) if e.event == e.window => e.window,
2726:             Event::ConfigureNotify(e) if e.event == e.window => {
2727:                 let active =
2728:                     windows.affects_active(e.window, main) && !windows.unmapped_root(e.window);
2729:                 if let Some(state) = windows.observed.get_mut(&e.window) {
2730:                     let next = (e.x, e.y, e.width, e.height, e.border_width);
2731:                     *geometry += u64::from(active && next != state.geometry);
2732:                     state.geometry = next;
2733:                 }
2734:                 continue;
2735:             }
2736:             Event::PropertyNotify(e) if e.atom == u32::from(AtomEnum::WM_TRANSIENT_FOR) => {
2737:                 let active = windows.affects_active(e.window, main);
2738:                 if let Some(state) = windows.observed.get_mut(&e.window) {
2739:                     // PropertyNotify carries the deletion, but a write requires reading the value.
2740:                     let next = if e.state == Property::DELETE {
2741:                         Ok(TransientValue::Parent(None))
2742:                     } else {
2743:                         transient_value(x, e.window)
2744:                     };
2745:                     match next {
2746:                         Ok(next) => {
2747:                             *control += u64::from(active && next != state.transient_for);
2748:                             state.transient_for = next;
2749:                         }
2750:                         Err(e) if e.code == "stale_target" => (), // The destroy event accounts for loss.
2751:                         Err(e) => return Err(e),
2752:                     }
2753:                 }
2754:                 continue;
2755:             }
2756:             Event::FocusOut(e)
2757:                 if windows.observed.contains_key(&e.event)
2758:                     && windows.affects_active(e.event, main)
2759:                     && matches!(
2760:                         e.mode,
2761:                         NotifyMode::NORMAL
2762:                             | NotifyMode::WHILE_GRABBED
2763:                             | NotifyMode::GRAB
2764:                             | NotifyMode::UNGRAB
2765:                     )
2766:                     && matches!(
2767:                         e.detail,
2768:                         NotifyDetail::ANCESTOR
2769:                             | NotifyDetail::NONLINEAR
2770:                             | NotifyDetail::INFERIOR
2771:                             | NotifyDetail::NONLINEAR_VIRTUAL
2772:                             | NotifyDetail::VIRTUAL
2773:                     ) =>
2774:             {
2775:                 if e.mode == NotifyMode::NORMAL
2776:                     && e.detail == NotifyDetail::INFERIOR
2777:                     && let Some((id, departures)) = &mut windows.child_focus
2778:                     && *id == e.event
2779:                 {
2780:                     // Stale grants immediately. Refresh will determine whether the
2781:                     // receiver stayed inside the same client-owned drawable.
2782:                     *geometry += 1;
2783:                     *departures = departures.saturating_add(1);
2784:                     continue;
2785:                 }
2786:                 // Count direct departures and focus leaving a watched window's descendants.
2787:                 *control += 1;
2788:                 if (e.mode, e.detail) == (NotifyMode::GRAB, NotifyDetail::INFERIOR)
2789:                     && let Some(input) = windows.input()
2790:                     && input.receiver == e.event
2791:                     && !input.held
2792:                 {
2793:                     input.control += 1;
2794:                     (input.grabbed, input.held) = (true, true);
2795:                 }
2796:                 continue;
2797:             }
2798:             Event::FocusIn(e)
2799:                 if (e.mode, e.detail) == (NotifyMode::UNGRAB, NotifyDetail::INFERIOR) =>
2800:             {
2801:                 if let Some(input) = windows.input()
2802:                     && input.receiver == e.event
2803:                 {
2804:                     input.held = false;
2805:                 }
2806:                 continue;
2807:             }
2808:             _ => continue,
2809:         };
2810:         if windows.observed.contains_key(&window) {
2811:             windows.main_lost |= windows.program.is_none() && window == main;
2812:             *control += u64::from(window != main && windows.affects_active(window, main));
2813:         }
2814:     }
2815:     require(!windows.main_lost, "stale_target")
2816: }
2817: /// A probe's own focus notifications must not consume the grant.
2818: fn own_probe(event: &Event, probe: &[u16; 4]) -> bool {
2819:     matches!(event, Event::FocusIn(e) | Event::FocusOut(e)
2820:         if matches!(e.mode, NotifyMode::GRAB | NotifyMode::UNGRAB) && probe.contains(&e.sequence))
2821: }
2822: /// Refusals of a poll that a window which opens, closes or takes the focus can cause.
2823: fn window_moved(error: &Fault) -> bool {
2824:     matches!(
2825:         error.code.as_str(),
2826:         "unjoined_effect"
2827:             | "late_frame"
2828:             | "window_not_viewable"
2829:             | "stale_focus"
2830:             | "focus_mismatch"
2831:             | "stale_target"
2832:             | "stale_window"
2833:             | "stale_geometry"
2834:             | "drawable_obscured"
2835:             | "modal_blocks_window"
2836:     )
2837: }
2838: fn same_publication(before: (u64, u64), after: (u64, u64)) -> Result<()> {
2839:     require(before == after, "late_frame")
2840: }
2841: fn release(credits: &mut HashSet<String>, frame: &str) -> Result<()> {
2842:     require(credits.remove(frame), "already_released")
2843: }
2844: fn set_watch(x: &X, xid: u32, mask: EventMask) -> Result<()> {
2845:     let attributes = ChangeWindowAttributesAux::new().event_mask(mask);
2846:     x.change_window_attributes(xid, &attributes)?
2847:         .check()
2848:         .map_err(|e| x11::target_error(xid, e))
2849: }
2850: fn event_mask(x: &X, xid: u32) -> Result<EventMask> {
2851:     Ok(x.get_window_attributes(xid)?
2852:         .reply()
2853:         .map_err(|e| x11::target_error(xid, e))?
2854:         .your_event_mask)
2855: }
2856: fn restore_watch(x: &X, (xid, mask): Watch) -> Result<()> {
2857:     set_watch(x, xid, mask)?;
2858:     require(event_mask(x, xid)? == mask, "watch_restore_failed")
2859: }
2860: fn window_events() -> EventMask {
2861:     EventMask::STRUCTURE_NOTIFY | EventMask::FOCUS_CHANGE | EventMask::PROPERTY_CHANGE
2862: }
2863: 
2864: fn add_watch(x: &X, xid: u32, watched: EventMask, saved: &mut Option<Watch>) -> Result<()> {
2865:     let prior = event_mask(x, xid)?;
2866:     *saved = Some((xid, prior));
2867:     set_watch(x, xid, prior | watched)
2868: }
2869: fn watch(x: &X, xid: u32) -> Result<EventMask> {
2870:     let mut saved = None;
2871:     add_watch(x, xid, window_events(), &mut saved)?;
2872:     Ok(saved.unwrap().1)
2873: }
2874: struct WatchRollback<'a> {
2875:     x: &'a X,
2876:     outgoing: Option<Watch>,
2877:     incoming: Option<Watch>,
2878: }
2879: impl Drop for WatchRollback<'_> {
2880:     fn drop(&mut self) {
2881:         let incoming = self
2882:             .incoming
2883:             .map(|mask| restore_watch(self.x, mask))
2884:             .transpose();
2885:         let outgoing = self
2886:             .outgoing
2887:             .map(|mask| restore_watch(self.x, mask))
2888:             .transpose();
2889:         if incoming.and(outgoing).is_err() {
2890:             x11::disconnect(self.x);
2891:         }
2892:     }
2893: }
2894: 
2895: fn switch_watch<T>(
2896:     x: &X,
2897:     previous: Option<Watch>,
2898:     next: Option<u32>,
2899:     transfer: impl FnOnce() -> Result<T>,
2900: ) -> Result<(Option<Watch>, T)> {
2901:     if previous.map(|(id, _)| id) == next {
2902:         return Ok((previous, transfer()?));
2903:     }
2904:     let outgoing = previous
2905:         .map(|(id, _)| event_mask(x, id).map(|mask| (id, mask)))
2906:         .transpose()
2907:         .inspect_err(|_| x11::disconnect(x))?;
2908:     let mut rollback = WatchRollback {
2909:         x,
2910:         outgoing,
2911:         incoming: None,
2912:     };
2913:     if let Some(id) = next {
2914:         add_watch(x, id, window_events(), &mut rollback.incoming)?;
2915:     }
2916:     #[cfg(test)]
2917:     if rollback.incoming.is_some() && tests::LOSE_WATCH_CONNECTION.replace(false) {
2918:         x11::disconnect(x);
2919:     }
2920:     let result = transfer()?;
2921:     if let Some(previous) = previous {
2922:         restore_watch(x, previous)?;
2923:     }
2924:     if x11::disconnected(x) {
2925:         return Err(Fault::refuse("watch_restore_failed"));
2926:     }
2927:     rollback.outgoing = None;
2928:     Ok((rollback.incoming.take(), result))
2929: }
2930: fn owned_drawable(x: &X, id: u32, owners: &Owners) -> Result<Witness> {
2931:     let pid = x11::client_pid(x, id)?.ok_or_else(|| Fault::refuse("foreign_transient"))?;
2932:     let (birth, executable) = owners
2933:         .get(&pid)
2934:         .ok_or_else(|| Fault::refuse("foreign_transient"))?;
2935:     x11::drawable(x, id, (pid, *birth, executable.clone()), false, true)
2936: }
2937: 
2938: /// The popups over `w` whose process still has the start time that `owners` read. Any other
2939: /// cover refuses.
2940: fn own_popups(x: &X, w: &Witness, owners: &Owners) -> Result<Vec<x11::SurfaceRect>> {
2941:     x11::program_popups(x, w, |pid| same_process(owners, pid), |_| Ok(false))
2942: }
2943: 
2944: fn same_process(owners: &Owners, pid: u32) -> bool {
2945:     owners
2946:         .get(&pid)
2947:         .is_some_and(|(birth, _)| x11::start(pid).is_ok_and(|start| start == *birth))
2948: }
2949: 
2950: fn checked_focus_program(
2951:     x: &X,
2952:     w: &Witness,
2953:     d: &mut environment::DisplayCustody,
2954:     members: &Owners,
2955: ) -> Result<(u16, u16)> {
2956:     x11::overlapped(x, w, |id| {
2957:         Ok(x11::client_pid(x, id)?.is_some_and(|pid| members.contains_key(&pid)))
2958:     })?;
2959:     authority_live()?;
2960:     d.activate()?;
2961:     let above = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
2962:     let raise = x.configure_window(w.xid, &above)?;
2963:     let raise_sequence = raise.sequence_number() as u16;
2964:     raise.check().map_err(|e| x11::target_error(w.xid, e))?;
2965:     #[cfg(test)]
2966:     require(!tests::FAIL_PROGRAM_RAISE.replace(false), "stale_focus")?;
2967:     authority_live()?;
2968:     let set = x.set_input_focus(InputFocus::PARENT, w.xid, x11rb::CURRENT_TIME)?;
2969:     let set_sequence = set.sequence_number() as u16;
2970:     set.check().map_err(|e| x11::target_error(w.xid, e))?;
2971:     x11::live(x, w, true)?;
2972:     x11::unobscured(x, w)?;
2973:     let focus = x.get_input_focus()?.reply()?;
2974:     require(
2975:         focus.focus == w.xid && focus.revert_to == InputFocus::PARENT,
2976:         "stale_focus",
2977:     )?;
2978:     Ok((raise_sequence, set_sequence))
2979: }
2980: impl Binding {
2981:     fn holder_name(&self) -> &'static str {
2982:         if self.uncertain {
2983:             "fenced"
2984:         } else {
2985:             self.holder.name()
2986:         }
2987:     }
2988: 
2989:     fn new(x: X, w: Witness, owned: Option<Owned>) -> Self {
2990:         Self {
2991:             raster_history: RasterHistory::default(),
2992:             click_feedback: None,
2993:             receiver: None,
2994:             program: None,
2995:             program_edit: None,
2996:             program_readback: None,
2997:             activation: None,
2998:             view: ProfileView::default(),
2999:             profile: None,
3000:             retired: false,
3001:             editor: None,
3002:             visual: None,
3003:             fixture: None,
3004:             owned_browser: None,
3005:             browser: None,
3006:             ax: None,
3007:             viewer: None,
3008:             provider: None,
3009:             x: Arc::new(x),
3010:             w,
3011:             owned,
3012:             drag_ended: false,
3013:             geometry: 1,
3014:             control: 1,
3015:             sequence: 0,
3016:             grant: None,
3017:             clipboard: None,
3018:             holder: Holder::default(),
3019:             human_return: None,
3020:             view_sequence: 0,
3021:             view_credit: None,
3022:             view_bytes: 0,
3023:             view_peak: 0,
3024:             view_releases: 0,
3025:             credits: HashSet::new(),
3026:             uncertain: false,
3027:             popups: Vec::new(),
3028:             dead: WatchedWindows::default(),
3029:         }
3030:     }
3031:     /// Refuse every cover except this Program's own popups.
3032:     fn unobscured(&self) -> Result<()> {
3033:         match (x11::unobscured(&self.x, &self.w), &self.program) {
3034:             (Err(e), Some(p)) if e.code == "drawable_obscured" => {
3035:                 let owners = p.owners(&self.x, &self.w)?;
3036:                 x11::grabbed(&self.x, || own_popups(&self.x, &self.w, &owners).map(drop))
3037:             }
3038:             (result, _) => result,
3039:         }
3040:     }
3041:     fn retire(&mut self) {
3042:         self.retired = true;
3043:         if self.view.owner.is_some() {
3044:             self.view.invalidate();
3045:         }
3046:         if let Some(f) = &mut self.fixture {
3047:             f.port.invalidate();
3048:         }
3049:         self.owned_browser.take();
3050:         self.browser.take();
3051:         self.ax.take();
3052:         self.viewer.take();
3053:         self.receiver.take();
3054:         self.revoke();
3055:     }
3056:     fn revoke(&mut self) {
3057:         self.clipboard = None;
3058:         if let Some(browser) = &mut self.owned_browser {
3059:             browser.port.clear_clipboard();
3060:             if self.uncertain {
3061:                 browser.port.clear_owned_world();
3062:             }
3063:         }
3064:         self.revoke_publication();
3065:     }
3066: 
3067:     fn revoke_publication(&mut self) {
3068:         self.raster_history = RasterHistory::default();
3069:         // A final poll may expire after the Lab has completed F/G/J.
3070:         // Invalidate only the active collection here. A gap during
3071:         // observation also discards the completed comparison.
3072:         self.dead.raster_trial = None;
3073:         self.grant = None;
3074:         self.program_readback = None;
3075:         if let Some(editor) = &mut self.program_edit {
3076:             editor.publication = None;
3077:             editor.history = None;
3078:         }
3079:         if let Some(viewer) = &mut self.viewer {
3080:             viewer.revoke();
3081:         }
3082:         if let Some(receiver) = &mut self.receiver {
3083:             receiver.revoke();
3084:         }
3085:         if let Some(ax) = &mut self.ax {
3086:             ax.revoke();
3087:         }
3088:         if let Some(browser) = &mut self.browser {
3089:             browser.grant = None;
3090:         }
3091:         if let Some(editor) = &mut self.editor {
3092:             editor.targets = None;
3093:         }
3094:         if let Some(browser) = &mut self.owned_browser {
3095:             browser.publication = None;
3096:             if let Some(visual) = &mut self.visual {
3097:                 visual.publication = None;
3098:             }
3099:         }
3100:     }
3101:     fn main(&self) -> u32 {
3102:         self.program.as_ref().map_or(self.w.xid, |p| p.main.xid)
3103:     }
3104:     /// Release display-wide HUMAN input that this lease holds.
3105:     fn release_input(&self, lease: &str) {
3106:         if let Some(p) = &self.program
3107:             && let Ok(mut d) = p.display.lock()
3108:         {
3109:             d.give(lease);
3110:         }
3111:     }
3112:     fn drain(&mut self) -> Result<()> {
3113:         let epoch = (self.geometry, self.control);
3114:         let result = drain_events(
3115:             &self.x,
3116:             self.main(),
3117:             (&mut self.geometry, &mut self.control, &mut self.dead),
3118:             self.activation.as_mut(),
3119:         );
3120:         if self.program.is_some() && (result.is_err() || epoch != (self.geometry, self.control)) {
3121:             self.revoke();
3122:         }
3123:         result
3124:     }
3125:     fn refresh(&mut self) -> Result<()> {
3126:         let before = self
3127:             .program
3128:             .as_ref()
3129:             .map(|p| (p.focus, self.geometry, self.control));
3130:         let result = self.refresh_target();
3131:         let after = self
3132:             .program
3133:             .as_ref()
3134:             .map(|p| (p.focus, self.geometry, self.control));
3135:         if before.is_some() && x11::disconnected(&self.x) {
3136:             self.retire();
3137:         } else if before.is_some() && (before != after || result.is_err()) {
3138:             self.revoke();
3139:         }
3140:         result
3141:     }
3142:     fn refresh_target(&mut self) -> Result<()> {
3143:         require(!self.retired, "retired_session")?;
3144:         if self.program.is_some() {
3145:             self.dead.child_focus.get_or_insert((self.w.xid, 0));
3146:         }
3147:         self.drain()?;
3148:         if self.dead.program.is_some() {
3149:             return self.refresh_program_windows(None);
3150:         }
3151:         let Some(p) = &mut self.program else {
3152:             let w = x11::witness(&self.x, self.w.xid, self.w.pid, self.w.start_time)?;
3153:             same_target(&w, &self.w)?;
3154:             self.geometry += u64::from(w != self.w);
3155:             self.w = w;
3156:             if let Some(p) = &self.profile {
3157:                 p.witness(&self.x, &self.w, self.view.reader.is_some())?;
3158:             }
3159:             if let Some(f) = &self.fixture {
3160:                 f.profile.witness(&self.x, &self.w, true)?;
3161:             }
3162:             if let Some(b) = &self.owned_browser {
3163:                 b.profile.witness(&self.x, &self.w, true)?;
3164:             }
3165:             return self.drain();
3166:         };
3167:         let display = p.display.clone();
3168:         let stamp = {
3169:             let d = deadline_display_lock(&display)?;
3170:             (d.revision, d.focus)
3171:         };
3172:         require(stamp.0 != u64::MAX, "epoch_exhausted")?;
3173:         let (w, path) = active(&self.x, p)?;
3174:         let main = p.main.xid;
3175:         if w.xid == main {
3176:             same_target(&w, &p.main)?;
3177:         } else if w.xid == self.w.xid {
3178:             same_target(&w, &self.w)?;
3179:         }
3180:         let owners = p.owners(&self.x, &w)?;
3181:         let d = deadline_display_lock(&display)?;
3182:         require((d.revision, d.focus) == stamp, "stale_focus")?;
3183:         let x = &self.x;
3184:         let next = (w.xid != main).then_some(w.xid);
3185:         x11::grabbed(x, || {
3186:             let at = x.get_input_focus()?.reply()?.focus;
3187:             drain_events(
3188:                 x,
3189:                 main,
3190:                 (&mut self.geometry, &mut self.control, &mut self.dead),
3191:                 self.activation.as_mut(),
3192:             )?;
3193:             x11::live(x, &w, true)?;
3194:             let actual = p.focus_path(x, |pid| owners.contains_key(&pid))?;
3195:             require(
3196:                 actual == path && x.get_input_focus()?.reply()?.focus == at,
3197:                 "stale_focus",
3198:             )?;
3199:             if self.activation.is_none() {
3200:                 (self.dead.transient, ()) = switch_watch(x, self.dead.transient, next, || {
3201:                     if let Some(id) = next {
3202:                         self.dead.enroll(x, id)?;
3203:                     }
3204:                     Ok(())
3205:                 })
3206:                 .inspect_err(|_| self.dead.retain_active(main))?;
3207:                 self.dead.retain_active(main);
3208:             }
3209:             let departures = self
3210:                 .dead
3211:                 .child_focus
3212:                 .replace((w.xid, 0))
3213:                 .map_or(0, |(_, n)| n);
3214:             p.refresh_focus(
3215:                 x,
3216:                 (&self.w, &w),
3217:                 (path, stamp),
3218:                 (departures, false),
3219:                 (&mut self.geometry, &mut self.control, self.sequence != 0),
3220:             );
3221:             self.w = w;
3222:             Ok(())
3223:         })
3224:     }
3225: 
3226:     /// A selection by a client names the frame it saw. Settlement holds no grant.
3227:     fn refresh_program_windows(&mut self, select: Option<(u32, Option<&str>)>) -> Result<()> {
3228:         let x = &self.x;
3229:         let p = self.program.as_mut().unwrap();
3230:         let owned = owners(x, |pid| p.owned(pid))?;
3231:         let owns = |pid| owned.contains_key(&pid);
3232:         let display = p.display.clone();
3233:         let mut d = deadline_display_lock(&display)?;
3234:         let root = x11::root(x);
3235:         x11::grabbed(x, || {
3236:             drain_events(
3237:                 x,
3238:                 p.main.xid,
3239:                 (&mut self.geometry, &mut self.control, &mut self.dead),
3240:                 None,
3241:             )?;
3242:             self.dead.sync_program(x, &owned)?;
3243:             let windows = self.dead.program.as_mut().unwrap();
3244:             windows.retire_retyped_startup(x)?;
3245:             let focus = x.get_input_focus()?.reply()?.focus;
3246:             let top = if focus > 1 && focus != root {
3247:                 Some(x11::top(x, focus)?)
3248:             } else {
3249:                 None
3250:             };
3251:             if let Some(input) = &mut windows.input
3252:                 && top.is_some()
3253:             {
3254:                 input.foreign |= !x11::client_pid(x, focus)?.is_some_and(owns);
3255:             }
3256:             let focused = if let Some(id) = top
3257:                 && (focus == id || x11::client_pid(x, focus)?.is_some_and(owns))
3258:             {
3259:                 windows.base(x, id)?
3260:             } else {
3261:                 None
3262:             };
3263:             let unselected_focus =
3264:                 focused.is_some_and(|base| windows.unselected.contains(&base.xid));
3265:             let rehome = select.is_none()
3266:                 && (unselected_focus || top.is_none() && !windows.live.contains_key(&self.w.xid))
3267:                 && matches!(self.holder, Holder::Ai)
3268:                 && !self.uncertain;
3269:             let (target, base, with_focus) = if let Some((index, frame)) = select {
3270:                 let target = windows
3271:                     .index(index)
3272:                     .ok_or_else(|| Fault::refuse("stale_window"))?;
3273:                 let base = windows
3274:                     .base(x, target)?
3275:                     .ok_or_else(|| Fault::refuse("stale_window"))?;
3276:                 require(
3277:                     frame.is_none_or(|frame| {
3278:                         self.grant.as_ref().is_some_and(|(id, epochs)| {
3279:                             id == frame && *epochs == (self.geometry, self.control)
3280:                         })
3281:                     }) && (d.revision, d.focus) == p.focus,
3282:                     "stale_frame",
3283:                 )?;
3284:                 require(top.is_none() || focused.is_some(), "foreign_focus")?;
3285:                 require(p.focus_path(x, owns)? == p.path, "stale_focus")?;
3286:                 d.idle()?;
3287:                 require(
3288:                     x11::owned_modal(x, base.xid, owns)? == target,
3289:                     "modal_blocks_window",
3290:                 )?;
3291:                 (target, base, true)
3292:             } else if let Some(base) = focused.filter(|_| !unselected_focus) {
3293:                 (top.unwrap(), base, true)
3294:             } else {
3295:                 let mut roots = windows.live.values().collect::<Vec<_>>();
3296:                 roots.sort_unstable_by_key(|(index, w)| (w.xid != p.main.xid, *index));
3297:                 let base = roots
3298:                     .into_iter()
3299:                     .find_map(|(_, w)| {
3300:                         windows
3301:                             .base(x, w.xid)
3302:                             .map(|base| base.filter(|base| !windows.unselected.contains(&base.xid)))
3303:                             .transpose()
3304:                     })
3305:                     .transpose()?
3306:                     .ok_or_else(|| Fault::refuse("stale_target"))?;
3307:                 let target = if rehome {
3308:                     x11::owned_modal(x, base.xid, owns)?
3309:                 } else {
3310:                     base.xid
3311:                 };
3312:                 (target, base, rehome)
3313:             };
3314:             let w = owned_drawable(x, target, &owned)?;
3315:             let (_, known) = windows
3316:                 .live
3317:                 .get(&target)
3318:                 .ok_or_else(|| Fault::refuse("stale_window"))?;
3319:             same_target(&w, known)?;
3320:             let base = match windows.live.get(&base.xid) {
3321:                 Some((_, known)) => {
3322:                     let base = owned_drawable(x, base.xid, &owned)?;
3323:                     same_target(&base, known)?;
3324:                     base
3325:                 }
3326:                 // `base` has just proved the unmapped root under this grab.
3327:                 None => base.clone(),
3328:             };
3329:             // A selection without a frame is a settlement's, not a client's.
3330:             let settling = select.is_some_and(|(_, frame)| frame.is_none());
3331:             // Further dialogs of the same unshown primary keep the binding on the pinned root.
3332:             let handoff = windows.startup.as_ref().filter(|startup| {
3333:                 (select.is_none() || settling)
3334:                     && p.main.xid == startup.root.xid
3335:                     && (base.xid != startup.root.xid
3336:                         || w.xid != startup.dialog.xid && !startup.unshown())
3337:             });
3338:             let mut started = handoff.is_some();
3339:             if let Some(startup) = handoff {
3340:                 // Only the one focused primary of the process that open pinned follows its
3341:                 // startup, as the pinned root or as a replacement. A refusal leaves the binding
3342:                 // on the dialog, so every later read proves the next window again.
3343:                 require(with_focus, "stale_focus")?;
3344:                 require(
3345:                     w.xid == base.xid && startup.succeeded_by(&w) && x11::primary(x, w.xid)?,
3346:                     "stale_target",
3347:                 )?;
3348:                 if w.xid != startup.root.xid {
3349:                     for &id in windows.live.keys() {
3350:                         let unique = windows.base(x, id)?.is_none_or(|other| {
3351:                             other.xid == base.xid || windows.unselected.contains(&other.xid)
3352:                         });
3353:                         require(unique, "ambiguous_window")?;
3354:                     }
3355:                 }
3356:             }
3357:             if rehome || select.is_some() {
3358:                 d.idle()?;
3359:                 x11::owned_pixels(x, target, owns)?;
3360:                 // A tooltip can cover a window that opened under the pointer. Settlement raises
3361:                 // that window over it. Focusing it below still refuses any foreign cover.
3362:                 let proved = |pid| !settling && same_process(&owned, pid);
3363:                 x11::program_popups(x, &w, proved, |id| {
3364:                     Ok(settling || windows.live.contains_key(&id))
3365:                 })?;
3366:                 let revision = d.revision;
3367:                 let moved = checked_focus_program(x, &w, &mut d, &owned);
3368:                 if let Some(input) = &mut windows.input {
3369:                     input.revision += d.revision - revision;
3370:                 }
3371:                 moved?;
3372:             }
3373:             let path = if with_focus {
3374:                 let path = x11::owned_focus(x, base.xid, owns)?;
3375:                 require(
3376:                     path.first().is_some_and(|entry| entry.0 == target),
3377:                     "stale_focus",
3378:                 )?;
3379:                 path
3380:             } else {
3381:                 vec![]
3382:             };
3383:             if select.is_some() {
3384:                 windows.unselected.remove(&base.xid);
3385:                 started |= windows.startup.as_ref().is_some_and(|startup| {
3386:                     w.xid == startup.root.xid && w.xid != startup.dialog.xid
3387:                 });
3388:             }
3389:             if started {
3390:                 windows.startup = None;
3391:             }
3392:             let stamp = (d.revision, d.focus);
3393:             windows.active = path.iter().map(|(id, _, _)| *id).collect();
3394:             let departures = self
3395:                 .dead
3396:                 .child_focus
3397:                 .replace((w.xid, 0))
3398:                 .map_or(0, |(_, n)| n);
3399:             p.refresh_focus(
3400:                 x,
3401:                 (&self.w, &w),
3402:                 (path, stamp),
3403:                 (departures, rehome || select.is_some()),
3404:                 (&mut self.geometry, &mut self.control, self.sequence != 0),
3405:             );
3406:             p.main = base;
3407:             self.w = w;
3408:             Ok(())
3409:         })
3410:     }
3411: 
3412:     fn select_program_window(&mut self, frame: &str, index: u32) -> Result<Output> {
3413:         require(!self.retired, "retired_session")?;
3414:         require(self.dead.program.is_some(), "not_program")?;
3415:         self.holder.ai()?;
3416:         require(!self.uncertain, "delivery_uncertain")?;
3417:         let result = self.refresh_program_windows(Some((index, Some(frame))));
3418:         let drained = self.drain();
3419:         self.revoke();
3420:         result?;
3421:         drained?;
3422:         Ok(json_output(
3423:             json!({"index":index,"focus":self.w.xid,"frame_id":frame,"control_epoch":self.control}),
3424:         ))
3425:     }
3426: 
3427:     /// The last checked input, while only this resident moved the focus since its ACK.
```
