# 7. Predicting closed-system upgrades

A closed workload feeds back: a worker cannot issue the next synchronous request until the current cycle has completed. Buying faster hardware can therefore increase the rate of incoming work as well as shorten individual service times.

## 7.1 The model to carry forward

Let N be the number of circulating jobs, Z the mean think time, X the completion throughput, R the mean system residence excluding think time, and Dᵢ the total service per completed job at device i. Then N = X(R + Z) and Uᵢ = XDᵢ. Measure demand per completed transaction, not per device visit; otherwise a frequently revisited device will look artificially cheap.

## 7.2 Population and saturation limits

Set D = ΣDᵢ and Dmax = max Dᵢ, assuming each resource is represented by one serial server. Since R ≥ D and each Uᵢ ≤ 1, X ≤ min[N/(Z + D), 1/Dmax]. Inverting gives R ≥ max[D, NDmax − Z]. The crossover estimate N⋆ = (D + Z)/Dmax is a useful scale for thinking about load, not an exact saturation point. Low population limits utilization; high population makes demand at the bottleneck decisive.

## 7.3 Update the demands, then recompute

If device i becomes s times faster and neither visit counts nor per-job work changes, replace Dᵢ by Dᵢ/s and recompute both bounds. An upgrade can change both D and Dmax. If it changes the software path, batching, or retry count, remeasure visits rather than scaling the old D blindly.

## 7.4 Where the benefit moves

For CPU demand 8 ms, disk demand 5 ms, and Z = 87 ms, X ≤ min(10N,125) jobs/s. Halving CPU demand gives X ≤ min(N/0.096,200): disk is now the ceiling. At N = 2 the demand-only bound changes little; at N = 100 the throughput ceilings differ substantially. Neither bound promises that measured throughput reaches it.

## 7.5 External rate versus feedback rate

An open system with rate λ fixed at 100/s still admits 100/s after a successful upgrade unless the source changes. Under a closed load test at fixed N, lower R drives X up, and this can partly offset a reduction in utilization. A 100-client closed benchmark is not evidence that a fixed-rate producer will behave the same way.

## 7.6 What to compare next

Compare a demand-bound estimate with measured throughput over a sweep of N; choose dense points near any apparent knee. If you need curves rather than ceilings, use a suitable exact network model or reproduce the arrival and service assumptions in simulation. The gap between a measured curve and a bound is not on its own evidence of a bug.

## 7.7 Independent practice

A batch system has demands 2, 3, and 5 ms and 20 circulating jobs. Replacing only the 2 ms device cannot raise the bottleneck ceiling of 200/s. Halving the 5 ms device yields 333⅓/s as the new ceiling because 3 ms is now largest. Explain why balanced resources can still have long queues at finite population.

**Exam Q&A**

**Q:** If the new bottleneck has utilization 0.92, is the system throughput 1/Dmax? **A:** No. The utilization law gives X = 0.92/Dmax at that operating point; 1/Dmax is the ceiling, not the measured value.
