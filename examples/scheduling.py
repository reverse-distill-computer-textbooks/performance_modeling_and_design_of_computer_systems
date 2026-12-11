"""Finite-trace single-server scheduling for chapters 29, 32, and 33.

Jobs are (arrival_tick, positive_service_ticks) in stable ID order. The
server has unit speed and preemption is free. Completion at t precedes
dispatch at t; all arrivals at t are considered at that dispatch. Break
priority ties by earlier arrival and then smaller input ID, even after
preemption. These are deterministic trace results, not M/G/1 averages.
"""
from dataclasses import dataclass
from enum import Enum


class Policy(Enum):
    FCFS = "FCFS"
    PSJF = "PSJF"
    SRPT = "SRPT"


@dataclass(frozen=True)
class Slice:
    job: int
    start: int
    end: int


@dataclass(frozen=True)
class Result:
    completion: tuple[int, ...]
    slices: tuple[Slice, ...]


def schedule(jobs: list[tuple[int, int]], policy: Policy) -> Result:
    if not isinstance(policy, Policy):
        raise ValueError("unknown scheduling policy")
    for a, s in jobs:
        if type(a) is not int or type(s) is not int or not (
            0 <= a < 2**32 and 1 <= s < 2**32
        ):
            raise ValueError("expected u32 arrivals and positive u32 service")
    order = sorted(range(len(jobs)), key=lambda i: (jobs[i][0], i))
    remaining = [s for _, s in jobs]
    done = [0] * len(jobs)
    timeline: list[Slice] = []
    ready = set()
    t = cursor = 0
    active = None
    while cursor < len(order) or ready:
        if not ready:
            t = max(t, jobs[order[cursor]][0])
        while cursor < len(order) and jobs[order[cursor]][0] <= t:
            ready.add(order[cursor])
            cursor += 1

        def key(i):
            a, s = jobs[i]
            priority = remaining[i] if policy is Policy.SRPT else s if policy is Policy.PSJF else 0
            return priority, a, i

        if policy is not Policy.FCFS or active is None:
            active = min(ready, key=key)
        end = t + remaining[active]
        if cursor < len(order):
            end = min(end, jobs[order[cursor]][0])
        remaining[active] -= end - t
        if timeline and timeline[-1].job == active and timeline[-1].end == t:
            timeline[-1] = Slice(active, timeline[-1].start, end)
        else:
            timeline.append(Slice(active, t, end))
        t = end
        if remaining[active] == 0:
            done[active] = t
            ready.remove(active)
            active = None
    return Result(tuple(done), tuple(timeline))


def demo() -> None:
    jobs = [(0, 8), (6, 4), (3, 1)]
    print("Jobs: A=(0,8) B=(6,4) C=(3,1), as (arrival, service)")
    for policy in Policy:
        result = schedule(jobs, policy)
        ends = " ".join(map(str, result.completion))
        flow = [end - a for end, (a, _) in zip(result.completion, jobs)]
        spans = " ".join(f"{'ABC'[x.job]}:[{x.start},{x.end})" for x in result.slices)
        print(f"{policy.value} completion={ends} total_flow={sum(flow)} {spans}")


if __name__ == "__main__":
    demo()
