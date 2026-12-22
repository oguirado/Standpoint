# src/x11.rs, lines 2531 to 3194, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/x11.rs

```text
2531:     pub(crate) struct Certificate {
2532:         /// The DAMAGE object of this tracker, scoped to its reader.
2533:         pub generation: u32,
2534:         pub drawable: u32,
2535:         pub receiver: u32,
2536:         pub point: (i16, i16),
2537:         pub pixel: (u16, u16),
2538:         pub region: Region,
2539:         pub geometry_epoch: u64,
2540:         pub armed_ns: u64,
2541:         /// The later of the baseline capture and the last accounted input.
2542:         pub since_ns: u64,
2543:         pub sealed_ns: u64,
2544:         pub rested_ns: u64,
2545:         pub events: usize,
2546:         pub repaints: u32,
2547:         pub button: u8,
2548:     }
2549: 
2550:     #[derive(Clone, Default, Debug, Serialize)]
2551:     pub(crate) struct Audit {
2552:         pub generation: u32,
2553:         pub drawable: u32,
2554:         pub armed_ns: u64,
2555:         pub events: usize,
2556:         /// Own paint of known extent that stayed outside R.
2557:         pub repaints: u32,
2558:         /// Own paint inside R that ended a baseline.
2559:         pub resets: u32,
2560:         pub anchors: u32,
2561:         pub presses: u32,
2562:         pub credits: u32,
2563:         pub invalid: Option<&'static str>,
2564:         pub invalid_ns: Option<u64>,
2565:         pub lost: Option<&'static str>,
2566:         pub note_ns: u64,
2567:         pub anchor_ns: u64,
2568:         pub check_ns: u64,
2569:         pub retired: Option<bool>,
2570:     }
2571: 
2572:     struct Anchor {
2573:         /// A request sent before the capture. Own paint the server reports at
2574:         /// or after it is later than these pixels, or indistinguishable.
2575:         mark: SequenceNumber,
2576:         at: Instant,
2577:         at_ns: u64,
2578:         rgb: Vec<u8>,
2579:     }
2580: 
2581:     pub(crate) struct Rest {
2582:         pub audit: Audit,
2583:         reader: std::sync::Weak<X>,
2584:         witness: Witness,
2585:         hit: Hit,
2586:         pixel: (u16, u16),
2587:         geometry: Vec<[i32; 5]>,
2588:         geometry_epoch: u64,
2589:         region: Region,
2590:         map: Vec<u8>,
2591:         device: (u16, u16),
2592:         opcode: u8,
2593:         event_type: u8,
2594:         damage: u32,
2595:         // The masks this reader held before, to give back what was added.
2596:         masks: Vec<(u32, EventMask)>,
2597:         raw: bool,
2598:         armed: Instant,
2599:         anchor: Option<Anchor>,
2600:         input: Option<Instant>,
2601:         // The raw edges of this reader's own checked press, in order.
2602:         owed: Vec<(bool, u8)>,
2603:         own: Vec<u16>,
2604:     }
2605: 
2606:     fn after(sequence: u16, mark: SequenceNumber) -> bool {
2607:         sequence.wrapping_sub(mark as u16) < 0x8000
2608:     }
2609: 
2610:     impl Rest {
2611:         /// Call under the grab that has just validated the pointer on `hit`
2612:         /// and is about to press. A failure leaves the reader as it was.
2613:         pub(crate) fn arm(
2614:             reader: &std::sync::Arc<X>,
2615:             w: &Witness,
2616:             hit: &Hit,
2617:             pixel: (u16, u16),
2618:             region: Region,
2619:             geometry_epoch: u64,
2620:         ) -> Result<Self> {
2621:             let x = reader.as_ref();
2622:             let (left, top, width, height) = region;
2623:             require(
2624:                 pixel.0.checked_sub(left).is_some_and(|dx| dx < width)
2625:                     && pixel.1.checked_sub(top).is_some_and(|dy| dy < height)
2626:                     && hit.windows.first() == Some(&w.xid),
2627:                 "rest_binding",
2628:             )?;
2629:             let unavailable = || Fault::refuse("rest_unavailable");
2630:             let extension = x.extension_information("DAMAGE")?.ok_or_else(unavailable)?;
2631:             let version =
2632:                 ext_reply(x, &ext_words::<12>(extension.major_opcode, 0, &[1]))?.raw_reply()?;
2633:             require(
2634:                 version.len() == 32 && wire_u32(&version, 8) == 1,
2635:                 "rest_unavailable",
2636:             )?;
2637:             x.extension_information(xinput::X11_EXTENSION_NAME)?
2638:                 .ok_or_else(unavailable)?;
2639:             let xi = xinput::xi_query_version(x, 2, 1)?.reply()?;
2640:             require(
2641:                 (xi.major_version, xi.minor_version) >= (2, 1),
2642:                 "rest_unavailable",
2643:             )?;
2644:             let map = x.get_pointer_mapping()?.reply()?.map;
2645:             require(map.first() == Some(&1), "unsupported_button")?;
2646:             let device = xtest_device(x, true)?;
2647:             let pointer = x.query_pointer(root(x))?.reply()?;
2648:             require(
2649:                 pointer.same_screen
2650:                     && (pointer.root_x, pointer.root_y) == hit.point
2651:                     && u16::from(pointer.mask) == 0,
2652:                 "input_state_changed",
2653:             )?;
2654:             let mut rest = Self {
2655:                 audit: Audit {
2656:                     drawable: w.xid,
2657:                     armed_ns: mono_ns(),
2658:                     ..Audit::default()
2659:                 },
2660:                 reader: std::sync::Arc::downgrade(reader),
2661:                 witness: w.clone(),
2662:                 hit: Hit {
2663:                     point: hit.point,
2664:                     windows: hit.windows.clone(),
2665:                 },
2666:                 pixel,
2667:                 geometry: hit.geometry(x)?,
2668:                 geometry_epoch,
2669:                 region,
2670:                 map,
2671:                 device,
2672:                 opcode: extension.major_opcode,
2673:                 event_type: extension.first_event,
2674:                 damage: 0,
2675:                 masks: Vec::new(),
2676:                 raw: false,
2677:                 armed: Instant::now(),
2678:                 anchor: None,
2679:                 input: None,
2680:                 owed: Vec::new(),
2681:                 own: Vec::new(),
2682:             };
2683:             if let Err(error) = rest.subscribe(x) {
2684:                 rest.retire(x);
2685:                 return Err(error);
2686:             }
2687:             rest.armed = Instant::now();
2688:             Ok(rest)
2689:         }
2690: 
2691:         fn subscribe(&mut self, x: &X) -> Result<()> {
2692:             let windows = self.hit.windows.iter().map(|&id| (id, mask()));
2693:             for (id, wanted) in windows.chain([(root(x), root_mask())]).collect::<Vec<_>>() {
2694:                 let prior = x
2695:                     .get_window_attributes(id)?
2696:                     .reply()
2697:                     .map_err(|e| target_error(id, e))?
2698:                     .your_event_mask;
2699:                 self.masks.push((id, prior));
2700:                 x.change_window_attributes(
2701:                     id,
2702:                     &ChangeWindowAttributesAux::new().event_mask(prior | wanted),
2703:                 )?
2704:                 .check()
2705:                 .map_err(|e| target_error(id, e))?;
2706:             }
2707:             self.raw = true;
2708:             xinput::xi_select_events(x, root(x), &raw_masks())?.check()?;
2709:             // RawRectangles on the witnessed drawable: every paint to it or to
2710:             // an inferior, in its own coordinates.
2711:             let id = x.generate_id().map_err(Fault::runtime)?;
2712:             let create = ext_words::<16>(self.opcode, 1, &[id, self.witness.xid]);
2713:             self.damage = id;
2714:             self.audit.generation = id;
2715:             ext_void(x, &create)?.check()?;
2716:             Ok(())
2717:         }
2718: 
2719:         fn wanted(&self, x: &X, id: u32) -> EventMask {
2720:             if id == root(x) { root_mask() } else { mask() }
2721:         }
2722: 
2723:         /// Give back the masks, the raw selection and the DAMAGE object.
2724:         /// Only what this tracker added is removed.
2725:         pub(crate) fn retire(&mut self, x: &X) -> Audit {
2726:             let mut clean = true;
2727:             if self.damage != 0 {
2728:                 clean &= ext_void(x, &ext_words::<8>(self.opcode, 2, &[self.damage]))
2729:                     .map_err(ReplyError::from)
2730:                     .and_then(|request| request.check())
2731:                     .is_ok()
2732:                     || self.audit.lost == Some("lost_damage");
2733:                 self.damage = 0;
2734:             }
2735:             if std::mem::take(&mut self.raw) {
2736:                 let none = raw_masks().map(|mut m| {
2737:                     m.mask = vec![xinput::XIEventMask::from(0u32)];
2738:                     m
2739:                 });
2740:                 clean &= xinput::xi_select_events(x, root(x), &none)
2741:                     .map_err(ReplyError::from)
2742:                     .and_then(|request| request.check())
2743:                     .is_ok();
2744:             }
2745:             for (id, prior) in std::mem::take(&mut self.masks) {
2746:                 let added = u32::from(self.wanted(x, id)) & !u32::from(prior);
2747:                 let restored = (|| -> Result<bool> {
2748:                     let current = x.get_window_attributes(id)?.reply()?.your_event_mask;
2749:                     let next = EventMask::from(u32::from(current) & !added);
2750:                     x.change_window_attributes(
2751:                         id,
2752:                         &ChangeWindowAttributesAux::new().event_mask(next),
2753:                     )?
2754:                     .check()?;
2755:                     Ok(x.get_window_attributes(id)?.reply()?.your_event_mask == next)
2756:                 })();
2757:                 // A window that is gone holds no mask.
2758:                 clean &= match restored {
2759:                     Ok(same) => same,
2760:                     Err(error) => {
2761:                         error.code == "stale_target" || xres_vanished(x, id).unwrap_or(false)
2762:                     }
2763:                 };
2764:             }
2765:             self.audit.invalid.get_or_insert("retired");
2766:             self.audit.retired = Some(clean);
2767:             self.audit.clone()
2768:         }
2769: 
2770:         pub(crate) fn invalidate(&mut self, why: &'static str) {
2771:             if self.audit.invalid.is_none() {
2772:                 self.audit.invalid = Some(why);
2773:                 self.audit.invalid_ns = Some(mono_ns());
2774:             }
2775:             self.anchor = None;
2776:         }
2777: 
2778:         fn lost(&mut self, why: &'static str) -> Fault {
2779:             self.audit.lost.get_or_insert(why);
2780:             self.invalidate(why);
2781:             Fault::refuse("rest_coverage")
2782:         }
2783: 
2784:         /// This reader's own checked press and release come next.
2785:         pub(crate) fn pressed(&mut self, button: u8) {
2786:             self.owed = vec![(true, button), (false, button)];
2787:             self.own.clear();
2788:             self.anchor = None;
2789:             self.audit.presses += 1;
2790:         }
2791: 
2792:         pub(crate) fn wants_anchor(&self) -> bool {
2793:             self.audit.invalid.is_none() && self.owed.is_empty() && self.anchor.is_none()
2794:         }
2795: 
2796:         /// A fresh baseline of R. Paint already drained is older than it.
2797:         pub(crate) fn anchor(&mut self, x: &X) -> Result<()> {
2798:             let started = Instant::now();
2799:             require(
2800:                 std::ptr::eq(self.reader.as_ptr(), x),
2801:                 "display_peer_mismatch",
2802:             )?;
2803:             // Never a NoOperation: those mark a recorded bracket.
2804:             let mark = x.get_input_focus()?;
2805:             let (mark, _) = (mark.sequence_number(), mark.reply()?);
2806:             let rgb = captured_region(x, &self.witness, self.region)?;
2807:             self.anchor = Some(Anchor {
2808:                 mark,
2809:                 at: Instant::now(),
2810:                 at_ns: mono_ns(),
2811:                 rgb,
2812:             });
2813:             self.audit.anchors += 1;
2814:             self.audit.anchor_ns += started.elapsed().as_nanos() as u64;
2815:             Ok(())
2816:         }
2817: 
2818:         fn button(&mut self, press: bool, e: &xinput::RawButtonPressEvent) {
2819:             let own = self
2820:                 .owed
2821:                 .first()
2822:                 .is_some_and(|&(edge, button)| edge == press && e.detail == u32::from(button))
2823:                 && e.sourceid == self.device.1
2824:                 && (e.deviceid == self.device.0 || e.deviceid == self.device.1);
2825:             if own {
2826:                 self.owed.remove(0);
2827:                 self.own.push(e.sequence);
2828:                 self.input = Some(Instant::now());
2829:                 self.anchor = None;
2830:             } else {
2831:                 self.invalidate("button");
2832:             }
2833:         }
2834: 
2835:         fn paint(&mut self, raw: &[u8]) {
2836:             if raw.len() != 32 || wire_u32(raw, 8) != self.damage {
2837:                 // Another subscription on this reader reports the same paint.
2838:                 if raw.len() != 32 {
2839:                     self.invalidate("damage_extent");
2840:                 }
2841:                 return;
2842:             }
2843:             let w = &self.witness;
2844:             let (x, y, width, height) = (
2845:                 wire_u16(raw, 16),
2846:                 wire_u16(raw, 18),
2847:                 wire_u16(raw, 20),
2848:                 wire_u16(raw, 22),
2849:             );
2850:             if raw[1] & 0x7f != 0
2851:                 || wire_u32(raw, 4) != w.xid
2852:                 || (wire_u16(raw, 28), wire_u16(raw, 30)) != (w.width, w.height)
2853:                 || width == 0
2854:                 || height == 0
2855:                 || x.checked_add(width).is_none_or(|right| right > w.width)
2856:                 || y.checked_add(height).is_none_or(|bottom| bottom > w.height)
2857:             {
2858:                 self.invalidate("damage_extent");
2859:                 return;
2860:             }
2861:             let (left, top, wide, high) = self.region;
2862:             let inside = u32::from(x) < u32::from(left) + u32::from(wide)
2863:                 && u32::from(left) < u32::from(x) + u32::from(width)
2864:                 && u32::from(y) < u32::from(top) + u32::from(high)
2865:                 && u32::from(top) < u32::from(y) + u32::from(height);
2866:             if !inside {
2867:                 self.audit.repaints += 1;
2868:             } else if self
2869:                 .anchor
2870:                 .as_ref()
2871:                 .is_some_and(|anchor| after(wire_u16(raw, 2), anchor.mark))
2872:             {
2873:                 self.anchor = None;
2874:                 self.audit.resets += 1;
2875:             }
2876:         }
2877: 
2878:         /// Every event the reader drains, in its order.
2879:         pub(crate) fn note(&mut self, event: &Event) {
2880:             let started = Instant::now();
2881:             self.audit.events += 1;
2882:             if self.audit.events > MAX_EVENTS {
2883:                 self.invalidate("overflow");
2884:             }
2885:             if event.raw_response_type() & 0x80 != 0 {
2886:                 self.invalidate("synthetic");
2887:             } else {
2888:                 match event {
2889:                     Event::Unknown(raw) if raw.first() == Some(&self.event_type) => self.paint(raw),
2890:                     Event::MotionNotify(_) => self.invalidate("motion"),
2891:                     Event::EnterNotify(c) | Event::LeaveNotify(c) => {
2892:                         // Only the implicit grab of the accounted press may
2893:                         // cross, and never with a normal crossing.
2894:                         if c.mode == NotifyMode::NORMAL || !self.own.contains(&c.sequence) {
2895:                             self.invalidate("crossing");
2896:                         }
2897:                     }
2898:                     Event::XinputRawMotion(_) => self.invalidate("raw_motion"),
2899:                     Event::XinputRawButtonPress(e) => self.button(true, e),
2900:                     Event::XinputRawButtonRelease(e) => self.button(false, e),
2901:                     Event::XinputRawKeyPress(_) | Event::XinputRawKeyRelease(_) => {
2902:                         self.invalidate("key")
2903:                     }
2904:                     Event::XinputHierarchy(_) | Event::XinputDeviceChanged(_) => {
2905:                         self.invalidate("device")
2906:                     }
2907:                     Event::MappingNotify(_) => self.invalidate("mapping"),
2908:                     Event::FocusIn(_) | Event::FocusOut(_) => self.invalidate("focus"),
2909:                     Event::CirculateNotify(_)
2910:                     | Event::ConfigureNotify(_)
2911:                     | Event::CreateNotify(_)
2912:                     | Event::DestroyNotify(_)
2913:                     | Event::GravityNotify(_)
2914:                     | Event::MapNotify(_)
2915:                     | Event::ReparentNotify(_)
2916:                     | Event::UnmapNotify(_)
2917:                     | Event::VisibilityNotify(_) => self.invalidate("topology"),
2918:                     // A property is no part of the hit, the input or the pixels.
2919:                     Event::PropertyNotify(_) => {}
2920:                     Event::Error(_) => self.invalidate("error"),
2921:                     _ => self.invalidate("unaccounted"),
2922:                 }
2923:             }
2924:             self.audit.note_ns += started.elapsed().as_nanos() as u64;
2925:         }
2926: 
2927:         /// The round trips of the final guard. Call under the grab of the
2928:         /// press with the hit that grab resolved, then drain the reader and
2929:         /// only then `seal`.
2930:         pub(crate) fn check(
2931:             &mut self,
2932:             x: &X,
2933:             w: &Witness,
2934:             hit: Option<&Hit>,
2935:             pixel: (u16, u16),
2936:             region: Region,
2937:             geometry_epoch: u64,
2938:         ) -> Result<()> {
2939:             let started = Instant::now();
2940:             let result = self.checked(x, w, hit, pixel, region, geometry_epoch);
2941:             self.audit.check_ns += started.elapsed().as_nanos() as u64;
2942:             result
2943:         }
2944: 
2945:         fn checked(
2946:             &mut self,
2947:             x: &X,
2948:             w: &Witness,
2949:             hit: Option<&Hit>,
2950:             pixel: (u16, u16),
2951:             region: Region,
2952:             geometry_epoch: u64,
2953:         ) -> Result<()> {
2954:             require(
2955:                 std::ptr::eq(self.reader.as_ptr(), x),
2956:                 "display_peer_mismatch",
2957:             )?;
2958:             require(self.audit.invalid.is_none(), "rest_invalidated")?;
2959:             require(
2960:                 self.witness == *w
2961:                     && self.region == region
2962:                     && self.pixel == pixel
2963:                     && self.geometry_epoch == geometry_epoch,
2964:                 "rest_binding",
2965:             )?;
2966:             require(hit == Some(&self.hit), "stale_hover_receiver")?;
2967:             require(self.hit.geometry(x)? == self.geometry, "stale_geometry")?;
2968:             live_identity(x, w)?;
2969:             let pointer = x.query_pointer(root(x))?.reply()?;
2970:             require(
2971:                 pointer.same_screen
2972:                     && (pointer.root_x, pointer.root_y) == self.hit.point
2973:                     && u16::from(pointer.mask) == 0,
2974:                 "rest_pointer",
2975:             )?;
2976:             require(
2977:                 x.get_pointer_mapping()?.reply()?.map == self.map,
2978:                 "unsupported_button",
2979:             )?;
2980:             require(
2981:                 xtest_device(x, true)? == self.device,
2982:                 "invalid_input_device",
2983:             )?;
2984:             match LOSE.take() {
2985:                 Some("damage") => {
2986:                     ext_void(x, &ext_words::<8>(self.opcode, 2, &[self.damage]))?.check()?;
2987:                 }
2988:                 Some("mask") => {
2989:                     let id = *self.hit.windows.last().unwrap();
2990:                     let current = x.get_window_attributes(id)?.reply()?.your_event_mask;
2991:                     let kept = u32::from(current) & !u32::from(EventMask::POINTER_MOTION);
2992:                     let aux = ChangeWindowAttributesAux::new().event_mask(EventMask::from(kept));
2993:                     x.change_window_attributes(id, &aux)?.check()?;
2994:                 }
2995:                 Some("raw") => {
2996:                     let none = raw_masks().map(|mut m| {
2997:                         m.mask = vec![xinput::XIEventMask::from(0u32)];
2998:                         m
2999:                     });
3000:                     xinput::xi_select_events(x, root(x), &none)?.check()?;
3001:                 }
3002:                 _ => {}
3003:             }
3004:             // A checked DamageSubtract proves the subscription is still live.
3005:             match ext_void(x, &ext_words::<16>(self.opcode, 3, &[self.damage]))?.check() {
3006:                 Ok(()) => (),
3007:                 Err(ReplyError::X11Error(_)) => return Err(self.lost("lost_damage")),
3008:                 Err(error) => return Err(error.into()),
3009:             }
3010:             for i in 0..self.masks.len() {
3011:                 let id = self.masks[i].0;
3012:                 let wanted = self.wanted(x, id);
3013:                 let held = x
3014:                     .get_window_attributes(id)?
3015:                     .reply()
3016:                     .map_err(|e| target_error(id, e))?
3017:                     .your_event_mask;
3018:                 if held & wanted != wanted {
3019:                     return Err(self.lost("lost_mask"));
3020:                 }
3021:             }
3022:             let selected = xinput::xi_get_selected_events(x, root(x))?.reply()?.masks;
3023:             let covered = raw_masks().iter().all(|wanted| {
3024:                 let bits = wanted.mask.iter().fold(0, |all, &m| all | u32::from(m));
3025:                 selected.iter().any(|held| {
3026:                     held.deviceid == wanted.deviceid
3027:                         && held.mask.iter().fold(0, |all, &m| all | u32::from(m)) & bits == bits
3028:                 })
3029:             });
3030:             if !covered {
3031:                 return Err(self.lost("lost_raw"));
3032:             }
3033:             // The 16-bit order of an event against the baseline holds only
3034:             // while fewer than half its range of requests separates them.
3035:             let now = x.get_input_focus()?;
3036:             let (now, _) = (now.sequence_number(), now.reply()?);
3037:             if self
3038:                 .anchor
3039:                 .as_ref()
3040:                 .is_some_and(|anchor| now.saturating_sub(anchor.mark) >= 0x8000)
3041:             {
3042:                 return Err(self.lost("lost_order"));
3043:             }
3044:             Ok(())
3045:         }
3046: 
3047:         /// No I/O. `pixels` is the whole pre-button R of this grab, captured
3048:         /// before `check`, with the reader drained since.
3049:         pub(crate) fn seal(&mut self, pixels: &[u8]) -> Result<Certificate> {
3050:             require(self.audit.invalid.is_none(), "rest_invalidated")?;
3051:             require(self.owed.is_empty(), "rest_input_pending")?;
3052:             let anchor = self
3053:                 .anchor
3054:                 .as_ref()
3055:                 .ok_or_else(|| Fault::refuse("rest_unanchored"))?;
3056:             require(anchor.rgb == pixels, "rest_pixels")?;
3057:             let now = Instant::now();
3058:             require(now.duration_since(anchor.at) <= EXPIRY, "rest_expired")?;
3059:             let (since, since_ns) = match self.input {
3060:                 Some(input) if input > anchor.at => (
3061:                     input,
3062:                     anchor.at_ns + input.duration_since(anchor.at).as_nanos() as u64,
3063:                 ),
3064:                 _ => (anchor.at, anchor.at_ns),
3065:             };
3066:             let rested = now.duration_since(since.max(self.armed));
3067:             require(rested >= REST, "rest_short")?;
3068:             self.audit.credits += 1;
3069:             Ok(Certificate {
3070:                 generation: self.damage,
3071:                 drawable: self.witness.xid,
3072:                 receiver: *self.hit.windows.last().unwrap(),
3073:                 point: self.hit.point,
3074:                 pixel: self.pixel,
3075:                 region: self.region,
3076:                 geometry_epoch: self.geometry_epoch,
3077:                 armed_ns: self.audit.armed_ns,
3078:                 since_ns,
3079:                 sealed_ns: mono_ns(),
3080:                 rested_ns: rested.as_nanos() as u64,
3081:                 events: self.audit.events,
3082:                 repaints: self.audit.repaints,
3083:                 button: 1,
3084:             })
3085:         }
3086:     }
3087: 
3088:     impl Drop for Rest {
3089:         /// A tracker dropped without `retire`, on an early exit or an unwind,
3090:         /// still gives its subscriptions back while its reader lives.
3091:         fn drop(&mut self) {
3092:             if (self.damage != 0 || self.raw || !self.masks.is_empty())
3093:                 && let Some(x) = self.reader.upgrade()
3094:             {
3095:                 self.retire(&x);
3096:             }
3097:         }
3098:     }
3099: 
3100:     /// Two checked NoOperation requests around the press and the release.
3101:     /// The server records both with their sequence numbers.
3102:     #[derive(Clone, Copy, Debug)]
3103:     pub(crate) struct Markers(u32, u32);
3104: 
3105:     /// What this client sends between the markers: the first marker's own
3106:     /// round trip, then the press and the release with one round trip each.
3107:     const ENCLOSED: u32 = 5;
3108: 
3109:     /// Exactly one checked press and one checked release of a button the
3110:     /// pointer already rests on, between two markers. The release follows a
3111:     /// failed press. Each request completes before the next is sent: this
3112:     /// X.Org build corrupts its heap when a recorded marker shares a batch
3113:     /// with XTEST input.
3114:     pub(crate) fn press_release(x: &X, button: u8, point: (i16, i16)) -> Result<Markers> {
3115:         let mutant = MUTANT.take();
3116:         let fake = |kind| -> Result<(SequenceNumber, Result<()>)> {
3117:             let request = xtest::fake_input(x, kind, button, 0, root(x), 0, 0, 0)?;
3118:             let sequence = request.sequence_number();
3119:             Ok((sequence, request.check().map_err(Fault::from)))
3120:         };
3121:         if mutant == Some("motion") {
3122:             // The count between the markers still holds.
3123:             inject(x, MOTION_NOTIFY_EVENT, 0, point)?;
3124:         }
3125:         let first = record_marker(x)?;
3126:         if mutant == Some("extra") {
3127:             inject(x, MOTION_NOTIFY_EVENT, 0, point)?;
3128:         }
3129:         let (press, pressed) = fake(BUTTON_PRESS_EVENT)?;
3130:         let (release, released) = if mutant == Some("held") {
3131:             (press + 2, Ok(()))
3132:         } else {
3133:             fake(BUTTON_RELEASE_EVENT)?
3134:         };
3135:         pressed.and(released)?;
3136:         let last = record_marker(x)?;
3137:         let pointer = x.query_pointer(root(x))?.reply()?;
3138:         require(u16::from(pointer.mask) == 0, "pointer_release_unproved")?;
3139:         require(
3140:             pointer.same_screen && (pointer.root_x, pointer.root_y) == point,
3141:             MOTION,
3142:         )?;
3143:         require(
3144:             press as u32 == first.wrapping_add(2)
3145:                 && release == press + 2
3146:                 && last.wrapping_sub(first) == ENCLOSED + 1,
3147:             REQUESTS,
3148:         )?;
3149:         Ok(Markers(first, last))
3150:     }
3151: 
3152:     /// What the server recorded inside the bracket.
3153:     #[derive(Clone, Debug, Serialize)]
3154:     pub(crate) struct Proof {
3155:         /// Input requests of this client between its two inner markers: the
3156:         /// checked press and the checked release.
3157:         pub requests: u32,
3158:         /// Every request the server read from this client between them.
3159:         pub enclosed: u32,
3160:         /// Core or XI2 button edges delivered to the scoped receiver.
3161:         pub delivered: usize,
3162:     }
3163: 
3164:     impl InputRecord {
3165:         pub(crate) fn start_rest(connect: impl FnOnce() -> Result<X>) -> Result<Self> {
3166:             Self::open(connect, true)
3167:         }
3168:     }
3169: 
3170:     // A normal crossing or any motion delivered to a client moved the pointer
3171:     // or the windows under it. The implicit grab of a press crosses otherwise.
3172:     fn motion_free(mut data: &[u8], xi: u8, headers_only: bool) -> Result<()> {
3173:         while !data.is_empty() {
3174:             require(data.len() >= 32, "invalid_input_record")?;
3175:             let (len, kind, mode) = if data[0] & 0x7f == GE_GENERIC_EVENT {
3176:                 let wire = 32 + 4 * wire_u32(data, 4) as usize;
3177:                 let len = if headers_only { 32 } else { wire };
3178:                 let kind = if data[1] == xi { wire_u16(data, 8) } else { 0 };
3179:                 (len, kind, data[18])
3180:             } else {
3181:                 (32, u16::from(data[0] & 0x7f), data[30])
3182:             };
3183:             require(data.len() >= len, "invalid_input_record")?;
3184:             let moved = match kind {
3185:                 6 | 17 => true,
3186:                 7 | 8 => mode == 0,
3187:                 _ => false,
3188:             };
3189:             require(!moved, MOTION)?;
3190:             data = &data[len..];
3191:         }
3192:         Ok(())
3193:     }
3194: 
```
