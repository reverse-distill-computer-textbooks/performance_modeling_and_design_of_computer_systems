# Start here

An independent companion to Mor Harchol-Balter’s *Performance Modeling and Design of Computer Systems: Queueing Theory in Action* (Cambridge University Press, 2013, print ISBN 978-1-107-02750-3). The 33 chapters track the [publisher’s 2013 print contents](https://assets.cambridge.org/97811070/27503/toc/9781107027503_toc.pdf) by number and nesting. Consult the [author’s CMU book page](https://www.cs.cmu.edu/~harchol/PerformanceModeling/book.html) for readings, updates, and supporting material. These are original explanations, diagrams, practice questions, and programs, not the original text or solutions manual.

## A reading path for systems engineers

- **Measured service is already knowable:** Start with chapters 2 and 6. Choose the system boundary, define what counts as a completion, and measure visits, busy time, occupancy, and response in the same window. Check conservation before fitting a distribution.
- **Predict capacity before buying it:** Read chapters 7, 13–19. Ask whether demand arrives from outside or circulates from a fixed set of clients. An open queue can have no finite stationary mean under overload; a bounded closed population can keep circulating while latency becomes unacceptably large.
- **Challenge the tail assumptions:** Read 20–27 with traces. Fit for the metric you actually need: service-time second moment for mean FCFS delay, or service-time tail behavior for size-sensitive policy. Test predictions by changing workload shape at fixed mean.
- **Choose a scheduler with an explicit objective:** Read 28–33. Record mean flow time, the distribution by size class, and worst observed waits separately. A lower overall mean need not improve service for every class.

## Closed network lab

![One closed cycle through a delay station, CPU, and disk](images/closed-cycle.svg)

Chapters 6, 7, and 19 ask what happens when a fixed set of clients alternates between work and thinking. The example has one shared CPU requiring 2 seconds per completed cycle, one disk requiring 1 second, and a 4-second think center with no queue. With one client the response time is 3 seconds and cycle throughput is 1/7 cycles/s. With 16 clients the mean response rises to about 28 seconds but throughput barely changes from the 8-client case. Why? The CPU caps throughput at 1/2 cycle/s no matter how many more clients join the queue.

The model assumes a single class in a closed product-form network: each single server is a load-independent FCFS center with exponential service and fixed visit ratios; think is an infinite-server delay center. Inputs are **visit-adjusted service demands**, not observed residence times. At population n, an arriving customer sees the mean occupancy qᵢ at n−1; it does not see the ordinary n-customer time-average. Calculate rᵢ(n) = dᵢ(1 + qᵢ(n−1)), X(n) = n/(Z + Σrᵢ(n)), then qᵢ(n) = X(n)rᵢ(n). The iteration takes O(nm) time and O(m) storage for m shared centers. Do not use unchanged for multiserver centers, multiple classes, blocking, or non-product-form scheduling.

Tests enumerate small network states independently. They normalize weights (Zᵏ/k!)∏dᵢⁿⁱ for k clients thinking and nᵢ at each server, then compute expected occupancies and throughput from the busy fraction of each server. Both implementations check 1,404 parameter combinations including zero think time and zero population. For extreme time scales, rescale all durations to friendly units before using the floating-point teaching implementation.

[Python model](examples/closed_network.py) · [Rust model](examples/closed_network.rs) · [Python enumeration tests](tests/test_closed_network.py)

## Scheduling lab

The second paired program compares policies on deterministic single-server traces, so the effect of a scheduling decision can be inspected without simulation noise. It separates an arriving job’s original service demand from the residual work on a job already being served. That distinction is the point of Chapter 33: an almost-completed big job can be smaller *now* than an arriving medium one. In the demo, A arrives at tick 0 needing 8 units, C at 3 needing 1, and B at 6 needing 4. Both preemptive policies finish C at 4. At tick 6, PSJF gives B the CPU because 4 is less than A’s original 8; SRPT keeps A running because it has only 3 units left. The total flow times are 21, 18, and 17 ticks for FCFS, PSJF, and SRPT respectively. The model assumes unit resource speed, known job lengths and zero preemption cost, with ties broken by earlier arrival and then input order. Both implementations compare 5,655 policy traces to an independent unit-tick model, including per-tick schedules, completion times, and work conservation. These results are checks of the programs and examples; they are not measurements of a real scheduler, steady-state tail estimates, or a proof of optimality.

[Python scheduler](examples/scheduling.py) · [Rust scheduler](examples/scheduling.rs) · [Python clock-reference tests](tests/test_scheduling.py)

## Edition notes and further reading

This companion uses the first 2013 Cambridge edition, not a course syllabus. The publisher’s sequence includes the preface and acknowledgments before Part I and the bibliography and index after Part VII. The book’s own reading suggestions are not reproduced; follow the original references for historical attribution and model-specific assumptions. The original bibliographic index is not reproduced; the companion has its own full-text search and section links. Titles within this guide are abbreviated or paraphrased while the numerical anchors follow the printed outline.
