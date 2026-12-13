//! Bounded, cooperative mock effect executor for the corpus hosts.
//! Owns one thread and one queued job. No UI framework dependency.
use crate::project::{OperationEvent, Project};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender, TrySendError},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

pub struct Worker {
    jobs: Option<SyncSender<u64>>,
    events: Receiver<(u64, OperationEvent)>,
    active: Arc<AtomicU64>,
    stopping: Arc<AtomicBool>,
    submitted: Option<u64>,
    thread: Option<JoinHandle<()>>,
}
impl Default for Worker {
    fn default() -> Self {
        Self::new(Duration::from_millis(150))
    }
}
impl Worker {
    pub fn new(step: Duration) -> Self {
        Self::spawn(step, false)
    }
    fn spawn(step: Duration, fail_first: bool) -> Self {
        let (jobs, requests) = mpsc::sync_channel::<u64>(1);
        let (results, events) = mpsc::sync_channel(16);
        let active = Arc::new(AtomicU64::new(0));
        let stopping = Arc::new(AtomicBool::new(false));
        let a = active.clone();
        let stop = stopping.clone();
        let thread = thread::spawn(move || {
            let mut should_fail = fail_first;
            while let Ok(id) = requests.recv() {
                if stop.load(Ordering::Acquire) {
                    break;
                }
                if a.load(Ordering::Acquire) != id {
                    continue;
                }
                let mut cancelled = false;
                for progress in (10..=90).step_by(10) {
                    // Split delays so cancellation/shutdown need not await a whole job.
                    let mut remaining = step;
                    while !remaining.is_zero() {
                        if stop.load(Ordering::Acquire) || a.load(Ordering::Acquire) != id {
                            cancelled = true;
                            break;
                        }
                        let slice = remaining.min(Duration::from_millis(5));
                        thread::sleep(slice);
                        remaining = remaining.saturating_sub(slice);
                    }
                    if cancelled || stop.load(Ordering::Acquire) || a.load(Ordering::Acquire) != id
                    {
                        cancelled = true;
                        break;
                    }
                    // Progress is lossy under backpressure; the runtime keeps it monotonic.
                    let _ = results.try_send((id, OperationEvent::Progress(progress)));
                }
                if cancelled {
                    continue;
                }
                let event = if should_fail {
                    should_fail = false;
                    OperationEvent::Failed
                } else {
                    OperationEvent::Completed
                };
                // Terminal results are retained until delivered, superseded, or shutdown.
                loop {
                    if stop.load(Ordering::Acquire) || a.load(Ordering::Acquire) != id {
                        break;
                    }
                    match results.try_send((id, event)) {
                        Ok(()) | Err(TrySendError::Disconnected(_)) => break,
                        Err(TrySendError::Full(_)) => thread::sleep(Duration::from_millis(1)),
                    }
                }
            }
        });
        Self {
            jobs: Some(jobs),
            events,
            active,
            stopping,
            submitted: None,
            thread: Some(thread),
        }
    }
    /// Nonblocking UI-loop service. Cancellation invalidates old results before
    /// draining them. Submission retries next pump if the single job slot is full.
    pub fn pump(&mut self, project: &mut Project) {
        let wanted = project.operation_id();
        self.active.store(wanted.unwrap_or(0), Ordering::Release);
        if wanted != self.submitted {
            if let Some(id) = wanted {
                match self.jobs.as_ref().expect("live sender").try_send(id) {
                    Ok(()) => self.submitted = Some(id),
                    Err(TrySendError::Full(_)) => {}
                    Err(TrySendError::Disconnected(_)) => {
                        project.operation_event(id, OperationEvent::Failed)
                    }
                }
            } else {
                self.submitted = None;
            }
        }
        for _ in 0..16 {
            match self.events.try_recv() {
                Ok((id, event)) => project.operation_event(id, event),
                Err(_) => break,
            }
        }
        if self.thread.as_ref().is_some_and(|t| t.is_finished()) {
            if let Some(id) = project.operation_id() {
                project.operation_event(id, OperationEvent::Failed);
            }
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::Release);
        self.active.store(0, Ordering::Release);
        self.jobs.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{Command, Settings};
    use std::time::Instant;
    fn settings(name: &str) -> Settings {
        Settings {
            profile: Default::default(),
            name: name.into(),
            backups: false,
            description: String::new(),
        }
    }
    fn finish(worker: &mut Worker, p: &mut Project) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while p.operation_id().is_some() {
            worker.pump(p);
            assert!(Instant::now() < deadline, "worker did not finish");
            thread::sleep(Duration::from_millis(1));
        }
    }
    #[test]
    fn worker_completes_once_and_preserves_draft() {
        let mut worker = Worker::new(Duration::ZERO);
        let mut p = Project::default();
        p.command(Command::Save(settings("Captured"))).unwrap();
        worker.pump(&mut p);
        p.draft.name = "New draft".into();
        finish(&mut worker, &mut p);
        for _ in 0..5 {
            worker.pump(&mut p);
        }
        assert_eq!(p.saved.unwrap().name, "Captured");
        assert_eq!(p.draft.name, "New draft");
        assert_eq!(p.executions, 1);
    }
    #[test]
    fn cancellation_replacement_ignores_old_payload() {
        let mut worker = Worker::new(Duration::from_millis(1));
        let mut p = Project::default();
        p.command(Command::Save(settings("Cancelled"))).unwrap();
        worker.pump(&mut p);
        p.command(Command::Cancel).unwrap();
        p.command(Command::Save(settings("Replacement"))).unwrap();
        finish(&mut worker, &mut p);
        assert_eq!(p.saved.unwrap().name, "Replacement");
        assert_eq!(p.executions, 2);
    }
    #[test]
    fn worker_failure_then_retry_succeeds() {
        let mut worker = Worker::spawn(Duration::ZERO, true);
        let mut p = Project::default();
        p.draft.name = "Preserved draft".into();
        p.command(Command::Save(settings("First"))).unwrap();
        finish(&mut worker, &mut p);
        assert!(p.saved.is_none());
        assert!(p.message.to_string().contains("failed"));
        assert_eq!(p.draft.name, "Preserved draft");
        p.command(Command::Save(settings("Retry"))).unwrap();
        finish(&mut worker, &mut p);
        assert_eq!(p.saved.unwrap().name, "Retry");
        assert_eq!(p.draft.name, "Preserved draft");
    }
    #[test]
    fn shutdown_interrupts_long_operation() {
        let mut worker = Worker::new(Duration::from_secs(60));
        let mut p = Project::default();
        p.command(Command::Save(settings("Long"))).unwrap();
        worker.pump(&mut p);
        let start = Instant::now();
        drop(worker);
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(p.saved.is_none());
    }
}
