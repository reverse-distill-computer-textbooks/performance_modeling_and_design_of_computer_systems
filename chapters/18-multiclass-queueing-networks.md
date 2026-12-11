# 18. Tracking Job Classes in a Queueing Network

A single throughput number can hide which flows are responsible for a bottleneck. Class labels retain route, demand and response differences without requiring a separate physical queue for every type of job.

## 18.1 Expanding the state space

Class can mean request kind, stage of a workflow, or origin. Mark a visit as (station i, class r). Routing can change either coordinate. When customers share FCFS, the ordered class sequence is generally the useful state: two queues with identical counts but different heads can have different next routing transitions. Marginalize that order only after using a theorem that licenses it.

## 18.2 Why track classes separately?

Suppose a build service mixes small cache hits with misses routed to a compiler and a remote storage node. One average demand per job might size the current deployment, but a change in hit rate changes both its CPU service and inter-site traffic. Tracking class-specific routes exposes which center utilization changes and which user group sees increased time. A priority policy is a separate modeling choice; labeling requests does not give them different priority.

## 18.3 Traffic equations on station–class pairs

Let eᵢᵣ be the external arrival rate and pᵢᵣ,ⱼₛ the probability a completion at (i,r) becomes a visit to (j,s). Solve λⱼₛ=eⱼₛ+Σᵢ,ᵣ λᵢᵣpᵢᵣ,ⱼₛ. Class-change events need a clear denominator: end-to-end response for an external family is not found by dividing every stage’s population by that stage’s external input, which may be zero. For a fixed original family, preserve an origin tag or compute visit ratios for that family. Node utilization contributes λᵢᵣE[Sᵢᵣ] from each type in a stable work-conserving single-server node.

## 18.4 One FCFS server serving several classes

If classes have independent external Poisson arrivals and a **common** exponential rate μ, let ρᵣ=λᵣ/μ and ρ=Σρᵣ<1. The probability of a specific ordered class word (r₁,…,rₙ) is (1−ρ)∏ₖρᵣₖ. Summing over words gives the usual geometric total length; conditional class counts are multinomial with probabilities λᵣ/Σλᵣ. With rates 2/s and 1/s, μ=5/s, the stationary chance of exactly the sequence (A,B) is 0.4×0.4×0.2=0.032. The word (B,A) is a distinct state with the same probability. Class-specific FCFS service distributions do not preserve this simple argument: the head’s class then affects the service rate.

## 18.5 Conditions behind multiclass product forms

For the common-rate exponential FCFS case, the local ordered-word factor above is used per station along with the expanded traffic equations. Different stations can have different common rates. Some other service disciplines have product forms under broader class-specific service assumptions, but this requires a different theorem; see Chapter 22 for processor sharing. For arbitrary FCFS class-dependent service, substituting a weighted mean can preserve utilization while significantly missing latency. For independent external class arrivals, an isolated FCFS station can instead use an M/G/1 mixture with the correct second moment.

## 18.6 Applying class-aware models

Label classes at the boundary where an engineering change swaps demands or routes. Use rates to compute work, but retain mean visits and origins for per-request latency.

### 18.6.1 A connection-oriented traffic model

Imagine two signaling classes that reserve service at setup and then traverse different switch ports. Model the control-message service requests as visits and preserve the route of each class. If 30 setup requests/s require a mean of three signaling events on a shared port, they contribute 90 visits/s there, not 30. If reservations can be refused, do not treat that resource as an unlimited waiting FCFS queue; use a suitable admission/loss model or explicitly delimit the control-path calculation.

### 18.6.2 Where each job class spends time

For common-rate FCFS with M/M/1 product form, E[Nᵢᵣ]=ρᵢᵣ/(1−ρᵢ) by summing the local class counts. An example center has rates (3,1)/s and capacity 6/s. Its total E[N]=2; the expected populations of its classes are 1.5 and 0.5. Dividing each population by its visit rate yields the same 0.5 s for both, consistent with shared exponential service and the same FCFS waiting work. Long-run visits by class and mean occupancy by class are not interchangeable across centers.

### 18.6.3 Distinguishing CPU-heavy and I/O-heavy traffic

A rendering class visits a CPU twice and storage once; a retrieval class visits CPU once and storage four times, as expected counts in a probabilistic route. At two jobs/s per class this is 6 CPU visits/s and 10 storage visits/s. If both centers have common exponential mean services 0.1 s and 0.06 s respectively, utilization is 0.6 at each. The rendering mean across visits is 2×0.25+0.15=0.65 s, retrieval 0.25+4×0.15=0.85 s. Equal utilization does not imply equal user latency. If service demands differ by class at the same FCFS node, these per-visit formulas no longer follow from the simple product form.

## 18.7 Further study

For separate service demands and preemptive time sharing read Chapter 22. For a tagged origin across class changes, inspect class conservation and routing assumptions before using the same label for origin and current stage. For closed workloads, fix population per class when the model requires it.

## 18.8 Practice and answers

**Q.** A node carries class A at 4 visits/s with 40 ms demand and B at 5 visits/s with 80 ms. What's its utilization?

**A.** 4×0.040+5×0.080=0.56. This load calculation does not prove the FCFS population is geometric. Variability, service ordering and the internal arrival process determine which performance formula applies.

**Q.** Why is labeling every arrival with its present queue name not useful for per-origin latency?

**A.** It loses the identity needed to associate time in multiple queues. Track origin separately or compute visits by an origin-conditioned routing model.
