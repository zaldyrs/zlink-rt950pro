//! Offline watchdog-feed policy, independent of any hardware watchdog driver.
//!
//! Every required task must report fresh progress between feed permits. Time
//! is supplied by the caller; tests do not establish its accuracy, periodic
//! invocation, actual task progress, RF inhibit, or electrical safety.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Task { Receiver, Input, Display }

impl Task {
    const fn index(self) -> usize {
        match self { Self::Receiver => 0, Self::Input => 1, Self::Display => 2 }
    }
    pub const fn mask(self) -> u8 { 1 << self.index() }
}

const ALL_TASKS: u8 = 0b111;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault { ClockRegression, FeedDeadline, TaskStalled(Task), FeedFailed, External }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision { Wait, FeedPermitted, Inhibit(Fault) }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AckError { NoPermit, Fault(Fault) }

/// A latched policy. No register, interrupt or physical device access.
pub struct Supervisor {
    required: u8,
    progressed: u8,
    pending: bool,
    last_task: [u64; 3],
    last_feed: u64,
    observed: u64,
    max_feed_gap: u64,
    max_task_gap: u64,
    fault: Option<Fault>,
}

impl Supervisor {
    /// Durations and timestamps use the same caller-defined monotonic unit.
    /// A zero duration, empty task set, or unknown task bit is rejected.
    pub fn new(start: u64, max_feed_gap: u64, max_task_gap: u64, required: u8) -> Option<Self> {
        if max_feed_gap == 0 || max_task_gap == 0 || required == 0 || required & !ALL_TASKS != 0 {
            return None;
        }
        Some(Self { required, progressed: 0, pending: false, last_task: [start; 3], last_feed: start,
            observed: start, max_feed_gap, max_task_gap, fault: None })
    }

    fn check(&mut self, now: u64) -> Result<(), Fault> {
        if let Some(fault) = self.fault { return Err(fault); }
        let fault = if now < self.observed {
            Some(Fault::ClockRegression)
        } else if now - self.last_feed > self.max_feed_gap {
            Some(Fault::FeedDeadline)
        } else {
            [Task::Receiver, Task::Input, Task::Display].into_iter().find_map(|task| {
                (self.required & task.mask() != 0 && now - self.last_task[task.index()] > self.max_task_gap)
                    .then_some(Fault::TaskStalled(task))
            })
        };
        self.observed = now;
        if let Some(fault) = fault { self.fault = Some(fault); Err(fault) } else { Ok(()) }
    }

    /// Late or regressing reports latch a fault instead of reviving a task.
    pub fn progress(&mut self, task: Task, now: u64) -> Result<(), Fault> {
        self.check(now)?;
        if self.required & task.mask() != 0 {
            self.last_task[task.index()] = now;
            self.progressed |= task.mask();
        }
        Ok(())
    }

    /// One permit remains outstanding until acknowledged; repeated polls wait.
    pub fn poll(&mut self, now: u64) -> Decision {
        if let Err(fault) = self.check(now) { return Decision::Inhibit(fault); }
        if self.pending || self.progressed & self.required != self.required || now == self.last_feed { return Decision::Wait; }
        self.pending = true;
        Decision::FeedPermitted
    }

    /// Record the outcome of a permitted feed. A failed feed permanently
    /// faults; success starts a new cycle and consumes prior progress reports.
    /// A backend's success report is not proof the hardware was actually fed.
    pub fn acknowledge(&mut self, now: u64, succeeded: bool) -> Result<(), AckError> {
        self.check(now).map_err(AckError::Fault)?;
        if !self.pending { return Err(AckError::NoPermit); }
        if !succeeded {
            self.fault = Some(Fault::FeedFailed);
            return Err(AckError::Fault(Fault::FeedFailed));
        }
        self.pending = false;
        self.progressed = 0;
        self.last_feed = now;
        Ok(())
    }

    /// An independent caller can permanently latch another observed failure.
    pub fn fail(&mut self) -> Fault {
        *self.fault.get_or_insert(Fault::External)
    }
}

/// Operations for a cooperative RX loop. Time and feed outcomes are supplied
/// by the backend. Isolation is best effort and must tolerate repeated calls.
pub trait CycleBackend {
    fn now(&mut self) -> Result<u64, Fault>;
    fn step(&mut self, task: Task) -> Result<(), Fault>;
    fn feed(&mut self) -> bool;
    fn isolate(&mut self);
}

impl Supervisor {
    /// Run each configured task once, check its completion time, then service
    /// a permitted feed synchronously. No board backend is provided.
    pub fn run_cycle(&mut self, backend: &mut impl CycleBackend) -> Result<(), Fault> {
        let result = self.run_cycle_inner(backend);
        if let Err(fault) = result {
            let latched = *self.fault.get_or_insert(fault);
            backend.isolate();
            return Err(latched);
        }
        Ok(())
    }

    fn run_cycle_inner(&mut self, backend: &mut impl CycleBackend) -> Result<(), Fault> {
        self.check(backend.now()?)?;
        if self.pending { return Err(Fault::External); }
        for task in [Task::Receiver, Task::Input, Task::Display] {
            if self.required & task.mask() != 0 {
                self.check(backend.now()?)?;
                backend.step(task)?;
                self.progress(task, backend.now()?)?;
            }
        }
        match self.poll(backend.now()?) {
            Decision::Wait => Ok(()),
            Decision::Inhibit(fault) => Err(fault),
            Decision::FeedPermitted => {
                let succeeded = backend.feed();
                self.acknowledge(backend.now()?, succeeded).map_err(|error| match error {
                    AckError::Fault(fault) => fault,
                    AckError::NoPermit => Fault::External,
                })
            }
        }
    }
}

/// Offline adapter boundary. A caller must establish the counter frequency,
/// ownership, and an independent bound on the time between observations.
/// No physical backend is supplied here.
pub trait CounterBackend {
    fn counter(&mut self) -> Result<u32, Fault>;
    fn step(&mut self, task: Task) -> Result<(), Fault>;
    fn feed(&mut self) -> bool;
    fn isolate(&mut self);
}

/// Translate advancing cycle observations to elapsed milliseconds for the
/// supervisor. Counter faults are treated as external faults; the supervisor
/// latches them and requests isolation. This cannot detect missing full wraps.
pub struct CounterCycle<B> {
    backend: B,
    elapsed: crate::cycle_elapsed::CycleElapsed,
}

impl<B: CounterBackend> CounterCycle<B> {
    /// The first counter observation and frequency are caller-supplied.
    /// Initialize the paired Supervisor at elapsed time zero.
    pub fn new(backend: B, hz: u32, max_gap: u32, first: u32)
        -> Result<Self, crate::cycle_elapsed::Error>
    {
        Ok(Self { backend, elapsed: crate::cycle_elapsed::CycleElapsed::new(hz, max_gap, first)? })
    }
    pub fn into_inner(self) -> B { self.backend }
}

impl<B: CounterBackend> CycleBackend for CounterCycle<B> {
    fn now(&mut self) -> Result<u64, Fault> {
        let raw = self.backend.counter()?;
        self.elapsed.sample(raw).map_err(|_| Fault::External)
    }
    fn step(&mut self, task: Task) -> Result<(), Fault> { self.backend.step(task) }
    fn feed(&mut self) -> bool { self.backend.feed() }
    fn isolate(&mut self) { self.backend.isolate(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RX: u8 = Task::Receiver.mask();
    const UI: u8 = Task::Input.mask() | Task::Display.mask();

    struct FakeCounter { raw: u32, advance: u32, steps: usize, feeds: usize, isolated: bool }
    impl CounterBackend for FakeCounter {
        fn counter(&mut self) -> Result<u32, Fault> {
            self.raw = self.raw.wrapping_add(self.advance);
            Ok(self.raw)
        }
        fn step(&mut self, _: Task) -> Result<(), Fault> { self.steps += 1; Ok(()) }
        fn feed(&mut self) -> bool { self.feeds += 1; true }
        fn isolate(&mut self) { self.isolated = true; }
    }

    #[test]
    fn counter_adapter_runs_supervised_cycle_across_wrap() {
        let first = u32::MAX - 499;
        let b = FakeCounter { raw: first, advance: 1000, steps: 0, feeds: 0, isolated: false };
        let mut c = CounterCycle::new(b, 1_000_000, 5000, first).unwrap();
        let mut s = Supervisor::new(0, 20, 10, RX | UI).unwrap();
        assert_eq!(s.run_cycle(&mut c), Ok(()));
        let b = c.into_inner();
        assert_eq!((b.steps, b.feeds, b.isolated), (3, 1, false));
    }

    #[test]
    fn counter_adapter_latches_stall_or_excess_gap_before_work() {
        for advance in [0, 5001] {
            let b = FakeCounter { raw: 0, advance, steps: 0, feeds: 0, isolated: false };
            let mut c = CounterCycle::new(b, 1_000_000, 5000, 0).unwrap();
            let mut s = Supervisor::new(0, 20, 10, RX).unwrap();
            assert_eq!(s.run_cycle(&mut c), Err(Fault::External));
            assert_eq!(s.run_cycle(&mut c), Err(Fault::External));
            let b = c.into_inner();
            assert_eq!((b.steps, b.feeds, b.isolated), (0, 0, true));
        }
    }

    struct FakeCycle {
        now: u64,
        step_time: u64,
        steps: usize,
        feeds: usize,
        isolated: bool,
        feed_succeeds: bool,
    }

    impl CycleBackend for FakeCycle {
        fn now(&mut self) -> Result<u64, Fault> { Ok(self.now) }
        fn step(&mut self, _: Task) -> Result<(), Fault> {
            self.steps += 1;
            self.now += self.step_time;
            Ok(())
        }
        fn feed(&mut self) -> bool {
            self.feeds += 1;
            self.feed_succeeds
        }
        fn isolate(&mut self) { self.isolated = true; }
    }

    #[test]
    fn outstanding_permit_prevents_new_cooperative_work() {
        let mut s = supervisor();
        all(&mut s, 101);
        assert_eq!(s.poll(101), Decision::FeedPermitted);
        let mut b = FakeCycle { now: 102, step_time: 1, steps: 0, feeds: 0,
            isolated: false, feed_succeeds: true };
        assert_eq!(s.run_cycle(&mut b), Err(Fault::External));
        assert!(b.isolated);
        assert_eq!((b.steps, b.feeds), (0, 0));
        assert_eq!(s.poll(103), Decision::Inhibit(Fault::External));
    }

    #[test]
    fn deadline_is_checked_before_starting_each_task() {
        struct ClockJump { reads: usize, steps: usize, isolated: bool }
        impl CycleBackend for ClockJump {
            fn now(&mut self) -> Result<u64, Fault> {
                self.reads += 1;
                Ok(if self.reads >= 4 { 111 } else { 100 })
            }
            fn step(&mut self, _: Task) -> Result<(), Fault> {
                self.steps += 1;
                Ok(())
            }
            fn feed(&mut self) -> bool { panic!("unexpected feed") }
            fn isolate(&mut self) { self.isolated = true; }
        }
        let mut s = supervisor();
        let mut b = ClockJump { reads: 0, steps: 0, isolated: false };
        assert_eq!(s.run_cycle(&mut b), Err(Fault::TaskStalled(Task::Receiver)));
        assert_eq!(b.steps, 1);
        assert!(b.isolated);
    }

    #[test]
    fn slow_step_isolates_before_later_tasks_or_feed() {
        let mut s = supervisor();
        let mut b = FakeCycle { now: 100, step_time: 11, steps: 0, feeds: 0,
            isolated: false, feed_succeeds: true };
        assert_eq!(s.run_cycle(&mut b), Err(Fault::TaskStalled(Task::Receiver)));
        assert!(b.isolated);
        assert_eq!((b.steps, b.feeds), (1, 0));
        assert!(s.run_cycle(&mut b).is_err());
        assert_eq!((b.steps, b.feeds), (1, 0));
    }

    #[test]
    fn cycle_feeds_after_progress_and_isolates_on_feed_failure() {
        let mut s = supervisor();
        let mut b = FakeCycle { now: 100, step_time: 1, steps: 0, feeds: 0,
            isolated: false, feed_succeeds: true };
        assert_eq!(s.run_cycle(&mut b), Ok(()));
        assert_eq!((b.steps, b.feeds), (3, 1));
        assert!(!b.isolated);
        b.feed_succeeds = false;
        assert_eq!(s.run_cycle(&mut b), Err(Fault::FeedFailed));
        assert!(b.isolated);
        assert_eq!((b.steps, b.feeds), (6, 2));
    }
    fn supervisor() -> Supervisor { Supervisor::new(100, 20, 10, RX | UI).unwrap() }
    fn all(s: &mut Supervisor, now: u64) {
        for task in [Task::Receiver, Task::Input, Task::Display] { s.progress(task, now).unwrap(); }
    }
    #[test]
    fn rejects_invalid_policy() {
        for (feed, task, required) in [(0, 1, RX), (1, 0, RX), (1, 1, 0), (1, 1, 8)] {
            assert!(Supervisor::new(0, feed, task, required).is_none());
        }
    }
    #[test]
    fn permits_one_feed_only_after_every_required_task_progresses() {
        let mut s = supervisor();
        s.progress(Task::Receiver, 101).unwrap();
        s.progress(Task::Input, 102).unwrap();
        assert_eq!(s.poll(102), Decision::Wait);
        s.progress(Task::Display, 103).unwrap();
        assert_eq!(s.poll(103), Decision::FeedPermitted);
        assert_eq!(s.poll(103), Decision::Wait);
        s.acknowledge(103, true).unwrap();
        all(&mut s, 104);
        assert_eq!(s.poll(104), Decision::FeedPermitted);
    }
    #[test]
    fn stalled_task_latches_before_late_progress_can_recover_it() {
        let mut s = supervisor();
        s.progress(Task::Receiver, 108).unwrap();
        assert_eq!(s.progress(Task::Input, 111), Err(Fault::TaskStalled(Task::Input)));
        assert_eq!(s.poll(111), Decision::Inhibit(Fault::TaskStalled(Task::Input)));
        assert_eq!(s.fail(), Fault::TaskStalled(Task::Input));
    }
    #[test]
    fn feed_deadline_applies_even_if_one_task_keeps_progressing() {
        let mut s = Supervisor::new(0, 5, 20, RX).unwrap();
        s.progress(Task::Receiver, 5).unwrap();
        assert_eq!(s.poll(6), Decision::Inhibit(Fault::FeedDeadline));
        assert_eq!(s.progress(Task::Receiver, 6), Err(Fault::FeedDeadline));
    }
    #[test]
    fn clock_regression_and_external_failure_are_permanent() {
        let mut s = supervisor();
        s.progress(Task::Receiver, 105).unwrap();
        assert_eq!(s.poll(104), Decision::Inhibit(Fault::ClockRegression));
        assert_eq!(s.poll(106), Decision::Inhibit(Fault::ClockRegression));
        let mut s = supervisor();
        assert_eq!(s.fail(), Fault::External);
        assert_eq!(s.poll(101), Decision::Inhibit(Fault::External));
    }
    #[test]
    fn ignores_unrequired_progress_and_accepts_exact_deadline() {
        let mut s = Supervisor::new(0, 10, 10, RX).unwrap();
        s.progress(Task::Input, 9).unwrap();
        assert_eq!(s.poll(9), Decision::Wait);
        s.progress(Task::Receiver, 10).unwrap();
        assert_eq!(s.poll(10), Decision::FeedPermitted);
    }
    #[test]
    fn arithmetic_is_safe_near_u64_limit() {
        let mut s = Supervisor::new(u64::MAX - 1, 2, 2, RX).unwrap();
        s.progress(Task::Receiver, u64::MAX).unwrap();
        assert_eq!(s.poll(u64::MAX), Decision::FeedPermitted);
        assert_eq!(s.poll(0), Decision::Inhibit(Fault::ClockRegression));
    }
    #[test]
    fn a_frozen_timestamp_cannot_issue_repeated_feed_permits() {
        let mut s = Supervisor::new(0, 10, 10, RX).unwrap();
        s.progress(Task::Receiver, 0).unwrap();
        assert_eq!(s.poll(0), Decision::Wait);
        assert_eq!(s.poll(1), Decision::FeedPermitted);
        s.acknowledge(1, true).unwrap();
        s.progress(Task::Receiver, 1).unwrap();
        assert_eq!(s.poll(1), Decision::Wait);
    }
    #[test]
    fn feed_failure_or_missing_acknowledgement_cannot_reset_deadline() {
        let mut s = Supervisor::new(0, 5, 10, RX).unwrap();
        assert_eq!(s.acknowledge(0, true), Err(AckError::NoPermit));
        s.progress(Task::Receiver, 1).unwrap();
        assert_eq!(s.poll(1), Decision::FeedPermitted);
        assert_eq!(s.acknowledge(2, false), Err(AckError::Fault(Fault::FeedFailed)));
        assert_eq!(s.poll(3), Decision::Inhibit(Fault::FeedFailed));
        let mut s = Supervisor::new(0, 5, 10, RX).unwrap();
        s.progress(Task::Receiver, 1).unwrap();
        assert_eq!(s.poll(1), Decision::FeedPermitted);
        assert_eq!(s.acknowledge(6, true), Err(AckError::Fault(Fault::FeedDeadline)));
    }
    #[test]
    fn progress_while_permit_is_pending_does_not_count_for_next_feed() {
        let mut s = Supervisor::new(0, 10, 10, RX).unwrap();
        s.progress(Task::Receiver, 1).unwrap();
        assert_eq!(s.poll(1), Decision::FeedPermitted);
        s.progress(Task::Receiver, 2).unwrap();
        s.acknowledge(2, true).unwrap();
        assert_eq!(s.poll(3), Decision::Wait);
    }
}
