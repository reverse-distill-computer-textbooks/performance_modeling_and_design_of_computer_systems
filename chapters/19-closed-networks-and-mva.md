# 19. Closed Queueing Networks and Mean Value Analysis

Some workloads conserve a finite population: terminal users alternate between thinking and submitting work, and batch jobs revisit resources in a loop. These systems have **endogenous throughput**. The more users you add, the closer throughput approaches its bottleneck limit, but waiting eventually absorbs most of the added population.

## 19.1 Choosing a finite-population model

In an interactive workload, a client with a request in flight does not normally launch a statistically independent new request. Model its think time at a delay center Z and count N clients across delay and all service centers. Then N=X(Z+R) with X completed user cycles per second and R mean server-side response. In an open model demand λ is specified externally and can exceed capacity even over long intervals. In the closed model adding N increases contention rather than creating a literal unstable population.

## 19.2 Product weights with a fixed population

For a single class of exponential FCFS centers, let visit ratios Vᵢ solve the routing flow equations up to a common scale. Set service demand Dᵢ=Vᵢ/μᵢ per cycle. For population N, a state n has weight ∏ᵢDᵢⁿⁱ restricted to Σnᵢ=N. Divide by G(N), the sum over these states. With a delay center of mean demand Z, its factor for n₀ users is Zⁿ⁰/n₀! instead. Changing the common visit normalization multiplies every state's weight by the same factor; occupancies are unchanged. Normalization over a fixed sum **couples** center populations even though the weight has separable factors.

### 19.2.1 A local-balance derivation

For single-server centers, compare a state n with nⱼ>0 to the predecessor n+eᵢ−eⱼ of an i→j transition. The product ratio contributes Dᵢ/Dⱼ. Summing incoming flux grouped by j yields π(n)Σᵢ μᵢpᵢⱼDᵢ/Dⱼ=π(n)Vⱼ/Dⱼ=π(n)μⱼ, matching the j service flux. This is a balance over the group, not a required equality on each edge. The delay center is handled with its n-dependent service capacity, which is exactly why its factor has a factorial. The population cap makes the state sum finite; irreducible service routing gives a unique stationary distribution.

### 19.2.2 Worked occupancy from fixed-sum weights

Two single-server centers visited alternately have mean services 2 and 1 time units. With two jobs, states with n₁=0,1,2 have weights 1,2,4, so π=(1,2,4)/7. The first station is busy 6/7 of the time, giving throughput (6/7)/2=3/7 per unit time. The second is busy 3/7 and has unit service rate, so its throughput is also 3/7. It's a useful independent check that both stations complete the same number of visits per user cycle in the long run.

## 19.3 Mean value analysis without enumerating states

For one customer class, FCFS single-server centers with common exponential service for that class, and an optional infinite-server think center, recursively compute mean counts for k=1,…,N. The outputs we need are mean response and throughput, not the full joint occupancy. The [closed-network lab](../start.md#closed-network-lab) compares the recurrence with fixed-sum enumeration.

### 19.3.1 Removing the tagged arrival

The arrival theorem says a job arriving to a center sees other jobs distributed as the corresponding closed network with one customer removed, under the product-form assumptions. Unlike PASTA, the one-customer subtraction is essential: the tagged customer cannot be one of the other customers at the destination. This is a stationary visit-epoch result, not a claim about an arbitrary deterministic workload or transient simulation.

### 19.3.2 Recurrence for residence, throughput and occupancy

Initialize Lᵢ(0)=0. At population k, the residence time **per cycle contributed by center i** is Rᵢ(k)=Dᵢ[1+Lᵢ(k−1)]; the expected residual of the job in service is its full exponential mean. For the delay center it is Z with no queueing. Compute X(k)=k/[Z+ΣᵢRᵢ(k)] and Lᵢ(k)=X(k)Rᵢ(k); the mean delay-center population is X(k)Z. All updates to Rᵢ must use k−1 occupancies. Use visit ratios consistently: Dᵢ already includes all mean visits in a cycle. This basic recurrence is not a drop-in for limited parallelism or class-dependent FCFS demand.

### 19.3.3 Worked interactive sizing case

For D₁=2, D₂=1 and Z=3 time units, at k=1: R₁=2, R₂=1, X=1/6 and (L₁,L₂)=(1/3,1/6). At k=2: R₁=8/3, R₂=7/6 and X=12/41. Counts at the two servers are 32/41 and 14/41; the think center holds 36/41 on average. They sum to two. The bottleneck bound X≤1/2 comes from the first center; increasing population cannot beat it without reducing its demand.

## 19.4 Further study

Use Chapter 7 to interpret asymptotic bounds and think-time changes. Consult Chapter 22 before generalizing to other local disciplines; not every service model allows the same residence formula. Compare occupancy enumeration for a tiny network before trusting code that only implements recursion.

## 19.5 Practice and answers

**Q.** Thirty users with mean think time 4 s achieve throughput six cycles/s. What server-side response is implied?

**A.** R=N/X−Z=30/6−4=1 s. This is an operational mean identity for the specified boundary and does not reveal the latency distribution.

**Q.** Why can a larger population produce almost no extra throughput yet much longer response?

**A.** The bottleneck’s busy fraction is already near one; after it saturates, N=X(Z+R) forces most growth into R. Add capacity at the bottleneck or reduce visits/demand there, rather than adding clients.
