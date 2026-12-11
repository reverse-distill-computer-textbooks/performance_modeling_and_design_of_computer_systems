# 15. Sizing a Server Pool for Load and Delay

Provision for simultaneous work, not merely average arrivals per second. Two streams with equal arrival rates can require very different server counts if their mean service demands differ.

## 15.1 Offered work versus utilization

Let a=λ/μ. In a stable lossless pool a is the expected number of busy servers; the busy fraction per server is a/k. These are different units: a=80 means the stream demands eighty continuously busy server equivalents, not 80% utilization. Stability needs k>a, but a tight wait objective generally needs more headroom. For a loss pool distinguish a from carried work a(1−B); low measured utilization can coexist with burst losses.

## 15.2 Infinite-server comparison

With arbitrarily many independent workers, each job begins immediately. This is a useful counterfactual for estimating concurrent demand in the absence of queueing.

### 15.2.1 Occupancy with no waiting

In M/M/∞ the departure hazard at population n is nμ and births occur at λ. Detailed balance gives πₙ=e⁻ᵃaⁿ/n!, a Poisson occupancy with mean and variance a. The same stationary occupancy count has this form with general independent service times of finite mean under Poisson arrivals: at an observation time, keep an earlier arrival with the probability its service has not ended. The survivors of the Poisson stream give mean λE[S]. This does not make the entire occupancy process Markov for general service.

### 15.2.2 A first sizing heuristic

Bound the probability that the infinite-server population exceeds a candidate inventory k to get a first guess, then recompute in the finite model. Finite-server jobs that wait remain in the population longer, so Poisson occupancy is **not** its waiting distribution or a guaranteed SLA. At a=100, the unconstrained occupancy has standard deviation 10; k=120 is a plausible trial point for a tight delay objective, not a stated violation probability. Validate it with Erlang C or a workload simulation.

## 15.3 Square-root safety staffing

The rule k≈a+β√a, rounded upward, assigns a baseline for mean work and headroom proportional to its square-root fluctuation. If a grows from 100 to 400 at β=2, the trial inventory grows from 120 to 440; the buffer doubles while load quadruples. This is motivated by a many-server regime in which utilization tends to one but the chance of delay need not vanish or approach one. Choose β by an explicit delay target, not by treating β as a normal quantile for the M/M/k waiting probability. For small pools, compute exact Erlang C. Bursty correlated arrivals, synchronized maintenance, staffing granularity and declared failure tolerance require separate margins.

## 15.4 Further study

Compare the measured empirical concurrency at short bin sizes against a Poisson baseline. Inspect failures and time-of-day changes before using a steady-state model. For changing load and service-phase distributions, consult Chapter 21; for task routing and job-size effects beyond provisioning, see Chapter 24.

## 15.5 Practice and answers

**Q.** Why does choosing k=ceil(a) not necessarily work?

**A.** If a is already integral, this chooses exactly critical load and violates strict stability. If nonintegral it can suffice for stability but leave so little spare rate that steady-state delays are unacceptable.

**Q.** λ is unchanged while the service time is halved. Should the safety term also be halved?

**A.** Not under the square-root rule. a is halved, but √a falls by a factor 1/√2. Revalidate the response-time criterion because μ changed as well.
