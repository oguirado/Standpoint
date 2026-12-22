# src/authority.rs, lines 9499 to 10280, at commit 4b468c5291efde39b51033d6cfc61c14c48cd03c

Full file: https://raw.githubusercontent.com/oguirado/Standpoint/4b468c5291efde39b51033d6cfc61c14c48cd03c/src/authority.rs

```text
9499:     impl Access {
9500:         pub(super) fn new(service: &ProgramAccess) -> Result<Self> {
9501:             Ok(Self {
9502:                 runtime: Builder::new_current_thread().enable_all().build()?,
9503:                 socket: service.socket.clone(),
9504:                 bus: service.bus,
9505:                 registry: service.registry,
9506:                 image: service.image.clone(),
9507:                 readback: None,
9508:             })
9509:         }
9510: 
9511:         pub(super) fn readback(
9512:             &mut self,
9513:             scope: &atspi::run_ax::Scope,
9514:             kind: atspi::run_ax::ReadbackKind,
9515:             end: Instant,
9516:         ) -> Result<atspi::run_ax::Readback> {
9517:             if self.readback.is_none() {
9518:                 self.readback = Some(self.run_reader()?);
9519:             }
9520:             self.readback.as_mut().unwrap().readback(scope, kind, end)
9521:         }
9522: 
9523:         /// Read the issued gedit Text object even when the last glyph is off-screen.
9524:         pub(super) fn insert_readback(
9525:             &self,
9526:             w: &Witness,
9527:             window_title: &str,
9528:             receiver: &Receiver,
9529:         ) -> Result<InsertReadback> {
9530:             const TEXT: &str = "org.a11y.atspi.Text";
9531:             const LIMIT: i32 = 4096;
9532:             let end = super::child_deadline(1.5, super::PROGRAM_READ_BUDGET);
9533:             atspi::bounded_for(
9534:                 &self.runtime,
9535:                 end.saturating_duration_since(Instant::now()),
9536:                 async {
9537:                     let (bus, id, registry) = self.connection().await?;
9538:                     let issued = &receiver.identity;
9539:                     let (app, path) = (issued.app.as_str(), issued.path.as_str());
9540:                     require(id == issued.bus && registry == issued.registry, CHANGED)?;
9541:                     atspi::identity(&bus, &id, app, w.pid).await?;
9542:                     require(
9543:                         Self::window(&bus, app, w, window_title).await? == issued.window,
9544:                         CHANGED,
9545:                     )?;
9546:                     let check_receiver = || async {
9547:                         let (_, role, states, _) =
9548:                             verify_editable(&bus, app, &issued.window, path).await?;
9549:                         require(
9550:                             role == issued.role && states.contains(State::Focused),
9551:                             CHANGED,
9552:                         )
9553:                     };
9554:                     let connection = &bus;
9555:                     let number = |name| async move {
9556:                         let value: OwnedValue = call(
9557:                             connection,
9558:                             app,
9559:                             path,
9560:                             "org.freedesktop.DBus.Properties",
9561:                             "Get",
9562:                             &(TEXT, name),
9563:                         )
9564:                         .await?;
9565:                         i32::try_from(value).map_err(Fault::runtime)
9566:                     };
9567:                     let position = || async {
9568:                         let selections: i32 =
9569:                             call(&bus, app, path, TEXT, "GetNSelections", &()).await?;
9570:                         Ok::<_, Fault>((
9571:                             number("CharacterCount").await?,
9572:                             number("CaretOffset").await?,
9573:                             selections,
9574:                         ))
9575:                     };
9576:                     check_receiver().await?;
9577:                     let (count, caret, selections) = position().await?;
9578:                     require(selections == 0, CHANGED)?;
9579:                     require(
9580:                         (0..=LIMIT).contains(&count) && (0..=count).contains(&caret),
9581:                         "ax_edit_readback_unavailable",
9582:                     )?;
9583:                     let text: String = call(&bus, app, path, TEXT, "GetText", &(0, count)).await?;
9584:                     require(
9585:                         text.len() <= count as usize * 4
9586:                             && text.chars().count() == count as usize
9587:                             && position().await? == (count, caret, selections),
9588:                         "ax_edit_readback_unavailable",
9589:                     )?;
9590:                     check_receiver().await?;
9591:                     let (x, y, width, height) =
9592:                         atspi::component_extents(&bus, app, path, CoordType::Screen).await?;
9593:                     let x = x
9594:                         .checked_sub(i32::from(w.x))
9595:                         .ok_or_else(|| Fault::refuse(CHANGED))?;
9596:                     let y = y
9597:                         .checked_sub(i32::from(w.y))
9598:                         .ok_or_else(|| Fault::refuse(CHANGED))?;
9599:                     require(
9600:                         x >= 0
9601:                             && y >= 0
9602:                             && width > 0
9603:                             && height > 0
9604:                             && width <= i32::from(w.width) - x
9605:                             && height <= i32::from(w.height) - y,
9606:                         CHANGED,
9607:                     )?;
9608:                     atspi::identity(&bus, &id, app, w.pid).await?;
9609:                     let owner: String =
9610:                         call(&bus, DB, DB_PATH, DB, "GetNameOwner", &REGISTRY).await?;
9611:                     require(
9612:                         owner == registry
9613:                             && x11::start(w.pid)? == w.start_time
9614:                             && x11::start(self.bus.0)? == self.bus.1,
9615:                         CHANGED,
9616:                     )?;
9617:                     self.image
9618:                         .witness(self.registry.0, self.registry.1, CHANGED)?;
9619:                     Ok(InsertReadback {
9620:                         editable: super::RasterEditable {
9621:                             text,
9622:                             caret: caret as usize,
9623:                             selection: None,
9624:                         },
9625:                         bounds: (x, y, width, height),
9626:                     })
9627:                 },
9628:             )
9629:         }
9630: 
9631:         async fn connection(&self) -> Result<(Connection, String, String)> {
9632:             require(x11::start(self.bus.0)? == self.bus.1, CHANGED)?;
9633:             self.image
9634:                 .witness(self.registry.0, self.registry.1, CHANGED)?;
9635:             ipc::endpoint(&self.socket)?;
9636:             let stream = UnixStream::connect(&self.socket).await?;
9637:             let peer = stream.peer_cred()?;
9638:             require(
9639:                 peer.uid() == rustix::process::getuid().as_raw()
9640:                     && peer.pid().and_then(|pid| u32::try_from(pid).ok()) == Some(self.bus.0),
9641:                 CHANGED,
9642:             )?;
9643:             let bus = zbus::connection::Builder::unix_stream(stream)
9644:                 .auth_mechanism(AuthMechanism::External)
9645:                 .build()
9646:                 .await
9647:                 .map_err(Fault::runtime)?;
9648:             let id: String = call(&bus, DB, DB_PATH, DB, "GetId", &()).await?;
9649:             let registry: String = call(&bus, DB, DB_PATH, DB, "GetNameOwner", &REGISTRY).await?;
9650:             atspi::identity(&bus, &id, &registry, self.registry.0).await?;
9651:             Ok((bus, id, registry))
9652:         }
9653: 
9654:         pub(super) fn run_reader(&self) -> Result<atspi::run_ax::Reader> {
9655:             atspi::run_ax::Reader::new(
9656:                 self.socket.clone(),
9657:                 self.bus,
9658:                 self.registry,
9659:                 self.image.clone(),
9660:             )
9661:         }
9662: 
9663:         pub(super) fn run_edges(
9664:             &self,
9665:             w: &Witness,
9666:             walk: &atspi::run_ax::Walk,
9667:             end: std::time::Instant,
9668:         ) -> Result<Vec<super::run_grounding::AxEdge>> {
9669:             use atspi_common::RelationType::{ControlledBy, ControllerFor, LabelFor, LabelledBy};
9670:             let left = end.saturating_duration_since(std::time::Instant::now());
9671:             require(!left.is_zero(), "deadline")?;
9672:             atspi::bounded_for(&self.runtime, left, async {
9673:                 let (bus, id, registry) = self.connection().await?;
9674:                 require(registry == walk.registry, "ax_registry_mismatch")?;
9675:                 let app = walk.application.as_str();
9676:                 atspi::identity(&bus, &id, app, w.pid).await?;
9677:                 let mut edges = Vec::new();
9678:                 // Both directions are defined. An application can expose only
9679:                 // the reverse link, so every actionable object participates.
9680:                 for c in &walk.controls {
9681:                     let reply = bus
9682:                         .call_method(
9683:                             Some(app),
9684:                             c.object.as_str(),
9685:                             Some(ACC),
9686:                             "GetRelationSet",
9687:                             &(),
9688:                         )
9689:                         .await
9690:                         .map_err(Fault::runtime)?;
9691:                     require(
9692:                         reply.header().sender().is_some_and(|s| s.as_str() == app),
9693:                         "ax_sender_mismatch",
9694:                     )?;
9695:                     let entries: Vec<(u32, Vec<ObjectRefOwned>)> =
9696:                         reply.body().deserialize().map_err(Fault::runtime)?;
9697:                     require(entries.len() <= 128, "ax_tree_incomplete")?;
9698:                     for (n, refs) in entries {
9699:                         let Some(kind) = [ControllerFor, ControlledBy, LabelFor, LabelledBy]
9700:                             .into_iter()
9701:                             .find(|k| *k as u32 == n)
9702:                         else {
9703:                             continue;
9704:                         };
9705:                         require(
9706:                             refs.len() <= 128 && edges.len() + refs.len() <= 4096,
9707:                             "ax_tree_incomplete",
9708:                         )?;
9709:                         for other in refs {
9710:                             require(
9711:                                 !other.is_null() && other.name_as_str() == Some(app),
9712:                                 "ax_app_changed",
9713:                             )?;
9714:                             edges.push(super::run_grounding::AxEdge {
9715:                                 object: c.object.clone(),
9716:                                 kind,
9717:                                 application: app.into(),
9718:                                 other: other.path_as_str().into(),
9719:                             });
9720:                         }
9721:                     }
9722:                 }
9723:                 atspi::identity(&bus, &id, app, w.pid).await?;
9724:                 self.image
9725:                     .witness(self.registry.0, self.registry.1, CHANGED)?;
9726:                 require(
9727:                     x11::start(w.pid)? == w.start_time && x11::start(self.bus.0)? == self.bus.1,
9728:                     CHANGED,
9729:                 )?;
9730:                 Ok(edges)
9731:             })
9732:         }
9733: 
9734:         pub(super) fn receiver(
9735:             &self,
9736:             w: &Witness,
9737:             window_title: &str,
9738:             target: &RasterTargetView,
9739:             editable_path: Option<&str>,
9740:             gesture: &super::Gesture,
9741:         ) -> Result<Receiver> {
9742:             self.resolve(w, window_title, Some(target), editable_path, gesture)
9743:         }
9744: 
9745:         /// Read whichever owned control now receives the gesture's point.
9746:         pub(super) fn successor(
9747:             &self,
9748:             w: &Witness,
9749:             window_title: &str,
9750:             gesture: &super::Gesture,
9751:         ) -> Result<Receiver> {
9752:             require(matches!(gesture, super::Gesture::Click(..)), CHANGED)?;
9753:             self.resolve(w, window_title, None, None, gesture)
9754:         }
9755: 
9756:         fn resolve(
9757:             &self,
9758:             w: &Witness,
9759:             window_title: &str,
9760:             target: Option<&RasterTargetView>,
9761:             editable_path: Option<&str>,
9762:             gesture: &super::Gesture,
9763:         ) -> Result<Receiver> {
9764:             let point = match *gesture {
9765:                 super::Gesture::Click(x, y)
9766:                 | super::Gesture::Pointer(
9767:                     super::PointerAction::DoubleClick((x, y))
9768:                     | super::PointerAction::Drag((x, y), _),
9769:                 ) => Some((x.into(), y.into())),
9770:                 _ => None,
9771:             };
9772:             super::authority_live()?;
9773:             let until = super::child_deadline(1.5, super::PROGRAM_READ_BUDGET);
9774:             let left = until.saturating_duration_since(std::time::Instant::now());
9775:             require(!left.is_zero(), atspi::AX_DEADLINE)?;
9776:             atspi::bounded_for(&self.runtime, left, async {
9777:                 let (bus, id, registry) = self.connection().await?;
9778:                 let apps: Vec<ObjectRefOwned> =
9779:                     call(&bus, &registry, ROOT, ACC, "GetChildren", &()).await?;
9780:                 require(apps.len() <= 128, CHANGED)?;
9781:                 let mut app = None;
9782:                 for node in &apps {
9783:                     let owner = node.name_as_str().ok_or_else(|| Fault::refuse(CHANGED))?;
9784:                     let pid: u32 =
9785:                         call(&bus, DB, DB_PATH, DB, "GetConnectionUnixProcessID", &owner).await?;
9786:                     if pid == w.pid {
9787:                         require(
9788:                             app.is_none()
9789:                                 && node.path_as_str() == ROOT
9790:                                 && zbus::names::UniqueName::try_from(owner).is_ok(),
9791:                             CHANGED,
9792:                         )?;
9793:                         app = Some(owner);
9794:                     }
9795:                 }
9796:                 let app = app.ok_or_else(|| Fault::refuse(CHANGED))?;
9797:                 atspi::identity(&bus, &id, app, w.pid).await?;
9798:                 let window = Self::window(&bus, app, w, window_title).await?;
9799:                 let (path, role, states, kind) = match (point, editable_path) {
9800:                     (None, Some(path)) => verify_editable(&bus, app, &window, path).await?,
9801:                     (point, _) => {
9802:                         let point = match (point, target) {
9803:                             (Some(point), _) => point,
9804:                             (None, Some(target)) => {
9805:                                 let (left, top, width, height) = target.bounds;
9806:                                 (left + width / 2, top + height / 2)
9807:                             }
9808:                             (None, None) => return Err(Fault::refuse(CHANGED)),
9809:                         };
9810:                         let surface = (0, 0, i32::from(w.width), i32::from(w.height));
9811:                         hit(&bus, app, &window, point, surface).await?
9812:                     }
9813:                 };
9814:                 let coord_type = if kind == "editable" {
9815:                     CoordType::Screen
9816:                 } else {
9817:                     CoordType::Window
9818:                 };
9819:                 let (x, y, width, height): (i32, i32, i32, i32) = call(
9820:                     &bus,
9821:                     app,
9822:                     &path,
9823:                     COMPONENT,
9824:                     "GetExtents",
9825:                     &(coord_type as u32),
9826:                 )
9827:                 .await?;
9828:                 let bounds = if kind == "editable" {
9829:                     (
9830:                         x.checked_sub(i32::from(w.x))
9831:                             .ok_or_else(|| Fault::refuse(CHANGED))?,
9832:                         y.checked_sub(i32::from(w.y))
9833:                             .ok_or_else(|| Fault::refuse(CHANGED))?,
9834:                         width,
9835:                         height,
9836:                     )
9837:                 } else {
9838:                     (x, y, width, height)
9839:                 };
9840:                 let view = RasterTargetView {
9841:                     role: kind.into(),
9842:                     name: if kind == "editable" {
9843:                         None
9844:                     } else {
9845:                         Some(title(&bus, app, &path).await?)
9846:                     },
9847:                     bounds,
9848:                     focused: states.contains(State::Focused),
9849:                 };
9850:                 require(target.is_none_or(|target| view == *target), CHANGED)?;
9851:                 atspi::identity(&bus, &id, app, w.pid).await?;
9852:                 require(x11::start(w.pid)? == w.start_time, CHANGED)?;
9853:                 let current_registry: String =
9854:                     call(&bus, DB, DB_PATH, DB, "GetNameOwner", &REGISTRY).await?;
9855:                 require(
9856:                     current_registry == registry && x11::start(self.bus.0)? == self.bus.1,
9857:                     CHANGED,
9858:                 )?;
9859:                 self.image
9860:                     .witness(self.registry.0, self.registry.1, CHANGED)?;
9861:                 Ok(Receiver {
9862:                     identity: Identity {
9863:                         bus: id,
9864:                         registry,
9865:                         app: app.into(),
9866:                         window,
9867:                         path,
9868:                         role,
9869:                     },
9870:                     states,
9871:                     view,
9872:                 })
9873:             })
9874:             .map_err(|error| match error.code.as_str() {
9875:                 "deadline" | atspi::AX_DEADLINE | super::CHILD_DEADLINE | "runtime" => error,
9876:                 _ => Fault::refuse(CHANGED),
9877:             })
9878:         }
9879: 
9880:         async fn window(
9881:             bus: &Connection,
9882:             app: &str,
9883:             w: &Witness,
9884:             expected: &str,
9885:         ) -> Result<String> {
9886:             let surface = (0, 0, i32::from(w.width), i32::from(w.height));
9887:             let drawable = (w.x.into(), w.y.into(), surface.2, surface.3);
9888:             let mut found = None;
9889:             for window in atspi::children(bus, app, ROOT).await? {
9890:                 let path = window.path_as_str();
9891:                 let role: u32 = call(bus, app, path, ACC, "GetRole", &()).await?;
9892:                 if !matches!(
9893:                     Role::try_from(role),
9894:                     Ok(Role::Frame | Role::Window | Role::Dialog | Role::FileChooser)
9895:                 ) {
9896:                     continue;
9897:                 }
9898:                 let states: StateSet = call(bus, app, path, ACC, "GetState", &()).await?;
9899:                 if !visible(states) || title(bus, app, path).await? != expected {
9900:                     continue;
9901:                 }
9902:                 let screen: (i32, i32, i32, i32) = call(
9903:                     bus,
9904:                     app,
9905:                     path,
9906:                     COMPONENT,
9907:                     "GetExtents",
9908:                     &(CoordType::Screen as u32),
9909:                 )
9910:                 .await?;
9911:                 let local: (i32, i32, i32, i32) = call(
9912:                     bus,
9913:                     app,
9914:                     path,
9915:                     COMPONENT,
9916:                     "GetExtents",
9917:                     &(CoordType::Window as u32),
9918:                 )
9919:                 .await?;
9920:                 if screen == drawable
9921:                     || (screen == surface && local == surface && states.contains(State::Active))
9922:                 {
9923:                     require(found.is_none(), CHANGED)?;
9924:                     found = Some(path.to_owned());
9925:                 }
9926:             }
9927:             found.ok_or_else(|| Fault::refuse(CHANGED))
9928:         }
9929:     }
9930: }
9931: 
9932: const RASTER_STABILITY: Duration = Duration::from_millis(450);
9933: const RASTER_CLICK_RADIUS: usize = 48;
9934: 
9935: type HoverTerminal<'a> = dyn Fn(Stamp, &StepWindow<'_>) -> Result<bool> + 'a;
9936: type HoverCapture<'a> = dyn FnMut() -> Result<Vec<u8>> + 'a;
9937: 
9938: #[derive(Clone, Copy)]
9939: struct RunHover<'a> {
9940:     window: &'a StepWindow<'a>,
9941:     motion: Stamp,
9942:     terminal: &'a HoverTerminal<'a>,
9943: }
9944: 
9945: struct RasterDispatch<'a, 'x> {
9946:     proof: &'a RasterProof,
9947:     wake: &'a mut RasterWake<'x>,
9948:     hover: Option<RunHover<'a>>,
9949:     guard: Option<&'a run_grounding::VisualGuard<'a>>,
9950:     browser_press: &'a mut BrowserPress,
9951:     /// Filled right before an input that can close the startup dialog.
9952:     startup: Option<&'a mut Option<StartupJoin>>,
9953: }
9954: 
9955: #[derive(Default)]
9956: struct BrowserPress {
9957:     point: Option<run_grounding::BrowserRegion>,
9958:     scoped: Option<ScopedBrowserPress>,
9959: }
9960: 
9961: /// A guarded Browser press can witness prompt paint adjacent to a click or
9962: /// along a drag. Retain the perimeter through the ordinary settlement frames.
9963: struct ScopedBrowserPress {
9964:     outer: RasterBox,
9965:     scope: [u16; 4],
9966:     path: [(u16, u16); 2],
9967:     baseline: Vec<u8>,
9968:     pressed_ns: u64,
9969: }
9970: 
9971: struct ScopedBrowserPaint {
9972:     outer: RasterBox,
9973:     rgb: Vec<u8>,
9974:     perimeter_sha256: String,
9975:     pressed_ns: u64,
9976:     paint_ns: u64,
9977: }
9978: 
9979: impl ScopedBrowserPress {
9980:     // Sample the same X11 root composite as the owned Browser publication.
9981:     fn capture(x: &X, w: &Witness, (left, top, width, height): RasterBox) -> Result<Vec<u8>> {
9982:         let setup = x.setup();
9983:         let screen = &setup.roots[0];
9984:         let origin = |base, offset| {
9985:             i16::try_from(i32::from(base) + i32::from(offset))
9986:                 .map_err(|_| Fault::refuse("outside_frame"))
9987:         };
9988:         let reply = x
9989:             .get_image(
9990:                 ImageFormat::Z_PIXMAP,
9991:                 screen.root,
9992:                 origin(w.x, left)?,
9993:                 origin(w.y, top)?,
9994:                 width,
9995:                 height,
9996:                 u32::MAX,
9997:             )?
9998:             .reply()?;
9999:         require(
10000:             (reply.depth, reply.visual) == (screen.root_depth, screen.root_visual),
10001:             "visual_mismatch",
10002:         )?;
10003:         let format = setup
10004:             .pixmap_formats
10005:             .iter()
10006:             .find(|f| f.depth == reply.depth)
10007:             .ok_or_else(|| Fault::refuse("unsupported_layout"))?;
10008:         let visual = screen
10009:             .allowed_depths
10010:             .iter()
10011:             .filter(|d| d.depth == reply.depth)
10012:             .flat_map(|d| &d.visuals)
10013:             .find(|v| v.visual_id == reply.visual)
10014:             .ok_or_else(|| Fault::refuse("unsupported_visual"))?;
10015:         frame::normalize(
10016:             width,
10017:             height,
10018:             *format,
10019:             *visual,
10020:             setup.image_byte_order,
10021:             &reply.data,
10022:         )
10023:     }
10024: 
10025:     fn arm(
10026:         x: &X,
10027:         w: &Witness,
10028:         proof: &RasterProof,
10029:         path: [(u16, u16); 2],
10030:         pixels: &[u8],
10031:     ) -> Result<Option<Self>> {
10032:         let (left, top, width, height) = proof.region;
10033:         let (right, bottom) = (left + width, top + height);
10034:         if pixels != proof.before_rgb
10035:             || !proof.hover_clean(Some(pixels))
10036:             || !path
10037:                 .iter()
10038:                 .all(|&(x, y)| (left..right).contains(&x) && (top..bottom).contains(&y))
10039:         {
10040:             return Ok(None);
10041:         }
10042:         let (l, t) = (left.saturating_sub(1), top.saturating_sub(1));
10043:         let outer = (
10044:             l,
10045:             t,
10046:             right.saturating_add(1).min(w.width) - l,
10047:             bottom.saturating_add(1).min(w.height) - t,
10048:         );
10049:         if outer == proof.region {
10050:             return Ok(None);
10051:         }
10052:         let baseline = timed("observe_capture", || Self::capture(x, w, outer))?;
10053:         if !crop(&baseline, outer.2, (left - l, top - t, width, height))
10054:             .flatten()
10055:             .eq(pixels)
10056:         {
10057:             return Ok(None);
10058:         }
10059:         let [(x, y), (end_x, end_y)] = path;
10060:         let padding = RASTER_CLICK_RADIUS as u16 - 1;
10061:         let scope = [
10062:             left.max(x.min(end_x).saturating_sub(padding)),
10063:             top.max(y.min(end_y).saturating_sub(padding)),
10064:             right.min(x.max(end_x).saturating_add(padding + 1)),
10065:             bottom.min(y.max(end_y).saturating_add(padding + 1)),
10066:         ];
10067:         Ok(Some(Self {
10068:             outer,
10069:             scope,
10070:             path,
10071:             baseline,
10072:             pressed_ns: crate::action::mono_ns(),
10073:         }))
10074:     }
10075: 
10076:     fn point(&self, index: usize) -> (u16, u16) {
10077:         let (x, y, width, _) = self.outer;
10078:         let width = usize::from(width);
10079:         (x + (index % width) as u16, y + (index / width) as u16)
10080:     }
10081: 
10082:     /// Outer changes veto the witness. At least one changed pixel must also
10083:     /// lie adjacent to the pressed pixel or the swept drag segment.
10084:     fn qualifies(&self, rgb: &[u8]) -> Option<bool> {
10085:         let [left, top, right, bottom] = self.scope;
10086:         let [(x0, y0), (x1, y1)] = self.path.map(|(x, y)| (i64::from(x), i64::from(y)));
10087:         let (dx, dy) = (x1 - x0, y1 - y0);
10088:         let span = dx.abs() + dy.abs();
10089:         let near_x = x0.min(x1) - 4..=x0.max(x1) + 4;
10090:         let near_y = y0.min(y1) - 4..=y0.max(y1) + 4;
10091:         let mut adjacent = false;
10092:         let mut changed = 0;
10093:         for (i, (a, b)) in self
10094:             .baseline
10095:             .as_chunks::<3>()
10096:             .0
10097:             .iter()
10098:             .zip(rgb.as_chunks::<3>().0)
10099:             .enumerate()
10100:         {
10101:             if a == b {
10102:                 continue;
10103:             }
10104:             let (x, y) = self.point(i);
10105:             let (px, py) = (i64::from(x), i64::from(y));
10106:             // Together with the endpoints' bounds, the cross product gives
10107:             // the segment padded by a square, including diagonal drags.
10108:             let cross = (dx * (py - y0) - dy * (px - x0)).abs();
10109:             if !(left..right).contains(&x)
10110:                 || !(top..bottom).contains(&y)
10111:                 || cross > span * (RASTER_CLICK_RADIUS as i64 - 1)
10112:             {
10113:                 return None;
10114:             }
10115:             adjacent |= cross <= span * 4 && near_x.contains(&px) && near_y.contains(&py);
10116:             changed += 1;
10117:         }
10118:         Some(changed >= 4 && adjacent)
10119:     }
10120: 
10121:     fn paint(
10122:         self,
10123:         b: &mut Binding,
10124:         region: RasterBox,
10125:         window: std::ops::Range<Instant>,
10126:         witness: (&Witness, u64, u64),
10127:         hover: Option<RunHover<'_>>,
10128:     ) -> Result<Option<ScopedBrowserPaint>> {
10129:         let drag = self.path[0] != self.path[1];
10130:         let prompt = Duration::from_millis(if drag { 150 } else { 75 });
10131:         let cutoff = (window.start + prompt).min(window.end);
10132:         let (source, geometry, control) = witness;
10133:         let check_window = || {
10134:             if let Some(run) = hover {
10135:                 run.window.check()?;
10136:             }
10137:             authority_live()
10138:         };
10139:         let mut candidate = None;
10140:         while Instant::now() < cutoff {
10141:             check_window()?;
10142:             let rgb = (|| {
10143:                 b.refresh()?;
10144:                 if b.w != *source || (b.geometry, b.control) != (geometry, control) {
10145:                     return Ok(None);
10146:                 }
10147:                 x11::grabbed(&b.x, || {
10148:                     if !x11::browser_surface(&b.x, &b.w)?.is_empty() {
10149:                         return Ok(None);
10150:                     }
10151:                     timed("observe_capture", || Self::capture(&b.x, &b.w, self.outer)).map(Some)
10152:                 })
10153:             })();
10154:             let rgb = match rgb {
10155:                 Ok(Some(rgb)) => rgb,
10156:                 Err(error) if matches!(error.code.as_str(), "deadline" | CHILD_DEADLINE) => {
10157:                     return Err(error);
10158:                 }
10159:                 _ => return Ok(None),
10160:             };
10161:             check_window()?;
10162:             let Some(qualifies) = self.qualifies(&rgb) else {
10163:                 return Ok(None);
10164:             };
10165:             if Instant::now() >= cutoff {
10166:                 break;
10167:             }
10168:             candidate = qualifies.then(|| (rgb, crate::action::mono_ns()));
10169:             // A drag can paint on both movement and release. Keep sampling
10170:             // inside the prompt window before pinning the frame for dwell.
10171:             if (!drag && candidate.is_some()) || !settle_retry(cutoff)? {
10172:                 break;
10173:             }
10174:         }
10175:         let Some((rgb, paint_ns)) = candidate else {
10176:             return Ok(None);
10177:         };
10178:         let (x, y, w, h) = region;
10179:         let perimeter: Vec<_> = rgb
10180:             .as_chunks::<3>()
10181:             .0
10182:             .iter()
10183:             .enumerate()
10184:             .filter(|(i, _)| {
10185:                 let (px, py) = self.point(*i);
10186:                 !(x..x + w).contains(&px) || !(y..y + h).contains(&py)
10187:             })
10188:             .flat_map(|(_, pixel)| pixel.iter().copied())
10189:             .collect();
10190:         check_window()?;
10191:         Ok((Instant::now() < window.end).then(|| ScopedBrowserPaint {
10192:             outer: self.outer,
10193:             rgb,
10194:             perimeter_sha256: frame::digest(&perimeter),
10195:             pressed_ns: self.pressed_ns,
10196:             paint_ns,
10197:         }))
10198:     }
10199: }
10200: 
10201: /// A capture can drain a paint queued after GetImage, before the next
10202: /// wait sees it. Latch it on the existing reader. This is only a veto.
10203: #[derive(Clone, Copy)]
10204: struct RasterFence {
10205:     drawable: u32,
10206:     region: (u16, u16, u16, u16),
10207:     damage: Option<u8>,
10208:     dirty: bool,
10209: }
10210: 
10211: impl RasterFence {
10212:     // A child's damage coordinates, a different report level or a short
10213:     // event cannot establish coverage of the subscribing drawable.
10214:     fn known_extent(&self, event: &Event, size: (u16, u16)) -> bool {
10215:         let Event::Unknown(raw) = event else {
10216:             return true;
10217:         };
10218:         let Some(&opcode) = raw.first() else {
10219:             return false;
10220:         };
10221:         if Some(opcode) != self.damage {
10222:             return true;
10223:         }
10224:         let word = |at: usize| u16::from_ne_bytes([raw[at], raw[at + 1]]);
10225:         let bounded = |at, limit| {
10226:             let start = word(at);
10227:             let span = word(at + 4);
10228:             i16::try_from(start).is_ok()
10229:                 && span > 0
10230:                 && start.checked_add(span).is_some_and(|end| end <= limit)
10231:         };
10232:         raw.len() == 32
10233:             && raw[1] & 0x7f == 0
10234:             && raw[4..8] == self.drawable.to_ne_bytes()
10235:             && raw[8..12] != [0; 4]
10236:             && (word(28), word(30)) == size
10237:             && bounded(16, size.0)
10238:             && bounded(18, size.1)
10239:     }
10240: 
10241:     // The hover wait consumes off-point damage. After F (or on a replacement
10242:     // subscription without a motion sequence), observe all of R on the same
10243:     // reader with bounded backoff, retaining the ordered prefix.
10244:     // No X event here can qualify a hover or establish a settled frame.
10245:     fn wait_region(
10246:         mut self,
10247:         until: Instant,
10248:         pending: &mut Vec<Event>,
10249:         mut poll: impl FnMut() -> Result<Option<Event>>,
10250:     ) -> Result<bool> {
10251:         let mut pause = Duration::from_millis(1);
10252:         if self.dirty {
10253:             return Ok(true);
10254:         }
10255:         while pending.len() < RASTER_PENDING_LIMIT && Instant::now() < until {
10256:             if let Some(event) = poll()? {
10257:                 if event.raw_response_type() & 0x80 == 0 {
10258:                     self.note(&event);
10259:                 }
10260:                 // Consume just the waking DAMAGE. Its full pixel recheck
10261:                 // decides whether to restart. Replay every structural event
10262:                 // and latch any further paint (including a fast reversion).
10263:                 if self.dirty && matches!(event, Event::Unknown(_)) {
10264:                     // H0's tracker still owes this paint its place in order.
10265:                     #[cfg(test)]
10266:                     h0::WOKE.with_borrow_mut(|woke| woke.push(event));
10267:                     return Ok(true);
10268:                 }
10269:                 pending.push(event);
10270:                 if self.dirty {
10271:                     return Ok(true);
10272:                 }
10273:             } else {
10274:                 std::thread::sleep(pause.min(until.saturating_duration_since(Instant::now())));
10275:                 pause = (pause * 2).min(Duration::from_millis(8));
10276:             }
10277:         }
10278:         Ok(false)
10279:     }
10280: 
```
