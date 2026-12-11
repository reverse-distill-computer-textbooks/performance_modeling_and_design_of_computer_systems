"""Single-class, product-form MVA for single servers plus a delay center."""
from dataclasses import dataclass
from math import isfinite


@dataclass(frozen=True)
class Point:
    throughput: float
    response: float
    occupancies: tuple[float, ...]


def mva(population: int, think: float, demands: list[float]) -> Point:
    """Demands are service time per completed cycle, including all visits.

    Return cycle throughput, residence time excluding think time, and the
    mean customer count at each single server. At population zero report
    zero throughput/occupancies and zero-load response (the sum of demands).
    """
    if not isinstance(population, int) or population < 0:
        raise ValueError("population must be a nonnegative integer")
    if not demands or any(not isfinite(d) or d <= 0 for d in demands):
        raise ValueError("provide positive finite service demands")
    if not isfinite(think) or think < 0:
        raise ValueError("think time must be finite and nonnegative")
    q = (0.0,) * len(demands)
    x, response = 0.0, sum(demands)
    for n in range(1, population + 1):
        residence = [d * (1 + seen) for d, seen in zip(demands, q)]
        response = sum(residence)
        x = n / (think + response)
        q = tuple(x * r for r in residence)
    return Point(x, response, q)


if __name__ == "__main__":
    print("jobs  cycles/s  response-s  cpu-jobs  disk-jobs")
    for n in [1, 2, 4, 8, 16]:
        p = mva(n, 4.0, [2.0, 1.0])
        x, r, q = p.throughput, p.response, p.occupancies
        print(f"{n:4}  {x:8.6f}  {r:10.6f}  {q[0]:8.6f}  {q[1]:9.6f}")
