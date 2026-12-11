"""Compare MVA against brute-force enumeration, not another recurrence."""
from itertools import product
from math import factorial, prod
import unittest

from examples.closed_network import mva


def product_form(n, z, demands):
    normalizer = 0.0
    weighted_counts = [0.0] * len(demands)
    busy = [0.0] * len(demands)
    for counts in product(range(n + 1), repeat=len(demands)):
        thinking = n - sum(counts)
        if thinking < 0:
            continue
        weight = z**thinking / factorial(thinking)
        weight *= prod(d**c for d, c in zip(demands, counts))
        normalizer += weight
        for i, count in enumerate(counts):
            weighted_counts[i] += weight * count
            busy[i] += weight if count else 0.0
    return ([v / normalizer for v in weighted_counts],
            [p / (normalizer * d) for p, d in zip(busy, demands)])


class ClosedNetworkTests(unittest.TestCase):
    def test_grid_against_full_product_form(self):
        for m in [1, 2, 3]:
            for n, z, ds in product(range(9), [0.0, 0.5, 4.0, 12.0],
                                     product([0.25, 1.0, 3.0], repeat=m)):
                p = mva(n, z, list(ds))
                q, throughputs = product_form(n, z, ds)
                for mean, observed, x in zip(p.occupancies, q, throughputs):
                    self.assertAlmostEqual(mean, observed, places=10)
                    self.assertAlmostEqual(p.throughput, x, places=10)
                self.assertAlmostEqual(n, sum(p.occupancies) + z * p.throughput)
                self.assertLessEqual(p.throughput * max(ds), 1 + 1e-12)
                self.assertAlmostEqual(n, p.throughput * (p.response + z))

    def test_invalid(self):
        for n,z,d in [(-1,1,[1]),(1,-1,[1]),(1,0,[]),(1,0,[0]),
                      (1,0,[float("inf")]),(1,float("nan"),[1])]:
            with self.assertRaises(ValueError):
                mva(n,z,d)
