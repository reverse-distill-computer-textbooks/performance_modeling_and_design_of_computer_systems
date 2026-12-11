# 33. Shortest remaining work and fairness

SRPT changes priority as remaining work declines. It minimizes total flow time on a single unit-rate processor for a fixed set of released jobs with exact remaining sizes, free preemption, and no other objectives. “Minimizes mean” does not mean uniformly best for every job or that its tails are a good fit for every workload.

## 33.1 Why remaining requirement changes the decision

Unlike original-size PSJF, SRPT keeps serving a large job near completion if its remaining work is smaller than a new arrival's size. Split the response of a size-x job into initial wait and residence from its first service. For continuous size under stationary M/G/1 assumptions, write ρ(y)=λE[S·1(S≤y)]. The residence mean is ∫₀ˣ 1/(1−ρ(y)) dy: at remaining y, only jobs smaller than y can interrupt. In a fixed trace with job A of size 8 at t=0 and B of size 3 at t=6, SRPT completes A at 8 and B at 11; PSJF completes B at 9 and A at 11. SRPT's total response is 13 rather than 14.

## 33.2 What work a newly arriving tag inherits

With a continuous service-size distribution and finite stable workload, mean initial wait is λE[min(S,x)²]/(2(1−ρ(x))²). Entire original sizes up to x contribute, and large jobs can also contribute once their remaining work crosses x. The process of relevant work increases by x when such a crossing occurs **at zero relevant work**: a larger remaining job cannot run while a strictly smaller one is waiting. The crossing rate in steady state is λP(S>x); below-x arrivals contribute ordinary squared increments. Balancing squared workload gives E[Vₓ]=λE[min(S,x)²]/(2(1−ρ(x))). Existing work Vₓ clears with future arrivals of original size below x; large jobs outside the threshold cannot approach it until the tag starts. This produces the second denominator. Handle atoms via consistent treatment of equality.

## 33.3 Comparing policy information and outcomes

Do not rank policies on the same mean alone. Assess how service sizes are obtained, whether cuts are cheap, and whether delayed large requests have separate contracts.

### 33.3.1 Remaining size versus original size

PSJF has a smaller inherited-work numerator than SRPT because originally large jobs never become higher priority. SRPT's residence term is smaller than or equal to x/(1−ρ(x)), since ρ(y) rises with y. Hence a small tag can have more **initial** blocking under SRPT while another job finishes earlier; use the total-flow objective to interpret this trade-off.

### 33.3.2 Remaining size versus attained age

FB favors jobs that have received little service, even when an old job is about to finish. Use FB when runtime estimates are unavailable and young jobs are likely to finish soon; use SRPT when the remaining-work estimates are useful. On traces with systematically underestimated long jobs, test degradation explicitly rather than assume the optimality result still applies.

### 33.3.3 Comparing a suite of choices

For a single trace, report mean response, per-size slowdown quantiles, tail delay, context-switch count, and fairness across classes. Compare against FCFS for simplicity, PS for size-blind sharing, and a size-aware variant for throughput-independent delay reduction. Keep arrivals and work fixed across all replay policies; if production users are closed-loop, run a second comparison that allows behavior to react to changed response times.

## 33.4 How to test a fairness claim

Compare E[T_SRPT(x)] against x/(1−ρ) across a range of sizes, not against a global average or ratio of averages. Small jobs often benefit considerably, while behavior for some larger sizes depends on distribution and load. Long interruptions can matter even when conditional mean slowdown looks acceptable; track tail and per-client service guarantees separately, and use bounded priority or explicit reservations when requirements demand them. An aging modification changes the SRPT optimality claim, and may still be the right engineering choice.

## 33.5 Follow-up and self-check

Try the [scheduling lab](../start.md#scheduling-lab) to compare policies on the same finite jobs. Read exact-size results alongside work on estimated-size scheduling; their assumptions differ. **Q:** A job of original size 30 has 2 units left when a fresh size-3 job arrives. Should SRPT favor the arrival because it began smaller? **A:** No. SRPT compares 2 to 3 and finishes the incumbent first. PSJF compares 30 to 3 and chooses the arrival; FB also favors the arrival here but for a different reason: its attained age starts at zero.
