# 30. Preemption without job-size predictions

A system can interrupt work without knowing how much a job has left. Ideal time-sharing, a stack of suspended jobs, and attained-service scheduling exploit different observable state. The models assume service resumes without lost work or overhead.

## 30.1 Sharing processor capacity

In ideal PS, n concurrent jobs each get 1/n of a unit-rate server. Use it as a model for a very small scheduling quantum relative to work sizes and negligible switch cost, not as the literal behavior of an OS scheduler.

### 30.1.1 Why split the processor?

A fresh 1 ms request reaching a lone 99 ms job gets immediate service at half rate and completes in 2 ms in ideal PS if there are no further arrivals. Under FCFS it needs 100 ms. PS pays for this by slowing the large job while sharing, not by inventing capacity.

### 30.1.2 Age describes completed work, not wall time

At a stationary snapshot of stable M/G/1/PS, conditional on system population, the attained-service ages have the equilibrium/excess marginal with density P(S>a)/E[S] for an age a (away from endpoints). Large jobs are more likely to be present; dividing a sampled job's wall-clock age by the current population is not the same statistic. This structural property uses the ideal PS assumptions, rather than applying to arbitrary priority service.

### 30.1.3 Mean response conditional on size

In stationary M/G/1/PS, a tagged job with work x has E[T|S=x] = x/(1−ρ); saturation slows all sizes on average by the same factor. At ρ=0.8, mean responses predicted for 1 and 20 ms jobs are 5 and 100 ms. This statement is about a conditional mean, not a bound on any sample job or its tail.

### 30.1.4 Why the linear scaling is plausible

Unfinished background jobs do not prevent the tag from making any progress, and sharing its capacity with arrivals produces an average load-dependent stretch. The exact theorem needs the stationary model; saying “every job gets 1−ρ every instant” is false. At a busy instant the tag gets 1/n, which varies with arrivals and completions.

### 30.1.5 What the comparison says about FCFS

FCFS has a size-independent mean wait from inherited workload, so small jobs can suffer large mean slowdown and high service variance can increase everybody's mean delay. In ideal PS, the mean response uses only E[S] and ρ. With deterministic service, FCFS mean response is E[S](1+ρ/(2(1−ρ))), lower than PS at positive load, so sharing is not a universal improvement.

## 30.2 Interrupting with the newest request

Preemptive-resume LCFS pushes new work on a stack. Completion of a fixed-size tag requires clearing all descendants generated while serving it and its interruptions. Its response is a busy period rooted in x units of work, thus E[T|x]=x/(1−ρ), like PS; the distributions and paths differ. If B and C overlap while A is suspended, C runs first here, whereas PS would give all three a share.

## 30.3 Giving the youngest work priority

Foreground–background (FB), also called least attained service, serves the job(s) with the least work already received; ties share capacity in its ideal model. For x>0 let Sₓ=min(S,x), ρₓ=λE[Sₓ]. The truncated workload captures all work that can precede a size-x tag up to its completion. Its mean initial value is λE[Sₓ²]/(2(1−ρₓ)); draining it and x under arrivals that bring truncated work gives E[T_FB(x)] = x/(1−ρₓ) + λE[Sₓ²]/(2(1−ρₓ)²). Favor FB when many jobs finish young and true sizes are missing. A discrete multilevel feedback queue is only an approximation; quantum and promotion rules influence both cost and fairness.

## 30.4 Follow-up checks

For scheduling comparisons, record actual context-switch cost and whether remaining-work estimates exist. Theoretical PS/FB ties are simultaneous sharing, which a serial implementation approximates through time slicing.

## 30.5 Original practice

**Q:** A and B are both unfinished and B has received 1 ms while A has received 3 ms. What happens for PS, FB, and preemptive LCFS if B arrived after A? **A:** PS divides equally; FB runs B until completion or equal attained work, barring other arrivals; LCFS runs B to completion (barring newer arrivals) even after B exceeds A's attained work.
