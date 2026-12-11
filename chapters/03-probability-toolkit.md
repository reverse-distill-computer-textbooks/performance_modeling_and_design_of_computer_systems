# 3. Probability tools for workload models

Write the random experiment before choosing a distribution. A workload generator must preserve the dependencies that matter to the resource you are sizing, not just a histogram of task sizes.

## 3.1 Outcomes and events

A sample space lists all possible outcomes at your resolution; an event is a set of them. When measuring two requests for deadline success, the ordered outcomes can be {(S,S),(S,F),(F,S),(F,F)}. 'At least one fails' includes three outcomes but is not automatically three quarters: equal probability is an additional assumption.

## 3.2 Assigning chances consistently

Probability is nonnegative, assigns 1 to the whole space, and adds over disjoint events. For overlapping events A and B, subtract P(A∩B) when finding P(A∪B). If 6% of jobs retry I/O, 4% retry a lock, and 1% do both, 9% retry at least one.

## 3.3 Conditioning changes the denominator

P(A∣B) = P(A∩B)/P(B) if P(B)>0. Out of 1000 logs, 120 involve a cache miss; 24 both miss and time out. Timeout probability conditional on a miss is 24/120 = 0.20, not 24/1000. Conditioning on a post-treatment outcome does not by itself establish cause.

## 3.4 Separating genuine and conditional independence

Independence means P(A∩B)=P(A)P(B); conditional independence uses that factorization within a fixed observed setting. Suppose a shard is overloaded half the time, and two requests are independently slow with probabilities 0.8 in overload and 0.2 otherwise. Their joint slow probability is 0.34 but the product of their overall marginals is 0.25. A shared condition induces dependence across requests.

## 3.5 Averaging across cases

Partition the population into disjoint cases Bᵢ. Then P(A) = Σᵢ P(A∣Bᵢ)P(Bᵢ). If 95% of requests are warm with a 1% timeout rate and the other 5% time out 20% of the time, aggregate timeout rate is 1.95%. An unweighted mean of the two rates describes a different mix.

## 3.6 Updating a class probability from an observation

Bayes' rule reverses conditioning: P(B∣A)=P(A∣B)P(B)/P(A). In the warm/cold example, P(cold∣timeout)=0.01/0.0195≈0.513. More than half of timed-out requests are cold even though cold requests form only a twentieth of traffic.

## 3.7 Counted values versus measured quantities

A retry count takes integer values. An idealized service latency can vary continuously even if a clock reports rounded microseconds. A mixed law can have both, such as an exact zero queue wait for immediate service and a positive continuous wait otherwise. Treating this as purely continuous would lose the zero-wait probability.

## 3.8 Reading distribution functions

F(x)=P(X≤x) is defined for every real-valued variable, including mixed ones. Differences F(b)−F(a) give P(a<X≤b); endpoint conventions matter for atoms. A percentile qₚ can be defined as the smallest x with F(x)≥p; discrete percentiles can repeat and need not have exactly p probability below them.

### 3.8.1 Mass at a discrete outcome

The PMF p(k) measures probability exactly at k. For P(N=0,1,2)=(0.5,0.3,0.2), P(N≥1)=0.5 and E[N]=0.7. The PMF totals 1; the CDF is a cumulative sum with jumps.

### 3.8.2 Area under a continuous density

For a continuous uniform service time over [1,5] ms, f=0.25/ms in the support. P(2<X<4)=0.5, but P(X=3)=0. A narrow density can exceed 1 numerically when measured in chosen units; only integrated areas give probabilities.

## 3.9 Mean, variance, and observable spread

Write Var(X)=E[X²]−E[X]², first checking whether the moments exist. If service time is equally likely 1 or 5 ms, its mean is 3 ms, variance 4 ms², and standard deviation 2 ms. A constant 3 ms service matches its mean but has variance zero. They need not have interchangeable queue waits because residual service is sensitive to the second moment.

## 3.10 The joint distribution contains the dependence

A joint law yields marginal laws by summing or integrating over the other variable; the marginals alone cannot recover the joint. If CPU and memory demands are each 1 or 3 with equal probability and always match, their sum is 2 or 6; if always opposed, the sum is constant 4. Same marginal distributions, radically different aggregate burstiness.

## 3.11 Conditional expectation controls a subgroup

With a discrete class C, E[X∣C=c] averages X only within the selected class. For a class-dependent distribution, E[X∣C] itself is a random variable over class C. Do not replace E[f(X)∣C] by f(E[X∣C]) for a nonlinear f: averaging exponential penalties, for example, requires information about within-class variability.

## 3.12 Breaking hard expectations into easy subproblems

The tower identity E[X]=E[E[X∣C]] averages the per-class means using class weights; probability is the same calculation with indicators. If a diagnostic path takes 8 ms on 10% of executions and 2 ms otherwise, the predicted mean is 2.6 ms. This reasoning also supports decomposing by first event in a stochastic service process.

## 3.13 Adding expectations without independence

E[X+Y]=E[X]+E[Y] for integrable X,Y regardless of dependence. If three tasks have individual success probabilities 0.9, 0.7, 0.5, expected successes are 2.1 even under common failures. A variance calculation instead needs covariance terms: Var(X+Y)=Var(X)+Var(Y)+2 Cov(X,Y).

## 3.14 Normal models and when to be wary of them

A normal distribution is specified by mean μ and variance σ². Use the standardized value (x−μ)/σ to evaluate its CDF. With μ=20 and σ=4, x=28 is two standard deviations above the mean. A normal law assigns positive probability to negative service times; using it for an individual nonnegative, strongly skewed task may be incoherent.

### 3.14.1 Changing the origin or units

If X is normal, aX+b remains normal, with mean aμ+b and variance a²σ² for a≠0. Converting 20±4 ms to microseconds gives mean 20000 μs and standard deviation 4000 μs, not 16000 μs. Independent normal components can be added, with means and variances summed.

### 3.14.2 Gaussian limits for standardized sums

For i.i.d. Xi with finite positive variance σ², (ΣXi−nμ)/(σ√n) converges in distribution to a standard normal. This helps approximate total time for many independent bounded-duration microtasks; it does not imply a given task is normal, guarantee accuracy in a rare tail, or apply unchanged to infinite-variance or strongly dependent samples.

## 3.15 Totals with a random count

When N is independent of i.i.d. Xi, E[Σᵢ₌₁ᴺ Xi]=E[N]E[X] by conditioning on N; Var(sum)=E[N]Var(X)+Var(N)E[X]² with finite second moments. If N is 0 or 2 with equal probability and every task takes exactly 3 ms, mean total is 3 ms and variance 9 ms². Do not treat a data-dependent count as independent; stopping-time versions require their own hypotheses.

## 3.16 Practice on dependency and mixture


**Q:** Two kernel operations each have CPU mean 2 ms. If they always stall together, does their total still have mean 4 ms? **A:** Their summed CPU demands do, by linearity. Their variance changes and overall elapsed time if they overlap is not necessarily their sum.
