# 23. Residual work explains FCFS waiting

The service duration seen by an arrival is sampled at a random point on the service timeline, not from a list of completed jobs. Combining this distinction with work already queued explains why variability hurts a FIFO queue.

## 23.1 A random inspection favors long intervals

If successive independent cycles have lengths X with finite positive mean, then the interval containing a typical stationary time is length-biased: a duration x contributes in proportion to x. For equally likely cycle lengths 1 and 9, a random cycle is long half the time, but a random time lands in a long cycle with probability 9/10. The mean length of the active interval is E[X²]/E[X]=8.2, compared with the ordinary mean of 5.

## 23.2 Derive the M/G/1 FCFS waiting equation

Assume Poisson arrivals at rate λ, independent identically distributed service S, an infinite buffer, and ρ=λE[S]<1. At a typical arrival, waiting equals the current residual service plus whole service times of jobs already waiting. PASTA gives the time sampled queue count, and those waiting jobs' unstarted service requirements have mean E[S] under FCFS. Thus E[W]=E[R₀]+λE[W]E[S], where R₀ is zero when idle. For finite E[S²], E[R₀]=λE[S²]/2 and E[W]=λE[S²]/[2(1−ρ)].

## 23.3 Convert accumulated reward into a time average

For independent regenerating cycles, put a reward Y on each cycle and divide its expected value by the expected cycle length: long-run reward rate is E[Y]/E[X] under the usual finite-mean assumptions. This is not E[Y/X]. A two-minute cycle with reward 8 and a six-minute cycle with reward 0, each equally probable, average to one reward unit per minute, not two.

## 23.4 Integrate the residual-service triangles

A completed service of length s contributes a triangular area ∫₀ˢ(s−u)du=s²/2 under the residual-work curve. In a stable lossless queue, completions occur at rate λ, so the all-time mean residual is λE[S²]/2; equivalently use the service-only time mean E[S²]/[2E[S]] times the busy fraction ρ. If a trace begins or ends mid-service, include clipped triangles or handle the edge separately.

## 23.5 Separate typical length, active length, and excess

At a stationary observation, conditional on an interval of size x, its age is uniform on [0,x], so the mean excess is x/2. In a population with lengths 2 (probability 3/4) and 10 (probability 1/4), typical length averages 4 and the inspected length averages 28/4=7; expected remaining time is 3.5. It need not equal half the mean length of a fresh sample.

## 23.6 A fixed capacity need not imply fixed mean latency

For λ=0.6, compare constant S=1 with exponential S of mean 1. Both give ρ=0.6; the second moments are 1 and 2, so mean wait is 0.75 versus 1.5 and mean total response is 1.75 versus 2.5. Under a stable unbounded heavy-tailed S with infinite second moment, mean wait can be infinite despite finite service mean. This does not make each individual customer's wait infinite.

## 23.7 Practice: contrast bursty work with a slower server

Model S as 0.5 or 1.5, each half the time, at λ=0.8. Compute mean wait and response. **Answer:** E[S]=1, E[S²]=1.25, and ρ=0.8, giving W=2.5 and T=3.5. Making every job take 1 instead reduces mean response to 3 without changing throughput or utilization.

**Check your understanding.** Why can a latency estimator that averages residuals over completed jobs be biased? It must weight by observed time: service intervals last different lengths, and a random observation lands in long services more often.
