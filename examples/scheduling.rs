//! Finite-trace single-server scheduling: FCFS, PSJF and SRPT.
//!
//! Each (arrival, service) uses integer ticks. Input index is stable job ID.
//! The server has unit speed, preemption is free, and a completion at t is
//! recorded before dispatch based on all arrivals at t. Break priority ties
//! by arrival, then input index. This lab is not a steady-state M/G/1 solver.
use std::collections::BTreeSet;

type Time = u128;
type Job = (u32, u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Policy {
    Fcfs,
    Psjf,
    Srpt,
}
impl Policy {
    fn name(self) -> &'static str {
        match self {
            Self::Fcfs => "FCFS",
            Self::Psjf => "PSJF",
            Self::Srpt => "SRPT",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Slice {
    pub job: usize,
    pub start: Time,
    pub end: Time,
}

#[derive(Debug, Eq, PartialEq)]
pub struct ResultTrace {
    pub completion: Vec<Time>,
    pub slices: Vec<Slice>,
}

pub fn schedule(jobs: &[Job], policy: Policy) -> Result<ResultTrace, &'static str> {
    if jobs.iter().any(|&(_, s)| s == 0) {
        return Err("service must be positive");
    }
    let mut order: Vec<_> = (0..jobs.len()).collect();
    order.sort_unstable_by_key(|&i| (jobs[i].0, i));
    let mut remaining: Vec<_> = jobs.iter().map(|&(_, s)| s).collect();
    let mut completion = vec![0; jobs.len()];
    let mut slices: Vec<Slice> = Vec::new();
    let mut ready = BTreeSet::<usize>::new();
    let mut active = None;
    let (mut t, mut cursor) = (0, 0);
    while cursor < order.len() || !ready.is_empty() {
        if ready.is_empty() {
            t = t.max(Time::from(jobs[order[cursor]].0));
        }
        while cursor < order.len() && Time::from(jobs[order[cursor]].0) <= t {
            ready.insert(order[cursor]);
            cursor += 1;
        }

        let i = if let (Policy::Fcfs, Some(i)) = (policy, active) {
            i
        } else {
            *ready
                .iter()
                .min_by_key(|&&i| {
                    let priority = match policy {
                        Policy::Fcfs => 0,
                        Policy::Psjf => jobs[i].1,
                        Policy::Srpt => remaining[i],
                    };
                    (priority, jobs[i].0, i)
                })
                .expect("there is at least one ready job")
        };
        let natural_end = t + Time::from(remaining[i]);
        let end = order
            .get(cursor)
            .map_or(natural_end, |&j| natural_end.min(Time::from(jobs[j].0)));
        remaining[i] -= u32::try_from(end - t).expect("interval cannot exceed the job size");
        match slices.last_mut() {
            Some(span) if span.job == i && span.end == t => span.end = end,
            _ => slices.push(Slice { job: i, start: t, end }),
        }
        t = end;
        if remaining[i] == 0 {
            completion[i] = t;
            ready.remove(&i);
            active = None;
        } else {
            active = Some(i);
        }
    }
    Ok(ResultTrace { completion, slices })
}

fn main() {
    let jobs = [(0, 8), (6, 4), (3, 1)];
    println!("Jobs: A=(0,8) B=(6,4) C=(3,1), as (arrival, service)");
    for policy in [Policy::Fcfs, Policy::Psjf, Policy::Srpt] {
        let trace = schedule(&jobs, policy).unwrap();
        let ends: Vec<_> = trace.completion.iter().map(ToString::to_string).collect();
        let flow: Time = trace
            .completion
            .iter()
            .zip(jobs)
            .map(|(&end, (a, _))| end - Time::from(a))
            .sum();
        let spans: Vec<_> = trace
            .slices
            .iter()
            .map(|x| format!("{}:[{},{})", ['A', 'B', 'C'][x.job], x.start, x.end))
            .collect();
        println!(
            "{} completion={} total_flow={} {}",
            policy.name(),
            ends.join(" "),
            flow,
            spans.join(" ")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock(jobs: &[Job], policy: Policy) -> (Vec<Time>, Vec<Option<usize>>) {
        let bound = jobs.iter().map(|j| j.0).max().unwrap_or(0)
            + jobs.iter().map(|j| j.1).sum::<u32>();
        let mut consumed = vec![0; jobs.len()];
        let mut finished = vec![0; jobs.len()];
        let mut execution = Vec::new();
        let mut running = None;
        for t in 0..bound {
            if finished.iter().all(|&end| end != 0) {
                break;
            }
            if policy != Policy::Fcfs || running.is_none() {
                running = None;
                let mut best = None;
                for (idx, &(arrival, size)) in jobs.iter().enumerate() {
                    if arrival > t || consumed[idx] == size {
                        continue;
                    }
                    let score = match policy {
                        Policy::Fcfs => (0, arrival, idx),
                        Policy::Psjf => (size, arrival, idx),
                        Policy::Srpt => (size - consumed[idx], arrival, idx),
                    };
                    if best.map_or(true, |b| score < b) {
                        best = Some(score);
                        running = Some(idx);
                    }
                }
            }
            execution.push(running);
            if let Some(i) = running {
                consumed[i] += 1;
                if consumed[i] == jobs[i].1 {
                    finished[i] = Time::from(t) + 1;
                    running = None;
                }
            }
        }
        (finished, execution)
    }

    #[test]
    fn every_small_trace_against_clock() {
        let mut n = 0;
        for len in 0..=3usize {
            for mut index in 0..12usize.pow(len as u32) {
                let mut jobs = Vec::new();
                for _ in 0..len {
                    jobs.push(((index % 12 / 3) as u32, (index % 3 + 1) as u32));
                    index /= 12;
                }
                for policy in [Policy::Fcfs, Policy::Psjf, Policy::Srpt] {
                    let got = schedule(&jobs, policy).unwrap();
                    let (ends, oracle) = clock(&jobs, policy);
                    let mut units = vec![None; oracle.len()];
                    for span in got.slices {
                        assert!(span.end > span.start);
                        assert!(span.start >= Time::from(jobs[span.job].0));
                        for t in span.start..span.end {
                            assert!(units[t as usize].replace(span.job).is_none());
                        }
                    }
                    assert_eq!((got.completion, &units), (ends, &oracle), "{jobs:?} {policy:?}");
                    assert_eq!(
                        units.iter().filter(|x| x.is_some()).count(),
                        jobs.iter().map(|j| j.1 as usize).sum()
                    );
                    n += 1;
                }
            }
        }
        assert_eq!(n, 5655);
    }

    #[test]
    fn example_ties_and_wide_time() {
        let jobs = [(0, 8), (6, 4), (3, 1)];
        assert_eq!(schedule(&jobs, Policy::Fcfs).unwrap().completion, [8, 13, 9]);
        assert_eq!(schedule(&jobs, Policy::Psjf).unwrap().completion, [13, 10, 4]);
        assert_eq!(schedule(&jobs, Policy::Srpt).unwrap().completion, [9, 13, 4]);
        for policy in [Policy::Fcfs, Policy::Psjf, Policy::Srpt] {
            assert_eq!(
                schedule(&[(0, 2), (2, 1), (2, 1)], policy).unwrap().completion,
                [2, 3, 4]
            );
        }
        let limit = u32::MAX;
        assert_eq!(
            schedule(&[(limit, limit)], Policy::Srpt).unwrap().completion,
            [2 * Time::from(limit)]
        );
        assert!(schedule(&[(0, 0)], Policy::Fcfs).is_err());
    }
}
