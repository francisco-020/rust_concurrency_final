use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{NUM_WORKERS, Task};
use crate::engine::Pool;

// Prioritize the highest-cost job that fits within the
// available budget and worker slots.
#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}

impl Policy for Solution {
    fn push(&mut self, j: WaitingTask) {
        self.q.push_back(j); // new jobs go to the back of the line
    }

fn pop(&mut self, f: Capacity, _t: Duration) -> Option<WaitingTask> {
    let mut best: Option<usize> = None;

    for i in 0..self.q.len() {
        if f.fits(&self.q[i]) {
            match best {
                None => best = Some(i),
                Some(b) => {
                    if self.q[i].task.cpu_cost > self.q[b].task.cpu_cost {
                        best = Some(i);
                    }
                }
            }
        }
    }

    match best {
        Some(i) => self.q.remove(i),
        None => None,
    }
}

    fn len(&self) -> usize {
        self.q.len()
    }
}

// the engine was missing some stuff so i put it all here, way easier to find :)
impl Solution {
    // reserve both the worker slot and budget when a job is dispatched this prevents 
    // the manager from exceeding the available resources
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.workers_reserved += 1;
        c.dispatched += 1;
        c.cpu_reserved += t.cpu_cost;
        if c.workers_reserved > c.peak_workers {
            c.peak_workers = c.workers_reserved;
        }

        if c.cpu_reserved > c.peak_cpu{
            c.peak_cpu = c.cpu_reserved;
        }
    }

    // Budget is now reserved at dispatch now we only increment the counter in this on_start function
    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
       c.started += 1;
    }

    // how many workers and how much budget are free. the min(100) is just so it cant
    // go negative, it never goes over 100 anyway bc the manager checks first lol
    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS - c.workers_reserved,
            budget: 100 - c.cpu_reserved.min(100),
        }
    }

    // Only stop when the queue is empty and the producer
    // has finished submitting all jobs.
    pub(crate) fn should_stop(_c: &Counters, e: bool, z: bool) -> bool {
        e && z
    }

    // Release the receiver lock before executing the job
    // so other workers can receive jobs concurrently.
    pub(crate) fn run_worker(
        w: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        p: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut v = Vec::new();

        loop {
            let result = {
                let receiver = rx.lock().unwrap();
                receiver.recv()
            };

            let Ok(x) = result else {
                break;
            };

            let t = x.task;
            let a = p.start_task(w, &t);
            t.run();
            let b = p.finish_task(w, &t);
            v.push(TaskRecord {
                id: t.id,
                kind: t.kind,
                worker_id: w,
                cpu_cost: t.cpu_cost,
                requested_duration_ms: t.duration_ms,
                arrival: x.arrived_at,
                start: a - p.origin(),
                finish: b - p.origin(),
            });
        }
        v
    }

}
