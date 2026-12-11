# 29. Nonpreemptive policies that ignore size

In a nonpreemptive policy, the selected job occupies the processor until completion. A decision at a departure can change who is next, but it cannot save a fresh arrival from the residual service already in progress.

## 29.1 Arrival order, reverse order, and a lottery

FCFS chooses the oldest waiting request; nonpreemptive LCFS chooses the newest waiting request when service frees; random order chooses a waiting job uniformly. These names do not refer to preemptive LCFS or time slicing. For a stable M/G/1 with independent i.i.d. service requirements (finite second moment), work conservation, no setup, and size-blind choices among unserved jobs, the same mean response follows: the workload process is unchanged and the work of jobs waiting but not yet served has mean E[S] per job. The in-service contribution is λE[S²]/2 in workload units. Combining the workload mean and Little's law gives E[W] = λE[S²]/(2(1−ρ)). Distributions and per-job outcomes can still differ radically.

Example: A runs from 0 to 5; B and C arrive at 1 and 3 and each need 1. FCFS finishes B at 6 and C at 7; LCFS finishes C at 6 and B at 7. Total response over this fixed cohort matches, but C is favored by LCFS. On a different finite trace with unequal sizes, aggregate response can differ even when the long-run model predicts an equal mean.

## 29.2 Where policy evidence matters

Use FCFS when arrival-order predictability and implementation simplicity matter. Try random tie-breaking to prevent systematic favoritism among otherwise equivalent sources, but don't claim deadlines; rerun on the original arrival stream and compare latency tails. If your scheduler uses hints correlated with size, the order is no longer size-blind for the above argument.

## 29.3 Original practice

**Q:** Jobs arrive at 1/s, E[S] = 0.5 s, E[S²] = 0.5 s². What mean response does the common model predict, and can you infer the 99th percentile? **A:** ρ = 0.5, E[W] = 0.5 s and E[T] = 1 s. The mean does not determine p99 or imply the policies have identical response distributions.
