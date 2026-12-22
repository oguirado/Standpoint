# standpoint/coordinator.py, lines 2566 to 3091, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/coordinator.py

```text
2566:     def _validate_native_terminal(self, proposal, body, sha, reply):
2567:         require(isinstance(reply, dict) and isinstance(reply.get("terminal"), dict), "invalid proposal terminal")
2568:         action = body["decision"]["action"]
2569:         visual = self.kind == "program" or action["kind"] in RASTER_ACTIONS
2570:         checked = program_reply(reply, action) if visual else reply
2571:         validate_proposal_reply(checked, body, expected_digest=sha)
2572:         terminal = reply["terminal"]
2573:         if terminal["status"] == "refused":
2574:             require(type(terminal["dispatch_count"]) is int and terminal["dispatch_count"] == 0
2575:                     and isinstance(terminal.get("reason"), str) and bool(terminal["reason"].strip())
2576:                     and terminal.get("ack") is None and terminal.get("effect") is None
2577:                     and ("before" not in terminal or self._issued_before(terminal["before"], proposal)),
2578:                     "contradictory refusal")
2579:         elif terminal["status"] == "unknown":
2580:             require("before" not in terminal or self._issued_before(terminal["before"], proposal),
2581:                     "foreign attempt before")
2582:         return terminal
2583: 
2584:     def _terminal(self, proposal, settled):
2585:         body = settled.native_body
2586:         sha = self._native_digest(proposal, body)
2587:         return self._validate_native_terminal(proposal, body, sha, settled.native_reply)
2588: 
2589:     @staticmethod
2590:     def _follows(frame, original, previous, epoch):
2591:         return (isinstance(frame, dict)
2592:                 and all(type(frame.get(key)) is type(original[key]) and frame[key] == original[key]
2593:                         for key in _WINDOW_KEYS)
2594:                 and isinstance(frame.get("frame_id"), str) and frame["frame_id"].strip()
2595:                 and frame["frame_id"] not in (original["frame_id"], previous["frame_id"])
2596:                 and wire.sha256(frame.get("sha256"))
2597:                 and wire.positive(frame.get("control_epoch")) and frame["control_epoch"] == epoch
2598:                 and wire.positive(frame.get("sequence")) and frame["sequence"] > previous["sequence"])
2599: 
2600:     def _frame_matches(self, frame, publication, meta):
2601:         binding = wire.Binding(self.allocation.run_id, self.session.id, hex(meta["xid"]), 1, 1,
2602:                                self.allocation.incarnation)
2603:         return (frame == wire.Frame(binding, meta["frame_id"], meta["sequence"], meta["sha256"])
2604:                 and publication == replace(binding, generation=meta["sequence"], control_epoch=meta["control_epoch"]))
2605: 
2606:     def _retry_program_read(self, call, *, deadline=None):
2607:         """Retry a read-only Program frame check across transient viewer contention."""
2608:         closing = getattr(self, "closing", None)
2609:         stopping = getattr(self, "stopping", None)
2610: 
2611:         def halted():
2612:             return (closing is not None and closing.is_set()) or (stopping is not None and stopping.is_set())
2613: 
2614:         if halted():
2615:             raise ParentDeadline("session_closing")
2616:         start = time.monotonic()
2617:         has_deadline = deadline is not None and deadline != math.inf
2618:         if has_deadline and not start < deadline:
2619:             raise ParentDeadline("deadline")
2620:         cutoff = start + _PROGRAM_BUSY_RETRY_SECONDS
2621:         if has_deadline:
2622:             cutoff = min(deadline, cutoff)
2623:         while True:
2624:             if halted():
2625:                 raise ParentDeadline("session_closing")
2626:             try:
2627:                 result = call()
2628:             except (OSError, ValueError) as error:
2629:                 if isinstance(error, BlockingIOError) or isinstance(error.__cause__, BlockingIOError):
2630:                     raise
2631:                 if "session_busy" not in (getattr(error, "code", None), getattr(error.__cause__, "code", None)):
2632:                     raise
2633:                 if halted():
2634:                     raise ParentDeadline("session_closing") from error
2635:                 now = time.monotonic()
2636:                 if has_deadline and not now < deadline:
2637:                     raise ParentDeadline("deadline") from error
2638:                 if now >= cutoff:
2639:                     raise
2640:                 pause = min(_PROGRAM_BUSY_PAUSE, cutoff - now)
2641:                 if closing is not None:
2642:                     woke = closing.wait(pause)
2643:                 else:
2644:                     time.sleep(pause)
2645:                     woke = False
2646:                 if woke or halted():
2647:                     raise ParentDeadline("session_closing") from error
2648:                 now = time.monotonic()
2649:                 if has_deadline and not now < deadline:
2650:                     raise ParentDeadline("deadline") from error
2651:                 if now >= cutoff:
2652:                     raise
2653:             else:
2654:                 if halted():
2655:                     raise ParentDeadline("session_closing")
2656:                 return result
2657: 
2658:     def _probe_program(self, proposal, *, document=None, readback=None, deadline=None,
2659:                        control=False, retain=None, sample=None):
2660:         begin_ns = _shadow_clock()
2661:         with _dispatch_span("discarded_capture"):
2662:             frame = self.session.capture()
2663:         meta = None
2664:         try:
2665:             meta, rgb, _ = describe_native_frame(frame)
2666:             current = self._retry_program_read(
2667:                 lambda: program_window(self.session, self.allocation.binding["binding"], meta,
2668:                                        project=_program_window),
2669:                 deadline=deadline,
2670:             )
2671:             require(proposal.window is not None and _same_drawable(proposal.window, current),
2672:                     "Program settlement drawable changed")
2673:             require(document is None or document.matches(current), "Program document changed")
2674:             projection_frame = (
2675:                 _BoundedProgramProjection(frame, deadline, retry=self._retry_program_read)
2676:                 if callable(getattr(frame, "program_editable", None))
2677:                 else frame
2678:             )
2679:             if readback is not None:
2680:                 if control:
2681:                     witness, _, ax = _program_witness(projection_frame, meta)
2682:                     if ax.get("ax_readiness") == "pending":
2683:                         return meta, None
2684:                     require(witness is not None, "Program AX receiver changed")
2685:                 read_deadline = deadline
2686:                 if (scale := getattr(proposal, "scale", None)) is not None:
2687:                     child = time.monotonic() + 1.5 * scale
2688:                     read_deadline = child if deadline is None else min(deadline, child)
2689:                 controls = (readback.read(current) if read_deadline is None
2690:                             else readback.read(current, deadline=read_deadline))
2691:                 rechecked = self._retry_program_read(lambda: readback.window(meta), deadline=deadline)
2692:                 require(rechecked == current, "Program control readback is stale")
2693:                 if sample is not None:
2694:                     # Copy the private observer's crop while this frame and readback are joined.
2695:                     sample(meta, rgb, begin_ns)
2696:                 if retain is not None:
2697:                     retain(meta["frame_id"])
2698:                     frame = None
2699:                 return meta, controls
2700:             raw, witness, reason, _ = _read_program_witness(projection_frame, meta)
2701:             edit, _ = _edit_witness(witness, reason, meta)
2702:             if document is None and raw is not None and "insert_readback" in raw:
2703:                 edit = dict(edit or {}, insert_readback=raw["insert_readback"])
2704:             return meta, edit
2705:         finally:
2706:             if frame is not None:
2707:                 cancel_native_frame(self.session, frame, meta)
2708: 
2709:     @staticmethod
2710:     def _bound_program_edit(edit, meta):
2711:         return (isinstance(edit, dict) and edit.get("status") == "available" and edit.get("frame_id") == meta["frame_id"]
2712:                 and edit.get("element_id") == "edit-" + meta["frame_id"]
2713:                 and edit.get("enabled") is True and edit.get("visible") is True and edit.get("focused") is True
2714:                 and "selection" in edit and edit["selection"] is None
2715:                 and box_in_bounds(edit.get("bounds"), meta["width"], meta["height"])
2716:                 and type(edit.get("caret")) is int
2717:                 and isinstance(edit.get("text"), str) and len(edit["text"]) <= 4096
2718:                 and 0 <= edit["caret"] <= len(edit["text"]))
2719: 
2720:     @staticmethod
2721:     def _proves_program_insert(action, original, native_effect, first, after, last):
2722:         native = native_effect.get("editable")
2723:         if native_effect.get("kind") != "visible-buffer-insert" or not all(
2724:                 SessionActor._bound_program_edit(edit, meta)
2725:                 for edit, meta in ((first, original), (native, native_effect["after"]), (last, after))):
2726:             return False
2727:         # Native proof binds the same editable across the insert. A scrollbar can
2728:         # resize it, so compare bounds between the two successor reads.
2729:         if last["bounds"] != native["bounds"]:
2730:             return False
2731:         caret = first["caret"]
2732:         return (exact_edit(first["text"], native["text"], (caret, caret), action["text"])
2733:                 and last["text"] == native["text"] and last["caret"] == native["caret"] == caret + len(action["text"]))
2734: 
2735:     @staticmethod
2736:     def _program_insert_sample_reason(sample, frame, expected, caret, receiver=None):
2737:         if not isinstance(sample, dict) or sample.get("frame_id") != frame:
2738:             return "ax_edit_readback_unavailable"
2739:         if sample.get("reason") == "ax_edit_receiver_changed":
2740:             return "ax_edit_receiver_changed"
2741:         if "reason" in sample or not wire.sha256(sample.get("receiver_sha256")):
2742:             return "ax_edit_readback_unavailable"
2743:         if receiver is not None and sample["receiver_sha256"] != receiver:
2744:             return "ax_edit_receiver_changed"
2745:         if sample.get("value_sha256") != expected:
2746:             return "ax_edit_value_mismatch"
2747:         if type(sample.get("caret")) is not int or sample["caret"] != caret:
2748:             return "ax_edit_caret_mismatch"
2749:         return None
2750: 
2751:     def _program_insert_effect(self, proposal, settled, native_effect, epoch):
2752:         native_after = native_effect["after"]
2753:         native_frame = native_after["frame_id"]
2754:         scoped = "insert_readback" in native_effect
2755:         kind = native_effect.get("kind")
2756:         if scoped:
2757:             native = native_effect["insert_readback"]
2758:             if not (kind in {"visible-buffer-insert", "program-insert-readback"}
2759:                     and isinstance(native, dict) and native.get("frame_id") == native_frame):
2760:                 return None, None
2761:         else:
2762:             native_edit = native_effect.get("editable")
2763:             if not (kind == "visible-buffer-insert" and isinstance(native_edit, dict)
2764:                     and native_edit.get("status") == "available" and native_edit.get("frame_id") == native_frame
2765:                     and native_edit.get("element_id") == "edit-" + native_frame):
2766:                 return None, None
2767: 
2768:         after, edit = self._probe_program(proposal)
2769:         # A successor from another drawable or control epoch invalidates recovery.
2770:         if not all(type(after.get(key)) is type(native_after[key]) and after[key] == native_after[key]
2771:                    for key in (*_DRAWABLE_KEYS, "control_epoch")):
2772:             return None, None
2773: 
2774:         original, issued = proposal.metadata, settled.issued_editable
2775:         action = proposal.supplied.decision["action"]
2776:         follows = self._follows(after, original, native_after, epoch)
2777:         if scoped:
2778:             if not follows or not self._bound_program_edit(issued, original):
2779:                 return None, "ax_edit_readback_unavailable"
2780:             text, caret = issued["text"], issued["caret"]
2781:             value = text[:caret] + action["text"] + text[caret:]
2782:             expected = sha256(value.encode()).hexdigest()
2783:             caret += len(action["text"])
2784:             reason = self._program_insert_sample_reason(native, native_frame, expected, caret)
2785:             if reason is not None or kind != "visible-buffer-insert":
2786:                 return None, reason or "ax_edit_readback_unavailable"
2787:             independent = edit.get("insert_readback") if isinstance(edit, dict) else None
2788:             reason = self._program_insert_sample_reason(independent, after["frame_id"], expected, caret,
2789:                                                         native["receiver_sha256"])
2790:             if reason is not None:
2791:                 return None, reason
2792:         elif not (follows and self._proves_program_insert(action, original, native_effect, issued, after, edit)):
2793:             return None, "independent_effect_unproved"
2794:         return _EffectProof("visible-buffer-insert", "type", issued["element_id"],
2795:                             original["frame_id"], after["frame_id"]), None
2796: 
2797:     def _save_as_insert_effect(self, proposal, settled, epoch):
2798:         original = proposal.metadata
2799:         issued = settled.program_controls
2800:         meta, current = self._probe_program(proposal, readback=self.allocation.program_readback)
2801:         if (not self._follows(meta, original, original, epoch) or current is None
2802:                 or (current.application, current.window, current.focus) !=
2803:                 (issued.application, issued.window, issued.focus)):
2804:             return None
2805:         before, after = _focused_filename(issued), _focused_filename(current)
2806:         text = settled.native_body["decision"]["action"]["text"]
2807:         if before is None or after is None or after == before or len(after) > len(before) + len(text):
2808:             return None
2809:         # The chooser reports the same focused entry and its value, without a caret offset.
2810:         prefix = len(os.path.commonprefix((before, after)))
2811:         suffix = len(os.path.commonprefix((before[::-1], after[::-1])))
2812:         if after.find(text, max(0, len(after) - len(text) - suffix), prefix + len(text)) >= 0:
2813:             return _EffectProof("visible-buffer-insert", "type", "edit-" + original["frame_id"],
2814:                                 original["frame_id"], meta["frame_id"])
2815: 
2816:     def _program_click_effect(self, proposal, settled, previous, epoch):
2817:         original = proposal.metadata
2818:         readback = self.allocation.program_readback
2819:         before, target = settled.program_controls, settled.program_target
2820:         # Share the AT-SPI readback budget across all successor probes.
2821:         scale = getattr(proposal, "scale", None)
2822:         deadline = time.monotonic() + (3 if scale is None else 5 * scale)
2823:         frame_id = None
2824: 
2825:         def retain(identity):
2826:             nonlocal frame_id
2827:             frame_id = identity
2828: 
2829:         sample = partial(_shadow_sample, proposal, cutoff=deadline)
2830:         # Keep the watch on the current successor grant until the next capture or settlement exit.
2831:         try:
2832:             while True:
2833:                 after, current = self._probe_program(
2834:                     proposal, readback=readback, deadline=deadline, control=True, retain=retain,
2835:                     sample=sample)
2836:                 if not self._follows(after, original, previous, epoch) or time.monotonic() >= deadline:
2837:                     return None
2838:                 if current is not None:
2839:                     if (before.application, before.window) != (current.application, current.window):
2840:                         return None
2841:                     if readback.calculator:
2842:                         if len(before.values) == len(current.values) == 1:
2843:                             (node, value), = before.values
2844:                             (current_node, current_value), = current.values
2845:                             if current_node == node and current_value != value:
2846:                                 return _EffectProof("program-control-value", "click", target["id"],
2847:                                                     original["frame_id"], after["frame_id"],
2848:                                                     value_sha256=digest(current_value.encode("utf-8")))
2849:                     else:
2850:                         issued, successor = before.control(target), current.control(target)
2851:                         if issued and successor and issued[0] == successor[0] and issued[1] != successor[1]:
2852:                             # The private observer needs a transition the pointer motion cannot cause.
2853:                             proposal.latched = _latched_transition(target, issued[1], successor[1])
2854:                             return _EffectProof("program-control-state", "click", target["id"],
2855:                                                 original["frame_id"], after["frame_id"])
2856:                 if not self._current_authority(epoch):
2857:                     return None
2858:                 remaining = deadline - time.monotonic()
2859:                 if remaining <= 0:
2860:                     return None
2861:                 # The resident paces successor captures on the issued control's AT-SPI watch.
2862:                 timing = after.get("_native_timing", {})
2863:                 stages = timing.get("stages", ()) if isinstance(timing, dict) else ()
2864:                 if not any(isinstance(stage, list) and stage and stage[0] in _CONTROL_WAKE_SPANS
2865:                            for stage in stages):
2866:                     time.sleep(min(0.025, remaining))
2867:                     if time.monotonic() >= deadline or not self._current_authority(epoch):
2868:                         return None
2869:                 previous = after
2870:         finally:
2871:             if frame_id is not None:
2872:                 cancel_frame(self.session, frame_id)
2873: 
2874:     def _independent_effect(self, proposal, settled, native_effect, epoch):
2875:         original = proposal.metadata
2876:         native = native_effect.get("after", original)
2877:         action = proposal.supplied.decision["action"]
2878:         kind, target, goal = None, None, "not_evaluated"
2879:         after = settled.after
2880:         if self.kind == "program" and settled.expected_save:
2881:             if (proposal.supplied.decision["expectation"]["kind"] == "changed_region"
2882:                     and native_effect.get("region_changed") is not True):
2883:                 return None, goal
2884:             document = self.allocation.program_document
2885:             deadline = time.monotonic() + 1.5 * (getattr(proposal, "scale", None) or 1)
2886:             while document.read() not in settled.expected_save and time.monotonic() < deadline:
2887:                 time.sleep(0.025)
2888:             after, edit = self._probe_program(proposal, document=document)
2889:             issued = settled.issued_editable
2890:             if (self._follows(after, original, native, epoch) and edit is not None and edit["focused"]
2891:                     and all(edit[key] == issued[key] for key in ("text", "bounds"))
2892:                     and document.read() in settled.expected_save):
2893:                 kind, target = "persisted-program-bytes", issued["element_id"]
2894:         elif self.kind == "program" and settled.program_controls is not None:
2895:             if action["kind"] == "click":
2896:                 # The native ACK can precede both repaint and AT-SPI readback convergence.
2897:                 return self._program_click_effect(proposal, settled, native, epoch), goal
2898:             readback = self.allocation.program_readback
2899:             before = settled.program_controls
2900:             after, current = self._probe_program(proposal, readback=readback)
2901:             if (self._follows(after, original, native, epoch) and current is not None
2902:                     and (before.application, before.window) == (current.application, current.window)
2903:                     and action["kind"] == "key" and current.focus is not None and current.focus != before.focus):
2904:                 kind, target = "structured-focus", before.focus[1]
2905:         elif not self._follows(after, original, native, epoch):
2906:             return None, goal
2907:         elif action["kind"] == "type":
2908:             first, last = settled.text_before, settled.text_after
2909:             if (isinstance(first, TextSample) and isinstance(last, TextSample)
2910:                     and action.get("element_id") in (None, first.control)
2911:                     and all(self._frame_matches(sample.frame, sample.publication, meta)
2912:                             and box_in_bounds(sample.geometry, meta["width"], meta["height"])
2913:                             for sample, meta in ((first, original), (last, after)))):
2914:                 kind, target = text_effect(first, last, action["text"], field=self.kind == "browser"), first.control
2915:         elif settled.view_before is not None and settled.view_after is not None:
2916:             (old_frame, before), (new_frame, current) = settled.view_before, settled.view_after
2917:             require(all(self._frame_matches(frame, view.publication, meta)
2918:                         and view.geometry[2:] == (meta["width"], meta["height"])
2919:                         and (view.browser_evidence is None or view.browser_evidence.frame == frame)
2920:                         for frame, view, meta in ((old_frame, before, original), (new_frame, current, after))),
2921:                     "foreign verification view")
2922:             verb, _, issued = _prepare(action, before, before, {"click", "key"})
2923:             perception = self.allocation.perception
2924:             kind, target = perception.effect(before, current, verb, issued), issued.identity
2925:             if kind == "structured-form-store-check":
2926:                 return None, goal
2927:             if kind and callable(getattr(perception, "effect_goal", None)):
2928:                 try:
2929:                     goal = perception.effect_goal(current)
2930:                 except (OSError, ValueError, KeyError, TypeError):
2931:                     goal = "unverified"
2932:         proof = _EffectProof(kind, action["kind"], target, original["frame_id"], after["frame_id"]) if kind else None
2933:         return proof, goal
2934: 
2935:     def _click_feedback(self, observed, settled, action):
2936:         """Join a legacy semantic click's native facts to the frame it was issued on.
2937: 
2938:         Return the retained facts, the reason they are absent, or None for an
2939:         action the private V1 observer does not cover. This never raises.
2940:         """
2941:         try:
2942:             if not isinstance(settled, Settlement) or action["kind"] != "click":
2943:                 return None
2944:             meta = observed.metadata
2945:             if self.browser is not None:
2946:                 effect = settled.browser_effect
2947:                 if effect is None or effect[0] != "structured-field-focus":
2948:                     return None
2949:                 facts = settled.click_facts
2950:                 row, = (row for row in observed.targets if row["id"] == effect[1])
2951:                 box = _focus_region(row["box"], meta)
2952:             elif self.kind == "program" and settled.program_target is not None:
2953:                 terminal = settled.native_reply["terminal"]
2954:                 if terminal.get("status") != "settled" or terminal.get("dispatch_count") != 1:
2955:                     return None
2956:                 facts = terminal.get("feedback")
2957:                 box = tuple(settled.program_target["box"][key] for key in _REGION_KEYS)
2958:             else:
2959:                 return None
2960:             return _join_click_facts(facts, meta, observed.frame, box)
2961:         except Exception:
2962:             return "native_facts_invalid"
2963: 
2964:     def _shadow_vote(self, proposal, result, feedback, sample, epoch):
2965:         """Evaluate one joined action. Return the vote, the reason for none, and the sample used."""
2966:         original, delivery = proposal.metadata, result["delivery"]
2967:         if isinstance(feedback, str):
2968:             return None, feedback, None, 0
2969:         if result["status"] != "settled" or delivery["status"] != "delivered" or delivery["dispatch_count"] != 1:
2970:             return None, "native_effect_unjoined", None, 0
2971:         if self.kind == "program":
2972:             if self.allocation.program_readback.calculator:
2973:                 # The value changes on the display, whose extent this readback does not witness.
2974:                 return None, "extent_unwitnessed", None, 0
2975:             if proposal.latched is not True:
2976:                 return None, "hover_only_transition", None, 0
2977:         if (sample is None or sample.metadata["frame_id"] != result["effect"].get("after_frame")
2978:                 or not self._follows(sample.metadata, original, original, epoch)):
2979:             return None, "successor_sample_absent", None, 0
2980:         if sample.begin_ns <= feedback.ack_ns:
2981:             return None, "sample_before_ack", sample, 0
2982:         if not sample.timely:
2983:             return None, "sample_past_cutoff", sample, 0
2984:         width = feedback.region[2]
2985:         if _local_delta(feedback.cold, sample.crop, width, feedback.hover):
2986:             return True, None, sample, 0
2987:         extra, previous = 0, sample.metadata
2988:         sampler = _LEGACY_SHADOW_SAMPLER
2989:         if callable(sampler):
2990:             # Lab only: later raw samples of this same action, inside the same cutoff.
2991:             for meta, rgb, begin_ns in sampler(self, proposal, sample.cutoff):
2992:                 if extra == _SHADOW_EXTRA_SAMPLES or time.monotonic() >= sample.cutoff:
2993:                     break
2994:                 if not (self._follows(meta, original, previous, epoch) and begin_ns > feedback.ack_ns
2995:                         and box_in_bounds(feedback.region, meta["width"], meta["height"])
2996:                         and self._current_authority(epoch)):
2997:                     break
2998:                 extra, previous = extra + 1, meta
2999:                 later = _ShadowSample(meta, _crop(rgb, meta["width"], feedback.region), begin_ns,
3000:                                       sample.cutoff, True)
3001:                 if _local_delta(feedback.cold, later.crop, width, feedback.hover):
3002:                     return True, None, later, extra
3003:         return False, None, sample, extra
3004: 
3005:     def _legacy_shadow(self, proposal, result, settled):
3006:         """Record the private V1 observation of one legacy semantic click.
3007: 
3008:         The profile is off. The default verifier already decided the reply. A
3009:         complete joined sample without new local pixels is an evaluated false.
3010:         A missing baseline, ACK, timely crop or identity leaves the vote absent.
3011:         One original action votes once. A failure here never changes the proposal.
3012:         """
3013:         feedback, sample = getattr(proposal, "feedback", None), getattr(proposal, "sample", None)
3014:         if feedback is None:
3015:             return
3016:         proposal.feedback = proposal.sample = None
3017:         begin = _shadow_cost_clock()
3018:         try:
3019:             original = proposal.metadata
3020:             key = (original["host"], original["session"], original["xid"], original["pid"],
3021:                    original["start_time"], proposal.identity, proposal.supplied.sha256)
3022:             seen = self.__dict__.setdefault("_shadow_keys", set())
3023:             if key in seen or proposal.shadow is not None:
3024:                 return
3025:             epoch = original["control_epoch"] + 1
3026:             vote, reason, used, extra = self._shadow_vote(proposal, result, feedback, sample, epoch)
3027:             joined = isinstance(feedback, _ClickFeedback)
3028:             record = {
3029:                 "schema": _SHADOW_SCHEMA, "profile": "V1", "surface": self.kind,
3030:                 "session_id": self.identity, "proposal_id": proposal.identity,
3031:                 "observation_id": proposal.observation_id, "decision_sha256": proposal.supplied.sha256,
3032:                 "target": settled.browser_effect[1] if self.browser is not None else settled.program_target["id"],
3033:                 "before_frame": original["frame_id"],
3034:                 "after_frame": used.metadata["frame_id"] if used is not None else None,
3035:                 "control_epoch": epoch, "would_settle": vote, "reason": reason,
3036:                 "default_status": result["status"], "dispatch_count": result["delivery"]["dispatch_count"],
3037:                 "region": list(feedback.region) if joined else None,
3038:                 "cold_sha256": feedback.cold_sha256 if joined else None,
3039:                 "pressed_sha256": feedback.pressed_sha256 if joined else None,
3040:                 "after_sha256": digest(used.crop) if used is not None else None,
3041:                 "ack_ns": feedback.ack_ns if joined else None,
3042:                 "sample_ns": used.begin_ns if used is not None else None,
3043:                 "lag_ns": used.begin_ns - feedback.ack_ns if used is not None else None,
3044:                 "extra_samples": extra,
3045:             }
3046:             record["cost_ns"] = _shadow_cost_clock() - begin
3047:             if len(seen) >= 4 * _SHADOW_LEDGER:
3048:                 seen.clear()
3049:             seen.add(key)
3050:             proposal.shadow = record
3051:             self.__dict__.setdefault("legacy_shadow", deque(maxlen=_SHADOW_LEDGER)).append(record)
3052:         except Exception:
3053:             # The passive observer has no say in the proposal.
3054:             pass
3055: 
3056:     def _current_authority(self, epoch):
3057:         status = self._native_custody()
3058:         return (not self.closing.is_set() and not self.stopping.is_set()
3059:                 and not self.authority_revoked and status.get("holder") == "ai"
3060:                 and status.get("input_fenced", False) is False and status["control_epoch"] == epoch)
3061: 
3062:     def _receiver_successor(self, action, region, original, joined):
3063:         """Check a native join of a disappearing named receiver against the click.
3064: 
3065:         The resident read both controls at the dispatched point. Both are click
3066:         controls, the issued receiver is named, the successor is a different
3067:         (role, name) control, and both hold the point inside the caller's
3068:         region and the issued frame.
3069:         """
3070:         if not (self.kind == "program" and action["kind"] == "click_at" and isinstance(joined, dict)
3071:                 and set(joined) == {"issued", "successor"}):
3072:             return False
3073:         x, y = action.get("x"), action.get("y")
3074:         if not (type(x) is int and type(y) is int):
3075:             return False
3076:         views = []
3077:         for key in ("issued", "successor"):
3078:             view = joined[key]
3079:             if not (isinstance(view, dict) and set(view) == {"role", "name", "bounds"}
3080:                     and view["role"] in _SUCCESSOR_CLICK_ROLES and isinstance(view["name"], str)
3081:                     and box_in_bounds(view["bounds"], original["width"], original["height"])):
3082:                 return False
3083:             left, top, width, height = view["bounds"]
3084:             if not (left <= x < left + width and top <= y < top + height):
3085:                 return False
3086:             views.append((view["role"], view["name"], tuple(view["bounds"])))
3087:         left, top, width, height = region
3088:         # A moved or restyled receiver keeps its (role, name): it did not disappear.
3089:         return (bool(views[0][1]) and views[0][:2] != views[1][:2]
3090:                 and left <= x < left + width and top <= y < top + height)
3091: 
```
