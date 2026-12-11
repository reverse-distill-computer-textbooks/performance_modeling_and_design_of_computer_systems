# 28. Metrics that distinguish schedulers

Two policies can have the same utilization and throughput but very different distributions of delay. Report the population, denominator, time interval, and requested service information as part of the metric.

## 28.1 Which averages survive aggregation?

At a stable, work-conserving single server without losses or overhead, busy fraction is ρ and long-run throughput is λ regardless of service order. Neither metric reveals whether large requests block small ones. Mean response and percentile response are workload-weighted over arrivals, not time-weighted over queue snapshots. Use a cohort whose arrivals were tracked to completion; otherwise unfinished slow requests bias the result.

## 28.2 Decomposing time for a single queue

For nonpreemptive service, response T = W+S, where W ends at the first start. With interruptions, the elapsed time after first start may include waiting. For a preemptive single processor, total nonservice time is T−S, and should not be confused with initial waiting. For ideal processor sharing a job works at fractional speed, so T−S measures time beyond dedicated service, not necessarily time when it received zero service.

## 28.3 Size normalization and tail targets

Slowdown is T/S for positive service S; mean slowdown is E[T/S], not E[T]/E[S]. Responses of 4 and 20 ms for jobs requiring 1 and 10 ms have per-job slowdowns 4 and 2; the mean slowdown is 3, while the ratio of means is 24/11. Targets like P(T>20 ms) or p99 answer different capacity questions from E[T]. If tiny service times make slowdown noisy, report raw and normalized metrics together, disclosing any floor.

## 28.4 When a scheduler treats a class poorly

Use conditional quantities E[T|S=x], E[T|S=x]/x, and deadline miss rates per class to ask who pays for lower global mean. Ideal PS's conditional slowdown under M/G/1 assumptions is 1/(1−ρ), a useful comparator rather than a universal fairness definition. A finite expected slowdown says little about extreme delays. Also check bounded admission, work conservation, and per-class progress when using priorities.

## 28.5 Deriving numbers from a trace

A sample job row records arrival, required work, service slices, and completion. Integrating the number of unfinished jobs gives the area contributed by each job's in-window residence. Divide by time for mean population, by completed (or fully observed) jobs for a response estimate once boundary effects are addressed. Little's law gives a cross-check in steady state, with arrival rate and response measured at the same boundary.

## 28.6 Continue reading by metric

Use queueing derivations for mean and conditional response under model assumptions, and trace replay or tail-specific analysis for an SLA. Record warm-up, observation length, empirical load, and uncertainty if comparing simulated tails.

## Self-check

**Q:** A policy changes completed-job mean response from 11 to 9 ms and leaves a long request unfinished at the stop time. Did it improve speed? **A:** Not established. Account for censoring, compare identical arrival cohorts, then inspect per-class and tail metrics separately.
