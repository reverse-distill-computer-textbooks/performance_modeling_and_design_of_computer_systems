# 31. Size or class at dispatch, without interruption

If a task must run to a safe endpoint, priority can still reshape the waiting queue. The cost is that a newly queued short or important job must wait behind whatever is already running.

## 31.1 Assigning priority to classes

For independent Poisson class streams i with rates λᵢ and service distributions Sᵢ, define ρᵢ=λᵢE[Sᵢ]. Smaller i means higher priority here, and ties use FCFS. Classes could represent latency contracts or estimated work buckets. Keep sum of loads below one for stable work-conserving operation without dropping, and distinguish class assignment by known size from priority assigned using hints.

## 31.2 Computing delay under nonpreemptive priorities

Let W₀ = Σᵢ λᵢE[Sᵢ²]/2 be mean residual work at an arrival, including idle time as zero. Let Hₖ=Σᵢ≤ₖρᵢ, H₀=0. Then E[Wₖ] = W₀/((1−Hₖ₋₁)(1−Hₖ)). Earlier high-and-same class work is inherited; higher arrivals can also overtake the tag during its wait. Even highest-priority jobs inherit residual work from **all** classes. For example with two deterministic classes (λ₁=0.4, S₁=1; λ₂=0.1, S₂=3), total load is 0.7 and W₀=0.65; waits are 0.65/0.6=1.083 and 0.65/(0.6×0.3)=3.611 time units.

## 31.3 Dispatching the shortest queued job

SJF applies static higher priority to smaller original requirements among waiting jobs. For a continuous size distribution, define ρ(x)=λE[S·1(S<x)]. The mean wait conditional on x is W₀/(1−ρ(x))², where W₀=λE[S²]/2. With atoms use an explicit tie convention and separate the two denominator terms as in the class formula. SJF can reduce mean response sharply on variable workloads with useful predictions; it is not an oracle when the size is an estimate, or globally optimal over arbitrary release times with purposeful idling.

## 31.4 Why dispatch alone cannot rescue every short job

A 1 μs control request arriving just after a 100 μs accelerator operation starts still waits about 100 μs, even if the control class always wins the next arbitration decision. Remedy choices include safe preemption, slicing large batches, or an isolated lane; each changes throughput, memory traffic, or provisioning cost. Worst-case service duration and empirical incumbent residual matter more here than queue order alone.

## 31.5 Original practice

**Q:** If large-job traffic is just 10% of arrivals, can it dominate the shortest class's waits? **A:** Yes. The initial residual term weights E[S²], not job count, so rare long operations can dominate it even when highest-priority jobs never queue behind *waiting* large jobs.
