# 26. Transforms for stationary FCFS M/G/1

An embedded departure chain avoids the need to track residual service as a continuous state variable. Its transform identifies the stationary count law, and the service transform then connects queue length, waiting, and total response.

## 26.1 Get the count PGF from departure epochs

Let Nₖ be the number left behind by departure k and Aₖ₊₁ count new arrivals during the next service, excluding any arrival that starts service when the queue was empty. Then Nₖ₊₁=max(Nₖ−1,0)+Aₖ₊₁; A has PGF B(z)=Lₛ(λ(1−z)) and is independent of the current embedded count. Stationary generating-function balance gives G(z)=p₀ B(z)(1−z)/(B(z)−z). Taking z→1 and requiring G(1)=1 yields p₀=1−ρ since B′(1)=ρ. Level crossings equate the count distribution just before Poisson arrivals and just after departures; PASTA then makes this also the time-stationary count distribution.

## 26.2 Recover response and waiting transforms

For FCFS, the customers left behind a departing tagged job are just those who arrived during its total response T, because later arrivals cannot delay its departure. Conditional Poisson arrivals during T yield G(z)=Lₜ(λ(1−z)); this evaluates Lₜ(s) directly for 0≤s≤λ. The usual FCFS waiting transform valid for s≥0 follows independently from stationary workload balance: workload decreases at unit rate when positive and jumps up by independent S at Poisson arrivals. Applying this balance to e⁻ˢᵂ yields 0=s(Lᵂ(s)−(1−ρ))+λ(Lₛ(s)−1)Lᵂ(s), hence Lᵂ(s)=(1−ρ)s/[s−λ+λLₛ(s)] and Lₜ(s)=Lᵂ(s)Lₛ(s). The atom at zero belongs to W, not necessarily T.

## 26.3 Reading path: sanity-check the workload model

Before relying on the transform, check workload conservation, independent Poisson arrivals, and service discipline. In priority, PS, or any size-based reordering, later arrivals may overtake a job, so the FCFS identification of jobs left behind does not hold. You can still derive useful workload results for a lossless nonanticipating work-conserving discipline, but the workload no longer equals a given job's wait.

## 26.4 Practice: cross-check a transform without inversion

With λ=0.5 and deterministic S=1, Lₛ(s)=exp(−s), so Lᵂ(s)=0.5s/[s−0.5+0.5exp(−s)]. Expanding the denominator as 0.5s+0.25s²+O(s³) gives Lᵂ(s)=1−0.5s+O(s²). **Answer:** E[W]=0.5 and E[T]=1.5, agreeing with the M/G/1 mean formula. E[N]=λE[T]=0.75 is an independent unit check.

**Check your understanding.** Why doesn't waiting for the next job when Nₖ=0 add an arrival to Aₖ₊₁? That first arrival enters service; A counts only those who arrive after that service starts. Including it counts the served job twice.
