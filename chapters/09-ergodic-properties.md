# 9. Ergodicity, returns, and long-run averages

Three questions sound alike but are not equivalent: does there exist a stationary law, does the state law converge to it, and does a single sufficiently long trajectory have stable averages?

## 9.1 Which convergence question are you asking?

For capacity the time fraction at full load may matter; for a 9 a.m. snapshot on day n, the distribution at a particular step matters. If clocks impose cycles, the first can be stable while the second oscillates. State the observable and sampling process first.

## 9.2 Finite chains as a starting point

A finite irreducible chain has a unique invariant law with every coordinate positive and finite mean returns. Periodicity still affects fixed-step convergence. For reducible chains, analyze each closed communicating class separately and compute probabilities of entering them.

### 9.2.1 A limiting state law

In a finite aperiodic irreducible chain, some common power has positive entries; probabilistic smoothing then repeatedly diminishes differences between initial distributions. This is not a license to discard burn-in blindly: a chain with rare inter-cluster moves can converge very slowly.

### 9.2.2 Mean return time

For recurrent state i with finite mean return, πᵢ = 1/Eᵢ[Tᵢ⁺], where Tᵢ⁺ counts at least one step (a self-loop is a one-step return). If the measured mean return to “ready” is 5 steps, “ready” accounts for 20% of steps in equilibrium.

### 9.2.3 Averages along one run

For an integrable reward g, a long-run average of g(Xₙ) approaches Σπᵢg(i) in the irreducible positive recurrent setting. Correlated observations need not obey standard errors calculated under independence. Use full regenerative cycles or check effective sample size.

## 9.3 The infinite-state distinction

An unbounded chain may escape, return with infinite mean delay, or return with finite mean delay. A 30-minute run alone can confuse slow escape with null recurrence; use structural arguments such as a drift condition, hitting probabilities, or exact return analysis.

### 9.3.1 Will the chain ever come back?

State i is recurrent when Prᵢ(Tᵢ⁺ < ∞) = 1, transient otherwise. The expected number of visits starting at i is ΣₙPrᵢ(Xₙ=i); by the strong Markov property it is infinite exactly in the recurrent case. Distinguish this count from the time between visits.

### 9.3.2 A nearest-neighbor walk

On all integers, a symmetric nearest-neighbor walk returns to 0 with probability one; Pr(X₂ₙ = 0) = (2n choose n) / 4ⁿ scales as 1/√(πn), whose sum diverges. For unequal left/right rates this return probability decays geometrically up to the same polynomial factor, making the walk transient.

### 9.3.3 Finite or infinite mean recurrence

The symmetric integer walk has no normalized invariant law: its stationary nonnegative weights would be constant on the whole line. It is null recurrent. A reflected walk biased toward its boundary instead has a geometric stationary law and finite mean return times.

## 9.4 Core ergodic conclusions

In an irreducible positive recurrent chain, empirical averages of integrable functions converge almost surely to their stationary expectations; periodicity does not invalidate this. For convergence of Pⁿᵢⱼ to πⱼ, require aperiodicity as well. Assuming “ergodic” without saying which result is needed invites periodic counterexamples.

## 9.5 Measure cycles, not convenient cutoffs

Starting from a reference state, divide the trace into successive return cycles. The average reward is total cycle reward divided by total cycle length, which converges to the ratio of means when finite. Do not take an ordinary mean of per-cycle reward rates: the average should weight longer cycles by their length.

## 9.6 Occupancy viewed as a rate

A stationary state mass πᵢ is the rate of visits per step, including successive self-loop visits. For transitions i→j, that rate is πᵢPᵢⱼ. A state with mass 0.25 and a 0.1 escape probability yields 0.025 escapes per step, not 0.25.

## 9.7 Detailed balance as a shortcut

If positive weights π satisfy πᵢPᵢⱼ = πⱼPⱼᵢ for all pairs, then their normalized vector is stationary and the equilibrium process is time reversible. Stationarity alone does not guarantee pairwise equality: a directed cycle has constant occupancy but visible net circulation.

## 9.8 Two obstructions to the simplest theorem

Check a chain's support graph before interpreting repeated updates as convergence. Periodicity couples step phase to state; reducibility couples long-run behavior to the starting point or the eventually reached class.

### 9.8.1 Even and odd phases

The period of state i is the gcd of lengths of paths returning to i with positive probability. A directed cycle of length 3 has period 3. In a numerical periodic example the Cesàro mean (the average of the time-indexed laws) can converge even when the individual laws do not.

### 9.8.2 Multiple communication classes

Suppose a transient start jumps to an always-healthy class with probability 0.8 and an always-degraded class with probability 0.2. The ensemble at long times has degradation probability 0.2; one run spends either all or none of its eventual time degraded. This mixture is not a substitute for per-path reliability.

## 9.9 A checklist before using a steady result

Identify closed classes; check accessibility, return behavior and integrability; then check periodicity if the output is a fixed-time probability. For data, record the exact sampling rule and test more than one initial condition.

## 9.10 Why a return-cycle proof works

Start at state i. By the strong Markov property, consecutive whole cycles after returns to i are independently distributed with the same law. Applying the strong law separately to cycle reward and cycle length and dividing produces the long-run ratio. Finite expected lengths and integrable rewards control the unfinished final cycle; the argument does not require observations within a cycle to be independent.

## 9.11 Independent practice

Construct the deterministic cycle A→B→C→A. For g(A)=4, g(B)=1, g(C)=1 the long-run average is exactly 2 for any initial state, even though Pr(Xₙ=A) need not converge. Add a probability 1/2 of staying at each state and predict which conclusions change.

**Exam Q&A**

**Q:** Can a chain visit every state infinitely often but have limiting time fraction 0 in each fixed state? **A:** Yes. The symmetric integer walk is null recurrent, with infinite mean return delay and zero long-run fraction at each fixed location.
