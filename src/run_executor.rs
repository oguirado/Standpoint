//! Resident GUI runs. A job snapshots the authenticated binding, then waits
//! and executes without holding the service lock. Only the journal can turn
//! a step into a returned success or a successor into input authority.
use super::*;
use crate::{
    action::{
        mono_ns,
        run_journal::{JournalTiming, Run, RunAdmission, RunScope},
    },
    atspi::run_ax as ax,
    cdp::{
        RunField,
        page_wait::{Anchor, Progress, Want},
    },
    run_protocol::{
        self, Action as Command, Admission, Custody, Expect, Locator, Observation, Plan, Predicate,
        PropertyValue, Receipt, Rect, Reply, Request, Route, Step, StepStatus,
    },
    run_reactor::{
        AppLiveness, Control, Input, Owner, Probe, RunClock, SettlementScheduler, Source, Stamp,
        StepExecutor, Transport, Watermark, Writer,
    },
};
use StepStatus::{
    CancelledBeforeInput, Deviated, InputUncertain, Passed, Refused, Settled, Unproved,
};
use run_grounding::{Grounding, Place, SemanticGuard};
use run_protocol::skills::{Invocation, Review, Scope as SkillScope};

/// All fields come from the resident's retained observation and lease, never
/// from the request. The context names this exact frame on this binding.
pub struct Published<'a> {
    pub frame_id: &'a str,
    pub observed: Observation<'a>,
    pub observation_end: Instant,
    pub provider_end: Instant,
    pub lease_end: Instant,
}

/// Measurement at the executor boundary, on CLOCK_MONOTONIC. In particular
/// CDP acknowledges an edit to this caller *after* its field readback. The
/// later effect mark includes independent recapture. These are milestones,
/// not additive spans in the transport's timing vocabulary.
#[derive(Debug, Serialize)]
pub struct StepTrace {
    pub index: u8,
    pub route: Route,
    pub input_ns: Option<u64>,
    pub ack_ns: Option<u64>,
    pub effect_ns: Option<u64>,
    pub commit_ns: Option<u64>,
    pub visible_sha256: Option<String>,
    pub frame_id: Option<String>,
    pub successor_id: Option<String>,
}

#[cfg(test)]
#[derive(Debug)]
pub(super) struct Evidence {
    pub frame_sha256: String,
    pub proof: Value,
    pub wait: Option<Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Profile {
    H1,
    C1,
    V1,
    G1,
}

#[derive(Debug, Serialize)]
pub struct Shadow {
    pub index: u8,
    pub profile: Profile,
    pub would_settle: bool,
}

#[derive(Debug)]
pub struct Report {
    pub(crate) fresh_execute: bool,
    pub reply: Reply,
    pub fresh_graphical: bool,
    pub trace: Vec<StepTrace>,
    pub journal: Vec<JournalTiming>,
    pub shadow: Vec<Shadow>,
}

impl Report {
    fn replay(reply: Reply) -> Self {
        Self {
            fresh_execute: false,
            reply,
            fresh_graphical: false,
            trace: Vec::new(),
            journal: Vec::new(),
            shadow: Vec::new(),
        }
    }

    /// Passive profiles see only immutable observations after the terminal
    /// barriers. None means no verdict. In particular there is no comparison
    /// against the default verdict and no path back to a writer or receipt.
    pub fn record_shadow(
        &mut self,
        profile: Profile,
        evaluate: impl Fn(&StepTrace) -> Option<bool>,
    ) {
        for step in &self.trace {
            if let Some(would_settle) = evaluate(step)
                && !self
                    .shadow
                    .iter()
                    .any(|v| v.index == step.index && v.profile == profile)
            {
                self.shadow.push(Shadow {
                    index: step.index,
                    profile,
                    would_settle,
                });
            }
        }
    }
}

/// One FIFO and one irreversible uncertainty fence per live incarnation.
/// A retired binding still has a read path to its original scoped records.
pub struct RunJob {
    ledger: Arc<Ledger>,
    live: Option<(Owner, Arc<AuthorityLock<Binding>>)>,
    principal: String,
    incarnation: String,
    session: String,
    budget: RequestBudget,
}

impl Service {
    pub fn run_job(&self, principal: &str, session: &str, budget: RequestBudget) -> RunJob {
        RunJob {
            ledger: self.ledger.clone(),
            live: self
                .live
                .get(session)
                .map(|l| (l.view_io.owner.clone(), l.binding.clone())),
            principal: principal.to_owned(),
            incarnation: self.incarnation.clone(),
            session: session.to_owned(),
            budget,
        }
    }
}

impl RunJob {
    fn scope(&self) -> RunScope<'_> {
        RunScope {
            principal: &self.principal,
            incarnation: &self.incarnation,
            session: &self.session,
        }
    }

    fn lookup(&self, bytes: &[u8]) -> Result<Reply> {
        match self.ledger.admit_run(self.scope(), bytes, None)? {
            RunAdmission::Rejoin(reply) => Ok(reply),
            RunAdmission::Execute(_) => Err(Fault::refuse("invalid_context")),
        }
    }

    // ID-only replay validates the sealed step identities in this job's
    // principal, incarnation and session. A pending snapshot may contain
    // only successful receipts, so matching its prefix alone is insufficient.
    fn check_predecessor(&self, chain: &run_protocol::Chain) -> Result<()> {
        let query = Request::Rejoin {
            schema: run_protocol::RequestSchema::V1,
            run_id: chain.run_id.clone(),
        };
        let predecessor = self.lookup(&query.encode()?)?;
        require(
            predecessor.status == run_protocol::RunStatus::Completed
                && predecessor.stop_index.is_none()
                && predecessor.receipts.len() == usize::from(predecessor.verified_prefix)
                && predecessor.receipts.iter().all(|r| {
                    matches!(r.status, Settled | Passed) && r.custody == Custody::Released
                }),
            "incomplete_predecessor",
        )?;
        require(
            predecessor.verified_prefix == chain.verified_prefix,
            "invalid_prefix",
        )
    }

    /// The control reader retains this handle independently of the writer.
    pub fn owner(&self) -> Result<Owner> {
        self.live
            .as_ref()
            .map(|(owner, _)| owner.clone())
            .ok_or_else(|| Fault::refuse("retired_session"))
    }

    pub fn execute(
        &self,
        bytes: &[u8],
        published: Option<Published<'_>>,
        queued: impl FnOnce(Control),
    ) -> Result<Report> {
        self.execute_inner(bytes, published, queued, None)
    }

    /// The resident supplies the review and authenticated current scope.
    /// No trigger, page, or untrusted wire field can provide either one.
    pub fn execute_skill(
        &self,
        bytes: &[u8],
        published: Option<Published<'_>>,
        review: &Review,
        scope: &SkillScope,
        queued: impl FnOnce(Control),
    ) -> Result<Report> {
        let call = Invocation::decode(bytes)?;
        let prior = match self.lookup(&call.rejoin()?) {
            Ok(reply) => Some(reply),
            Err(e) if e.code == "unknown_run" => None,
            Err(e) => return Err(e),
        };
        let original = call.context().to_owned();
        let (body, context) = review.expand(call).map_err(|e| {
            if prior.is_some() {
                Fault::refuse("run_body_changed")
            } else {
                e
            }
        })?;
        if prior.is_some() {
            // The journal compares the full normalized expansion, even after
            // withdrawal. Neither a grant nor renewed trust is needed to read.
            return self.lookup(&body).map(Report::replay);
        }
        let mut live = published.ok_or_else(|| Fault::refuse("holder_required"))?;
        require(
            original == live.observed.context && original == live.frame_id,
            "invalid_context",
        )?;
        review.qualification(scope)?;
        live.observed.context = &context;
        self.execute_inner(&body, Some(live), queued, Some((review, scope)))
    }

    fn execute_inner(
        &self,
        bytes: &[u8],
        published: Option<Published<'_>>,
        queued: impl FnOnce(Control),
        skill: Option<(&Review, &SkillScope)>,
    ) -> Result<Report> {
        // A retry never needs an unspent frame, queue slot, or a live writer.
        match self.lookup(bytes) {
            Ok(reply) => return Ok(Report::replay(reply)),
            Err(e) if e.code == "invalid_context" && published.is_some() => (),
            Err(e) => return Err(e),
        }
        let live = published.ok_or_else(|| Fault::refuse("invalid_context"))?;
        let key = frame::digest(&serde_json::to_vec(&[
            &self.principal,
            &self.incarnation,
            &self.session,
        ])?);
        let Admission::Execute {
            request: Request::Execute(plan),
            claim,
        } = run_protocol::admit(bytes, &key, None, Some(&live.observed))?
        else {
            return Err(Fault::refuse("unknown_run"));
        };
        let (owner, binding) = self
            .live
            .as_ref()
            .ok_or_else(|| Fault::refuse("retired_session"))?;
        let clock = RunClock::new(
            self.budget,
            plan.timeout_ms,
            live.lease_end
                .min(live.observation_end)
                .min(live.provider_end),
            self.budget.scaled(COMPLETION_RESERVE_SECONDS),
            self.budget.scaled(0.05),
        )?;
        let ticket = owner.queue(clock)?;
        let skill_control = skill.map(|_| ticket.control());
        queued(ticket.control());
        let mut writer = ticket.acquire()?;
        require(!owner.taking(), "session_busy")?;
        // Never replace an earlier caller deadline with a new per-call budget.
        let _scope = DEADLINE
            .get()
            .unwrap_or_else(|| AuthorityDeadline::new(self.budget, true))
            .limit(writer.clock().work_end())
            .enter();
        let mut b = deadline_lock(binding)?;
        // Another writer may have won while this caller waited.
        match self.lookup(bytes) {
            Ok(reply) => return Ok(Report::replay(reply)),
            Err(e) if e.code == "invalid_context" => (),
            Err(e) => return Err(e),
        }
        let _registration = skill
            .zip(skill_control)
            .map(|((review, scope), control)| review.attach(scope, control))
            .transpose()?;
        let review = skill.map(|(review, _)| review);
        // Only a new claim depends on the predecessor. Its terminal is
        // immutable and conveys no grant or observation to this writer.
        if let Some(chain) = &plan.chain {
            self.check_predecessor(chain)?;
        }
        let initial = b
            .visual
            .as_ref()
            .and_then(|v| v.publication.as_ref())
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        let f = &initial.0;
        require(
            f.frame_id == live.frame_id
                && f.session == self.session
                && f.host == self.incarnation
                && u32::from(f.width) == live.observed.width
                && u32::from(f.height) == live.observed.height,
            "stale_frame",
        )?;
        require(
            match live.observed.route {
                Route::Atspi => b.program_edit.is_some(),
                Route::Cdp => b.owned_browser.is_some(),
                Route::Visual => true,
            },
            "unsupported_target",
        )?;
        let first = writer.step(&plan.steps[0], live.observation_end, live.provider_end)?;
        let mut scheduler = SerialScheduler {
            claim: &claim,
            observation_end: live.observation_end,
            provider_end: live.provider_end,
            first_end: first.deadline(),
        };
        let subjects = Subject::issued(&b, &plan);
        let grounding = with_child_deadline(first.deadline(), || {
            Grounding::begin(&mut b, live.frame_id, &first)
        })?;
        let journal = match self
            .ledger
            .admit_run(self.scope(), bytes, Some(&live.observed))?
        {
            RunAdmission::Rejoin(reply) => return Ok(Report::replay(reply)),
            RunAdmission::Execute(run) => run,
        };
        #[cfg(test)]
        RUN_EVIDENCE.with_borrow_mut(|evidence| evidence.clear());
        let mut executor = GuiExecutor {
            review,
            owner,
            grounding,
            journal,
            subjects,
            route: live.observed.route,
            slots: Vec::new(),
            trace: Vec::with_capacity(plan.steps.len()),
            stop: None,
            failed_barrier: false,
        };
        let outcome = scheduler.run(&mut writer, &plan, &mut executor);
        if let Err(fault) = outcome
            && !executor.failed_barrier
        {
            // Cancellation/deadline between steps cannot leave a permanent
            // PENDING prefix. Commit an explicit no-send at the next ordinal.
            let i = executor.trace.len();
            if let Some(step) = plan.steps.get(i) {
                executor.stop_before(i as u8, step, fault)?;
            } else {
                return Err(fault);
            }
        }
        let failed = executor.failed_barrier;
        if failed && let Some(review) = review {
            review.quarantine();
        }
        let trace = std::mem::take(&mut executor.trace);
        let journal = executor
            .journal
            .timing()
            .iter()
            .map(|t| JournalTiming {
                barrier: t.barrier,
                index: t.index,
                journal_sync_ns: t.journal_sync_ns,
            })
            .collect();
        drop(executor);
        let mut reply = self.lookup(bytes)?;
        if failed {
            // Only a sealed unresolved intent can report the failed step.
            require(
                reply
                    .receipts
                    .iter()
                    .any(|r| r.reason == "intent_without_terminal" && r.custody == Custody::Fenced),
                "journal_unavailable",
            )?;
        }
        reply.timing = writer.timing();
        reply.encode(&claim)?;
        let mut report = Report {
            fresh_execute: true,
            reply,
            fresh_graphical: plan.projection == run_protocol::Return::Compact,
            trace,
            journal,
            shadow: Vec::new(),
        };
        report.record_shadow(Profile::V1, |step| {
            (step.route != Route::Visual && step.ack_ns.is_some())
                .then_some(step.visible_sha256.is_some())
        });
        Ok(report)
    }
}

/// Serial is the only schedule selected by the resident. An executor returns
/// only after the terminal barrier and the disposition of its private frame.
pub struct SerialScheduler<'a> {
    pub claim: &'a run_protocol::Claim,
    pub observation_end: Instant,
    pub provider_end: Instant,
    pub first_end: Instant,
}

impl SettlementScheduler for SerialScheduler<'_> {
    fn run(
        &mut self,
        writer: &mut Writer,
        plan: &Plan,
        executor: &mut dyn StepExecutor,
    ) -> Result<Vec<Receipt>> {
        // Check the whole admitted body before even the first executor
        // call. Step digests alone do not bind timeouts or the projection.
        let mut request = serde_json::to_value(plan)?;
        request["mode"] = json!("execute");
        run_protocol::admit(
            &serde_json::to_vec(&request)?,
            &self.claim.binding,
            Some(self.claim),
            None,
        )?;
        let mut out: Vec<Receipt> = Vec::with_capacity(plan.steps.len());
        for (i, step) in plan.steps.iter().enumerate() {
            let end = if i == 0 {
                self.first_end.min(self.provider_end)
            } else {
                self.provider_end
            };
            let mut window = writer.step(step, self.observation_end, end)?;
            let receipt = executor.execute(i as u8, step, &mut window)?;
            receipt.encode()?;
            require(
                usize::from(receipt.index) == i
                    && receipt.plan_digest == self.claim.plan_digest
                    && receipt.action_digest == step.action_digest()?
                    && receipt.expectation_digest == step.expectation_digest()?
                    && receipt.evidence_policy == plan.evidence_policy,
                "receipt_mismatch",
            )?;
            let success = receipt.goes_on();
            if success {
                require(
                    (receipt.status == Passed) == step.is_read()
                        && receipt.proved()
                            != (matches!(step.expect, Some(Expect::Delivery {}))
                                || observed_key(&receipt)
                                || receipt.answered())
                        && out.last().is_none_or(|prior| {
                            prior.epoch[1] == receipt.epoch[0]
                                && prior.sequence[1] <= receipt.sequence[0]
                        })
                        && receipt.proposal_id.as_ref().is_none_or(|id| {
                            !out.iter().any(|r| r.proposal_id.as_ref() == Some(id))
                        })
                        && (step.wait_until.is_none()
                            || receipt.wait_outcome.as_deref() == Some("verified")),
                    "receipt_mismatch",
                )?;
            }
            out.push(receipt);
            if !success {
                break;
            }
        }
        Ok(out)
    }
}

struct GuiExecutor<'a, 'b> {
    review: Option<&'a Review>,
    owner: &'a Owner,
    grounding: Grounding<'b>,
    journal: Run<'a>,
    subjects: HashMap<String, Subject>,
    route: Route,
    // Region predicates have no locator. Grounding's slots name only
    // committed targets, the journal names every instruction.
    slots: Vec<u8>,
    trace: Vec<StepTrace>,
    stop: Option<Fault>,
    failed_barrier: bool,
}

impl StepTrace {
    fn new(index: u8, route: Route) -> Self {
        Self {
            index,
            route,
            input_ns: None,
            ack_ns: None,
            effect_ns: None,
            commit_ns: None,
            visible_sha256: None,
            frame_id: None,
            successor_id: None,
        }
    }

    fn acknowledged(&mut self, r: &mut Receipt, window: &StepWindow<'_>) {
        window.acknowledged();
        self.ack_ns = Some(mono_ns());
        r.dispatch_count = Some(1);
        r.ack = Some(true);
    }
}

fn stamp(b: &Binding, r: &mut Receipt) {
    r.epoch[1] = b.control;
    r.sequence[1] = b.sequence;
}

fn duration_ms(duration: Duration) -> u32 {
    u32::try_from(duration.as_millis()).unwrap_or(u32::MAX)
}

// Both producers rejoin the native paint proof to a separately captured
// successor. Measure that bracket without estimating the provider's dwell.
fn joined_stability_ms(proved_ns: u64) -> u32 {
    duration_ms(Duration::from_nanos(mono_ns().saturating_sub(proved_ns)))
}

fn observed_key(receipt: &Receipt) -> bool {
    matches!(receipt.reason.as_str(), "caret_unchanged" | "field_emptied")
}

fn reason(fault: &Fault) -> String {
    if fault.code == "click_proof_unavailable" {
        fault.detail.clone()
    } else if fault.code.len() <= 48 && crate::action::valid_id(&fault.code) {
        fault.code.clone()
    } else {
        "native_failure".into()
    }
}

fn stop(r: &mut Receipt, fault: &Fault, uncertain: bool) {
    r.custody = Custody::Released;
    // An unmet page wait can report its final sample without a match.
    if (fault.code != "wait_unmet" || uncertain) && r.changed().is_none() {
        r.matched = None;
    }
    if r.ack == Some(true) && fault.code == "interrupted" {
        // The reading after this input ended early. Only the delivery stands.
        r.native_outcome = Some("delivered".into());
        r.wait_outcome = None;
    }
    r.reason = if r.delivered() && fault.code == "control_requested" {
        "interrupted".into()
    } else {
        reason(fault)
    };
    if matches!(
        fault.code.as_str(),
        "browser_option_absent" | "browser_option_ambiguous" | "browser_option_disabled"
    ) && let Ok(mut options) = serde_json::from_str::<Vec<String>>(&fault.detail)
    {
        options.truncate(10);
        r.options = (!options.is_empty()).then_some(options);
    }
    r.status = if uncertain {
        r.custody = Custody::Fenced;
        r.reason = "delivery_uncertain".into();
        InputUncertain
    } else if r.dispatch_count == Some(0)
        && r.wait_outcome.is_none()
        && matches!(fault.code.as_str(), "cancelled" | "disconnected")
    {
        CancelledBeforeInput
    } else if !r.delivered()
        && (r.proposal_id.is_none() || r.wait_outcome.as_deref() == Some("unmet"))
    {
        Deviated
    } else if r.dispatch_count == Some(1) {
        Unproved
    } else {
        Refused
    };
    r.value = None;
    fit_select_receipt(r);
}

fn fit_select_receipt(r: &mut Receipt) {
    // Measure the whole terminal, including JSON escapes and receipt evidence.
    while (r.options.is_some() || r.chosen.is_some() || r.value.is_some() || r.changed().is_some())
        && serde_json::to_vec(r).is_ok_and(|bytes| bytes.len() > run_protocol::MAX_RECEIPT_BYTES)
    {
        if r.changed().is_some() {
            r.matched = None;
        } else if let Some(options) = &mut r.options {
            options.pop();
            if options.is_empty() {
                r.options = None;
            }
        } else if let Some(chosen) = &mut r.chosen {
            if chosen.pop().is_none() {
                r.chosen = None;
            }
        } else if r.value.as_mut().is_some_and(|value| value.pop().is_none()) {
            r.value = None;
        }
    }
}

fn reserve(r: &Receipt) -> Result<()> {
    // Check the escaped policy as well as the largest terminal fields before
    // motion. A recovery intent is substantially smaller than its receipt.
    let mut bound = serde_json::to_value(r)?;
    bound["reason"] = json!("x".repeat(48));
    bound["status"] = json!(CancelledBeforeInput);
    bound["epoch"][1] = json!(u64::MAX);
    bound["sequence"][1] = json!(u64::MAX);
    bound["elapsed_ms"] = json!(u32::MAX);
    bound["stability_ms"] = json!(u32::MAX);
    bound["stability_policy"] = json!("semantic-visible");
    bound["evidence_digest"] = json!(r.plan_digest);
    bound["native_outcome"] = json!("delivered");
    bound["wait_outcome"] = json!("verified");
    bound["custody"] = json!(Custody::Released);
    bound["dispatch_count"] = Value::Null;
    require(
        serde_json::to_vec(&bound)?.len() <= run_protocol::MAX_RECEIPT_BYTES,
        "receipt_too_large",
    )
}

enum Ready<'s> {
    Visual(Box<Place>, Box<Proposal>),
    Semantic(Box<SemanticGuard<'s>>),
    Region,
}

impl GuiExecutor<'_, '_> {
    fn project(&self, index: u8, step: &Step) -> Result<Option<Step>> {
        use run_protocol::{Anchor, Locator, Relation};
        if index == 0 && self.route == Route::Cdp && browser_document_click(step) {
            // Ground an editable receiver by its hit and focus. The journal
            // and effect check still use the caller's document expectation.
            let mut local: Step = serde_json::from_slice(&serde_json::to_vec(step)?)?;
            local.expect = Some(Expect::Inferred {});
            return Ok(Some(local));
        }
        if self.slots.len() == usize::from(index) {
            return Ok(None);
        }
        // Keep the journal plan and predicates in the caller's coordinate
        // system. Only the locator resolved by Grounding needs a local anchor.
        let mut local: Step = serde_json::from_slice(&serde_json::to_vec(step)?)?;
        let target = if local.is_read() {
            let mut state = local.wait_until.as_mut();
            if let Some(Predicate::Event { state: proof, .. }) = state {
                state = Some(proof);
            }
            match state {
                Some(Predicate::Node { target, .. } | Predicate::Text { target, .. }) => {
                    Some(target)
                }
                _ => None,
            }
        } else {
            local.target.as_mut()
        };
        let Some(Locator::Relation { relation }) = target else {
            return Ok(None);
        };
        if matches!(relation, Relation::FocusSuccessor { .. }) {
            require(
                self.slots.last().copied() == index.checked_sub(1),
                "relation_unproved",
            )?;
        }
        let anchor = match relation {
            Relation::Child { anchor, .. }
            | Relation::ControlledBy { anchor }
            | Relation::LabelledBy { anchor }
            | Relation::FocusSuccessor { anchor } => anchor,
        };
        let Anchor::Step(ordinal) = anchor else {
            return Ok(None);
        };
        *ordinal = self
            .slots
            .iter()
            .position(|v| v == ordinal)
            .ok_or_else(|| Fault::refuse("invalid_anchor"))? as u8;
        Ok(Some(local))
    }

    fn fence(&mut self) {
        self.owner.input_uncertain();
        self.grounding.binding.uncertain = true;
        self.grounding.binding.revoke();
    }

    fn stop_before(&mut self, index: u8, step: &Step, fault: Fault) -> Result<()> {
        let proposal = (!step.is_read()).then(token).transpose()?;
        let b = &self.grounding.binding;
        let mut trace = StepTrace::new(index, self.route);
        if let Err(error) =
            self.journal
                .step(index, proposal.as_deref(), b.control, b.sequence, |_, r| {
                    r.dispatch_count = Some(0);
                    stop(r, &fault, false);
                    Ok(())
                })
        {
            self.fence();
            return Err(error);
        }
        trace.commit_ns = Some(mono_ns());
        self.trace.push(trace);
        Ok(())
    }

    fn prepare<'s>(
        &mut self,
        step: &'s Step,
        proposal: Option<&str>,
        window: &StepWindow<'_>,
    ) -> Result<Ready<'s>> {
        if let Some(error) = self.stop.take() {
            return Err(error);
        }
        let semantic = matches!(step.action, Command::Click {} | Command::Key { .. })
            && !matches!(
                step.expect,
                Some(Expect::Region { .. } | Expect::InferredRegion { .. })
            );
        let run = &mut self.grounding;
        if matches!(
            step.expect,
            Some(Expect::Region { .. } | Expect::InferredRegion { .. })
        ) {
            let id = proposal.ok_or_else(|| Fault::refuse("invalid_proposal"))?;
            let place = run.place(step, window)?;
            let (point, region, shift) = (place.point, place.region, place.shift);
            let proposal = visual_proposal(step, point, region, shift, run, id)?;
            Ok(Ready::Visual(Box::new(place), proposal))
        } else if step.is_read()
            && matches!(
                step.wait_until.as_ref().map(predicate_state),
                Some(
                    Predicate::Region { .. }
                        | Predicate::Appears { .. }
                        | Predicate::TextStable { .. }
                )
            )
        {
            Ok(Ready::Region)
        } else {
            let guard = run.semantic(step, window)?;
            if semantic
                && let Some(Locator::Relation {
                    relation:
                        run_protocol::Relation::Child {
                            anchor: run_protocol::Anchor::Step(slot),
                            ..
                        },
                }) = &step.target
                && run.binding.owned_browser.is_some()
            {
                let opener = self
                    .slots
                    .get(usize::from(*slot))
                    .ok_or_else(|| Fault::refuse("invalid_anchor"))?;
                require(
                    matches!(
                        self.journal.plan().steps[usize::from(*opener)].action,
                        Command::Click {}
                    ),
                    "look_first",
                )?;
            }
            Ok(Ready::Semantic(Box::new(guard)))
        }
    }
}

impl StepExecutor for GuiExecutor<'_, '_> {
    fn execute(&mut self, index: u8, step: &Step, window: &mut StepWindow<'_>) -> Result<Receipt> {
        let start = Instant::now();
        #[cfg(test)]
        let altered = REWRITE_EXECUTOR_STEP
            .take()
            .map(|rewrite| -> Result<Step> {
                let mut altered = serde_json::from_slice(&serde_json::to_vec(step)?)?;
                rewrite(&mut altered);
                Ok(altered)
            })
            .transpose()?;
        #[cfg(test)]
        let step = altered.as_ref().unwrap_or(step);
        let admitted = self
            .journal
            .plan()
            .steps
            .get(usize::from(index))
            .ok_or_else(|| Fault::refuse("invalid_step_index"))?;
        require(
            serde_json::to_vec(step)? == serde_json::to_vec(admitted)?,
            "run_body_changed",
        )?;
        let proposal = (!step.is_read()).then(token).transpose()?;
        let local = self.project(index, step);
        let keep_value = match (&step.action, &step.target) {
            (Command::Type { .. }, Some(Locator::Id { id })) => self.journal.plan().steps
                [usize::from(index) + 1..]
                .iter()
                .flat_map(|s| s.precondition.iter().chain(&s.wait_until))
                .any(|p| matches!(text_target(p), Some(Locator::Id { id: later }) if later == id)),
            _ => false,
        };
        let mut replacement = None;
        let mut handover = None;
        let mut navigated = false;
        let tail = &self.journal.plan().steps[usize::from(index) + 1..];
        let last = tail.is_empty();
        let wait_only = !last && tail.iter().all(|s| matches!(s.action, Command::Wait {}));
        // A page-wait suffix reads the owned document directly. It needs no
        // new control inventory, which a fast stream may never hold still.
        let page_suffix =
            wait_only && step.wait_until.is_none() && tail.iter().all(Step::page_wait);
        let ready = with_child_deadline(window.deadline(), || match local.as_ref() {
            Ok(mapped) => {
                let step = mapped.as_ref().unwrap_or(step);
                self.prepare(step, proposal.as_deref(), window)
            }
            Err(error) => Err(error.clone()),
        });
        let next_page = if wait_only
            && step.wait_until.is_none()
            && matches!(step.expect, Some(Expect::Delivery {}))
        {
            self.journal.plan().steps[usize::from(index) + 1]
                .wait_until
                .as_ref()
                .filter(|p| p.page_wait())
                .map(|p| page_spec(p, &self.subjects))
                .transpose()
        } else {
            Ok(None)
        };
        let visual = matches!(
            step.expect,
            Some(Expect::Region { .. } | Expect::InferredRegion { .. })
        );
        let region_read = matches!(ready, Ok(Ready::Region));
        let page_read = step.page_wait();
        let mut trace = StepTrace::new(
            index,
            if visual || region_read && !page_read {
                Route::Visual
            } else {
                self.route
            },
        );
        let run = &mut self.grounding;
        let (epoch, seq) = (run.binding.control, run.binding.sequence);
        trace.frame_id = run.binding.grant.as_ref().map(|g| g.0.clone());
        let review = self.review;
        run.binding.run_step = true;
        let committed = self
            .journal
            .step(index, proposal.as_deref(), epoch, seq, |_, r| {
                r.dispatch_count = Some(0);
                let mut action = Attempt {
                    r,
                    trace: &mut trace,
                    window,
                    owner: self.owner,
                    subjects: &self.subjects,
                    document_frame: None,
                    handover: &mut handover,
                    delivery_handover: !last && !page_suffix,
                    wait_only,
                    next_page,
                };
                let result = with_child_deadline(action.window.deadline(), || {
                    reserve(action.r)?;
                    action.window.check()?;
                    let _send = review.map(Review::handoff).transpose()?;
                    action.perform(run, step, ready?, keep_value)
                });
                if let Some(id) = action.document_frame.take() {
                    navigated = true;
                    // A new document has no transferable old target set.
                    let b = &mut run.binding;
                    if b.grant.as_ref().is_some_and(|(issued, _)| id == *issued) {
                        b.grant.take();
                    }
                    b.credits.remove(&id);
                    if let Some(v) = b.visual.as_mut()
                        && v.publication.as_ref().is_some_and(|p| p.0.frame_id == id)
                    {
                        v.publication.take();
                    }
                }
                stamp(run.binding, r);
                r.elapsed_ms = duration_ms(start.elapsed());
                match result {
                    Ok(value) => {
                        replacement = value;
                        r.custody = Custody::Released;
                        (r.status, r.reason) = if r.answered() {
                            (Unproved, std::mem::take(&mut r.reason))
                        } else if r.delivered() {
                            let reason = if observed_key(r) {
                                &r.reason
                            } else if wait_only && step.wait_until.is_none() {
                                "wait_only"
                            } else {
                                "effect_unproved"
                            };
                            (Unproved, reason.into())
                        } else if r.stability_policy.as_deref() == Some("screen_answered") {
                            (Settled, "screen_answered".into())
                        } else if navigated && r.chosen.is_some() {
                            (Settled, "document_changed".into())
                        } else if step.is_read() {
                            (Passed, "verified".into())
                        } else if matches!(step.expect, Some(Expect::Inferred {}))
                            && matches!(&step.wait_until, Some(Predicate::Node {
                                property, equals: PropertyValue::Flag(true), ..
                            }) if property == "focused")
                        {
                            (Settled, "inferred_focus".into())
                        } else {
                            (Settled, "verified".into())
                        };
                        fit_select_receipt(r);
                    }
                    Err(fault) => {
                        stop(
                            r,
                            &fault,
                            run.binding.uncertain || r.dispatch_count.is_none(),
                        );
                    }
                }
                if let Some(review) = review
                    && (matches!(r.status, Unproved | Deviated | InputUncertain)
                        || matches!(
                            r.reason.as_str(),
                            "ambiguous_target"
                                | "stale_target"
                                | "stale_browser_target"
                                | "rotated_document"
                                | "stale_region"
                        ))
                {
                    review.quarantine();
                }
                if r.dispatch_count == Some(0) && !r.motion {
                    trace.input_ns = None;
                }
                Ok(())
            });
        run.binding.run_step = false;
        if committed.is_err()
            && let Some(review) = review
        {
            review.quarantine();
        }
        if committed.is_ok() {
            trace.commit_ns = Some(mono_ns());
        }
        self.trace.push(trace);
        let receipt = match committed {
            Err(error) => {
                self.failed_barrier = true;
                let _ = run.committed(Err(error.clone()), window);
                self.fence();
                return Err(error);
            }
            Ok(r) => Receipt::decode(&r.encode()?)?,
        };
        if receipt.status == InputUncertain {
            self.fence();
        }
        if (navigated || matches!(step.expect, Some(Expect::Document {})))
            && receipt.status == Settled
        {
            self.stop = Some(Fault::refuse(
                if self
                    .grounding
                    .binding
                    .owned_browser
                    .as_ref()
                    .and_then(|b| b.publication.as_ref())
                    .is_some_and(|at| at.dialog.is_some())
                {
                    "js_dialog_open"
                } else {
                    "rotated_document"
                },
            ));
        } else if !region_read
            && receipt.goes_on()
            && !(page_suffix && receipt.reason == "wait_only")
        {
            // Cancellation after a sync cannot erase its durable result.
            // Retire J and stop the next ordinal without touching its target.
            // Only project after Run::step has checked and sealed the
            // original ordinal and both digests. No local ID is persisted.
            let mut projected;
            let slot = if self.slots.len() == usize::from(index) {
                &receipt
            } else {
                projected = Receipt::decode(&receipt.encode()?)?;
                projected.index = self.slots.len() as u8;
                if let Ok(Some(mapped)) = &local {
                    projected.action_digest = mapped.action_digest()?;
                    projected.expectation_digest = mapped.expectation_digest()?;
                }
                &projected
            };
            #[cfg(test)]
            if let Some(interpose) = BEFORE_HANDOFF.take() {
                interpose(self.grounding.binding);
            }
            match self.grounding.committed(Ok(slot), window) {
                Ok(()) => {
                    self.slots.push(index);
                    // This is an expected replacement, never an observation.
                    // Publish it privately only after the terminal sync and
                    // the target handoff. A new input retires the old one.
                    if let Some(Locator::Id { id }) = &step.target
                        && let Some(Subject::Field { value, .. }) = self.subjects.get_mut(id)
                    {
                        *value = replacement;
                    }
                }
                Err(error) => self.stop = Some(handover.unwrap_or(error)),
            }
        }
        #[cfg(test)]
        tests::interpose(&AFTER_STEP);
        Ok(receipt)
    }
}

/// A step by picture as a proposal on the current picture, which can lie `shift` pixels away
/// from the one that the plan was made for.
fn visual_proposal(
    step: &Step,
    (x, y): (u16, u16),
    region: Rect,
    shift: (i32, i32),
    run: &Grounding<'_>,
    proposal: &str,
) -> Result<Box<Proposal>> {
    let f = run.frame()?;
    let visual = run.binding.visual.as_ref();
    let run = &visual.ok_or_else(|| Fault::refuse("stale_target"))?.run;
    let moved = |x: u32, y: u32| {
        let at = |v: u32, by: i32| u16::try_from(i64::from(v) + i64::from(by));
        match (at(x, shift.0), at(y, shift.1)) {
            (Ok(x), Ok(y)) => Ok(json!({"x":x,"y":y})),
            _ => Err(Fault::refuse("stale_region")),
        }
    };
    let mut action = json!({"x":null,"y":null,"keysym":null,"text":null,"ms":null,"element_id":null,"mark_id":null});
    let (kind, point) = match &step.action {
        Command::ClickAt {} => ("click_at", true),
        Command::RightClick {} => ("right_click", true),
        Command::DoubleClick {} => ("double_click", true),
        Command::Drag { to } => {
            action["from"] = json!({"x":x,"y":y});
            action["to"] = moved(to.x, to.y)?;
            ("drag", false)
        }
        Command::Scroll { dx, dy } => {
            action["dx"] = json!(dx);
            action["dy"] = json!(dy);
            ("scroll", true)
        }
        Command::Hold(hold) | Command::HoldHere(hold) => {
            action["hold"] = json!(hold);
            if shift != (0, 0) && !hold.path.is_empty() {
                let path = hold.path.iter().map(|p| moved(p.x.into(), p.y.into()));
                action["hold"]["path"] = json!(path.collect::<Result<Vec<_>>>()?);
            }
            ("hold", matches!(step.action, Command::Hold(..)))
        }
        Command::Type { text, paste, .. } => {
            action["text"] = json!(text);
            if *paste {
                action["paste"] = json!(true);
            }
            ("type_visible", false)
        }
        Command::Key { keysym } => {
            action["keysym"] = json!(keysym);
            ("key_visible", false)
        }
        Command::Keys { keysym, count } => {
            action["keysym"] = json!(keysym);
            action["count"] = json!(count);
            ("key_visible", false)
        }
        _ => return Err(Fault::refuse("unsupported_action")),
    };
    action["kind"] = json!(kind);
    if point {
        action["x"] = json!(x);
        action["y"] = json!(y);
    }
    let body = json!({"run":run,"host":f.host,"session":f.session,"frame":f.frame_id,"target":f.frame_id,
        "proposal_id":proposal,"decision":{"schema":"cu.action/v1","observation":f.frame_id,"action":action,
        "expectation":{"kind":"changed_region","region":region},"confidence":1.0,"need_reasoning":null}});
    let mut proposal = Proposal::decode(&body.to_string())?;
    proposal.normalize_visual()?;
    Ok(proposal)
}

struct Attempt<'a, 'w> {
    r: &'a mut Receipt,
    trace: &'a mut StepTrace,
    window: &'a mut StepWindow<'w>,
    owner: &'a Owner,
    subjects: &'a HashMap<String, Subject>,
    document_frame: Option<String>,
    /// Why the next step cannot start from the page a delivery left.
    handover: &'a mut Option<Fault>,
    delivery_handover: bool,
    wait_only: bool,
    next_page: Result<Option<(Option<&'a Anchor>, Want)>>,
}

impl Attempt<'_, '_> {
    fn perform(
        &mut self,
        run: &mut Grounding<'_>,
        step: &Step,
        ready: Ready<'_>,
        keep_value: bool,
    ) -> Result<Option<Box<BrowserRasterReadback>>> {
        let ready = match ready {
            Ready::Semantic(guard) if matches!(step.expect, Some(Expect::Delivery {})) => {
                return self.deliver(run, step, *guard).map(|()| None);
            }
            Ready::Visual(place, proposal) => {
                return self.act(run, step, *place, &proposal).map(|()| None);
            }
            ready => ready,
        };
        let r = &mut *self.r;
        let trace = &mut *self.trace;
        let window = &mut *self.window;
        let mut subject = None;
        let mut feedback = None;
        let mut signalled = false;
        let mut dialog_frame = None;
        let proposal = r.proposal_id.clone();
        let proof = match ready {
            Ready::Region => {
                let state = step
                    .wait_until
                    .as_ref()
                    .ok_or_else(|| Fault::refuse("invalid_read_step"))?;
                let proof = if step.page_wait() {
                    let spec = page_spec(state, self.subjects)?;
                    let armed = arm_page(run.binding, spec, window, false)?;
                    let mut sample = None;
                    let result = poll_page(run.binding, armed, window, &mut sample);
                    let (quiet_ms, page_busy) = sample.unzip();
                    r.matched = Some(run_protocol::WaitEvidence {
                        matched: result.as_ref().ok().cloned(),
                        quiet_ms,
                        page_busy,
                        changed: None,
                    });
                    if result.as_ref().is_err_and(|e| e.code == "wait_unmet") {
                        r.wait_outcome = Some("unmet".into());
                    }
                    json!({"predicate":frame::digest(&serde_json::to_vec(state)?), "matched":result?})
                } else {
                    wait(
                        run.binding,
                        state,
                        None,
                        self.owner,
                        window,
                        matches!(step.action, Command::Assert {}),
                    )?
                };
                r.wait_outcome = Some("verified".into());
                proof
            }
            Ready::Visual(..) => return Err(Fault::refuse("unsupported_action")),
            Ready::Semantic(guard) => {
                let owner = self.owner;
                let id = guard.id().to_owned();
                let target = Subject::from_binding(run.binding, &id)?;
                subject = Some(target);
                let result =
                    run.execute_semantic(*guard, proposal.as_deref(), window, |b, current, w| {
                        require(id == current, "stale_target")?;
                        let target = subject.as_ref();
                        if step.is_read() {
                            let state = step
                                .wait_until
                                .as_ref()
                                .ok_or_else(|| Fault::refuse("invalid_read_step"))?;
                            let selected = predicate_target(step, state, target, self.subjects)?;
                            let value = wait(
                                b,
                                state,
                                selected,
                                owner,
                                w,
                                matches!(step.action, Command::Assert {}),
                            )?;
                            r.wait_outcome = Some("verified".into());
                            return Ok(value);
                        }
                        precondition(b, step, target, self.subjects, w)?;
                        if let Some(selected) = subject.as_mut() {
                            selected.arm_value_wait(b, step, keep_value)?;
                        }
                        let (proof, local) = b.lending(|b| {
                            let mut delivery = Delivery {
                                b,
                                window: w,
                                r,
                                trace,
                            };
                            if delivery.b.owned_browser.is_some() {
                                delivery.browser(step, current)
                            } else {
                                delivery.program(step, current, owner)
                            }
                        })?;
                        feedback = Some(local);
                        Ok(proof)
                    });
                let (proof, local) = match (feedback, result) {
                    // Only acknowledged navigation can rejoin a rotated document.
                    (Some(Feedback::Navigation(nav)), Err(e)) if e.code == "rotated_document" => {
                        let (proof, local) = nav
                            .recapture(run.binding, window, &mut self.document_frame)
                            .map_err(|error| {
                                if matches!(step.expect, Some(Expect::State {})) {
                                    unavailable_click_proof(r, step, "was delivered")
                                } else {
                                    error
                                }
                            })?;
                        (proof, Some(Feedback::Stable(local)))
                    }
                    (Some(Feedback::BrowserSuccessor(dialog)), Ok(proof)) => {
                        require(
                            step.wait_until.is_none(),
                            if proof["kind"] == "modal_opened" {
                                "js_dialog_open"
                            } else {
                                "rotated_document"
                            },
                        )?;
                        dialog_frame = Some(dialog.recapture(
                            run.binding,
                            window,
                            &proof,
                            &mut self.document_frame,
                        )?);
                        (proof, Some(Feedback::Readback))
                    }
                    (_, Err(e)) => return Err(e),
                    (Some(Feedback::Navigation(_)), Ok(_)) => {
                        return Err(Fault::refuse("unjoined_effect"));
                    }
                    (local, Ok(proof)) => (proof, local),
                };
                if proof["caret_unchanged"] == true {
                    r.reason = "caret_unchanged".into();
                } else if proof["kind"] == "field_emptied" {
                    r.reason = "field_emptied".into();
                } else if !step.is_read() {
                    let stability = match local {
                        Some(Feedback::Stable(local)) => {
                            local.join(run.binding, window)?;
                            signalled = matches!(
                                local.witnessed,
                                Witnessed::Control {
                                    signalled: true,
                                    ..
                                }
                            );
                            trace.visible_sha256 = Some(local.digest);
                            duration_ms(local.stability)
                        }
                        Some(Feedback::JoinedSince(proved_ns)) => {
                            trace.visible_sha256 =
                                proof["visible_sha256"].as_str().map(str::to_owned);
                            require(trace.visible_sha256.is_some(), "visible_effect_unproved")?;
                            joined_stability_ms(proved_ns)
                        }
                        Some(Feedback::Readback) => 0,
                        _ => return Err(Fault::refuse("unjoined_effect")),
                    };
                    r.stability_policy = Some(if trace.visible_sha256.is_none() {
                        "semantic-readback".into()
                    } else if proof["caret_readback"] == true {
                        "semantic-caret".into()
                    } else {
                        "semantic-visible".into()
                    });
                    r.stability_ms = Some(stability);
                }
                proof
            }
        };
        window.check()?;
        let b = &mut *run.binding;
        b.holder.ai()?;
        b.refresh()?;
        require(!b.uncertain && b.activation.is_none(), "delivery_uncertain")?;
        let frame = match &dialog_frame {
            Some(frame) => frame,
            None => current(b)?,
        };
        trace.successor_id = Some(frame.frame_id.clone());
        if !step.is_read() {
            require(
                r.dispatch_count == Some(1)
                    && r.ack == Some(true)
                    && r.epoch[0].checked_add(1) == Some(frame.control_epoch)
                    && frame.sequence > r.sequence[0]
                    && trace.frame_id.as_deref() != Some(&frame.frame_id),
                "unjoined_effect",
            )?;
            if observed_key(r) {
                if let Some(predicate) = &step.wait_until {
                    require(r.reason == "field_emptied", "effect_unproved")?;
                    let selected =
                        predicate_target(step, predicate, subject.as_ref(), self.subjects)?;
                    wait(b, predicate, selected, self.owner, window, false)?;
                }
                r.native_outcome = Some("delivered".into());
                // Only the local observation is verified. Neither key proves an effect.
                r.wait_outcome = Some("verified".into());
                return Ok(None);
            }
            if b.owned_browser.is_some() && matches!(step.action, Command::Click {}) {
                let observed = match (&step.expect, proof["kind"].as_str()) {
                    (Some(Expect::State {}), Some("document_changed")) => "changed the document",
                    (Some(Expect::Document {}), Some("modal_opened")) => "opened a dialog",
                    (Some(Expect::Document {}), Some("focused_control")) => "focused the control",
                    (
                        Some(Expect::Document {}),
                        Some("dom_changed" | "visible_control_changed"),
                    ) => "changed the control state",
                    _ => "",
                };
                if !observed.is_empty() {
                    return Err(unavailable_click_proof(r, step, observed));
                }
            }
            r.native_outcome = Some("verified".into());
        }
        trace.effect_ns = Some(mono_ns());
        r.evidence_digest = Some(frame::digest(&serde_json::to_vec(&(
            &r.proposal_id,
            &r.action_digest,
            &r.expectation_digest,
            &frame.frame_id,
            &frame.sha256,
            &proof,
        ))?));
        #[cfg(test)]
        RUN_EVIDENCE.with_borrow_mut(|evidence| {
            evidence.insert(
                trace.index,
                Evidence {
                    frame_sha256: frame.sha256.clone(),
                    proof,
                    wait: None,
                },
            );
        });
        if !step.is_read()
            && let Some(predicate) = &step.wait_until
        {
            let verified = (|| {
                let selected = predicate_target(step, predicate, subject.as_ref(), self.subjects)?;
                let same = selected
                    .zip(subject.as_ref())
                    .is_some_and(|(a, b)| std::ptr::eq(a, b));
                let state = if signalled && same && scoped_change(predicate) {
                    predicate_state(predicate)
                } else {
                    predicate
                };
                wait(b, state, selected, self.owner, window, false)
            })();
            match verified {
                Ok(state) => {
                    r.wait_outcome = Some("verified".into());
                    r.evidence_digest = Some(frame::digest(&serde_json::to_vec(&(
                        &r.evidence_digest,
                        &state,
                    ))?));
                    #[cfg(test)]
                    RUN_EVIDENCE.with_borrow_mut(|evidence| {
                        evidence.get_mut(&trace.index).unwrap().wait = Some(state);
                    });
                }
                Err(error) => {
                    if matches!(error.code.as_str(), "wait_unmet" | "assertion_failed") {
                        r.wait_outcome = Some("unmet".into());
                    }
                    return Err(error);
                }
            }
        }
        window.check()?;
        b.refresh()?;
        if dialog_frame.is_some() {
            require(
                b.grant.as_ref().is_some_and(|(id, epoch)| {
                    Some(id) == trace.successor_id.as_ref() && *epoch == (b.geometry, b.control)
                }),
                "stale_frame",
            )?;
        } else {
            require(
                Some(&current(b)?.frame_id) == trace.successor_id.as_ref(),
                "stale_frame",
            )?;
        }
        window.check()?;
        Ok(match subject {
            Some(Subject::Field { value, .. }) if keep_value => value,
            _ => None,
        })
    }
}

impl Attempt<'_, '_> {
    /// One step by picture. It gets the word that a proposal gets. The plan goes on when the
    /// screen answered, and also when it did not after a key, a press into the field that has the
    /// keyboard, and a text that stands there. It ends when nobody took what it pasted, unless a
    /// dialog came first, which the next step names.
    fn act(
        &mut self,
        run: &mut Grounding<'_>,
        step: &Step,
        place: Place,
        proposal: &Proposal,
    ) -> Result<()> {
        precondition(run.binding, step, None, self.subjects, self.window)?;
        run.binding.dead.run_region = RegionCheck::from_step(step);
        let mut record = json!({"dispatch_count":0});
        self.trace.input_ns = Some(mono_ns());
        let key = match &step.action {
            Command::Key { .. } | Command::Keys { .. } => true,
            Command::Hold(hold) | Command::HoldHere(hold) => hold.button.is_none(),
            _ => false,
        };
        let proved = |record: &Value| record["status"] == "settled";
        let result = run.act(
            place,
            proposal,
            &mut record,
            self.window,
            |record, answer| {
                let ack = &record["ack"];
                let cut = ack["text_stopped"].is_string() || ack["hold"]["stopped"].is_string();
                let untaken = ack["selection_taken"] == false && !answer.dialog;
                !cut && !untaken && (key || answer.answered || answer.there || proved(record))
            },
        );
        run.binding.dead.run_region = None;
        self.acknowledge(run.binding, &mut record, proposal)?;
        let answer = result?;
        self.trace.successor_id = Some(run.frame()?.frame_id.clone());
        if proved(&record) {
            let effect = record["effect"].take();
            let still = record["settle_end_mono_ns"]
                .as_u64()
                .unwrap_or_else(mono_ns);
            let screen = effect["kind"] == "screen_answered";
            let policy = if screen {
                "screen_answered"
            } else {
                "full-region"
            };
            self.verified(run, policy, still, effect)?;
        } else {
            let reason = match record["reason"].as_str() {
                _ if record["ack"]["selection_taken"] == false => "clipboard_transfer_unproved",
                reason => reason.unwrap_or("region_change_unproved"),
            };
            let reason = Fault::refuse(reason);
            if !answer.boxes.is_empty() {
                self.r.matched = Some(run_protocol::WaitEvidence {
                    changed: Some(answer.boxes),
                    ..Default::default()
                });
            }
            if !run.goes_on() {
                return Err(reason);
            }
            let outcome = if answer.answered {
                "answered"
            } else {
                "unchanged"
            };
            self.r.native_outcome = Some(outcome.into());
            self.r.reason = self::reason(&reason);
        }
        if let Some(predicate) = &step.wait_until {
            let selected = predicate_target(step, predicate, None, self.subjects)?;
            let met = wait(
                run.binding,
                predicate,
                selected,
                self.owner,
                self.window,
                false,
            );
            self.r.wait_outcome = Some(if met.is_ok() { "verified" } else { "unmet" }.into());
            met?;
        }
        self.window.check()
    }

    /// Seal the proof of a step by picture with the frame that shows it.
    fn verified(
        &mut self,
        run: &Grounding<'_>,
        policy: &str,
        proved_ns: u64,
        effect: Value,
    ) -> Result<()> {
        let frame = run.frame()?;
        let r = &mut *self.r;
        r.stability_policy = Some(policy.into());
        r.stability_ms = Some(joined_stability_ms(proved_ns));
        r.native_outcome = Some("verified".into());
        r.evidence_digest = Some(frame::digest(&serde_json::to_vec(&(
            &r.proposal_id,
            &r.action_digest,
            &r.expectation_digest,
            &frame.frame_id,
            &frame.sha256,
            &effect,
        ))?));
        self.trace.effect_ns = Some(mono_ns());
        self.trace.visible_sha256 = effect["recapture_region_sha256"]
            .as_str()
            .map(str::to_owned);
        #[cfg(test)]
        RUN_EVIDENCE.with_borrow_mut(|evidence| {
            let proof = Evidence {
                frame_sha256: frame.sha256.clone(),
                proof: effect,
                wait: None,
            };
            evidence.insert(r.index, proof);
        });
        Ok(())
    }

    /// What the wire knows of an input by picture.
    fn acknowledge(&mut self, b: &mut Binding, record: &mut Value, p: &Proposal) -> Result<()> {
        let r = &mut *self.r;
        r.motion = record["motion"] == true;
        #[cfg(test)]
        if let Some(rewrite) = REWRITE_VISUAL_ACK.take() {
            rewrite(&mut record["ack"]);
        }
        if b.uncertain {
            r.dispatch_count = None;
        } else if record["dispatch_count"] == 1 {
            r.dispatch_count = Some(1);
            let ack = &record["ack"];
            if ack["frame_id"] != p.frame
                || ack["control_epoch"].as_u64() != r.epoch[0].checked_add(1)
                || ack["events"].as_u64().is_none_or(|n| n == 0)
                    && !ack["hold"]["stopped"].is_string()
                || !matches!(
                    ack["native"].as_str(),
                    Some("checked_xtest" | "checked_cdp")
                )
            {
                b.uncertain = true;
                return Err(Fault::refuse("delivery_uncertain"));
            }
            self.trace.ack_ns = record["dispatch_end_mono_ns"].as_u64();
            r.ack = Some(true);
            if let Some(lines) = ack["typed_lines"].as_u64() {
                r.chosen = Some(lines.to_string());
                r.native_outcome = Some("delivered".into());
            }
        }
        Ok(())
    }

    /// Press a control whose effect nothing proves, because the caller asked
    /// for it. A delivered click stays UNPROVED. Its own condition retains
    /// its existing behavior. A bare click can leave a read-only wait suffix.
    fn deliver(
        &mut self,
        run: &mut Grounding<'_>,
        step: &Step,
        guard: SemanticGuard<'_>,
    ) -> Result<()> {
        let (r, window) = (&mut *self.r, &mut *self.window);
        let proposal = r.proposal_id.clone().unwrap_or_default();
        run.admit(&guard, window)?;
        let b = &mut *run.binding;
        let target = guard.id().to_owned();
        let subject = Subject::from_binding(b, &target)?;
        precondition(b, step, Some(&subject), self.subjects, window)?;
        let until = step.wait_until.as_ref();
        let (mut page, mut selected) = (None, None);
        let spec = match until {
            Some(predicate) if predicate.page_wait() => Some(page_spec(predicate, self.subjects)?),
            Some(predicate) => {
                selected = predicate_target(step, predicate, Some(&subject), self.subjects)?;
                let met = sample(b, predicate, selected, window)?;
                require(!met, "condition_already_met")?;
                None
            }
            None => self.next_page.clone()?,
        };
        if let Some(spec) = spec {
            // Take the baseline before pressing, including when a page
            // renders the next wait's match in the click handler itself.
            window.prepare_input(Input::Browser)?;
            page = Some(arm_page(b, spec, window, true)?);
        }
        let sent = (|| {
            let (effect, _) = Delivery {
                b: &mut *run.binding,
                window,
                r,
                trace: self.trace,
            }
            .browser_transition(step, BrowserInput::Click { target })?;
            r.native_outcome = Some("delivered".into());
            let reason = match effect["kind"].as_str() {
                Some("document_changed") => "rotated_document",
                Some("modal_opened") => "js_dialog_open",
                Some("unproved") if until.is_none() && !self.wait_only => {
                    effect["reason"].as_str().unwrap_or("effect_unproved")
                }
                _ => "effect_unproved",
            };
            require(
                reason == "effect_unproved" && (until.is_some() || self.wait_only),
                reason,
            )?;
            run.succeed(&guard, window)
        })();
        let b = &mut *run.binding;
        // A condition that is never polled ends with its click.
        if let (Err(_), Some((document, _)), Some(browser)) = (&sent, &page, &mut b.owned_browser) {
            browser.port.end_wait(document, r.dispatch_count == Some(0));
        }
        sent?;
        if let Some(predicate) = until {
            let result = match page {
                Some(armed) => poll_page(b, armed, window, &mut None).map(Some),
                None => wait(b, predicate, selected, self.owner, window, false).map(|_| None),
            };
            r.matched = result
                .inspect_err(|e| {
                    if e.code == "wait_unmet" {
                        r.wait_outcome = Some("unmet".into());
                    }
                })?
                .map(|matched| run_protocol::WaitEvidence {
                    matched: Some(matched),
                    ..Default::default()
                });
            r.wait_outcome = Some("verified".into());
        } else if page.is_some() {
            let control = b.control;
            page_port(b)?.carry_wait(control);
        }
        if self.delivery_handover {
            *self.handover = run.finish_delivery(guard, &proposal, window).err();
        }
        self.trace.successor_id = run.frame().ok().map(|f| f.frame_id.clone());
        Ok(())
    }
}

fn current(b: &Binding) -> Result<&Frame> {
    b.holder.ai()?;
    let f = &b
        .visual
        .as_ref()
        .and_then(|v| v.publication.as_ref())
        .ok_or_else(|| Fault::refuse("stale_frame"))?
        .0;
    require(
        !b.retired
            && !b.uncertain
            && b.owned.is_some()
            && b.credits.contains(&f.frame_id)
            && b.grant
                .as_ref()
                .is_some_and(|(id, at)| *id == f.frame_id && *at == (b.geometry, b.control))
            && (b.sequence, b.geometry, b.control)
                == (f.sequence, f.geometry_epoch, f.control_epoch),
        "stale_frame",
    )?;
    Ok(f)
}

fn rect(r: Rect) -> Result<(u16, u16, u16, u16)> {
    let n = |v| u16::try_from(v).map_err(|_| Fault::refuse("outside_frame"));
    Ok((n(r.x)?, n(r.y)?, n(r.w)?, n(r.h)?))
}

pub(super) struct RegionCheck(Rect, String);

impl RegionCheck {
    fn from_step(step: &Step) -> Option<Self> {
        if let Some(Predicate::Region {
            r#box: area,
            sha256,
        }) = &step.precondition
        {
            Some(Self(*area, sha256.clone()))
        } else {
            None
        }
    }

    pub(super) fn check(&self, x: &X, w: &Witness) -> Result<()> {
        require(
            frame::digest(&x11::captured_region(x, w, rect(self.0)?)?) == self.1,
            "precondition_failed",
        )
    }
}

fn predicate_state(mut p: &Predicate) -> &Predicate {
    if let Predicate::Event { state, .. } = p {
        p = state;
    }
    p
}

fn scoped_change(p: &Predicate) -> bool {
    matches!(p,Predicate::Event{source,r#type:kind,scope,..} if source=="app" && kind=="changed" && scope=="owned")
}

fn text_target(p: &Predicate) -> Option<&Locator> {
    match p {
        Predicate::Text { target, .. } => Some(target),
        Predicate::Node {
            target,
            property,
            equals: PropertyValue::Text(_),
        } if matches!(property.as_str(), "text" | "value") => Some(target),
        _ => None,
    }
}

fn predicate_target<'a>(
    step: &Step,
    p: &Predicate,
    selected: Option<&'a Subject>,
    issued: &'a HashMap<String, Subject>,
) -> Result<Option<&'a Subject>> {
    match predicate_state(p) {
        Predicate::Region { .. } => Ok(None),
        Predicate::Text { target, .. } | Predicate::Node { target, .. } => {
            let resolved = if step.is_read()
                || serde_json::to_vec(&step.target)? == serde_json::to_vec(target)?
            {
                selected
            } else if let Locator::Id { id } = target {
                issued.get(id)
            } else {
                None
            };
            // A read or precondition can refer to an earlier committed edit.
            // Recheck the original salted backend and current document, then
            // compare the live value and both offsets in sample(). An edit's
            // own postcondition always uses its new replacement first.
            if matches!(resolved, Some(Subject::Field { value: None, .. }))
                && let Some(Locator::Id { id }) = text_target(p)
                && let Some(prior @ Subject::Field { value: Some(_), .. }) = issued.get(id)
            {
                return Ok(Some(prior));
            }
            resolved
                .map(Some)
                .ok_or_else(|| Fault::refuse("unsupported_target"))
        }
        _ => Err(Fault::refuse("invalid_event")),
    }
}

fn precondition(
    b: &mut Binding,
    step: &Step,
    selected: Option<&Subject>,
    issued: &HashMap<String, Subject>,
    w: &StepWindow<'_>,
) -> Result<()> {
    if let Some(predicate) = &step.precondition {
        let target = predicate_target(step, predicate, selected, issued)?;
        require(sample(b, predicate, target, w)?, "precondition_failed")?;
    }
    w.check()
}

fn page_spec<'a>(
    predicate: &Predicate,
    subjects: &'a HashMap<String, Subject>,
) -> Result<(Option<&'a Anchor>, Want)> {
    let anchor = match predicate.container() {
        None => None,
        Some(Locator::Id { id }) => match subjects.get(&container_key(id)) {
            Some(Subject::Container(anchor)) => Some(anchor),
            _ => return Err(Fault::refuse("invalid_anchor")),
        },
        _ => return Err(Fault::refuse("invalid_anchor")),
    };
    let want = match predicate {
        Predicate::Appears { role, name, .. } => Want::Appears {
            role: role.clone(),
            name: name.clone(),
        },
        Predicate::TextStable { for_ms, .. } => Want::TextStable {
            hold: Duration::from_millis(u64::from(*for_ms)),
        },
        _ => return Err(Fault::refuse("invalid_read_step")),
    };
    Ok((anchor, want))
}

/// A plan can name one issued ID as a control and as a container. Issued IDs
/// have no colon, so the two never collide.
fn container_key(id: &str) -> String {
    format!("container:{id}")
}

enum Subject {
    Container(Anchor),
    Field {
        frame: String,
        id: String,
        row: Value,
        value: Option<Box<BrowserRasterReadback>>,
    },
    Control(ax::Target),
    Editor(String),
}

impl Subject {
    /// Keep only identities actually named by predicates, never a copy of
    /// the editor contents. A foreign ID cannot be rebound to a later row.
    fn issued(b: &Binding, plan: &Plan) -> HashMap<String, Subject> {
        plan.steps
            .iter()
            .flat_map(|s| s.precondition.iter().chain(&s.wait_until))
            .filter_map(|p| match predicate_state(p) {
                Predicate::Node {
                    target: Locator::Id { id },
                    ..
                }
                | Predicate::Text {
                    target: Locator::Id { id },
                    ..
                } => Self::from_binding(b, id).ok().map(|s| (id.clone(), s)),
                Predicate::Appears {
                    container: Some(Locator::Id { id }),
                    ..
                }
                | Predicate::TextStable {
                    container: Some(Locator::Id { id }),
                    ..
                } => {
                    let frame = &current(b).ok()?.frame_id;
                    let at = b.owned_browser.as_ref()?.publication.as_ref()?;
                    let field = at.field(id).ok().filter(|_| at.frame == *frame);
                    Some((container_key(id), Self::Container(Anchor::new(id, field))))
                }
                _ => None,
            })
            .collect()
    }

    fn from_binding(b: &Binding, id: &str) -> Result<Self> {
        let frame = &current(b)?.frame_id;
        if let Some(browser) = &b.owned_browser {
            let field = browser
                .publication
                .as_ref()
                .filter(|at| at.frame == *frame)
                .ok_or_else(|| Fault::refuse("stale_frame"))?
                .field(id)?;
            return Ok(Self::Field {
                frame: frame.clone(),
                id: id.into(),
                row: field.row.clone(),
                value: None,
            });
        }
        let edit = b
            .program_edit
            .as_ref()
            .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
        if let Some(control) = edit.click(frame, &b.w, id) {
            return Ok(Self::Control(control.into()));
        }
        let e = edit
            .published(frame)
            .and_then(|r| r.as_ref().ok())
            .filter(|_| id == Editable::element_id(frame))
            .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
        Ok(Self::Editor(e.object().into()))
    }

    // CDP rows intentionally expose a length, never the editable value.
    // Keep a native replacement oracle only for requested comparisons on
    // this field. It never leaves this run or enters the durable reply.
    fn arm_value_wait(&mut self, b: &mut Binding, step: &Step, keep_value: bool) -> Result<()> {
        let (
            Self::Field {
                frame, id, value, ..
            },
            Command::Type { text, .. },
        ) = (self, &step.action)
        else {
            return Ok(());
        };
        if !keep_value {
            let Some(target) = step.wait_until.as_ref().and_then(text_target) else {
                return Ok(());
            };
            if serde_json::to_vec(target)? != serde_json::to_vec(&step.target)? {
                return Ok(());
            }
        }
        let browser = b
            .owned_browser
            .as_mut()
            .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
        let at = browser
            .publication
            .as_ref()
            .filter(|at| at.frame == *frame)
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        let field = at.field(id)?;
        let fields = at
            .fields
            .as_deref()
            .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
        owned_cdp_deadline(&mut browser.port)?;
        let proof = browser
            .port
            .prepare_raster_readback(
                &at.document,
                &b.w,
                fields,
                Some(fields),
                (&Gesture::VisualText(text.clone()), 1),
                rect(field_area(field)?)?,
            )?
            .ok_or_else(|| Fault::refuse("unsupported_expectation"))?;
        require(proof.text_field() == Some(field), "stale_browser_target")?;
        *value = Some(Box::new(proof));
        Ok(())
    }
}

fn field_area(field: &BrowserField) -> Result<Rect> {
    let [x, y, w, h] = serde_json::from_value::<[u32; 4]>(field.row["box"].clone())?;
    Ok(Rect { x, y, w, h })
}

fn ax_scope(b: &Binding) -> Result<ax::Scope> {
    Ok(ax::Scope {
        witness: b.w.clone(),
        title: x11::title(&b.x, b.w.xid)?,
    })
}

fn reader(b: &Binding) -> Result<ax::Reader> {
    b.program_edit
        .as_ref()
        .and_then(|edit| edit.raster_access.as_ref())
        .ok_or_else(|| Fault::refuse("ax_target_missing"))?
        .run_reader()
}

fn editable(b: &mut Binding, w: &StepWindow<'_>) -> Result<Editable> {
    let main = b.main();
    let multiple = b.dead.program.as_ref().is_some_and(|p| p.live.len() > 1);
    // Retry only while the next probe keeps its post-probe reserve.
    let end = DEADLINE
        .get()
        .map_or(w.deadline(), |d| w.deadline().min(d.end()));
    let room = end.checked_sub(PROGRAM_POST_PROBE_RESERVE).unwrap_or(end);
    let mut mismatch = None;
    loop {
        // Cancellation and transport faults win. A lapsed window keeps the mismatch.
        w.check().map_err(|e| match mismatch.take() {
            Some(m) if e.code == "deadline" => m,
            _ => e,
        })?;
        let title = x11::title(&b.x, b.w.xid)?;
        let edit = b
            .program_edit
            .as_mut()
            .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
        match edit.probe(
            &b.w,
            Some(&title),
            main,
            multiple,
            ProgramRead::Recheck(None),
        ) {
            // An edit can retitle the window (gedit marks it modified). X and
            // AT-SPI publish the new title separately, so poll until they join.
            Err(e) if e.code == WINDOW_MISMATCH && retry_poll(room) => mismatch = Some(e),
            // Running out of probe room keeps the concrete mismatch.
            Err(e) if e.code == "ax_deadline" => return Err(mismatch.unwrap_or(e)),
            sample => {
                return sample?
                    .snapshot
                    .editable
                    .map_err(|reason| Fault::refuse(&reason));
            }
        }
    }
}

// A region can remain byte-identical across navigation. Bracket the X
// capture with the same document pin as the semantic reader, outside grabs.
fn check_document(b: &mut Binding) -> Result<()> {
    if b.owned_browser.is_some() {
        let id = current(b)?.frame_id.clone();
        b.browser_publication(&id)?;
        let browser = b.owned_browser.as_mut().expect("checked above");
        let at = browser
            .publication
            .as_ref()
            .filter(|at| at.frame == id)
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        owned_cdp_deadline(&mut browser.port)?;
        browser
            .port
            .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
    }
    Ok(())
}

#[cfg(test)]
type PredicateHook = Box<dyn FnOnce(&mut Binding)>;

#[cfg(test)]
thread_local! {
    // Test readback for the latest fresh run on this thread. Replay leaves it intact.
    pub(super) static RUN_EVIDENCE: RefCell<std::collections::BTreeMap<u8, Evidence>> = const { RefCell::new(std::collections::BTreeMap::new()) };
    pub(super) static AFTER_STEP: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
    pub(super) static AFTER_BROWSER_EDIT_PROOF: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
    pub(super) static AFTER_BROWSER_TRANSITION_ACK: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
    pub(super) static BEFORE_HANDOFF: RefCell<Option<PredicateHook>> = const { RefCell::new(None) };
    pub(super) static REWRITE_EXECUTOR_STEP: RefCell<Option<StepHook>> = const { RefCell::new(None) };
    pub(super) static BEFORE_PREDICATE: RefCell<Option<PredicateHook>> = const { RefCell::new(None) };
    pub(super) static REWRITE_VISUAL_ACK: RefCell<Option<AckHook>> = const { RefCell::new(None) };
    pub(super) static AFTER_REGION_SAMPLE: RefCell<Option<PredicateHook>> = const { RefCell::new(None) };
    pub(super) static BEFORE_VISIBLE_RECAPTURE: RefCell<Option<PredicateHook>> = const { RefCell::new(None) };
}
#[cfg(test)]
type AckHook = Box<dyn FnOnce(&mut Value)>;
#[cfg(test)]
type StepHook = Box<dyn FnOnce(&mut Step)>;

fn sample(
    b: &mut Binding,
    p: &Predicate,
    selected: Option<&Subject>,
    w: &StepWindow<'_>,
) -> Result<bool> {
    w.check()?;
    #[cfg(test)]
    if let Some(interpose) = BEFORE_PREDICATE.take() {
        interpose(b);
    }
    b.refresh()?;
    current(b)?;
    let (property, expected) = match p {
        Predicate::Region {
            r#box: area,
            sha256,
        } => {
            check_document(b)?;
            let bytes = capture(b, *area)?;
            #[cfg(test)]
            if let Some(interpose) = AFTER_REGION_SAMPLE.take() {
                interpose(b);
            }
            check_document(b)?;
            w.check()?;
            return Ok(frame::digest(&bytes) == *sha256);
        }
        Predicate::Node {
            property, equals, ..
        } => {
            let value = match equals {
                PropertyValue::Flag(v) => json!(v),
                PropertyValue::Text(v) => json!(v),
            };
            (property.as_str(), value)
        }
        Predicate::Text { exact, .. } => ("text", json!(exact)),
        Predicate::Event { .. } | Predicate::Appears { .. } | Predicate::TextStable { .. } => {
            return Ok(false);
        }
    };
    let value = match selected.ok_or_else(|| Fault::refuse("unsupported_target"))? {
        Subject::Container(_) => return Err(Fault::refuse("unsupported_target")),
        Subject::Control(t) => {
            use atspi_common::{State, StateSet};
            let scope = ax_scope(b)?;
            let walk = reader(b)?.read(&scope, Some(t), w.deadline())?;
            let row = walk.control(t)?;
            let flag = |state| json!(row.states & StateSet::new(state).bits() != 0);
            match property {
                "name" | "text" => json!(row.name),
                "checked" => flag(State::Checked),
                "selected" => flag(State::Selected),
                "expanded" => flag(State::Expanded),
                "focused" => flag(State::Focused),
                "enabled" => flag(State::Enabled),
                _ => Value::Null,
            }
        }
        Subject::Editor(object) => {
            let e = editable(b, w)?;
            require(e.object() == object, "ax_target_changed")?;
            e.view("")[property].clone()
        }
        Subject::Field {
            frame,
            id,
            row,
            value,
        } => {
            let browser = b
                .owned_browser
                .as_mut()
                .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
            let at = browser
                .publication
                .as_ref()
                .ok_or_else(|| Fault::refuse("stale_frame"))?;
            owned_cdp_deadline(&mut browser.port)?;
            browser
                .port
                .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
            let rows = browser
                .port
                .owned_fields(&at.document, &b.w, frame, b.sequence)?;
            let field = rows
                .iter()
                .find(|f| f.row["id"] == *id)
                .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
            require(
                ["name", "role", "editable", "box"]
                    .iter()
                    .all(|key| row[*key] == field.row[*key]),
                "stale_browser_target",
            )?;
            browser
                .port
                .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
            match property {
                "name" | "role" | "focused" | "editable" | "enabled" => field.row[property].clone(),
                "value" if field.row["select"]["text_omitted"] == false => {
                    field.row["select"]["value"].clone()
                }
                "text" if !field.editable() => field.row["name"].clone(),
                "text" | "value" if field.editable() => {
                    let proof = value
                        .as_ref()
                        .ok_or_else(|| Fault::refuse("invalid_property"))?;
                    let exact = expected
                        .as_str()
                        .ok_or_else(|| Fault::refuse("invalid_property"))?;
                    let wanted = proof
                        .text_value_sha256()
                        .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
                    let id = at.frame.clone();
                    let live = browser.proves_raster(&b.x, &b.w, &id, proof)?;
                    w.check()?;
                    return Ok(live && wanted == frame::digest(exact.as_bytes()));
                }
                "checked" | "selected" | "expanded" => field.row["states"][property].clone(),
                _ => Value::Null,
            }
        }
    };
    w.check()?;
    require(
        !value.is_null() && (value.is_string() == expected.is_string()),
        "invalid_property",
    )?;
    Ok(value == expected)
}

struct PredicateProbe<'a> {
    b: &'a mut Binding,
    predicate: &'a Predicate,
    selected: Option<&'a Subject>,
    once: bool,
    last_read: Duration,
}

impl Source for PredicateProbe<'_> {
    type Output = Value;
    fn arm(&mut self, w: &StepWindow<'_>) -> Result<()> {
        w.check()
    }
    fn drain(&mut self, w: &StepWindow<'_>) -> Result<()> {
        w.check()
    }
    fn fence(&mut self, w: &StepWindow<'_>) -> Result<()> {
        w.check()
    }
    fn probe(&mut self, _: &Watermark, w: &StepWindow<'_>) -> Result<Probe<Value>> {
        // Avoid starting a multi-RPC inventory with less room than its
        // preceding round trip. A timed-out partial CDP batch loses the
        // attachment, even though no more input is being attempted.
        let start = Instant::now();
        if self.b.owned_browser.is_some()
            && w.deadline().saturating_duration_since(start) <= self.last_read.saturating_mul(2)
        {
            return Ok(Probe::At(w.deadline()));
        }
        let hit = sample(self.b, self.predicate, self.selected, w)?;
        self.last_read = self.last_read.max(start.elapsed());
        if hit {
            Ok(Probe::Ready(
                json!({"predicate":frame::digest(&serde_json::to_vec(self.predicate)?)}),
            ))
        } else if self.once {
            Err(Fault::refuse("assertion_failed"))
        } else {
            self.b.serve_view(w.deadline());
            Ok(Probe::Silent)
        }
    }
}

// Observe the reader's authenticated event sequence without treating a
// signal as a native effect. A wait has no press for Watch::round_trip.
struct EventMark<'a, 'r> {
    watch: &'a mut ax::Watch<'r>,
    armed: bool,
}

impl Source for EventMark<'_, '_> {
    type Output = Stamp;
    fn arm(&mut self, w: &StepWindow<'_>) -> Result<()> {
        if !self.armed {
            self.watch.arm(w)?;
            self.armed = true;
        }
        w.check()
    }
    fn drain(&mut self, w: &StepWindow<'_>) -> Result<()> {
        self.watch.drain(w)
    }
    fn fence(&mut self, w: &StepWindow<'_>) -> Result<()> {
        self.watch.fence(w)
    }
    fn probe(&mut self, baseline: &Watermark, _: &StepWindow<'_>) -> Result<Probe<Stamp>> {
        baseline
            .stamp(Transport::Atspi)
            .map(Probe::Ready)
            .ok_or_else(|| Fault::refuse("event_order"))
    }
}

fn changed(
    b: &mut Binding,
    target: &ax::Target,
    owner: &Owner,
    w: &mut StepWindow<'_>,
    once: bool,
) -> Result<Value> {
    let mut independent = reader(b)?;
    let scope = ax_scope(b)?;
    let issued = independent.read(&scope, Some(target), w.deadline())?;
    let mut watch = independent.watch(owner, scope, target.clone(), issued)?;
    let mut source = EventMark {
        watch: &mut watch,
        armed: false,
    };
    let before = w.observe(&mut source)?;
    #[cfg(test)]
    if let Some(interpose) = BEFORE_PREDICATE.take() {
        interpose(b);
    }
    loop {
        let after = w.observe(&mut source)?;
        require(
            before.generation == after.generation && after.sequence >= before.sequence,
            "event_order",
        )?;
        if after.sequence > before.sequence {
            return Ok(json!([before.generation, before.sequence, after.sequence]));
        }
        require(!once, "assertion_failed")?;
        b.serve_view(w.deadline());
        require(retry_poll(w.deadline()), "wait_unmet")?;
    }
}

fn wait(
    b: &mut Binding,
    predicate: &Predicate,
    selected: Option<&Subject>,
    owner: &Owner,
    window: &mut StepWindow<'_>,
    once: bool,
) -> Result<Value> {
    let result = (|| {
        let (predicate, event) = if let Some(Subject::Control(target)) = selected
            && scoped_change(predicate)
        {
            let stamp = changed(b, target, owner, window, once)?;
            (predicate_state(predicate), Some(stamp))
        } else {
            (predicate, None)
        };
        let mut proof = window.observe(&mut PredicateProbe {
            b,
            predicate,
            selected,
            once,
            last_read: Duration::ZERO,
        })?;
        if let Some(mark) = event {
            proof["event"] = mark;
        }
        Ok(proof)
    })();
    result.map_err(|e: Fault| {
        if matches!(
            e.code.as_str(),
            "deadline" | "child_deadline" | "ax_deadline"
        ) {
            Fault::refuse("wait_unmet")
        } else {
            e
        }
    })
}

/// One wait on an issued container. The page's own events wake each probe.
struct PageProbe<'a> {
    b: &'a mut Binding,
    document: crate::cdp::OwnedDocument,
    progress: Progress,
}

impl PageProbe<'_> {
    /// Custody, window and document as `sample` checks them for a field.
    fn document(b: &mut Binding, w: &StepWindow<'_>) -> Result<crate::cdp::OwnedDocument> {
        w.check()?;
        check_document(b)?;
        let at = b
            .owned_browser
            .as_ref()
            .and_then(|browser| browser.publication.as_ref())
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        Ok(at.document.clone())
    }

    fn read(&mut self, w: &StepWindow<'_>) -> Result<Option<run_protocol::Matched>> {
        w.check()?;
        self.b.refresh()?;
        current(self.b)?;
        // CDP gives one probe a fraction of this time. Shorter probes leave
        // room to answer a viewer between them without cutting the Run.
        let probe_end = self.b.viewer_poll_end(w.deadline());
        let browser = self
            .b
            .owned_browser
            .as_mut()
            .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
        owned_cdp_deadline(&mut browser.port)?;
        let found =
            browser
                .port
                .poll_wait(&self.document, &self.b.w, &mut self.progress, probe_end)?;
        if found.is_some() {
            Self::document(self.b, w)?;
        }
        Ok(found)
    }
}

impl Source for PageProbe<'_> {
    type Output = run_protocol::Matched;
    fn arm(&mut self, w: &StepWindow<'_>) -> Result<()> {
        w.check()
    }
    fn drain(&mut self, w: &StepWindow<'_>) -> Result<()> {
        w.check()
    }
    fn fence(&mut self, w: &StepWindow<'_>) -> Result<()> {
        w.check()
    }
    fn probe(&mut self, _: &Watermark, w: &StepWindow<'_>) -> Result<Probe<Self::Output>> {
        // As in PredicateProbe, a read cut by the deadline would lose the attachment.
        let room = w.deadline().saturating_duration_since(Instant::now());
        if room <= (3 * self.progress.cost).max(Duration::from_millis(100)) {
            return Ok(Probe::At(w.deadline()));
        }
        let found = match self.read(w) {
            // A very large page needs more than one probe to answer. The next one
            // throws the late answer away, and only the end of the wait is unmet.
            Err(e)
                if matches!(e.code.as_str(), "cdp_read_failed" | "child_deadline")
                    && page_port(self.b).is_ok_and(|port| port.read_cut()) =>
            {
                self.b.serve_view(w.deadline());
                return Ok(Probe::Silent);
            }
            found => found?,
        };
        // The page already waited for its next event.
        if found.is_none() {
            self.b.serve_view(w.deadline());
        }
        Ok(found.map_or_else(|| Probe::At(Instant::now()), Probe::Ready))
    }
}

fn page_port(b: &mut Binding) -> Result<&mut crate::cdp::ProfilePort> {
    let browser = b
        .owned_browser
        .as_mut()
        .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
    owned_cdp_deadline(&mut browser.port)?;
    Ok(&mut browser.port)
}

type PageWait = (crate::cdp::OwnedDocument, Progress);

/// Take the baseline of a page wait. A `fresh` one never continues the
/// baseline that an earlier unmet wait left, and puts it aside.
fn arm_page(
    b: &mut Binding,
    (anchor, want): (Option<&Anchor>, Want),
    window: &StepWindow<'_>,
    fresh: bool,
) -> Result<PageWait> {
    b.refresh()?;
    current(b)?;
    let document = PageProbe::document(b, window)?;
    let control = b.control;
    let life = window.deadline().saturating_duration_since(Instant::now());
    let begun = page_port(b)?.begin_wait(&document, anchor, want, control, life, fresh);
    match begun {
        Ok(progress) => Ok((document, progress)),
        Err(e) => Err(page_fault(b, e)),
    }
}

fn poll_page(
    b: &mut Binding,
    (document, progress): PageWait,
    window: &mut StepWindow<'_>,
    sample: &mut Option<(u32, bool)>,
) -> Result<run_protocol::Matched> {
    // The click that a wait was armed for is part of its chain.
    let control = b.control;
    page_port(b)?.carry_wait(control);
    let mut probe = PageProbe {
        b,
        document,
        progress,
    };
    let result = window.observe(&mut probe);
    *sample = probe.progress.sample;
    end_page(probe.b, &probe.document, result)
}

fn end_page<T>(
    b: &mut Binding,
    document: &crate::cdp::OwnedDocument,
    result: Result<T>,
) -> Result<T> {
    let result = result.map_err(|e| page_fault(b, e));
    // The next Run of a chain continues an unmet or interrupted wait.
    if !matches!(&result, Err(e) if matches!(e.code.as_str(), "wait_unmet" | "cancelled" | "disconnected"))
        && let Ok(port) = page_port(b)
    {
        port.end_wait(document, false);
    }
    result
}

fn page_fault(b: &mut Binding, e: Fault) -> Fault {
    match e.code.as_str() {
        "deadline" | "child_deadline" => Fault::refuse("wait_unmet"),
        // The renderer drops the isolated world with its document. The
        // navigation event can arrive after the failed read.
        "foreign_or_failed_reply" | "stale_target"
            if page_port(b).is_ok() && check_document(b).is_err() =>
        {
            Fault::refuse("rotated_document")
        }
        _ => e,
    }
}

fn capture(b: &Binding, area: Rect) -> Result<Vec<u8>> {
    b.holder.ai()?;
    require(!b.retired && !b.uncertain, "custody_unavailable")?;
    let area = rect(area)?;
    x11::grabbed(&b.x, || {
        x11::live(&b.x, &b.w, true)?;
        x11::focus(&b.x, b.w.xid)?;
        if b.owned_browser.is_some() {
            require(
                x11::browser_surface(&b.x, &b.w)?.is_empty(),
                "stale_browser_target",
            )?;
        } else {
            x11::unobscured(&b.x, &b.w)?;
        }
        timed("observe_capture", || {
            x11::captured_region(&b.x, &b.seen.picture, area)
        })
    })
}

/// The last pre-press check is inside the existing receiver's X grab. Never
/// call a semantic provider here. Its reply can itself require the X server.
pub(super) struct ProgramPress<'a, 'w> {
    window: &'a mut StepWindow<'w>,
    area: Rect,
    pixels: &'a [u8],
    condition: Option<&'a Predicate>,
}

impl ProgramPress<'_, '_> {
    pub(super) fn check(&mut self, x: &X, w: &Witness) -> Result<()> {
        require(
            x11::captured_region(x, w, rect(self.area)?)? == self.pixels,
            "stale_region",
        )?;
        if let Some(Predicate::Region {
            r#box: area,
            sha256,
        }) = self.condition
        {
            require(
                frame::digest(&x11::captured_region(x, w, rect(*area)?)?) == *sha256,
                "precondition_failed",
            )?;
        }
        self.window.prepare_input(Input::Direct)?;
        Ok(())
    }
}

fn program_area(bounds: ax::Bounds) -> Result<Rect> {
    let (x, y, w, h) = bounds;
    let n = |v| u32::try_from(v).map_err(|_| Fault::refuse("outside_frame"));
    require(w > 0 && h > 0, "outside_frame")?;
    Ok(Rect {
        x: n(x)?,
        y: n(y)?,
        w: n(w)?,
        h: n(h)?,
    })
}

enum Witnessed {
    Control {
        target: ax::Target,
        walk: Box<ax::Walk>,
        signalled: bool,
    },
    Editor(Box<Editable>),
    Browser(Box<BrowserRasterReadback>),
    Form {
        document: String,
        frame: String,
        target: String,
        original: Box<Value>,
        selection: Option<String>,
    },
}

enum Feedback {
    Stable(Visible),
    Navigation(Box<Navigation>),
    JoinedSince(u64),
    Readback,
    BrowserSuccessor(Box<BrowserSuccessor>),
    /// Acknowledged input that the caller asked for without proof.
    Delivered,
}

struct Visible {
    area: Rect,
    digest: String,
    witnessed: Witnessed,
    stability: Duration,
}

impl Visible {
    /// Local feedback must be new at the receiver and survive a second
    /// independent sample. A moved pointer or a window-wide delta is not a
    /// control-state transition.
    fn verify(
        b: &Binding,
        area: Rect,
        cold: &[u8],
        before: &[u8],
        witnessed: Witnessed,
        window: &StepWindow<'_>,
    ) -> Result<Self> {
        let (_, _, w, h) = rect(area)?;
        require(
            w > 0
                && h > 0
                && cold.len() == usize::from(w) * usize::from(h) * 3
                && cold.len() == before.len(),
            "invalid_expectation_region",
        )?;
        let end = window
            .deadline()
            .min(Instant::now() + Duration::from_millis(450));
        // Calculator can paint an intermediate button shade for a full
        // poll interval after the value has changed. Require the same
        // changed patch across three intervals before taking the successor.
        let dwell = match &witnessed {
            Witnessed::Control { walk, .. } if walk.calculator => Duration::from_millis(75),
            _ => Duration::from_millis(17),
        };
        let mut candidate = None;
        loop {
            window.check()?;
            let start = Instant::now();
            let after = capture(b, area)?;
            if start >= end || Instant::now() >= end {
                break;
            }
            require(
                after.len() == before.len() && !after.is_empty(),
                "invalid_expectation_region",
            )?;
            if after == before || after == cold {
                candidate = None;
            } else {
                let digest = frame::digest(&after);
                match &candidate {
                    Some((previous, since)) if *previous == digest => {
                        let stability = start.saturating_duration_since(*since);
                        if stability >= dwell {
                            return Ok(Self {
                                area,
                                digest,
                                witnessed,
                                stability,
                            });
                        }
                    }
                    _ => {
                        // Only pixels stable across motion count. As on the
                        // CDP edit lane, exclude isolated noise and a caret.
                        let width = usize::from(w);
                        let mut bounds = (width, 0, usize::from(h), 0);
                        let mut count = 0;
                        for (i, ((a, b), c)) in cold
                            .as_chunks::<3>()
                            .0
                            .iter()
                            .zip(before.as_chunks::<3>().0)
                            .zip(after.as_chunks::<3>().0)
                            .enumerate()
                        {
                            if a == b && b != c {
                                bounds.0 = bounds.0.min(i % width);
                                bounds.1 = bounds.1.max(i % width);
                                bounds.2 = bounds.2.min(i / width);
                                bounds.3 = bounds.3.max(i / width);
                                count += 1;
                            }
                        }
                        candidate =
                            (count >= 6 && bounds.1 >= bounds.0 + 2 && bounds.3 >= bounds.2 + 2)
                                .then_some((digest, Instant::now()));
                    }
                }
            }
            if !retry_poll(end) {
                break;
            }
        }
        Err(Fault::refuse("visible_effect_unproved"))
    }

    /// Rejoin the native transition after the independent successor J.
    fn join(&self, b: &mut Binding, w: &StepWindow<'_>) -> Result<()> {
        w.check()?;
        let f = current(b)?;
        let (_, pixels, _) = b
            .visual
            .as_ref()
            .and_then(|v| v.publication.as_ref())
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        let patch = RasterProof::crop(f, pixels, rect(self.area)?)?;
        require(
            frame::digest(&patch) == self.digest,
            "visible_effect_unproved",
        )?;
        match &self.witnessed {
            Witnessed::Control { target, walk, .. } => {
                let live = reader(b)?.read(&ax_scope(b)?, Some(target), w.deadline())?;
                let (prior, after) = (walk.control(target)?, live.control(target)?);
                require(
                    live.registry == walk.registry
                        && live.application == walk.application
                        && live.window == walk.window
                        && live.calculator == walk.calculator
                        && live.values == walk.values
                        && prior.parent == after.parent
                        && prior.latched() == after.latched(),
                    "ax_target_changed",
                )?;
            }
            Witnessed::Editor(after) => require(editable(b, w)? == **after, "ax_editable_changed")?,
            Witnessed::Form {
                document,
                frame,
                target,
                original,
                selection,
            } => {
                let browser = b
                    .owned_browser
                    .as_mut()
                    .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
                let at = browser
                    .publication
                    .as_ref()
                    .filter(|at| at.document_id == *document)
                    .ok_or_else(|| Fault::refuse("rotated_document"))?;
                browser
                    .port
                    .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
                let rows = browser
                    .port
                    .owned_fields(&at.document, &b.w, frame, b.sequence)?;
                let row = &rows
                    .iter()
                    .find(|f| f.row["id"] == *target)
                    .ok_or_else(|| Fault::refuse("stale_browser_target"))?
                    .row;
                require(
                    row["focused"] == true
                        && ["name", "role", "editable", "box"]
                            .iter()
                            .all(|k| row[*k] == original[*k])
                        && selection.as_ref().is_none_or(|value| {
                            row["select"]["value"] == *value
                                && row["select"]["text_omitted"] == false
                        }),
                    "unjoined_effect",
                )?;
                browser
                    .port
                    .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
            }
            Witnessed::Browser(readback) => {
                let id = f.frame_id.clone();
                let browser = b
                    .owned_browser
                    .as_mut()
                    .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
                let at = browser
                    .publication
                    .as_ref()
                    .filter(|at| at.frame == id)
                    .ok_or_else(|| Fault::refuse("stale_frame"))?;
                browser
                    .port
                    .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
                require(
                    browser.proves_raster(&b.x, &b.w, &id, readback)?,
                    "unjoined_effect",
                )?;
            }
        }
        #[cfg(test)]
        if let Some(interpose) = BEFORE_VISIBLE_RECAPTURE.take() {
            interpose(b);
        }
        require(
            frame::digest(&capture(b, self.area)?) == self.digest,
            "visible_effect_unproved",
        )?;
        w.check()
    }
}

struct Delivery<'a, 'w> {
    b: &'a mut Binding,
    window: &'a mut StepWindow<'w>,
    r: &'a mut Receipt,
    trace: &'a mut StepTrace,
}

// Before a click's press attempt, the only mouse RPC in run_edit is
// mouseMoved. A read failure follows its send, even without a hover ACK.
pub(super) fn browser_motion(click: bool, attempted: bool, result: &Result<Value>) -> bool {
    if !click || attempted {
        return click;
    }
    let Err(fault) = result else {
        return false;
    };
    let phase = fault.detail.strip_prefix(&fault.code);
    matches!(
        phase,
        Some("_pre_hover_motion_timeout" | "_pre_hover_point" | "_pre_hover_stability")
    ) || (fault.code == "cdp_read_failed"
        && (fault.detail == "Input.dispatchMouseEvent: cdp_read_failed"
            || phase.is_some_and(|s| s.starts_with("_pre_hover_mouse_move_ack_timeout"))))
}

impl Delivery<'_, '_> {
    fn browser(&mut self, step: &Step, id: &str) -> Result<(Value, Feedback)> {
        let input = match &step.action {
            Command::Click {} => BrowserInput::Click {
                target: id.to_owned(),
            },
            Command::Type { text, replace, .. } => BrowserInput::Type {
                target: id.to_owned(),
                text: text.clone(),
                replace: *replace,
            },
            Command::Key { keysym } => BrowserInput::Key {
                target: id.to_owned(),
                keysym: keysym.clone(),
            },
            _ => return Err(Fault::refuse("unsupported_action")),
        };
        // A click on a non-editable target takes the activation path that
        // `standpoint_propose` uses. The edit path proves editable focus only.
        let field = self
            .b
            .owned_browser
            .as_ref()
            .and_then(|b| b.publication.as_ref()?.field(id).ok());
        let activation = matches!(input, BrowserInput::Click { .. })
            && field.is_some_and(|field| !field.editable());
        let select = field.is_some_and(|field| field.row.get("select").is_some());
        let edit_key = matches!(&input, BrowserInput::Key { keysym, .. }
            if field.is_some_and(|field| field.edit_key(keysym)));
        let editable_fallback = self.r.index == 0
            && browser_document_click(step)
            && field.is_some_and(BrowserField::editable);
        let legacy_edit = (matches!(step.expect, Some(Expect::Inferred {})) || editable_fallback)
            && field.is_some_and(|field| field.rich_editor() || field.text_receiver().is_none());
        if activation
            || select
            || legacy_edit
            || matches!(input, BrowserInput::Key { .. }) && !edit_key
            || matches!(step.expect, Some(Expect::Document {})) && !editable_fallback
        {
            return self.browser_transition(step, input);
        }
        let b = &mut *self.b;
        let frame = current(b)?.frame_id.clone();
        b.browser_publication(&frame)?;
        b.owned
            .as_mut()
            .ok_or_else(|| Fault::refuse("owned_browser_required"))?
            .sample_source_access();
        let epoch = (b.geometry, b.control);
        require(b.control < u64::MAX, "invalid_epoch")?;
        let browser_view = b.browser_view();
        b.arm_typed(&input)?;
        let browser = b
            .owned_browser
            .as_mut()
            .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
        let at = browser
            .publication
            .take()
            .filter(|at| at.frame == frame)
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        let field = at.field(id)?;
        require(
            browser_actions(browser.click, browser.type_text, browser.key, field)
                .contains(&input.kind()),
            "unsupported_capability",
        )?;
        let click = matches!(input, BrowserInput::Click { .. });
        let issued = RunField {
            document: &at.document,
            field,
            fields: at
                .fields
                .as_deref()
                .ok_or_else(|| Fault::refuse("stale_browser_target"))?,
            frame_id: &frame,
            sequence: b.sequence,
        };
        self.window.check()?;
        b.grant.take();
        self.trace.input_ns = Some(mono_ns());
        let mut attempted = false;
        BROWSER_POLL_VIEW.set(browser_view.map(|view| (view, Instant::now())));
        let result = browser.port.run_edit(
            (&browser.profile, &b.x, &b.w),
            issued,
            &input,
            self.window,
            &mut attempted,
        );
        if let Some((view, _)) = BROWSER_POLL_VIEW.take() {
            b.view_sequence = view.view_sequence;
        }
        self.r.motion = browser_motion(click, attempted, &result);
        let effect = match result {
            Err(_) if attempted => {
                b.uncertain = true;
                b.revoke();
                self.r.dispatch_count = None;
                return Err(Fault::refuse("delivery_uncertain"));
            }
            other => other?,
        };
        require(attempted, "unjoined_effect")?;
        self.trace.acknowledged(self.r, self.window);
        self.r.popup_closed = effect["popup_closed"].as_str().map(str::to_owned);
        self.r.value = effect["value"].as_str().map(str::to_owned);
        let refreshed = b.refresh();
        let kept = (b.geometry, b.control) == epoch;
        // The input spends its epoch. The events of its window have their own.
        b.control += 1;
        refreshed?;
        require(kept, "stale_frame")?;
        if effect["kind"] == "unproved" {
            return Err(Fault::refuse(
                effect["reason"].as_str().unwrap_or("unjoined_effect"),
            ));
        }
        let expected = if click {
            "focused_control"
        } else if edit_key {
            "field_key"
        } else {
            "field_value"
        };
        require(
            effect["kind"] == expected && effect["visible_sha256"].is_string(),
            "unjoined_effect",
        )?;
        let proved_ns = mono_ns();
        #[cfg(test)]
        if let Some(interpose) = AFTER_BROWSER_EDIT_PROOF.take() {
            interpose();
        }
        Ok((effect, Feedback::JoinedSince(proved_ns)))
    }

    fn send_program(
        &mut self,
        step: &Step,
        gesture: &Gesture,
        target: ProgramTarget<'_>,
        area: Rect,
    ) -> Result<Vec<u8>> {
        let b = &mut *self.b;
        let frame = current(b)?.frame_id.clone();
        let baseline = capture(b, area)?;
        let press = ProgramPress {
            window: self.window,
            area,
            pixels: &baseline,
            condition: step.precondition.as_ref(),
        };
        self.trace.input_ns = Some(mono_ns());
        let result = timed("dispatch_input", || {
            b.dispatch_checked(&frame, gesture, None, Some(target), None, Some(press))
        });
        if b.uncertain {
            self.r.dispatch_count = None;
        }
        self.r.motion = matches!(gesture, Gesture::Click(..)) && (result.is_ok() || b.uncertain);
        let (ack, _) = result?;
        if ack["frame_id"] != frame
            || ack["native"] != "checked_xtest"
            || ack["control_epoch"].as_u64() != self.r.epoch[0].checked_add(1)
        {
            b.uncertain = true;
            self.r.dispatch_count = None;
            return Err(Fault::refuse("delivery_uncertain"));
        }
        self.trace.acknowledged(self.r, self.window);
        // The delivery window may have closed since the ACK. That stops the plan, not the session.
        self.window.check()?;
        Ok(baseline)
    }

    fn program(&mut self, step: &Step, id: &str, owner: &Owner) -> Result<(Value, Feedback)> {
        let frame = &current(self.b)?.frame_id;
        let edit = self
            .b
            .program_edit
            .as_ref()
            .ok_or_else(|| Fault::refuse("ax_target_missing"))?;
        let (area, baseline, proof, witnessed) = if let Some(control) =
            edit.click(frame, &self.b.w, id).cloned()
        {
            let target = ax::Target::from(&control);
            let area = self.b.framed(program_area(target.bounds)?)?;
            let mut independent = reader(self.b)?;
            let scope = ax_scope(self.b)?;
            let issued = independent.read(&scope, Some(&target), self.window.deadline())?;
            issued.admit(&target)?;
            let gesture = match &step.action {
                Command::Click {} => {
                    let (x, y) = self.b.framed_point(control.point()?)?;
                    Gesture::Click(x, y)
                }
                Command::Key { keysym } => {
                    let keys = key(keysym)?;
                    require(
                        issued.focus.as_slice() == [target.object.as_str()] && keys == [0xff0d],
                        "ax_focus_changed",
                    )?;
                    Gesture::Chord(keys)
                }
                _ => return Err(Fault::refuse("unsupported_action")),
            };
            let mut watch = independent.watch(owner, scope, target.clone(), issued)?;
            let mut observed = ControlProbe(&mut watch);
            let (before, base) = self.window.observe(&mut observed)?;
            require(before.effect.is_none(), "unjoined_effect")?;
            let baseline =
                self.send_program(step, &gesture, ProgramTarget::Click(&control), area)?;
            observed.0.round_trip(Instant::now(), self.window)?;
            let (proof, post) = self.window.observe(&mut observed)?;
            require(
                base.generation == post.generation && post.sequence >= base.sequence,
                "event_order",
            )?;
            let signalled = post.sequence > base.sequence || proof.wake == ax::Wake::Event;
            let effect = proof
                .effect
                .ok_or_else(|| Fault::refuse("ax_effect_unavailable"))?;
            (
                area,
                baseline,
                json!({"kind":"control_state","effect":effect,"signalled":signalled}),
                Witnessed::Control {
                    target,
                    walk: Box::new(proof.walk),
                    signalled,
                },
            )
        } else {
            let before = edit
                .published(frame)
                .and_then(|r| r.as_ref().ok())
                .filter(|_| id == Editable::element_id(frame))
                .ok_or_else(|| Fault::refuse("ax_target_missing"))?
                .clone();
            let view = before.view("");
            let area = program_area(serde_json::from_value(view["bounds"].clone())?)?;
            let area = self.b.framed(area)?;
            let target = ProgramTarget::Editable(&before);
            let gesture = match &step.action {
                Command::Type { text, .. }
                    if before.insertable() && crate::action::valid_visual_text(text) =>
                {
                    Gesture::VisualText(text.clone())
                }
                Command::Key { keysym } => {
                    let keys = key(keysym)?;
                    if run_shortcut(&keys) {
                        // Program file readback belongs to the single proposal path.
                        // An ACK on this lane can establish delivery alone.
                        self.send_program(step, &Gesture::Chord(keys), target, area)?;
                        self.r.native_outcome = Some("delivered".into());
                        return Err(Fault::refuse("effect_unproved"));
                    }
                    require(
                        crate::action::caret_chord(&keys, false)
                            || RasterEditable::has_key_readback(target, &keys),
                        "ax_effect_unavailable",
                    )?;
                    Gesture::Chord(keys)
                }
                _ => return Err(Fault::refuse("unsupported_action")),
            };
            let baseline = self.send_program(step, &gesture, target, area)?;
            if matches!(&gesture, Gesture::Chord(keys) if crate::action::caret_chord(keys, false)) {
                let end = self
                    .window
                    .deadline()
                    .min(Instant::now() + RASTER_STABILITY);
                let (after, observed, unchanged) = loop {
                    let after = editable(self.b, self.window)?;
                    let observed = after.view("");
                    require(
                        before.focused
                            && after.focused
                            && before.object() == after.object()
                            && view["text"] == observed["text"],
                        "ax_editable_changed",
                    )?;
                    let unchanged = view["caret"] == observed["caret"]
                        && view["selection"] == observed["selection"];
                    if !unchanged || Instant::now() >= end {
                        break (after, observed, unchanged);
                    }
                    retry_poll(end);
                };
                if let Gesture::Chord(keys) = &gesture
                    && RasterEditable::has_key_readback(target, keys)
                    && !(unchanged && matches!(keys.as_slice(), [0xff52 | 0xff54]))
                {
                    require(
                        serde_json::from_value::<RasterEditable>(view.clone())?.matches_keys(
                            &serde_json::from_value(observed.clone())?,
                            keys,
                            1,
                        ),
                        "ax_editable_changed",
                    )?;
                }
                let proved_ns = mono_ns();
                let pixels = capture(self.b, area)?;
                require(
                    editable(self.b, self.window)? == after,
                    "ax_editable_changed",
                )?;
                return Ok((
                    json!({"kind":"editable","caret_readback":true,
                    "caret_unchanged":unchanged,"visible_sha256":frame::digest(&pixels),
                    "value_sha256":frame::digest(&serde_json::to_vec(&observed)?)}),
                    Feedback::JoinedSince(proved_ns),
                ));
            }
            let after = loop {
                self.window.check()?;
                let after = editable(self.b, self.window)?;
                require(before.object() == after.object(), "ax_editable_changed")?;
                let changed = match &gesture {
                    Gesture::VisualText(text) => before.proves_insert(&after, text),
                    Gesture::Chord(keys) => serde_json::from_value::<RasterEditable>(view.clone())?
                        .proves_key(&serde_json::from_value(after.view(""))?, keys),
                    _ => false,
                };
                if changed {
                    break after;
                }
                require(retry_poll(self.window.deadline()), "ax_value_unavailable")?;
            };
            let proof = json!({"kind":"editable","value_sha256":frame::digest(&serde_json::to_vec(&after.view(""))?)});
            (area, baseline, proof, Witnessed::Editor(Box::new(after)))
        };
        let local = Visible::verify(self.b, area, &baseline, &baseline, witnessed, self.window)?;
        Ok((proof, Feedback::Stable(local)))
    }
}

fn key(keysym: &str) -> Result<Vec<u32>> {
    serde_json::from_value::<Action>(json!({"kind":"key","keysym":keysym,"text":null,
        "x":null,"y":null,"ms":null,"element_id":null,"mark_id":null}))?
    .chord()
}

/// Navigation and keys retain the existing owned-browser dispatch, including
/// its hover checks and both button replies. The run imposes an additional
/// absolute deadline and takes a fresh local baseline after that hover.
pub(super) struct BrowserPress<'a, 'w> {
    window: &'a mut StepWindow<'w>,
    pub(super) kind: Input,
    navigation_fallback: Option<&'a mut bool>,
    receipt_room: Duration,
    area: Rect,
    pressed: &'a mut Vec<u8>,
    moved: &'a mut bool,
    condition: Option<&'a Predicate>,
    pub(super) requested: bool,
    pub(super) inferred: bool,
}

impl BrowserPress<'_, '_> {
    pub(super) fn check(&mut self) -> Result<()> {
        if let Some(fallback) = &mut self.navigation_fallback
            && !**fallback
        {
            match self.window.prepare_input(Input::Navigation).map(drop) {
                Ok(()) => return Ok(()),
                Err(error) if error.code == "deadline" => {
                    // Hover can use the navigation reserve. Keep the same
                    // guarded press and select delivery before sending it.
                    **fallback = true;
                    self.requested = true;
                }
                Err(error) => return Err(error),
            }
        }
        require(
            self.window
                .deadline()
                .saturating_duration_since(Instant::now())
                >= self.receipt_room,
            "deadline",
        )?;
        self.window.prepare_input(self.kind)?;
        Ok(())
    }

    pub(super) fn moved(&mut self) {
        *self.moved = true;
    }

    pub(super) fn before_send(&mut self, x: &X, w: &Witness) -> Result<()> {
        self.check()?;
        *self.pressed = x11::grabbed(x, || {
            require(
                x11::browser_surface(x, w)?.is_empty(),
                "stale_browser_target",
            )?;
            x11::focus(x, w.xid)?;
            if let Some(Predicate::Region {
                r#box: area,
                sha256,
            }) = self.condition
            {
                require(
                    frame::digest(&x11::captured_region(x, w, rect(*area)?)?) == *sha256,
                    "precondition_failed",
                )?;
            }
            x11::captured_region(x, w, rect(self.area)?)
        })?;
        self.check()
    }
}

struct Navigation {
    session: String,
    host: String,
    before: Witness,
    geometry: u64,
    effect: Value,
    area: Rect,
    cold: Vec<u8>,
    pressed: Vec<u8>,
    readback: BrowserRasterReadback,
}

struct BrowserSuccessor {
    session: String,
    host: String,
    document: String,
}

impl BrowserSuccessor {
    fn recapture(
        self,
        b: &mut Binding,
        window: &StepWindow<'_>,
        effect: &Value,
        held: &mut Option<String>,
    ) -> Result<Frame> {
        window.check()?;
        let (meta, pixels) = b.capture(&self.session, &self.host)?;
        let frame: Frame = serde_json::from_value(meta)?;
        *held = Some(frame.frame_id.clone());
        frame.verify(&self.session, pixels.len())?;
        let browser = b
            .owned_browser
            .as_mut()
            .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
        let at = browser
            .publication
            .as_ref()
            .filter(|at| Some(&at.frame) == held.as_ref() && at.document_id == self.document)
            .ok_or_else(|| Fault::refuse("rotated_document"))?;
        if effect["kind"] == "modal_opened" {
            owned_cdp_deadline(&mut browser.port)?;
            require(
                at.dialog.is_some()
                    && browser
                        .port
                        .check_owned_dialog((&browser.profile, &b.x, &b.w), &at.document)?
                        == at.dialog
                    && browser.port.dialog_opened(&at.document)? == *effect,
                "unjoined_effect",
            )?;
        } else {
            require(at.dialog.is_none(), "unjoined_effect")?;
        }
        window.check()?;
        Ok(frame)
    }
}

impl Navigation {
    fn recapture(
        self,
        b: &mut Binding,
        window: &StepWindow<'_>,
        held: &mut Option<String>,
    ) -> Result<(Value, Visible)> {
        window.check()?;
        b.holder.ai()?;
        let expected = &self.effect["after_document_id"];
        require(
            b.grant.is_none() && !b.uncertain && b.w == self.before && b.geometry == self.geometry,
            "rotated_document",
        )?;
        // The native ACK can precede the compositor's first new page.
        // Start V1 only after grounding has actually seen the destination,
        // and bracket the proof with a second full, independent publication.
        let browser = b
            .owned_browser
            .as_mut()
            .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
        let at = browser
            .publication
            .as_ref()
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        require(
            at.document_id == *expected
                && at.dialog.is_none()
                && at.popups.is_empty()
                && at.document.handoff_eligible(),
            "rotated_document",
        )?;
        owned_cdp_deadline(&mut browser.port)?;
        browser
            .port
            .check_owned_document(&browser.profile, &b.x, &b.w, &at.document)?;
        let local = Visible::verify(
            b,
            self.area,
            &self.cold,
            &self.pressed,
            Witnessed::Browser(Box::new(self.readback)),
            window,
        )?;
        let previous = b.sequence;
        let (meta, rgb) = b.capture(&self.session, &self.host).inspect_err(|_| {
            b.grant.take();
        })?;
        let id = meta["frame_id"]
            .as_str()
            .ok_or_else(|| Fault::refuse("invalid_frame"))?;
        *held = Some(id.to_owned());
        let f = current(b)?;
        require(
            f.session == self.session
                && f.host == self.host
                && f.frame_id == id
                && f.sequence > previous
                && b.w == self.before
                && b.geometry == self.geometry
                && f.sha256 == frame::digest(&rgb),
            "unjoined_effect",
        )?;
        let at = b
            .owned_browser
            .as_ref()
            .and_then(|v| v.publication.as_ref())
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        require(
            at.frame == id
                && at.document_id == *expected
                && at.dialog.is_none()
                && at.popups.is_empty()
                && at.document.handoff_eligible(),
            "rotated_document",
        )?;
        window.check()?;
        Ok((self.effect, local))
    }
}

impl Delivery<'_, '_> {
    fn browser_transition(
        &mut self,
        step: &Step,
        input: BrowserInput,
    ) -> Result<(Value, Feedback)> {
        let b = &mut *self.b;
        let issued = current(b)?;
        let (id, session, host) = (
            issued.frame_id.clone(),
            issued.session.clone(),
            issued.host.clone(),
        );
        let witness = b.w.clone();
        let geometry = b.geometry;
        b.browser_publication(&id)?;
        let browser = b
            .owned_browser
            .as_mut()
            .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
        let at = browser
            .publication
            .as_ref()
            .filter(|v| v.frame == id)
            .ok_or_else(|| Fault::refuse("stale_frame"))?;
        let before_doc = at.document_id.clone();
        let field = at.field(input.target())?;
        // A form step requires a postcondition on the same receiver. A handled
        // submit proves state only with the native trusted submit witness.
        let select = field.row.get("select").is_some();
        let select_type = select
            && matches!(input, BrowserInput::Type { .. })
            && matches!(step.expect, Some(Expect::Value {} | Expect::Inferred {}));
        let select_key = select
            && matches!(&input, BrowserInput::Key { keysym, .. } if crate::cdp::select_menu_key(keysym));
        let menu = if select_key && !at.popups.is_empty() {
            owned_cdp_deadline(&mut browser.port)?;
            browser.port.select_open(&at.document, field)?
        } else {
            false
        };
        let same_target = matches!(&step.wait_until,Some(Predicate::Node{target:Locator::Id{id},..}) if matches!(&step.target,Some(Locator::Id{id:t}) if t==id));
        let form = same_target
            && matches!(step.expect, Some(Expect::State {} | Expect::Inferred {}))
            && match (&input, &step.wait_until) {
                (
                    BrowserInput::Click { .. },
                    Some(Predicate::Node {
                        property,
                        equals: PropertyValue::Flag(true),
                        ..
                    }),
                ) => {
                    property == "focused"
                        && (select
                            || (!field.editable()
                                && field.handles_submit()
                                && field.row["role"] == "button"))
                }
                (
                    BrowserInput::Key { keysym, .. },
                    Some(Predicate::Node {
                        property,
                        equals: PropertyValue::Text(value),
                        ..
                    }),
                ) => {
                    select
                        && property == "value"
                        && matches!(keysym.as_str(), "Down" | "Up" | "Home" | "End")
                        && field.row["select"]["text_omitted"] == false
                        && field.row["select"]["value"] != *value
                        && field.row["select"]["options"]
                            .as_array()
                            .is_some_and(|rows| {
                                rows.iter()
                                    .filter(|r| r["value"] == *value && r["disabled"] == false)
                                    .count()
                                    == 1
                            })
                }
                _ => false,
            };
        let keys = match &input {
            BrowserInput::Key { keysym, .. } => Some(key(keysym)?),
            _ => None,
        };
        let shortcut = keys.as_deref().is_some_and(run_shortcut);
        let rich_enter = field.rich_editor() && matches!(keys.as_deref(), Some([0xff0d]));
        let mut inferred = matches!(step.expect, Some(Expect::Inferred {}))
            || matches!(step.expect, Some(Expect::State {}))
                && field.script_activation()
                && (field.popup_parent().is_some() || field.discloses());
        require(
            browser_actions(browser.click, browser.type_text, browser.key, field)
                .contains(&input.kind())
                && (!select
                    || select_type
                    || form
                    || inferred && matches!(input, BrowserInput::Key { .. })),
            "unsupported_capability",
        )?;
        let navigation = browser_input_cap(&input, Some(field)) == Input::Navigation.room();
        let document = navigation && field.navigates();
        let requested = matches!(step.expect, Some(Expect::Delivery {}));
        let click = matches!(input, BrowserInput::Click { .. });
        let rich = field.rich_editor()
            && (click
                || rich_enter
                || matches!(&input, BrowserInput::Type { .. })
                || matches!(&input, BrowserInput::Key { keysym, .. } if field.edit_key(keysym)));
        let backend = field.backend();
        let script_state =
            matches!(step.expect, Some(Expect::State {})) && click && field.script_activation();
        let supported = match step.expect {
            Some(Expect::Document {}) => document,
            Some(Expect::Delivery {}) => navigation,
            Some(Expect::Inferred {}) => true,
            _ => !navigation || form || script_state,
        };
        let can_infer = self.r.index == 0
            && click
            && !select
            && matches!(step.expect, Some(Expect::State {} | Expect::Document {}));
        require(supported || can_infer, "unsupported_expectation")?;
        inferred |= !supported;
        let inferred_document = inferred && document;
        let mut fallback =
            rich_enter || inferred && !inferred_document && !form && !select_type && !menu;
        let activation = click && !select && !field.editable();
        let document_click = document && browser_document_click(step);
        let mut kind = if document_click {
            Input::Direct
        } else if navigation && !requested && !script_state && !fallback {
            Input::Navigation
        } else {
            Input::Browser
        };
        match self.window.prepare_input(kind).map(drop) {
            Err(error) if inferred_document && error.code == "deadline" => {
                fallback = true;
                kind = Input::Browser;
                self.window.prepare_input(kind)?;
            }
            result => result?,
        }
        let mut area = field_area(field)?;
        let form_witness = if form {
            // Editable focus uses the same eight-pixel perimeter as
            // Grounding::join_edit. Include nearby submit feedback as well.
            let pad = if select { 8 } else { 64 };
            let x = area.x.saturating_sub(pad);
            let y = area.y.saturating_sub(pad);
            area = Rect {
                x,
                y,
                w: (area.x + area.w + pad).min(u32::from(b.w.width)) - x,
                h: (area.y + area.h + pad).min(u32::from(b.w.height)) - y,
            };
            Some(Witnessed::Form {
                document: before_doc.clone(),
                frame: id.clone(),
                target: input.target().to_owned(),
                original: Box::new(field.row.clone()),
                selection: match &step.wait_until {
                    Some(Predicate::Node {
                        equals: PropertyValue::Text(s),
                        ..
                    }) => Some(s.clone()),
                    _ => None,
                },
            })
        } else {
            None
        };
        let readback = if select_type || menu || form || requested || fallback || shortcut {
            None
        } else if script_state {
            owned_cdp_deadline(&mut browser.port)?;
            match browser.port.arm_run_state(&at.document, field) {
                Ok(readback) => Some(readback),
                Err(error) if can_infer && error.code == "unsupported_expectation" => {
                    inferred = true;
                    fallback = true;
                    None
                }
                Err(error) => return Err(error),
            }
        } else {
            let gesture = match keys {
                Some(keys) => {
                    require(
                        !matches!(keys.as_slice(), [0xffe3, 0x63 | 0x76]),
                        "unsupported_capability",
                    )?;
                    Gesture::Chord(keys)
                }
                None if click => {
                    let [x, y] = field.center();
                    Gesture::Click(
                        u16::try_from(x).map_err(Fault::runtime)?,
                        u16::try_from(y).map_err(Fault::runtime)?,
                    )
                }
                _ => return Err(Fault::refuse("unsupported_action")),
            };
            let fields = at
                .fields
                .as_deref()
                .ok_or_else(|| Fault::refuse("stale_browser_target"))?;
            owned_cdp_deadline(&mut browser.port)?;
            let readback = browser.port.prepare_raster_readback(
                &at.document,
                &b.w,
                fields,
                Some(fields),
                (&gesture, 1),
                rect(area)?,
            )?;
            // A link or form readback is its hit-tested activation.
            require(
                readback.is_some(),
                if navigation {
                    "stale_browser_target"
                } else {
                    "unsupported_expectation"
                },
            )?;
            readback
        };
        let control_bounds = field.bounds();
        let cold = if menu || select_type {
            Vec::new()
        } else {
            capture(b, area)?
        };
        let mut pressed = Vec::new();
        let delivery = requested || fallback && click && !rich;
        let downgrade = inferred_document && !form && matches!(kind, Input::Navigation);
        let press = BrowserPress {
            window: self.window,
            kind: if downgrade { Input::Browser } else { kind },
            navigation_fallback: downgrade.then_some(&mut fallback),
            // Leave room for both CDP button replies before spending the grant.
            receipt_room: if document_click {
                Duration::from_millis(2200)
            } else {
                Duration::ZERO
            },
            area,
            pressed: &mut pressed,
            moved: &mut self.r.motion,
            condition: step.precondition.as_ref(),
            requested: delivery,
            inferred,
        };
        self.trace.input_ns = Some(mono_ns());
        let _proof = crate::cdp::DocumentProof::watch(press.window.control.clone());
        let result = b.browser_input_checked(&id, input, Some(press));
        if b.uncertain {
            self.r.dispatch_count = None;
        }
        let (ack, _) = result?;
        // Window events after the input add to its epoch.
        if ack["frame_id"] != id
            || ack["control_epoch"].as_u64() <= Some(self.r.epoch[0])
            || ack["sequence"] != self.r.sequence[0]
        {
            self.r.dispatch_count = None;
            b.uncertain = true;
            return Err(Fault::refuse("delivery_uncertain"));
        }
        self.trace.acknowledged(self.r, self.window);
        let delivered_key = shortcut || rich_enter && ack["effect"]["kind"] == "unproved";
        if document_click || delivered_key {
            self.r.native_outcome = Some("delivered".into());
        }
        #[cfg(test)]
        if let Some(interpose) = AFTER_BROWSER_TRANSITION_ACK.take() {
            interpose();
        }
        let mut effect = ack["effect"].clone();
        self.r.chosen = effect["chosen"].as_str().map(str::to_owned);
        self.r.popup_closed = effect["popup_closed"].as_str().map(str::to_owned);
        self.r.value = effect["value"].as_str().map(str::to_owned);
        self.window.check()?;
        if select_type && effect["kind"] == "document_changed" {
            let after = effect["after_document_id"]
                .as_str()
                .filter(|id| *id != before_doc)
                .ok_or_else(|| Fault::refuse("unjoined_effect"))?;
            require(
                effect["before_document_id"] == before_doc,
                "unjoined_effect",
            )?;
            let successor = BrowserSuccessor {
                session,
                host,
                document: after.to_owned(),
            };
            return Ok((effect, Feedback::BrowserSuccessor(Box::new(successor))));
        }
        if select_type && effect["kind"] == "select_value"
            || menu
                && matches!(
                    effect["kind"].as_str(),
                    Some("select_menu_key" | "select_menu_closed")
                )
        {
            return Ok((effect, Feedback::Readback));
        }
        if delivered_key {
            if rich_enter
                && effect["field"] == "emptied"
                && effect["echoed"] == true
                && effect["reresolved"] != true
            {
                return Ok((
                    json!({"kind":"field_emptied","backend":backend}),
                    Feedback::Delivered,
                ));
            }
            return Err(Fault::refuse("effect_unproved"));
        }
        if inferred && activation && effect["kind"] == "modal_opened" {
            self.r.native_outcome = Some("delivered".into());
            let dialog = BrowserSuccessor {
                session,
                host,
                document: before_doc,
            };
            return Ok((effect, Feedback::BrowserSuccessor(Box::new(dialog))));
        }
        if fallback {
            if activation && !document && effect["kind"] == "dom_changed" {
                return Ok((effect, Feedback::Readback));
            }
            if activation && !document && effect["kind"] == "visible_control_changed" {
                let bounds = rect(area)?;
                let end = self
                    .window
                    .deadline()
                    .min(Instant::now() + RASTER_STABILITY);
                let mut sample = None;
                loop {
                    self.window.check()?;
                    let after = capture(b, area)?;
                    if let Some((before, since)) = &sample
                        && *before == after
                    {
                        effect["visible_sha256"] = json!(frame::digest(&after));
                        return Ok((effect, Feedback::JoinedSince(*since)));
                    }
                    sample = (after != cold
                        && run_grounding::reshaped(bounds, control_bounds, &pressed, &after))
                    .then(|| (after, mono_ns()));
                    if !retry_poll(end) {
                        break;
                    }
                }
            }
            if rich {
                let expected = match step.action {
                    Command::Click {} => "focused_control",
                    Command::Type { .. } => "field_value",
                    _ => "field_key",
                };
                if effect["kind"] == expected {
                    effect["backend"] = json!(backend);
                    return Ok((effect, Feedback::Readback));
                }
            }
            self.r.native_outcome = Some("delivered".into());
            return Err(if matches!(step.expect, Some(Expect::Inferred {})) {
                Fault::refuse("inferred_delivery")
            } else {
                unavailable_click_proof(self.r, step, "was delivered")
            });
        }
        if inferred_document
            && matches!(step.expect, Some(Expect::State {}))
            && effect["kind"] != "document_changed"
        {
            return Err(unavailable_click_proof(self.r, step, "was delivered"));
        }
        if requested {
            return Ok((effect, Feedback::Delivered));
        }
        // The click has its receipt. A bounded CDP proof read can expire
        // while the document request is still on its way.
        if document_click
            && matches!(
                effect["reason"].as_str(),
                Some("unsettled_browser_input" | "cdp_read_failed" | "child_deadline" | "deadline")
            )
            && let Some(proof) = &readback
        {
            let check = || self.window.check();
            let waited = (|| {
                let browser = b.owned_browser.as_mut().expect("owned browser transition");
                owned_cdp_deadline(&mut browser.port)?;
                if !browser.port.input_awaited() {
                    return Ok(());
                }
                let mut previous = None;
                loop {
                    check()?;
                    b.serve_view(self.window.deadline());
                    let browser = b.owned_browser.as_mut().expect("owned browser transition");
                    owned_cdp_deadline(&mut browser.port)?;
                    let surface = (&browser.profile, b.x.as_ref(), &b.w);
                    require(!browser.port.click_downloads(), "download_started")?;
                    let after = browser.port.pending_document(surface)?;
                    require(!browser.port.click_downloads(), "download_started")?;
                    if let Some(after) = after
                        && browser.port.prove_raster_readback(surface, &after, proof)?
                    {
                        if previous.as_ref() == Some(&after) {
                            effect = json!({"kind":"document_changed","before_document_id":before_doc,
                                            "after_document_id":browser.document_id(&after)?});
                            return Ok(());
                        }
                        previous = Some(after);
                    } else {
                        previous = None;
                    }
                    require(
                        retry_poll(self.window.deadline()),
                        "unsettled_browser_input",
                    )?;
                }
            })();
            // A stop during any proof read takes precedence over its transport result.
            check().and(waited)?;
        }
        if effect["kind"] == "unproved" {
            return Err(Fault::refuse(
                effect["reason"].as_str().unwrap_or("unjoined_effect"),
            ));
        }
        if let Some(witness) = form_witness {
            let verified = match &step.action {
                Command::Click {} if select => effect["kind"] == "focused_control",
                Command::Key { .. } => {
                    effect["kind"] == "select_value"
                        && effect["selected"]["events"] == json!(["input", "change"])
                        && matches!(&step.wait_until,Some(Predicate::Node{equals:PropertyValue::Text(v),..}) if effect["selected"]["value"]==*v)
                }
                Command::Click {} => {
                    effect["kind"] == "form_submitted"
                        && effect["trusted"] == true
                        && effect["default_prevented"] == true
                }
                _ => false,
            };
            require(verified && effect["reresolved"] != true, "unjoined_effect")?;
            let proof = Visible::verify(b, area, &cold, &pressed, witness, self.window)?;
            let mut effect = effect;
            effect["visible_sha256"] = json!(proof.digest);
            return Ok((effect, Feedback::Stable(proof)));
        }
        let readback = readback.ok_or_else(|| Fault::refuse("unjoined_effect"))?;
        if script_state {
            require(effect["kind"] == "dom_changed", "unjoined_effect")?;
            let witness = Witnessed::Browser(Box::new(readback));
            let proof = Visible::verify(b, area, &cold, &pressed, witness, self.window)?;
            return Ok((effect, Feedback::Stable(proof)));
        }
        if navigation {
            require(
                effect["kind"] == "document_changed"
                    && effect["before_document_id"] == before_doc
                    && effect["after_document_id"].is_string()
                    && effect["after_document_id"] != before_doc,
                "unjoined_effect",
            )?;
            let nav = Navigation {
                session,
                host,
                geometry,
                before: witness,
                effect: effect.clone(),
                area,
                cold,
                pressed,
                readback,
            };
            return Ok((effect, Feedback::Navigation(Box::new(nav))));
        }
        require(
            matches!(effect["kind"].as_str(), Some("field_key" | "modal_closed")),
            "unjoined_effect",
        )?;
        let witness = Witnessed::Browser(Box::new(readback));
        let proof = Visible::verify(b, area, &cold, &pressed, witness, self.window)?;
        Ok((effect, Feedback::Stable(proof)))
    }
}

fn browser_document_click(step: &Step) -> bool {
    matches!(
        (&step.action, &step.expect),
        (Command::Click {}, Some(Expect::Document {}))
    )
}

fn unavailable_click_proof(r: &mut Receipt, step: &Step, observed: &str) -> Fault {
    r.native_outcome = Some("delivered".into());
    r.stability_policy = None;
    r.stability_ms = None;
    let proof = if matches!(step.expect, Some(Expect::Document {})) {
        "Document"
    } else {
        "State"
    };
    Fault {
        detail: format!("{proof} proof is unavailable for this control and the click {observed}."),
        ..Fault::refuse("click_proof_unavailable")
    }
}

/// Retain the reader's pre-input watermark as well as the independently
/// verified state. A scoped signal may have arrived before the post-ACK
/// probe was armed. A successful silent fallback alone proves no event.
struct ControlProbe<'w, 'a>(&'w mut ax::Watch<'a>);

impl Source for ControlProbe<'_, '_> {
    type Output = (ax::Proof, Stamp);
    fn arm(&mut self, w: &StepWindow<'_>) -> Result<()> {
        self.0.arm(w)
    }
    fn drain(&mut self, w: &StepWindow<'_>) -> Result<()> {
        self.0.drain(w)
    }
    fn fence(&mut self, w: &StepWindow<'_>) -> Result<()> {
        self.0.fence(w)
    }
    fn probe(&mut self, baseline: &Watermark, w: &StepWindow<'_>) -> Result<Probe<Self::Output>> {
        let at = baseline
            .stamp(Transport::Atspi)
            .ok_or_else(|| Fault::refuse("event_order"))?;
        Ok(match self.0.probe(baseline, w)? {
            Probe::Ready(proof) => Probe::Ready((proof, at)),
            Probe::Silent => Probe::Silent,
            Probe::At(end) => Probe::At(end),
        })
    }
}
