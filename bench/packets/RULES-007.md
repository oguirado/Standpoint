# src/authority.rs, lines 4607 to 5306, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
4607:     fn dispatch_checked(
4608:         &mut self,
4609:         frame: &str,
4610:         g: &Gesture,
4611:         focus: Option<FocusProgram>,
4612:         program_target: Option<ProgramTarget<'_>>,
4613:         input: Option<RasterDispatch<'_, '_>>,
4614:         mut press: Option<run_executor::ProgramPress<'_, '_>>,
4615:     ) -> Result<Output> {
4616:         // Even a refused hover can have moved the pointer without a new epoch.
4617:         self.raster_history = RasterHistory::default();
4618:         if let Some(windows) = &mut self.dead.program {
4619:             windows.input = None;
4620:         }
4621:         let (raster, mut wake, run_hover, guard, mut browser_press, mut startup) = match input {
4622:             Some(input) => {
4623:                 require(
4624:                     std::ptr::eq(input.wake.x, self.x.as_ref()),
4625:                     "display_peer_mismatch",
4626:                 )?;
4627:                 (
4628:                     Some(input.proof),
4629:                     Some(input.wake),
4630:                     input.hover,
4631:                     input.guard,
4632:                     Some(input.browser_press),
4633:                     input.startup,
4634:                 )
4635:             }
4636:             None => (None, None, None, None, None, None),
4637:         };
4638:         authority_live()?;
4639:         self.holder.ai()?;
4640:         require(self.owned.is_some(), "borrowed_read_only")?;
4641:         require(self.profile.is_none(), "observation_only")?;
4642:         require(
4643:             self.owned_browser.is_none() || raster.is_some(),
4644:             "owned_browser_target_required",
4645:         )?;
4646:         require(!self.uncertain, "delivery_uncertain")?;
4647:         let issued = self
4648:             .grant
4649:             .as_ref()
4650:             .filter(|(id, _)| id == frame)
4651:             .map(|(_, epoch)| *epoch)
4652:             .ok_or_else(|| Fault::refuse("invalid_grant"))?;
4653:         self.refresh()?;
4654:         let mut transfer = None;
4655:         let mut browser_insert = None;
4656:         let strokes = match g {
4657:             Gesture::Text(text) => x11::strokes(&self.x, Some(text))?,
4658:             Gesture::VisualText(text)
4659:                 if self.owned_browser.is_some() && (!text.is_ascii() || text.contains('\t')) =>
4660:             {
4661:                 browser_insert = Some(text.as_str());
4662:                 vec![]
4663:             }
4664:             Gesture::VisualText(text) if text.contains('\t') => {
4665:                 require(raster.is_some(), "literal_tab_unsupported")?;
4666:                 transfer = Some(text.as_str());
4667:                 vec![x11::chord(&self.x, &[0xffe3, 0x76])?]
4668:             }
4669:             Gesture::VisualText(text) => match x11::text(&self.x, text) {
4670:                 Err(e)
4671:                     if e.code == "unsupported_key"
4672:                         && !text.is_ascii()
4673:                         && (crate::action::valid_text(text, false)
4674:                             || raster.is_some() && crate::action::valid_visual_text(text)) =>
4675:                 {
4676:                     transfer = Some(text.as_str());
4677:                     vec![x11::chord(&self.x, &[0xffe3, 0x76])?]
4678:                 }
4679:                 result => result?,
4680:             },
4681:             Gesture::Save => x11::strokes(&self.x, None)?,
4682:             Gesture::Chord(keysyms) => {
4683:                 let stroke = x11::chord(&self.x, keysyms).or_else(|error| {
4684:                     // The private X keymap can put operators on a shifted level
4685:                     // and keypad digits on a Num Lock level. Use the physical
4686:                     // keypad key in its current state, without toggling Num Lock.
4687:                     let keypad = match (keysyms.split_last(), error.code.as_str()) {
4688:                         (Some((&0x2b, _)), "unsupported_key") => 0xffab,
4689:                         (Some((&0x2a, _)), "unsupported_key") => 0xffaa,
4690:                         (Some((&0xffae, _)), "unsupported_key") => 0xff9f,
4691:                         (Some((key @ 0xffb0..=0xffb9, _)), "unsupported_key") => {
4692:                             const NAVIGATION: [u32; 10] = [
4693:                                 0xff9e, 0xff9c, 0xff99, 0xff9b, 0xff96, 0xff9d, 0xff98, 0xff95,
4694:                                 0xff97, 0xff9a,
4695:                             ];
4696:                             NAVIGATION[(key - 0xffb0) as usize]
4697:                         }
4698:                         _ => return Err(error),
4699:                     };
4700:                     let mut keys = keysyms.clone();
4701:                     *keys.last_mut().expect("keypad chord") = keypad;
4702:                     x11::chord(&self.x, &keys)
4703:                 })?;
4704:                 vec![stroke]
4705:             }
4706:             Gesture::Paste(text) => {
4707:                 transfer = Some(text.as_str());
4708:                 vec![x11::chord(&self.x, &[0xffe3, 0x76])?]
4709:             }
4710:             Gesture::Click(..) | Gesture::Pointer(_) | Gesture::Copy => vec![],
4711:         };
4712:         let owners = self
4713:             .program
4714:             .as_ref()
4715:             .map(|p| p.owners(&self.x, &self.w))
4716:             .transpose()?;
4717:         let display = self.program.as_ref().map(|p| p.display.clone());
4718:         #[cfg(test)]
4719:         tests::interpose(&tests::BEFORE_DISPATCH_CUSTODY);
4720:         let d = display.as_deref().map(deadline_display_lock).transpose()?;
4721:         if let (Some(d), Some(p)) = (&d, &self.program) {
4722:             d.idle()?;
4723:             if (d.revision, d.focus) != p.focus {
4724:                 self.revoke();
4725:             }
4726:             require(self.grant.is_some(), "invalid_grant")?;
4727:         }
4728:         require(self.geometry == issued.0, "stale_geometry")?;
4729:         require(self.control == issued.1, "stale_focus")?;
4730:         require(issued.1 != u64::MAX, "epoch_exhausted")?;
4731:         let mut bound_text_region = false;
4732:         if let (Some(browser), Some(proof)) = (&mut self.owned_browser, raster) {
4733:             require(
4734:                 match g {
4735:                     Gesture::Click(..) | Gesture::Pointer(_) => browser.click,
4736:                     Gesture::VisualText(_) => browser.type_text,
4737:                     Gesture::Chord(_) => browser.key,
4738:                     _ => false,
4739:                 },
4740:                 "unsupported_capability",
4741:             )?;
4742:             let at = browser
4743:                 .publication
4744:                 .as_ref()
4745:                 .filter(|at| at.frame == frame)
4746:                 .ok_or_else(|| Fault::refuse("stale_frame"))?;
4747:             if !matches!(g, Gesture::VisualText(_)) {
4748:                 check_browser_raster_surface(&at.popups, g, proof.region)?;
4749:             }
4750:             let owned = self.owned.as_mut().expect("owned browser");
4751:             owned.check_profile_roots()?;
4752:             owned.sample_source_access();
4753:             // CDP can need the browser's own X connection. Finish this check
4754:             // before grabbing X, then validate the live receiver and pixels.
4755:             owned_cdp_deadline(&mut browser.port)?;
4756:             browser
4757:                 .port
4758:                 .check_owned_document(&browser.profile, &self.x, &self.w, &at.document)?;
4759:             require(at.document.tab_selected, "unsupported_capability")?;
4760:             let readback = browser
4761:                 .port
4762:                 .owned_fields(&at.document, &self.w, frame, self.sequence)
4763:                 .and_then(|fields| {
4764:                     browser.port.prepare_raster_readback(
4765:                         &at.document,
4766:                         &self.w,
4767:                         &fields,
4768:                         at.fields.as_deref(),
4769:                         g,
4770:                         proof.region,
4771:                     )
4772:                 });
4773:             browser
4774:                 .port
4775:                 .check_owned_document(&browser.profile, &self.x, &self.w, &at.document)?;
4776:             let readback = readback?;
4777:             if matches!(g, Gesture::VisualText(_)) {
4778:                 if let Some(field) = readback
4779:                     .as_ref()
4780:                     .and_then(BrowserRasterReadback::text_field)
4781:                 {
4782:                     check_observed_browser_text_surface(&at.popups, field, proof.region)?;
4783:                     if at
4784:                         .fields
4785:                         .as_ref()
4786:                         .is_some_and(|issued| issued.contains(field))
4787:                     {
4788:                         // A caret repaint can change the pixels of a published field
4789:                         // without invalidating its document-bound text receiver.
4790:                         let [left, top, right, bottom] = field.bounds();
4791:                         let (x, y, w, h) = proof.region;
4792:                         let [x, y, w, h] = [x, y, w, h].map(i64::from);
4793:                         bound_text_region =
4794:                             left <= x && top <= y && x + w <= right && y + h <= bottom;
4795:                     }
4796:                 } else {
4797:                     check_browser_raster_surface(&at.popups, g, proof.region)?;
4798:                 }
4799:             }
4800:             proof.browser_readback.replace(readback);
4801:             require(
4802:                 browser_insert.is_none() || proof.browser_readback.borrow().is_some(),
4803:                 "unproved_browser_field",
4804:             )?;
4805:         }
4806:         if program_target.is_some() || raster.is_some() && self.program_edit.is_some() {
4807:             let end = child_deadline(1.5, PROGRAM_READ_BUDGET);
4808:             with_child_deadline(end, || {
4809:                 let main = self.main();
4810:                 let multiple = self.dead.program.as_ref().is_some_and(|p| p.live.len() > 1);
4811:                 let title = x11::title(&self.x, self.w.xid)?;
4812:                 let reader = self.program_edit.as_mut().expect("issued Program target");
4813:                 let click = match (raster, program_target) {
4814:                     (None, Some(ProgramTarget::Click(target))) => Some(target),
4815:                     _ => None,
4816:                 };
4817:                 let current = reader.probe(
4818:                     &self.w,
4819:                     Some(&title),
4820:                     main,
4821:                     multiple,
4822:                     ProgramRead::Recheck(click),
4823:                 );
4824:                 let issued = reader
4825:                     .publication
4826:                     .as_ref()
4827:                     .filter(|view| view.frame == frame && view.drawable == self.w)
4828:                     .ok_or_else(|| Fault::refuse("ax_target_not_issued"))?;
4829:                 let current = if raster.is_some()
4830:                     && program_target.is_none()
4831:                     && !matches!(g, Gesture::Copy | Gesture::Paste(_))
4832:                     && issued.unregistered_non_editor(main)
4833:                 {
4834:                     match current {
4835:                         Err(error) if error.code == APP_UNREGISTERED => None,
4836:                         Err(error) => return Err(error),
4837:                         Ok(_) => return Err(Fault::refuse("ax_receiver_changed")),
4838:                     }
4839:                 } else {
4840:                     let current = current?;
4841:                     let issued = issued.ax.sample()?;
4842:                     require(current.receiver == issued.receiver, "ax_receiver_changed")?;
4843:                     if let Some(ProgramTarget::Editable(edit)) = program_target {
4844:                         require(
4845:                             current.snapshot.editable.as_ref() == Ok(edit),
4846:                             "ax_editable_changed",
4847:                         )?;
4848:                     }
4849:                     if !current.receiver.tree_complete() {
4850:                         require(
4851:                             current.snapshot.editable == issued.snapshot.editable,
4852:                             "ax_receiver_changed",
4853:                         )?;
4854:                     }
4855:                     Some(current)
4856:                 };
4857:                 if let (Some(proof), Some(current)) = (raster, &current) {
4858:                     let spreadsheet = current.receiver.spreadsheet();
4859:                     let current = &current.snapshot;
4860:                     require(
4861:                         ProgramEdit::raster_target(current, g)? == program_target,
4862:                         "ax_target_changed",
4863:                     )?;
4864:                     if program_target.is_none()
4865:                         && matches!(g, Gesture::Chord(keys) if matches!(keys.as_slice(), [0xff55 | 0xff56]))
4866:                         && let Some(document) = &current.cut.document
4867:                     {
4868:                         require(
4869:                             issued.snapshot()?.cut.document.as_ref() == Some(document),
4870:                             "ax_receiver_changed",
4871:                         )?;
4872:                         proof.receiver.replace(Some(RasterReceiver::Document(document.clone())));
4873:                     } else if spreadsheet
4874:                         && matches!(g, Gesture::Chord(keys) if matches!(keys.as_slice(), [0xff09 | 0xff0d]))
4875:                     {
4876:                         // Calc commits the editor and transfers focus on Tab or Return.
4877:                         // The pinned editable was rechecked above. Settle the transition on pixels.
4878:                         proof
4879:                             .ax_fallback
4880:                             .set(Some("ax_spreadsheet_focus_transition"));
4881:                     } else if let Some(target) = program_target {
4882:                         let view = RasterTargetView::from(target, current)?;
4883:                         let editable_path = match target {
4884:                             ProgramTarget::Editable(edit) => Some(edit.object()),
4885:                             ProgramTarget::Click(_) => None,
4886:                         };
4887:                         let receiver = reader
4888:                             .raster_access
4889:                             .as_ref()
4890:                             .ok_or_else(|| Fault::refuse("ax_target_changed"))?
4891:                             .receiver(&self.w, &title, &view, editable_path, g)?;
4892:                         if let Gesture::VisualText(text) = g
4893:                             && text.contains('\n')
4894:                         {
4895:                             require(
4896:                                 receiver.text_receiver() != Some("single_line"),
4897:                                 "multiline_text_unsupported",
4898:                             )?;
4899:                         }
4900:                         if let Gesture::Chord(keys) = g
4901:                             && let [0xffe3, key @ (0x79 | 0x7a)] = keys.as_slice()
4902:                         {
4903:                             let ProgramTarget::Editable(edit) = target else {
4904:                                 return Err(Fault::refuse("ax_edit_history_unproved"));
4905:                             };
4906:                             let history = reader
4907:                                 .history
4908:                                 .as_ref()
4909:                                 .filter(|h| h.receiver.same_object(&receiver))
4910:                                 .ok_or_else(|| Fault::refuse("ax_edit_history_unproved"))?;
4911:                             let current = if *key == 0x7a {
4912:                                 &history.after
4913:                             } else {
4914:                                 &history.before
4915:                             };
4916:                             require(
4917:                                 edit.view("")["text"].as_str() == Some(current),
4918:                                 "ax_edit_history_unproved",
4919:                             )?;
4920:                         }
4921:                         if !matches!(g, Gesture::Chord(keys)
4922:                             if !RasterEditable::has_key_readback(target, keys))
4923:                         {
4924:                             // Bind a named click receiver to the inventory it was
4925:                             // issued from. Only a control new to this inventory
4926:                             // can later stand in for a receiver that disappears.
4927:                             let named = matches!(target, ProgramTarget::Click(_))
4928:                                 && matches!(g, Gesture::Click(..))
4929:                                 && receiver.view.name.as_deref().is_some_and(|n| !n.is_empty());
4930:                             // The observed and the rechecked inventories both count:
4931:                             // a control either already held is never a successor.
4932:                             proof.successor_basis.replace(named.then(|| {
4933:                                 let observed = issued.ax.sample().ok().map(|s| &s.snapshot);
4934:                                 SuccessorBasis::new(
4935:                                     observed.into_iter().chain(std::iter::once(current)),
4936:                                     observed.is_some(),
4937:                                 )
4938:                             }));
4939:                             proof.receiver.replace(Some(RasterReceiver::Control(Box::new(receiver))));
4940:                         }
4941:                     } else if ProgramEdit::ambiguous_editable(current) {
4942:                         return Err(Fault::refuse("ax_ambiguous_target"));
4943:                     } else if let Err(reason) = current.editable.as_ref() {
4944:                         match reason.as_str() {
4945:                             "ax_deadline" => proof.ax_fallback.set(Some("ax_deadline")),
4946:                             "ax_tree_incomplete" => proof.ax_fallback.set(Some("ax_tree_incomplete")),
4947:                             _ if spreadsheet => proof
4948:                                 .ax_fallback
4949:                                 .set(Some("ax_spreadsheet_editor_unavailable")),
4950:                             // A bounded walk holds no AX witness for a cut subtree.
4951:                             _ if !current.cut.is_empty() => {
4952:                                 proof.ax_fallback.set(Some("ax_tree_incomplete"))
4953:                             }
4954:                             _ => {}
4955:                         }
4956:                     } else if !current.cut.is_empty() {
4957:                         proof.ax_fallback.set(Some("ax_tree_incomplete"));
4958:                     }
4959:                 }
4960:                 authority_live()
4961:             })
4962:             .map_err(|error| match error.code.as_str() {
4963:                 CHILD_DEADLINE => Fault::refuse(crate::atspi::AX_DEADLINE),
4964:                 _ => error,
4965:             })?;
4966:         }
4967:         if self.program.is_some()
4968:             && matches!(g, Gesture::Chord(_))
4969:             && let Some(proof) = raster
4970:             && proof.receiver.borrow().is_none()
4971:             && proof.ax_fallback.get().is_none()
4972:         {
4973:             proof.ax_fallback.set(Some("ax_key_effect_unavailable"));
4974:         }
4975:         // The observer must round-trip on its own X connection before the server grab.
4976:         let mut recording = focus
4977:             .zip(d.as_ref())
4978:             .map(|(_, d)| x11::InputRecord::start(|| d.observe_display()));
4979:         let copied = if matches!(g, Gesture::Copy) {
4980:             let Some(ProgramTarget::Editable(edit)) = program_target else {
4981:                 return Err(Fault::refuse("clipboard_source_unproved"));
4982:             };
4983:             let state: RasterEditable = serde_json::from_value(edit.view(""))?;
4984:             Some(state.selected_text()?)
4985:         } else {
4986:             None
4987:         };
4988:         let selection = transfer
4989:             .map(|_| {
4990:                 if matches!(g, Gesture::VisualText(text) if text.contains(['\n', '\t'])) {
4991:                     require(
4992:                         raster.is_some_and(|proof| {
4993:                             proof
4994:                                 .receiver
4995:                                 .borrow()
4996:                                 .as_ref()
4997:                                 .and_then(RasterReceiver::control)
4998:                                 .is_some_and(|receiver| {
4999:                                     receiver.text_receiver() == Some("multiline")
5000:                                 })
5001:                         }),
5002:                         "multiline_text_receiver_unproved",
5003:                     )?;
5004:                 }
5005:                 require(
5006:                     matches!(program_target, Some(ProgramTarget::Editable(_))),
5007:                     "clipboard_receiver_unproved",
5008:                 )?;
5009:                 let display = d
5010:                     .as_ref()
5011:                     .ok_or_else(|| Fault::refuse("clipboard_display_unproved"))?;
5012:                 x11::Selection::offer(display.observe_display()?)
5013:             })
5014:             .transpose()?;
5015:         let mut attempted = false;
5016:         // The server of a Browser drag whose release is not proved.
5017:         let mut held = None;
5018:         let mut pointer_events = None;
5019:         let (main, target) = (self.main(), self.w.xid);
5020:         let program_click = self.program.as_ref().and_then(|_| raster?.program_click(g));
5021:         let unbound_raster_click = raster.is_some_and(|proof| proof.unbound_click(g));
5022:         let browser_path = self
5023:             .owned_browser
5024:             .as_ref()
5025:             .and_then(|_| raster?.unbound_pointer_path(g));
5026:         let raster_pixels = |region| {
5027:             if browser_path.is_some() {
5028:                 ScopedBrowserPress::capture(&self.x, &self.w, region)
5029:             } else {
5030:                 x11::captured_region(&self.x, &self.w, region)
5031:             }
5032:         };
5033:         let browser_drag = focus.is_none()
5034:             && browser_path.is_some()
5035:             && matches!(g, Gesture::Pointer(PointerAction::Drag(..)));
5036:         let stage_click =
5037:             focus.is_none() && (program_click.is_some() || unbound_raster_click || browser_drag);
5038:         let measure_hover = self.owned_browser.is_some() && run_hover.is_none();
5039:         let mut pending = Vec::new();
5040:         let mut hover_events = Some(&mut pending);
5041:         let moved = Cell::new(false);
5042:         // H0 (Lab only): a pure raster left click of a run whose plan opted
5043:         // in, on an owned Program display that can host the strict observer.
5044:         #[cfg(test)]
5045:         let h0 = self.dead.h0.is_some()
5046:             && stage_click
5047:             && unbound_raster_click
5048:             && matches!(g, Gesture::Click(..))
5049:             && run_hover.is_some()
5050:             && guard.is_some()
5051:             && self.owned_browser.is_none()
5052:             && d.is_some();
5053:         // Like the activation recorder, it round-trips before the server grab.
5054:         #[cfg(test)]
5055:         let mut rest_recording = (h0 && self.dead.rest.is_some()).then(|| {
5056:             x11::InputRecord::start_rest(|| d.as_ref().expect("display custody").observe_display())
5057:         });
5058:         #[cfg(test)]
5059:         let mut rest_pixels = None;
5060:         #[cfg(test)]
5061:         let mut rested: Option<x11::rest::Certificate> = None;
5062:         #[cfg(test)]
5063:         let mut rest_markers = None;
5064:         let mut dispatch_grabbed = |browser: Option<&OwnedBrowser>,
5065:                                     mut staged: Option<_>,
5066:                                     geometry: &mut u64,
5067:                                     control: &mut u64,
5068:                                     dead: &mut WatchedWindows| {
5069:             let owned = |pid| {
5070:                 owners
5071:                     .as_ref()
5072:                     .map_or(pid == self.w.pid, |set| set.contains_key(&pid))
5073:             };
5074:             if let Some(p) = &self.program {
5075:                 p.pixels(&self.x, &self.w, owned)?;
5076:                 let owners = owners.as_ref().expect("Program owners");
5077:                 let popups = own_popups(&self.x, &self.w, owners)?;
5078:                 // A Run still proves its steps on a view without popups.
5079:                 require(
5080:                     popups.is_empty() || guard.is_none() && press.is_none(),
5081:                     "drawable_obscured",
5082:                 )?;
5083:                 check_program_popups(&[&self.popups[..], &popups].concat(), g)?;
5084:                 if let Some(proof) = raster {
5085:                     proof.hide(&popups);
5086:                 }
5087:             } else if let (Some(_), Some(proof)) = (browser, raster) {
5088:                 let popups = x11::browser_surface(&self.x, &self.w)?;
5089:                 require(guard.is_none() || popups.is_empty(), "stale_browser_target")?;
5090:                 let readback = proof.browser_readback.borrow();
5091:                 if let Some(field) = readback
5092:                     .as_ref()
5093:                     .and_then(BrowserRasterReadback::text_field)
5094:                 {
5095:                     check_browser_text_surface(&self.x, &self.w, &popups, field, proof.region)?;
5096:                 } else {
5097:                     check_browser_raster_surface(&popups, g, proof.region)?;
5098:                 }
5099:             } else {
5100:                 x11::live(&self.x, &self.w, false)?;
5101:                 x11::unobscured(&self.x, &self.w)?;
5102:                 x11::focus(&self.x, target)?;
5103:             }
5104:             let click_point = program_click.or(match *g {
5105:                 Gesture::Click(px, py) if self.program.is_some() || browser.is_some() => {
5106:                     Some((px, py))
5107:                 }
5108:                 Gesture::Pointer(PointerAction::Drag(from, _)) if browser_drag => Some(from),
5109:                 _ => None,
5110:             });
5111:             let owned_hit = click_point
5112:                 .map(|(px, py)| x11::program_hit(&self.x, &self.w, px, py, owned))
5113:                 .transpose()?;
5114:             let hit = match (g, &owned_hit) {
5115:                 (_, Some(hit)) => Some(hit.point),
5116:                 (Gesture::Click(px, py), None) => {
5117:                     Some(x11::hit(&self.x, &self.w, *px, *py, owned)?)
5118:                 }
5119:                 _ => None,
5120:             };
5121:             let staged_right =
5122:                 stage_click && matches!(g, Gesture::Pointer(PointerAction::RightClick(_)));
5123:             let pointer_input = match *g {
5124:                 Gesture::Pointer(action) if !staged_right => {
5125:                     Some(x11::PointerInput::prepare(&self.x, &self.w, action, owned)?)
5126:                 }
5127:                 _ => None,
5128:             };
5129:             if let Some(proof) = raster {
5130:                 drain(&self.x, main, geometry, control, dead)?;
5131:                 let focused = x11::focus(&self.x, target)?;
5132:                 if browser.is_some() {
5133:                     require(
5134:                         x11::client_pid(&self.x, focused)? == Some(self.w.pid),
5135:                         "foreign_receiver",
5136:                     )?;
5137:                 }
5138:                 let probe = x11::input_idle(&self.x, focused)?;
5139:                 #[cfg(test)]
5140:                 let canvas_active = dead.canvas.is_some() || dead.rest.is_some();
5141:                 drain_observing(&self.x, main, (geometry, control, dead), |event| {
5142:                     #[cfg(test)]
5143:                     if canvas_active && canvas::own_crossing(event, &probe) {
5144:                         return false;
5145:                     }
5146:                     !own_probe(event, &probe)
5147:                 })?;
5148:                 require(x11::focus(&self.x, target)? == focused, "stale_focus")?;
5149:                 let pointer = self.x.query_pointer(x11::root(&self.x))?.reply()?;
5150:                 if let Gesture::Pointer(action) = *g
5151:                     && proof.receiver.borrow().is_none()
5152:                     && !staged_right
5153:                 {
5154:                     let (x, y) = action.destination();
5155:                     let local = (
5156:                         i32::from(pointer.root_x) - i32::from(self.w.x),
5157:                         i32::from(pointer.root_y) - i32::from(self.w.y),
5158:                     );
5159:                     proof
5160:                         .gesture_endpoints
5161:                         .set(Some([local, (i32::from(x), i32::from(y))]));
5162:                 }
5163:                 require(
5164:                     pointer.same_screen
5165:                         && u16::from(pointer.mask) == 0
5166:                         && self.x.query_keymap()?.reply()?.keys == [0; 32],
5167:                     "input_state_changed",
5168:                 )?;
5169:                 require(
5170:                     x11::process_identity(self.w.pid)?
5171:                         == (self.w.start_time, self.w.executable.clone()),
5172:                     "stale_process",
5173:                 )?;
5174:                 if let Some(guard) = guard {
5175:                     use run_grounding::GuardPhase;
5176:                     // This grab covers both the new search and the motion or
5177:                     // press. No CDP or AX round trip may occur inside it.
5178:                     let phase = match (staged.is_some(), g) {
5179:                         (true, _) => GuardPhase::AfterHover,
5180:                         (_, Gesture::Chord(_) | Gesture::VisualText(_)) => GuardPhase::Text,
5181:                         _ => GuardPhase::BeforeMotion,
5182:                     };
5183:                     guard.recheck(&self.x, &self.w, browser.is_some(), focused, owned, phase)?;
5184:                 }
5185:                 let pixels = raster_pixels(proof.region)?;
5186:                 #[cfg(test)]
5187:                 if h0 && staged.is_none() {
5188:                     rest_pixels = Some(pixels.clone());
5189:                 }
5190:                 if let Some(stage) = &mut staged {
5191:                     let stage: &mut StagedRasterClick<'_> = stage;
5192:                     require(
5193:                         hit == Some(stage.point) && (pointer.root_x, pointer.root_y) == stage.point,
5194:                         "input_state_changed",
5195:                     )?;
5196:                     require(owned_hit == stage.receiver, "stale_hover_receiver")?;
5197:                     require(
5198:                         owned_hit
5199:                             .as_ref()
5200:                             .map(|hit| hit.geometry(&self.x))
5201:                             .transpose()?
5202:                             == stage.geometry,
5203:                         "stale_geometry",
5204:                     )?;
5205:                     let wait_remainder = stage.early
5206:                         && (pixels != proof.before_rgb || !stage.baseline_matches(run_hover)?);
5207:                     #[cfg(test)]
5208:                     let wait_remainder = if let Some(canvas) = &mut dead.canvas {
5209:                         let eligible = canvas.final_check(&self.x, &self.w, *geometry)?;
5210:                         let expired = stage.until.is_none_or(|end| Instant::now() >= end);
5211:                         wait_remainder || stage.early && (!eligible || expired)
5212:                     } else {
5213:                         wait_remainder
5214:                     };
5215:                     // The Run hover witness owns its subscription. Replace it
5216:                     // under this grab before pressing, without another motion.
5217:                     if stage.probe.take().is_some()
5218:                         && let Some(hit) = owned_hit.as_ref()
5219:                     {
5220:                         let wake = wake.as_deref_mut().expect("staged raster wake");
5221:                         wake.arm(hit);
5222:                         #[cfg(test)]
5223:                         if let Some(canvas) = &mut dead.canvas {
5224:                             canvas.replace_probe(wake.damage.as_ref());
5225:                         }
5226:                     }
5227:                     if wait_remainder {
5228:                         stage.early = false;
5229:                         return Ok((None, staged));
5230:                     }
5231:                     #[cfg(test)]
5232:                     if let Some(lane) = &mut dead.overlap {
5233:                         // Erratum 2. The whole pre-button R against the
5234:                         // pre-hover baseline, under the grab of this press.
5235:                         let clean = pixels == proof.before_rgb;
5236:                         lane.hover_clean = Some(clean);
5237:                         if lane.strict && !clean {
5238:                             self.grant.take();
5239:                             return Err(Fault::refuse(overlap::UNQUALIFIED));
5240:                         }
5241:                     }
5242:                     #[cfg(test)]
5243:                     if let Some(h2::Slot::Resume(held)) = &dead.h2
5244:                         && pixels != held.baseline
5245:                     {
5246:                         // Erratum 2 on the staged successor: its real
5247:                         // pre-button R against the baseline bound under the
5248:                         // grab that authorized its own early motion.
5249:                         self.grant.take();
5250:                         return Err(Fault::refuse(overlap::UNQUALIFIED));
5251:                     }
5252:                     let mut positioned_click = program_click;
5253:                     if run_hover.is_none()
5254:                         && proof.receiver.borrow().is_none()
5255:                         && let (Some(point), Gesture::Click(..)) = (program_click, g)
5256:                         && let Some(readout) = XcalcReadout::read(&self.x, &self.w, point)
5257:                             .filter(|readout| readout.overlaps(proof.region))
5258:                     {
5259:                         proof.receiver.replace(Some(RasterReceiver::Xcalc(readout)));
5260:                     }
5261:                     if let (Some(press), Some(path)) = (browser_press.as_deref_mut(), browser_path)
5262:                     {
5263:                         if !browser_drag {
5264:                             press.point = run_grounding::BrowserRegion::press(
5265:                                 &self.x, &self.w, proof, path[0], &pixels,
5266:                             )?;
5267:                             if press.point.is_some() {
5268:                                 positioned_click = Some(path[0]);
5269:                             }
5270:                         }
5271:                         press.scoped =
5272:                             ScopedBrowserPress::arm(&self.x, &self.w, proof, path, &pixels)?;
5273:                     }
5274:                     proof.pre_input_rgb.replace(Some(pixels));
5275:                     proof.positioned_program_click.set(positioned_click);
5276:                 } else if !bound_text_region && proof.differs(&proof.before_rgb, &pixels) {
5277:                     if self.program.is_some()
5278:                         && matches!(g, Gesture::Chord(_) | Gesture::VisualText(_))
5279:                         && proof.caret_changed(&pixels)
5280:                     {
5281:                         // Keep both samples: toggling back to the original caret
5282:                         // state cannot become the action's visible effect.
5283:                         proof.pre_input_rgb.replace(Some(pixels));
5284:                     } else {
5285:                         self.grant.take();
5286:                         return Err(Fault::refuse("stale_region"));
5287:                     }
5288:                 }
5289:             }
5290:             if let Some(direction) = focus {
5291:                 let p = self
5292:                     .program
5293:                     .as_ref()
5294:                     .ok_or_else(|| Fault::refuse("not_program"))?;
5295:                 self.activation
5296:                     .insert(Activation::new(
5297:                         &self.x,
5298:                         p,
5299:                         &self.w,
5300:                         direction,
5301:                         owners.as_ref().unwrap(),
5302:                     )?)
5303:                     .arm(&self.x)?;
5304:             }
5305:             let focus = self.x.get_input_focus()?.reply()?;
5306:             drain_events(
```
