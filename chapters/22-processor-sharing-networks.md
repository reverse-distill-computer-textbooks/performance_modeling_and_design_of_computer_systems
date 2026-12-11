# 22. Product forms for time-sharing networks

Processor sharing is the idealization of dividing capacity evenly among all present jobs. BCMP results explain when a network’s equilibrium can be computed from local factors even if service distributions differ and paths are probabilistic.

## 22.1 Revisit the node factorization idea

For a stable open single-class Jackson network of M/M/1 queues, one can solve traffic equations and then factor the joint count law into geometric node distributions. This is a stationary result; it does not assert independent departures, delays, or occupancies at different times along a tagged path. BCMP gives additional cases where a factorization survives despite richer local disciplines or class descriptions.

## 22.2 Conditions behind a multi-class product form

The BCMP theorem covers particular node types such as FCFS, processor sharing, infinite server, and preemptive-resume last-come-first-served. Nodes, classes, routing rules, and service laws must meet their applicable assumptions. Open networks normalize after solving class-specific traffic equations; closed networks constrain populations and use a common normalizer, so node counts cannot be independent across a fixed total.

### 22.2.1 Why the FCFS result is narrower

At a standard FCFS BCMP node, exponential service has the same service-time distribution across classes at that node. With class-dependent service times, the class in the active position changes the instantaneous completion rate; FIFO order matters, and treating the aggregate node as one M/M/1 based on the average service rate may be wrong. Use the equal-service-rate case where justified or switch to methods that track enough state.

### 22.2.2 The occupancy factor at a sharing node

For a stable single-capacity open PS node with class loads ρᵣ=λᵣE[Sᵣ] and ρ=Σρᵣ<1, the stationary probability for counts nᵣ is (1−ρ) n! ∏(ρᵣⁿʳ/nᵣ!), with n=Σnᵣ. Total count is geometric with ratio ρ; given n, class counts are multinomial with probabilities ρᵣ/ρ. For loads 0.3 and 0.2, P(one of each)=(0.5)×2×0.3×0.2=0.06.

## 22.3 Memoryless demands under PS

With n identical exponential jobs, each receives 1/n of the server and its instantaneous finishing rate is μ/n. Total departure rate is μ when nonempty; counts follow the M/M/1 birth–death chain with stationary mean ρ/(1−ρ). That matches FCFS occupancy, but individual completion order differs. An arrival that brings the count from one to two immediately obtains half the capacity instead of waiting for its predecessor to finish.

## 22.4 Phase-type service at a sharing node

In a Coxian service model, a job can either finish after a phase or advance to the next; all active jobs receive the same capacity share. Track counts per phase, with transition intensity equal to count times the phase rate divided by total count. If each external job visits phase i with probability pᵢ, feed πᵢ=λpᵢ jobs per unit time into that phase in the traffic calculation; its fractional workload is πᵢ/μᵢ. The phases give a route-level way to see why only total service demand enters equilibrium total count.

## 22.5 Analyze an open tandem of sharing resources

When all jobs visit two stable PS centers in sequence, each has throughflow λ. For mean work one and two units at a common capacity normalized to one and λ=0.3, the node loads are 0.3 and 0.6, and route mean response is 1/(1−0.3)+2/(1−0.6)≈6.43. Summing mean hop times needs no independent-hop assumption; using a convolution for a route percentile would need much more justification.

## 22.6 Account for repeated visits

Let Pᵢⱼ be the routing probability from i to j and γ external arrival rates. Solve λ=γ+λP before computing each ρᵢ. If a job at a lone service center loops with probability 0.25, external rate 0.3 gives visit rate 0.4 and traffic at each visit determines the queue load. Distinguish mean time per visit from mean time per external job; the latter includes all revisits.

## 22.7 Reading path: approximate sharing in a real server

Actual timeslices incur scheduling and cache overhead, and heterogeneous jobs may compete for several bottlenecks. Compare an ideal PS prediction with telemetry at several levels of concurrency. If machine capacity drops with the number of active jobs, a fixed-rate PS center ceases to be a faithful representation.

## 22.8 Practice: class loads versus arrival shares

Class A arrives twice per second and demands 0.1 s; class B arrives once per second and demands 0.4 s. Compute the load and the chance that a single resident is from class B, conditional on exactly one resident. **Answer:** ρ=0.2+0.4=0.6; conditional probability is 0.4/0.6=2/3, unlike its one-third share of arrivals.

**Check your understanding.** What does an insensitive count law leave out? It does not make customer latency insensitive to the individual job size and does not establish route-delay independence.
