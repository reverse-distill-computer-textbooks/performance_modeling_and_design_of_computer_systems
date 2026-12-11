from itertools import product
import unittest

from examples.scheduling import Policy, schedule


def tick_oracle(jobs, policy):
    """Unit-step reference; no release sorting or event jumps."""
    consumed = [0] * len(jobs)
    finished = [0] * len(jobs)
    active = None
    execution = []
    for t in range(max((a for a, _ in jobs), default=0) + sum(s for _, s in jobs)):
        if all(finished):
            break
        if policy is not Policy.FCFS or active is None:
            active = None
            best = None
            for i, (a, s) in enumerate(jobs):
                if a > t or consumed[i] == s:
                    continue
                if policy is Policy.FCFS:
                    score = (a, i)
                elif policy is Policy.PSJF:
                    score = (s, a, i)
                else:
                    score = (s - consumed[i], a, i)
                if best is None or score < best:
                    active, best = i, score
        execution.append(active)
        if active is not None:
            consumed[active] += 1
            if consumed[active] == jobs[active][1]:
                finished[active] = t + 1
                active = None
    return tuple(finished), execution


class SchedulingTests(unittest.TestCase):
    def test_event_engine_against_every_small_tick_trace(self):
        choices = list(product(range(4), range(1, 4)))
        cases = 0
        for n in range(4):
            for jobs in product(choices, repeat=n):
                for policy in Policy:
                    result = schedule(jobs, policy)
                    ends, oracle = tick_oracle(jobs, policy)
                    units = [None] * len(oracle)
                    for span in result.slices:
                        self.assertLess(span.start, span.end)
                        self.assertGreaterEqual(span.start, jobs[span.job][0])
                        for t in range(span.start, span.end):
                            self.assertIsNone(units[t])
                            units[t] = span.job
                    self.assertEqual((result.completion, units), (ends, oracle), (jobs, policy))
                    self.assertEqual(sum(x is not None for x in units), sum(s for _, s in jobs))
                    cases += 1
        self.assertEqual(cases, 5655)

    def test_discriminating_trace_and_boundary_cases(self):
        jobs = [(0, 8), (6, 4), (3, 1)]
        self.assertEqual(schedule(jobs, Policy.FCFS).completion, (8, 13, 9))
        self.assertEqual(schedule(jobs, Policy.PSJF).completion, (13, 10, 4))
        self.assertEqual(schedule(jobs, Policy.SRPT).completion, (9, 13, 4))
        # Completion at t=2, then dispatch two newly arrived tied jobs.
        for policy in Policy:
            self.assertEqual(schedule([(0, 2), (2, 1), (2, 1)], policy).completion, (2, 3, 4))
        # Wide time: no unit-clock loop in the actual event engine.
        limit = 2**32 - 1
        self.assertEqual(schedule([(limit, limit)], Policy.SRPT).completion, (2 * limit,))
        for invalid in [[(0, 0)], [(-1, 1)], [(0, 2**32)], [(0.0, 1)]]:
            with self.assertRaises(ValueError):
                schedule(invalid, Policy.FCFS)


if __name__ == "__main__":
    unittest.main()
