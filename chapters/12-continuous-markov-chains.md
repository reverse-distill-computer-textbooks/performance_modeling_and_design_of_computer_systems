# 12. Markov chains on a continuous clock

The chain advances through random holding intervals. A jump that appears frequently in event logs need not originate from a state that occupies much wall-clock time. The generator preserves this distinction.

## 12.1 From state-dependent clocks to a generator

For i≠j, Qᵢⱼ is the instantaneous transition rate i→j, in units of inverse time. Put qᵢ = Σⱼ≠ᵢQᵢⱼ and Qᵢᵢ=−qᵢ. A state with qᵢ>0 holds for Exp(qᵢ) then chooses j with probability Qᵢⱼ/qᵢ; qᵢ=0 is absorbing. Never interpret a negative diagonal as a probability. For countably many states also check that jumps cannot accumulate in finite time.

## 12.2 Snapshot distributions and equilibrium

For a finite homogeneous generator and row initial law α, p(t)=α exp(tQ) solves p′=pQ. Equilibrium solves πQ=0 and Σπᵢ=1. With repair rate 9/h and breakdown rate 1/h the good-state mass is 0.9. The good and bad states alternate in the embedded jump chain, which spends half of its jumps on each: the jump average is not the time average.

## 12.3 Translate a jump-chain average into a time average

If qᵢ>0 and the embedded chain has stationary law ν, the time fraction is proportional to νᵢ/qᵢ when normalization is finite. Visit frequency times mean sojourn determines time mass. For simulation, accumulate duration by state, including the final partial interval, rather than just histogramming the completed changes.

### 12.3.1 Flows in units of transitions per time

The balance equation for i is Σⱼ≠ᵢ πⱼQⱼᵢ = πᵢqᵢ. It balances all incoming against all outgoing flow. In a one-way homogeneous three-state cycle all masses are equal despite nonzero circulation: stationarity is not reversibility. Pairwise equality is sufficient and stronger.

### 12.3.2 Conditions and solver cross-checks

A finite irreducible generator has one stationary probability and p(t) converges to it; the possibility of waiting makes discrete jump periodicity irrelevant to the time law. For countable chains, check nonexplosion and positive recurrence before interpreting a formal solution as an equilibrium. In finite numerical checks choose c ≥ max qᵢ with c>0, P=I+Q/c, and compare πP=π with πQ=0. Transient uniformization averages αPⁿ over Poisson(c t) weights, so the omitted count tail bounds the missing total probability.

## 12.4 Independent practice

Three states cycle deterministically on jumps, with exit rates 1,2,4 per minute. The jump law is uniform, but the time law is proportional to (1,1/2,1/4), giving (4/7,2/7,1/7). Verify that each edge carries rate 4/7 per minute, and compute the mean time for a complete tour (7/4 minutes).

**Exam Q&A**

**Q:** In a continuous-time service log, busy states contribute most recorded events yet most time is marked idle. Contradiction? **A:** No. A state can have a much higher exit rate than idle; use clock-time weights for utilization and jump counts for event frequencies.
