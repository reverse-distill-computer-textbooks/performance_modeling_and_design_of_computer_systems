# 16. Reverse-Time Arguments and Queue Departures

An output stream can have simple statistics even when the mechanism producing it is state dependent. Time reversal tells you what is preserved and prevents the common mistake of assuming that every queue emits independent Poisson traffic.

## 16.1 Finite-chain modeling patterns

List the quantities needed for the next jump, fix the state space, then write each physically enabled transition. After solving πQ=0 and Σπ=1, weight a state-dependent event rate by π to compute throughput. Enablement rules matter as much as rates.

### 16.1.1 Modeling finite buffers

In a two-stage tandem with capacities B₁ and B₂, the pair (n₁,n₂) specifies occupancies but not the semantics of a full downstream buffer. With drop-on-transfer an attempted stage-1 completion from (n₁,B₂) goes to (n₁−1,B₂); with a simple blocking-before-service interpretation it is disabled until space opens. Blocking after service can require an extra state recording a completed job holding the upstream server. These different generators need not yield the same loss or throughput.

### 16.1.2 Closed batch system feeding two I/O servers

Let N batch jobs alternate between one CPU and an I/O pool with two workers. If i are at I/O, CPU → I/O jumps occur at μcpu for i<N; I/O → CPU at min(i,2)μio for i>0. With N=3 and both rates 1/s, the stationary weights for i=0,1,2,3 are 1,1,1/2,1/4. CPU throughput is 1−π₃=10/11 jobs/s, equal to the weighted total I/O completion rate. Unlike an open queue, i cannot grow beyond N.

## 16.2 Constructing the reversed process

For i≠j and πᵢ>0, the reversed rate q*ᵢⱼ=πⱼqⱼᵢ/πᵢ follows by conditioning a stationary transition on its destination. Choose diagonals so rows sum to zero. A reversible process is the special case Q*=Q. A directed three-node carousel with equal one-way rates has uniform π and a reversed carousel in the opposite direction. Time reversal is a tool for distributions of traces in stationarity, not a claim that a production server can undo a departure.

## 16.3 Poisson departures from a stable M/M/1

Burke’s theorem: in stationary M/M/1 with λ<μ, departures form a Poisson process of rate λ, and the queue state at time t is independent of the **departure history through t**. Reversing the stationary birth–death chain exchanges forward downward transitions with reverse births. Those births have the same constant rate λ in every state and can be driven by an external Poisson clock independent of the starting state. Translating this in time proves both statements. Do not instead assert that the current state is independent of **future** departures: knowing it is empty affects the next departure.

## 16.4 A direct interdeparture check

After departures, the post-departure stationary population has P(empty)=1−ρ: downward rates are μ at each nonempty state and the conditional geometric law shifted by one is the original law. If nonempty, the next interdeparture is Exp(μ); if empty, add an independent Exp(λ) to it. The Laplace transform is

μ/(μ+s) × [ρ+(1−ρ)λ/(λ+s)] = λ/(λ+s).

This recovers the exponential marginal. It does not prove that an entire sequence of such gaps is independent; the reverse-time argument is what settles the stronger Poisson claim.

## 16.5 Tandems of single servers

Under independent service and external Poisson input, a stationary first M/M/1 server emits a Poisson stream into its successor. With one visit per stage, λ=6 jobs/s and stage capacities 10/s and 8/s give total mean response 1/(10−6)+1/(8−6)=0.75 s. Use linearity to sum means; don't multiply the two marginal latency distributions to get a per-customer tail without establishing independence. Finite buffers, blocking, and shared service resources invalidate this simple tandem calculation.

## 16.6 Routing in acyclic networks

In a feed-forward network, compute traffic rates from source to sink: propagate λᵢpᵢⱼ from node i to its successors, and add exogenous traffic at each node. Independent per-customer route choices thin a Poisson output stream. In the classic Markovian acyclic setting you can reason by a topologically ordered cut: replace the selected node’s independent Poisson input streams by its independently marked Poisson output streams, leaving other streams crossing the cut alone. Be careful not to argue that all links everywhere are mutually independent; upstream and downstream counts along a route are related. Correlated route choices and shared controls break the cut argument.

## 16.7 Further study

Chapter 17 handles routing loops, for which a topological cut is unavailable. Chapters 18 and 22 show what changes when class or service discipline matters. Treat measured departures as empirical evidence, not as a proof that the arrival and service assumptions hold.

## 16.8 Practice and answers

**Q.** Why does a server that completes a job at most once per time unit not have a true Poisson output, even if its long-run throughput equals λ?

**A.** There is a hard lower bound on interdeparture gaps; a Poisson process has positive probability of arbitrarily short gaps. Matching a single rate does not establish an output-process model.

**Q.** Does an intermediate-stage input necessarily remain independent Poisson if a controller retries the same job whenever a full downstream buffer is observed?

**A.** No. Decisions depend on the state just observed and repeated jobs are correlated. Write a model that includes that policy rather than applying independent marking.
