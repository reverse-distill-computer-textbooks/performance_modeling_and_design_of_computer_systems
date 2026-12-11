# 6. Getting predictions from measured flow and occupancy

Operational laws use conserved work and population rather than exponential input or service assumptions. Verify that occupancy, flow, and elapsed time all describe the same boundary and customer class. A paired closed-network modeling laboratory is most closely associated with Chapter 19.

## 6.1 Little's identity for entering and leaving work

For a stable population with long-run admitted throughput λ and mean sojourn W, mean occupancy L=λW. A repair center admitting 18 jobs/hour with mean time 20 minutes has average occupancy 6 jobs. Apply the identity to queue-only occupancy using waiting time and the population that enters that boundary; do not substitute offered rates when jobs can be lost.

## 6.2 An area-counting intuition

Plot the number present against time. Each job contributes one unit of height from arrival until departure. Summing vertical slices gives the occupancy area; summing horizontal spans gives the total time customers spent there. If two jobs occupy [0,4) and [3,5), both calculations give 6 job-seconds over [0,5).

## 6.3 Adding the think station to a closed loop

Across the joint response-and-think cycle, the mean population is the fixed N, and per-cycle mean duration is R+Z. Thus N=X(R+Z). For N=48, X=6/s and Z=5 s, inferred R=3 s. If R comes out negative, the counts, time units, or boundary assumptions are inconsistent.

## 6.4 An open-system proof by time accounting

Define the area over [0,T] by summing the lengths of all customer intervals clipped to [0,T]. This sample-path equality is exact even without stationarity. Replacing clipped spans by completed sojourns in the limiting ratio requires controlling boundary effects and establishing finite, compatible long-run averages.

### 6.4.1 Defining the empirical quantities

Define L_T = area/T and X_T = departures/T. If C_T departures have total measured sojourn H_T, the empirical mean is W_T=H_T/C_T for C_T>0. The product X_T W_T = H_T/T. It equals L_T only up to the cohort and boundary correction; no departures means W_T is undefined.

### 6.4.2 Handling work that straddles the window

A job spanning [−2,3) contributes 3 to an occupancy area starting at 0 but 5 to completed sojourns. A job arriving at 7 that is still present at a horizon of 10 contributes 3 to area but nothing to a completion-only cohort. A long-run proof takes the difference divided by T to zero under appropriate boundary control; the difference does not vanish for arbitrary growing backlogs.

### 6.4.3 Applying the result to pieces and classes

The identity applies to any consistently defined subpopulation. If admission rates of small and large jobs are 4/s and 1/s and their mean times are 0.1 s and 1 s, mean occupancies are 0.4 and 1. The lower-volume class can still dominate the number of jobs inside the system.

## 6.5 The corresponding time argument for recirculating customers

Each fixed-population token alternates between thinking and active service. Integrate those two occupancy processes, and add: together they have height N at each time. Treat cycles as the counted work unit even though the tokens themselves never permanently depart.

### 6.5.1 What to average over the cycle

Measure X as completed response-and-think cycles per unit time, R as mean observed active span per cycle, and Z as mean observed think span per cycle. When cycles progress in steady state, count rates at the two phase boundaries agree; at a short horizon counts can differ.

### 6.5.2 Why the cycle equation follows

Adding active and think person-time gives NT. Grouping the same time by completed cycles gives C_T times their mean duration plus the clipped partial-cycle correction. Divide by T and take limits with negligible normalized correction to conclude N=X(R+Z).

## 6.6 Using weighted occupancy or accumulated rewards

Replace height one per resident job by that job's current reward rate g. The average cumulative resident reward rate equals arrival throughput times mean reward integral per job under similar limit and boundary conditions. A job holding 2 MiB for its first second and 1 MiB for its second contributes 3 MiB·s; admitting an average of four such jobs per second gives 12 MiB average occupancy. A stricter assumption of fixed reward rates is unnecessary for area counting.

## 6.7 Checking a dashboard using the law

A pool records 300 admitted requests/s and mean in-system time 90 ms, predicting 27 resident requests on average. If its dashboard shows 12, investigate sampling, partitions, dropped work, and whether time includes remote dependencies omitted from occupancy. This is a measurement consistency check, not a proof that any particular queueing distribution fits.

## 6.8 Relating device flow to job flow

If each completed job visits device i an average Vᵢ times, stable throughput at that device is Xᵢ=VᵢX₀ for a consistent population. If a transaction commits at 40/s and averages 1.5 reads, the device sees 60 associated read visits/s. Provenance matters if a separate background flow also reads there.

## 6.9 Composing throughput, service, and utilization

On one worker Uᵢ=XᵢSᵢ=X₀VᵢSᵢ, with Sᵢ mean service time per visit and compatible measurement intervals. If V=3, S=2 ms and X₀=100/s, U=0.6. If the estimate exceeds one on a single worker, either measured rates cannot be sustained or the units or boundary differ. For multiserver pools distinguish summed busy capacity from normalized utilization.

## 6.10 Measuring demand per completed job

Demand Dᵢ=VᵢSᵢ is the mean service requirement at device i per job, not mean elapsed time at that device. Estimate Dᵢ=Uᵢ/X₀ for a single consistently measured device; for pooled workers use total busy capacity rather than fraction of aggregate capacity. If CPU demand is 8 ms and disk demand is 20 ms on separate single servers, disk gives the tighter throughput upper bound, 50 jobs/s.

## 6.11 Where operational accounting stops

Conservation equations can constrain means with few distributional assumptions. They do not by themselves predict queue delay quantiles, departures' variability, or individual fairness. Compare them with renewal-reward results, sample-path proofs, and workload-conditioned measurements when choosing another modeling layer.

## 6.12 Practice on operational equations


**Q:** Twelve interactive clients think for 4 s on average. Throughput is 2/s, and one server is busy 70% of elapsed time. What are mean active response and demand at that server? **A:** R=12/2−4=2 s; server demand is 0.70/2=0.35 s/job. The 1.65 s difference is not automatically queue wait at that server; active response can include other devices.
