# 10. Random surfers, shared slots, and generating functions

These three model families connect chain algebra to observable quantities: rank mass, the fraction of slots with a delivery, and queue-length tails. They also expose what goes wrong when the chosen state omits relevant information.

## 10.1 Ranking with a stationary flow

A directed graph is converted into a chain by supplying outgoing probabilities. Its stationary vector represents the long-run mass of a specified random surfer, not an intrinsic measure of quality. Select it when the links are meaningful and treat abnormal graph structure or biased inputs as measurement problems.

### 10.1.1 The surfer transition matrix

If page i has dᵢ outgoing edges, assign Pᵢⱼ = 1/dᵢ on each distinct outgoing neighbor j. With A→{B,C}, B→C, and C→A, balance gives πB = πA/2 and πA = πC. Normalization gives (0.4,0.2,0.4), not a score proportional to the number of outgoing edges.

### 10.1.2 Sinks and trapped flow

A page with no outgoing neighbors gives a zero row and therefore no outgoing probability distribution. A closed strongly connected component traps all mass that reaches it, even if there is no dead-end page. The two issues are related but require separately defining all rows and making cross-component movement possible.

### 10.1.3 A reset distribution

Replace dangling rows by a probability row v, then use P′ = αP + (1−α)𝟙v for 0 < α < 1. With v positive on every state, every transition is positive, so a unique stationary vector exists and iterates converge. The reset also gives a personalized experiment if v is chosen to represent an audience; it changes the model, not just the numerical method.

### 10.1.4 What makes ranking usable?

Compare old and new rankings on an independently judged query set before crediting a graph model with better results. Report sensitivity to α, v, and disconnected or newly added subgraphs. A rank vector that is numerically converged can still be wrong for an application when query intent is absent from the score.

### 10.1.5 Iterate without making teleportation dense

Store only real edges and the dangling-node mask. Form the sparse multiplication on non-dangling rows and distribute the missing dangling mass plus reset mass according to v. Check nonnegativity, Σπᵢ ≈ 1, and the residual in ℓ¹; contraction by at most α yields ‖π − π̂‖₁ ≤ ‖π̂P′ − π̂‖₁/(1−α).

## 10.2 Contention as a probability model

Use a slotted random-access model to estimate an ideal shared channel analytically. The model assumes independent attempt choices, synchronized slots, and exactly one delivery if exactly one attempt occurs. It does not describe a physical deployment or how to disrupt one.

### 10.2.1 One-success probability

For independent Bernoulli attempts with probability q at each of b backlogged abstract clients, Pr(success) = bq(1−q)ᵇ⁻¹. In a Poisson count approximation with mean G attempts per slot, this becomes Ge⁻ᴳ. The approximation is validated by taking b→∞ with q=G/b; it is not exact for small b.

### 10.2.2 Backlog transitions at a slot boundary

For a simplified finite-source model let Bₙ=b at slot start; only backlogged clients attempt during the slot, with success indicator S, and among the M−b start-of-slot idle clients each requests independently with probability a at the slot end. Then Bₙ₊₁=b−S+A, with A ∼ Binomial(M−b,a), independent of S conditional on b. If arrivals can attempt immediately, this kernel no longer applies.

### 10.2.3 Drift and utilization

The one-step conditional drift is (M−b)a−bq(1−q)ᵇ⁻¹ in this model. Low success at high b can create long residence in a poorly performing region even though a finite irreducible chain has an invariant law. Plot drift, but validate performance against the full stationary backlog distribution, especially when different regions have different exit times.

### 10.2.4 A model-based comparison of access rules

Compare the stationary delivery fraction Σᵦπᵦbq(1−q)ᵇ⁻¹ for two abstract retry rules and also inspect latency by load regime. The slot-level maximum alone is not a meaningful end-to-end optimum because the rule changes π. As a safe design exercise, compare random access in the mathematical model with a teaching model of reservations; account for control-slot overhead explicitly.

## 10.3 Transforming infinitely many balance equations

When states are nonnegative counts, weighting by zⁿ converts shifts in a recurrence into factors of z. This is especially useful when a step admits a batch with a known probability-generating function. Check the boundary terms separately rather than pretending n=0 follows an interior equation.

### 10.3.1 A transform of a count distribution

Define G(z)=E[zᴺ]=Σₙπₙzⁿ; G(1)=1 and, when finite, G′(1)=E[N]. For independent counts the PGF of their sum is the product. A pole outside the unit disk may reveal tail decay, but interpreting singularities requires knowing which numerator factors cancel.

### 10.3.2 Solving a simple batch balance

For N′=(N−1)⁺+A with independent arrivals A having PGF F, stationarity gives G(z)=F(z)[π₀+(G(z)−π₀)/z], hence G(z)=π₀F(z)(z−1)/(z−F(z)). As z→1, G(1)=1 implies π₀=1−E[A] in the stable case. With A equal to 0 or 2 with probabilities 0.7 and 0.3, π₀=0.4. The model allows idle time before an arrival within the same tick; a different event order changes the boundary term.

## 10.4 Choose what to reuse

Use sparse iteration for large finite graphs, direct finite balance for small state families, and generating functions when shift structure dominates. Compare answers to the observable you actually need: rank, successful-slot rate, empty probability, or tail.

## 10.5 Independent practice

In a one-server batch queue let A always equal 1. Is the formula's cancellation proof a stability argument? No. N′=(N−1)⁺+1 fixes every state n≥1, so there is not a unique stationary law. The critical load removes the derivative signal, and degeneracy also breaks irreducibility.

**Exam Q&A**

**Q:** Why does 1/e in the Poisson attempt approximation not automatically equal realized long-run throughput? **A:** It is the best conditional success probability at a fixed attempt mean, whereas backlog and attempts fluctuate with the state and the model may include overhead.
