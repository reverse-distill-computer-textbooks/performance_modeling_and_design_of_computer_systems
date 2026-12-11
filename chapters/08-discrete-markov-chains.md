# 8. Markov chains at discrete steps

A state description is sufficient when it retains the information that changes the law of the next step. A concise, wrong state model can be worse than a larger, valid one.

## 8.1 Step index or wall time?

Use a DTMC when one observation step is a tick, a decision, or an event index. An event-indexed chain is usually not time sampled: a queue that remains idle 99 seconds between short bursts can look busy at most event instants. Keep timing separate or use chapter 12 if physical time is the question.

## 8.2 The Markov assumption

With row convention, Pᵢⱼ = Pr(Xₙ₊₁ = j given Xₙ = i), Pᵢⱼ ≥ 0, and row sums are 1. Time homogeneity means the same rule after each step. If the next event depends on a cooldown that began several steps back, include remaining cooldown; the Markov property is a claim about the model state, not about whether real systems remember their past.

## 8.3 Building finite examples

Define the observation boundary, label all reachable states, and list mutually exclusive next-step events. Include stays; they often account for most of the probability. Classifying outcomes before entering numbers is less error prone than guessing a transition matrix.

### 8.3.1 A compact repair model

Observe just after simultaneous end-of-tick updates. If i of three modules are down, independently each working module fails with probability p; when i > 0 the technician finishes one repair with probability r. The next state is i + F − B with F ∼ Binomial(3 − i,p) and B ∼ Bernoulli(r 𝟙{i>0}). If repairs are instead chosen after new failures, this is a different transition kernel.

### 8.3.2 A location-dependent inventory

Let i count spare chargers at the departure site and let K be the total. If a charger travels with probability p when i > 0, the next departure site's inventory is K − i + 1; otherwise it is K − i. Alternating sites with equal rules needs no site label; asymmetric probabilities require location in the state.

### 8.3.3 States of a program

A parser in Retry advances to Done with probability 0.6, stays in Retry with 0.3, and fails with 0.1; mark both outcomes absorbing. Eventual success from Retry is x = 0.6 + 0.3x = 6/7. If malformed-input retries decay in success probability, the model instead needs retry count or another predictive feature.

## 8.4 Several steps by composition

For a row distribution α, the law at time n is αPⁿ. Matrix multiplication sums intermediate paths: (P²)ᵢⱼ = ΣₖPᵢₖPₖⱼ. A chain with jump probability a from A to B and b from B to A has two-step A→B probability (1 − a)a + a(1 − b). Use vector updates for one initial distribution and short horizons; use sparse representations when the full powers densify.

## 8.5 A probability vector unchanged by a step

Solve πP = π with positive mass constrained by πᵢ ≥ 0 and Σπᵢ = 1. One balance equation is redundant in a finite chain. With a = 0.1 and b = 0.3 in the two-state example, the stationary mass on B is a/(a+b) = 0.25. Residuals and normalization are useful independent checks on numerical solves.

## 8.6 When the state distribution converges

For a finite irreducible and aperiodic chain, αPⁿ converges to the unique π for every α. A two-state deterministic alternator still has π = (1/2,1/2), but starting at A the distribution oscillates. It is enough for some state of an irreducible chain to have a self-loop to rule out nontrivial periodicity.

## 8.7 Rewards computed from equilibrium

After solving π, compute the steady per-step cost Σπᵢcᵢ. For costs that depend on transitions use ΣᵢⱼπᵢPᵢⱼcᵢⱼ. Reuse π only while the underlying transition law remains fixed; changing the maintenance policy changes the chain.

### 8.7.1 Downtime versus repair expense

For one module with p = 0.02 and r = 0.5, πdown = 1/26. Cost 40 per down sampled tick plus cost 3 per successful repair gives 40/26 + 3(0.5)/26 ≈ 1.5962 per tick. Counting cost 3 for every down tick would model a different billing rule.

### 8.7.2 A stockout calculation

For one traveling charger, i = 0 always leads to i = 1; from i = 1 the charger travels with probability p, preserving i = 1. Therefore π₀ = (1−p)/(2−p). If a missing charger matters only on independent demand with probability p, the unmet probability per step is pπ₀, not π₀.

## 8.8 A countably infinite queue

An unbounded queue can be represented by states 0,1,… ; a finite numerical truncation with a forced cap changes behavior. Check whether the answer is insensitive to the boundary or solve the full recurrence, especially near saturation where the tail decays slowly.

## 8.9 Conditions in the infinite setting

Irreducibility alone does not give an invariant probability on a countable space. Positive recurrence gives a unique stationary probability; aperiodicity is additionally needed for pointwise convergence from a fixed start. A formal nonnegative solution of πP = π is not a probability unless its total mass is finite and nonzero.

## 8.10 Solve by adjacent flow

For a reflected walk with upward p > 0, downward q > 0, and the other probability assigned to stays, stationarity implies πₙp = πₙ₊₁q. Thus πₙ = (1−ρ)ρⁿ for ρ = p/q < 1; for ρ ≥ 1 geometric weights cannot be normalized. An artificially capped version always normalizes, so a finite solve is not a stability proof.

## 8.11 Independent practice

For p = 0.2 and q = 0.4 the reflected walk is empty half the time and πₙ = 2⁻ⁿ⁻¹. The tail above 5 jobs is 1/64. Check flow across the cut {0,…,5} and match the upward boundary probability π₅p to π₆q.

**Exam Q&A**

**Q:** Is an observed 50/50 time share enough to assert that the law at the n-th step converges to (1/2,1/2)? **A:** No. A deterministic alternating chain has exactly that time share but no such one-time limit from a fixed start.
