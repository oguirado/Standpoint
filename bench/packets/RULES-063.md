# standpoint/observation.py, lines 579 to 884, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/standpoint/observation.py

```text
579: def public_observation(context, identity, meta, frame, evidence, *, kind, modal=False, include=None,
580:                        targets=(), source="none", input_available=False, ocr_text=None, limitations=(),
581:                        program_save=None, calculator=False, raster=False, compact=False, retained_targets=None,
582:                        retained_raster_actions=None,
583:                        click_filter=None, windows=None, window_input=False, ocr_languages=None, ocr_expires_ns=None,
584:                        first_paint_pending=False, visual_pending=False, program_editor=False, visual_lane=False,
585:                         text_receiver=None, clipboard=False, target_pages=None, retained_click_refusals=None):
586:     include = {"image", "ocr", "structure", "targets", "description"} if include is None else set(include)
587:     clipboard = clipboard and (compact or "targets" in include)
588:     # Only the positive native witness on an owned, unmodal CDP document counts.
589:     # Painted-empty and unknown documents keep the ordinary visual path.
590:     visual_pending = (kind == "browser" and source == "cdp" and not modal
591:                       and (visual_pending is True or first_paint_pending is True))
592:     limitations = list(limitations)
593:     ax = {}
594:     coverage = None
595:     cut_limitations = []
596:     click_omission_count = None
597:     popups = ()
598:     focused_edit = False
599:     clipboard_ready = clipboard and kind == "browser" and not modal and not visual_pending
600:     raster_actions = set(RASTER_ACTIONS) if raster and kind != "program" and (
601:         compact or kind == "browser" and visual_lane and "targets" in include) else set()
602:     # Include shapes the reply. With visual_lane, the Program raster grant is offered on every
603:     # target-bearing form. A partial view without targets stays reviewer-side.
604:     program_raster = kind == "program" and raster and (compact or visual_lane and "targets" in include)
605:     if kind == "program" and (source == "none" or program_raster):
606:         witness, semantic_witness, reason, ax = _read_program_witness(frame, meta)
607:         edit, reason = _edit_witness(semantic_witness, reason, meta)
608:         if reason == "ax_witness_unavailable":
609:             ax = {"ax_readiness": "unavailable", "reason": reason}
610:             semantic_witness = None
611:         elif witness is not None:
612:             popups = witness.get("popups", ())
613:             cut_count, cut_limitations = _program_tree_cut(witness, meta)
614:             coverage = _program_coverage(witness, ax, cut_count)
615:             if clipboard and not modal and edit is not None and edit["focused"]:
616:                 clipboard_ready = witness.get("text_receiver") in TEXT_RECEIVER_EFFECTS
617:             if program_raster:
618:                 raster_actions = _program_raster_actions(witness, ax, edit, editor=program_editor)
619:                 focused_edit = edit is not None and edit["focused"]
620:                 text_receiver = witness.get("text_receiver")
621:     click_refusals = {}
622:     if kind == "program" and source == "none" and (input_available or {"structure", "targets"} & include):
623:         clicks, click_budget_omitted, click_omission_count = _program_click_targets(
624:             semantic_witness, meta, input_available, click_filter, click_refusals)
625:         if click_budget_omitted:
626:             limitations.append("ax_click_budget_omitted")
627:         if semantic_witness is not None and semantic_witness.get("click_inventory_changed") is True:
628:             limitations.append("ax_click_inventory_changed")
629:         if semantic_witness is not None:
630:             limitations.extend(cut_limitations)
631:         if edit is None:
632:             limitations.append(reason)
633:         else:
634:             actions = []
635:             if input_available and edit["focused"] and edit["selection"] is None:
636:                 actions.append("type")
637:             if input_available and edit["focused"] and program_save is not None and program_save(edit["text"]):
638:                 actions.append("key")
639:             # The public target's display string carries the visible value for
640:             # this textbox, including a positively observed empty string.
641:             target = public_target(edit["element_id"], "textbox", edit["text"], edit["bounds"],
642:                                    enabled=True, focused=edit["focused"], editable=True, source="atspi",
643:                                    actions=actions)
644:             targets = (target,)
645:         if edit is not None or clicks:
646:             source = "atspi"
647:         targets = (*targets, *clicks)
648:         input_available = any(target["actions"] for target in targets)
649:     window_shortcuts = bool(raster_actions)
650:     # Visual marks belong to the compact inventory. The full form keeps its AX rows.
651:     scan_marks = compact and "click_at" in raster_actions
652:     labels_on_request = source in {"cdp", "atspi"} and bool(targets) and not {"labels", "ocr"} & include
653:     if scan_marks:
654:         with _dispatch_span("marks", enabled=kind == "program"):
655:             semantic_boxes = [target["box"] for target in targets if target["actions"]]
656:             visual, raw_limits, geometry = _visual_targets(frame, meta, semantic_boxes)
657:     else:
658:         visual, raw_limits, geometry = [], None, ()
659:     mark_limits = raw_limits.copy() if raw_limits is not None else None
660:     if mark_limits is not None and kind == "program":
661:         mark_limits["omitted"] += len(geometry) - len(visual)
662:     mark_count = len(visual)
663:     image_reason = None
664:     if "image" in include:
665:         image_reason = "requested"
666:     elif compact and raster_actions and not visual and not any(target["actions"] for target in targets):
667:         image_reason = "no_actionable_target"
668:     image = _image(frame, evidence) if image_reason else {"status": "omitted"}
669:     if image_reason and "sha256" not in image:
670:         raster_actions.clear()
671:         visual = []
672:         mark_limits = None
673:     point_hints = {}
674:     if "click_at" in raster_actions:
675:         for target in targets:
676:             if target["id"] not in click_refusals:
677:                 continue
678:             box = target["box"]
679:             midpoint = {"x": box["x"] + box["w"] // 2, "y": box["y"] + box["h"] // 2, "w": 1, "h": 1}
680:             if not any(row is not target and row["source"] == "atspi" and _box_intersection(midpoint, row["box"])
681:                        for row in targets):
682:                 point_hints[target["id"]] = f"{CLICK_AT_FALLBACK}{target['id']}:{midpoint['x']},{midpoint['y']}"
683:     if retained_click_refusals is not None:
684:         retained_click_refusals.update(click_refusals)
685:     compact_targets = targets
686:     if visual:
687:         visual_boxes = [mark["box"] for mark in visual]
688:         compact_targets = [
689:             target for target in targets
690:             if target["source"] != "atspi" or target["actions"] or target["editable"]
691:             or not any(_box_iou(target["box"], box) >= 0.5 for box in visual_boxes)
692:         ]
693:     inventory = [*compact_targets, *visual] if compact else list(targets) if "targets" in include else []
694:     omitted = 0
695:     tail = []
696:     if compact:
697:         inventory.sort(key=lambda row: _target_order(row, calculator))
698:         if "targets" not in include:
699:             limit = _COMPACT_CALCULATOR_LIMIT if calculator else COMPACT_TARGET_LIMIT
700:             if kind == "program" and any("type" in target["actions"] for target in targets):
701:                 # Leave room for the editor value and its focus and readiness fields.
702:                 limit = min(limit, _COMPACT_EDITABLE_PROGRAM_LIMIT)
703:             omitted = max(0, len(inventory) - limit)
704:             if target_pages is not None and omitted:
705:                 tail = inventory[limit:]
706:             inventory = inventory[:limit]
707:             if mark_limits is not None:
708:                 mark_limits["limit"] = min(mark_limits["limit"], limit)
709:     retained_marks = sum(row["source"] == "visual" for row in inventory) if mark_limits is not None else 0
710:     # Labels and OCR read the frame. Neither spawns on a frame proved blank.
711:     label_marks = retained_marks > 0 and not labels_on_request and not visual_pending
712:     read_ocr = "ocr" in include and (not visual_pending or ocr_text is not None)
713:     read_label_blocks = (label_marks and "labels" in include and ocr_text is None
714:                          and callable(getattr(frame, "ocr_blocks", None)))
715:     ocr_options = _ocr_options(frame, ocr_languages,
716:                                ocr_expires_ns if label_marks or (read_ocr and ocr_text is None) else None)
717:     ocr, reason = {"status": "omitted"}, None
718:     if read_ocr or read_label_blocks:
719:         with _dispatch_span("ocr" if read_ocr else "marks", enabled=kind == "program" and ocr_text is None):
720:             ocr, reason = _ocr(frame, meta, ocr_text, ocr_options)
721:     if "status" in image and (not compact or image["status"] != "omitted"):
722:         limitations.append("image_" + image["status"])
723:     if ocr["status"] != "available" and (not compact or "ocr" in include):
724:         limitations.append("ocr_" + ocr["status"])
725:     if kind == "browser":
726:         limitations.extend(
727:             f"unproved_browser_popup:{target['id']}"
728:             for target in inventory
729:             if target["source"] == "cdp" and target["id"].startswith("datalist-")
730:         )
731:     ocr_reasons = set()
732:     if label_marks:
733:         with _dispatch_span("marks", enabled=kind == "program"):
734:             ocr_reasons.update(_label_targets(frame, meta, inventory, geometry, raw_limits, ocr, reason, ocr_options))
735:             if not read_ocr and ocr["status"] == "failed" and any(
736:                 row["source"] == "visual" and not row["name"] for row in inventory
737:             ):
738:                 ocr_reasons.add("ocr_failed")
739:     def click_limits(rows):
740:         ids = {row["id"] for row in rows}
741:         return {f"{click_refusals[target]}:{target}" for target in ids & click_refusals.keys()} | {
742:             point_hints[target] for target in ids & point_hints.keys()
743:         }
744: 
745:     limitations.extend(sorted(click_limits(inventory)))
746:     if not compact and "structure" in include and "targets" not in include:
747:         limitations.extend(sorted(click_limits(targets)))
748:     if tail:
749:         def label_page(captured, rows, expires_ns):
750:             nonlocal ocr, reason
751:             if visual_pending or not any(row["source"] == "visual" for row in rows):
752:                 return click_limits(rows)
753:             if labels_on_request:
754:                 return {"mark_labels_on_request"} | click_limits(rows)
755:             options = _ocr_options(captured, ocr_languages, expires_ns)
756:             with _dispatch_span("marks", enabled=kind == "program"):
757:                 if (ocr["status"] == "omitted" and "labels" in include
758:                         and callable(getattr(captured, "ocr_blocks", None))):
759:                     ocr, reason = _ocr(captured, meta, ocr_text, options)
760:                 limitations = _label_targets(captured, meta, rows, geometry, raw_limits, ocr, reason, options,
761:                                              require_inventory=True)
762:                 if limitations is None:
763:                     return None
764:                 if reason in _OCR_LIMITATIONS:
765:                     limitations.add(reason)
766:                 if not read_ocr and ocr["status"] == "failed" and any(
767:                     row["source"] == "visual" and not row["name"] for row in rows
768:                 ):
769:                     limitations.add("ocr_failed")
770:                 return limitations | click_limits(rows)
771: 
772:         target_pages.append(CompactTargetPages(tail, limit, label_page))
773:     if mark_limits is not None:
774:         if labels_on_request and retained_marks:
775:             mark_limits["labels"] = "on_request"
776:             ocr_reasons.add("mark_labels_on_request")
777:         mark_limits["omitted"] += mark_count - retained_marks
778:         mark_limits["truncated"] |= not mark_limits["scan_complete"] or mark_limits["omitted"] > 0
779:     if reason in _OCR_LIMITATIONS:
780:         ocr_reasons.add(reason)
781:     limitations.extend(sorted(ocr_reasons.difference(limitations)))
782:     if "structure" not in include:
783:         limitations.append("structure_omitted")
784:     elif source == "none":
785:         limitations.append("structure_unavailable")
786:     if retained_targets is not None:
787:         retained_targets.extend(inventory)
788:     if compact and "targets" not in include:
789:         inventory = _compact_names(inventory)
790:     inventory_sha = digest(json_bytes(inventory))
791:     structure = {"source": "none"}
792:     if "structure" in include and source != "none":
793:         structure = {"source": source}
794:         structure.update({"inventory_sha256": inventory_sha} if compact else {"nodes": list(targets)})
795:     pending = kind == "browser" and source == "cdp" and not modal and first_paint_pending is True and not targets
796:     if "targets" not in include and not compact:
797:         limitations.append("targets_omitted")
798:     elif pending:
799:         limitations.append(BROWSER_FIRST_PAINT_PENDING)
800:     elif not inventory:
801:         limitations.append("targets_unavailable")
802:     if visual_pending:
803:         limitations.append(BROWSER_VISUAL_PENDING)
804:     actions = {action for target in inventory for action in target["actions"]}
805:     if windows and window_input and (compact or "targets" in include):
806:         actions.add("select_window")
807:         if compact and window_shortcuts:
808:             actions.add("key_visible")
809:     actions.update(raster_actions)
810:     if retained_raster_actions is not None:
811:         retained_raster_actions.update(raster_actions)
812:     input_available = input_available or bool(raster_actions) or "select_window" in actions or clipboard_ready
813:     if not input_available:
814:         limitations.append("input_unavailable")
815:     effects = []
816:     if source == "atspi":
817:         if "type" in actions:
818:             effects.append("visible-buffer-insert")
819:         if "key" in actions:
820:             effects.append("persisted-program-bytes")
821:     elif source == "cdp":
822:         if "type" in actions or any("select" in target and "key" in target["actions"] for target in inventory):
823:             effects.append("structured-field-value")
824:         if any(target["editable"] and "click" in target["actions"] for target in inventory):
825:             effects.append("structured-field-focus")
826:         if "key" in actions or any(not target["editable"] and "click" in target["actions"]
827:                                    for target in inventory):
828:             effects.append("structured-document-change")
829:     if raster_actions:
830:         effects.append("program-region-change")
831:     if "type_visible" in raster_actions and kind in ("program", "browser"):
832:         if isinstance(text_receiver, str) and text_receiver in TEXT_RECEIVER_EFFECTS:
833:             effects.append(TEXT_RECEIVER_EFFECTS[text_receiver])
834:         elif kind == "program" and not focused_edit:
835:             limitations.append("text_keymap_only")
836:         else:
837:             limitations.append("text_receiver_unproved")
838:         if text_receiver != "multiline":
839:             limitations.append("literal_tab_unsupported")
840:         if text_receiver == "single_line":
841:             limitations.append("multiline_text_unsupported")
842:     if "select_window" in actions:
843:         effects.append("program-window-focus")
844:     if clipboard_ready:
845:         effects.extend(CLIPBOARD_EFFECTS.values())
846:     result = {
847:         "schema": SCHEMA, "session_id": context["session_id"], "observation_id": identity, "context": context,
848:         # The frame digest is SHA-256 of packed RGB24. The PNG and inventory have separate digests.
849:         "frame": {"id": meta["frame_id"], "sequence": meta["sequence"], "generation": meta["sequence"],
850:                   "geometry_epoch": meta["geometry_epoch"], "width": meta["width"], "height": meta["height"],
851:                   "sha256": meta["sha256"], "coordinate_space": "guest" if kind == "vm" else "surface"},
852:         "surface": {"kind": kind, "mode": {"browser": "private_profile", "vm": "guest_viewer"}.get(kind, "owned"),
853:                     "window_id": str(meta["xid"]), "modal": modal},
854:         "capabilities": {"image": "sha256" in image, "ocr": "ocr" in include and ocr["status"] == "available",
855:                          "cdp": structure["source"] == "cdp" or any(t["source"] == "cdp" for t in inventory),
856:                          "atspi": structure["source"] == "atspi" or any(t["source"] == "atspi" for t in inventory),
857:                          "input": input_available,
858:                          "actions": sorted(actions),
859:                          "effects": effects},
860:         "image": image, "ocr": ocr, "structure": structure, "targets": inventory,
861:         "inventory_sha256": inventory_sha, "limitations": limitations,
862:         **ax,
863:     }
864:     if windows is not None:
865:         result["windows"] = windows
866:     if click_omission_count is not None:
867:         result["ax_click_targets_omitted"] = click_omission_count
868:     if coverage is not None:
869:         result["ax_coverage"] = coverage
870:     if popups:
871:         result["program_popups"] = [dict(zip("xywh", box, strict=True)) for box in popups]
872:     if compact:
873:         if image_reason:
874:             result["image_reason"] = image_reason
875:         if omitted:
876:             result["targets_omitted"] = omitted
877:         if mark_limits is not None:
878:             result["visual_marks"] = mark_limits
879:         for key in ("image", "ocr", "structure"):
880:             if key not in include and not (key == "image" and image_reason):
881:                 result.pop(key)
882:         result["capabilities"]["atspi"] = source == "atspi"
883:         result["capabilities"]["cdp"] = source == "cdp"
884:     return result
```
