# 32. Interruptible service with known priorities

Preemptive resume can eliminate low-priority blocking, but only if checkpoint state stays intact and switch cost is accounted for. Keep original job size and remaining work distinct.

## 32.1 Why resume can lower delay

If a 10-unit job starts at t=0 and a size-1 urgent job arrives at t=2, a zero-cost resume scheduler may complete urgent work at t=3 rather than t=11. The first job completes at t=11 rather than t=10. The combined response changes from 19 to 12; late arrivals no longer inherit the entire incumbent residual. With costly checkpointing, recalculate before prescribing preemption.

## 32.2 Response under preemptive class priority

Let Hₖ be cumulative load through class k, with H₀=0, and Vₖ=Σᵢ≤ₖλᵢE[Sᵢ²]/2. For FCFS within class and independent Poisson streams, E[Tₖ] = E[Sₖ]/(1−Hₖ₋₁) + Vₖ/((1−Hₖ₋₁)(1−Hₖ)). Before first service, the tagged job needs the existing work of same or higher classes cleared and is delayed by fresh higher arrivals; during its own work only higher-class arrivals interrupt it. For the top class, lower jobs disappear from the ideal response model, unlike in the nonpreemptive case. This does not imply zero additional practical overhead.

## 32.3 Preemptive shortest original requirement

PSJF keeps priority based on the initial size. An original size-12 job with 1 remaining still does not outrank a freshly arriving size-4 job. For continuous size and independent Poisson arrivals, set ρ(x)=λE[S·1(S<x)] and V(x)=λE[S²·1(S<x)]/2. Conditional mean is x/(1−ρ(x)) + V(x)/(1−ρ(x))². If sizes tie with positive probability, account for equal-size arrivals using an explicit rule and class loads.

## 32.4 Response distribution from a clearance transform

For continuous sizes at tag x, model high-priority arrivals as a Poisson stream of rate λₓ=λP(S<x), with service transform gₓ(u) from the conditional smaller-job distribution. The time to clear fixed work w with these interruptions has transform exp(−κ(s)w), where κ solves κ=s+λₓ(1−gₓ(κ)), with κ(0)=0 in the stable case. The tag sees a stationary high-priority workload V at arrival (PASTA), independent of future input; thus its response transform is exp(−κ(s)x) E[exp(−κ(s)V)]. Use this route for computing moments or a distribution estimate; a Laplace transform is not itself a tail probability.

## 32.5 Original practice

**Q:** With deterministic sizes 1 and 3, rates 0.4 and 0.1, and equal-size FCFS ties, what is the short class mean response under preemptive priority? **A:** H₀=0, H₁=0.4, V₁=0.2, so E[T₁]=1+0.2/0.6=1.333 time units. The short stream behaves as if alone.
