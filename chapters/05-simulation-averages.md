# 5. What simulation averages actually converge to

A simulated trajectory is one realization. Decide whether the measurement averages time, replicas, or arriving customers; those estimators need not answer the same question.

## 5.1 Three notions of convergence

Almost-sure convergence means convergence along trajectories outside a null set. Convergence in probability means P(|Xₙ−X|>ε) tends to zero for each ε>0; convergence in distribution compares CDFs at continuity points of the limiting law. Almost sure implies in probability implies in distribution, not generally their converses. A central limit theorem concerns distributional convergence of a scaled error, not exact eventual agreement.

## 5.2 Laws of large numbers and their hypotheses

For i.i.d. integrable samples, the sample mean converges almost surely to the mean (strong law); it also converges in probability (weak law). When variance is finite, Chebyshev bounds the probability of an error above ε by σ²/(nε²). Correlated queue observations cannot use that i.i.d. bound without replacing the variance calculation.

## 5.3 Different ways to average a state

Let Q(t) be the number of jobs present. A time average uses the area under Q(t) divided by elapsed time. An ensemble average at t fixes t and averages Q(t) over repeated simulations. Starting every replica empty makes its early ensemble mean small; extending a single trajectory can largely remove this initialization effect.

### 5.3.1 Why the choice affects what you see

A service alternates a 9 ms idle interval and a 1 ms busy interval. Averaging over its two transition types gives an apparent busy fraction 1/2; choosing a uniform time gives 1/10. Collecting state only when it changes implicitly weights short and long dwell times equally.

### 5.3.2 State an estimator before coding it

For change times tₖ and states qₖ over [tₖ,tₖ₊₁), compute Σ qₖ(tₖ₊₁−tₖ)/T, clipping to the observation window. In 10 s, 2 jobs for 1 s followed by 6 jobs for 9 s gives 5.6 jobs at an arbitrary time, not the raw snapshot mean 4.

### 5.3.3 Interpreting the limit as experienced occupancy

For indicator state Q≥k, the time average is the fraction of elapsed time the threshold is exceeded. For the value Q, it is average occupancy, not the distribution of a job's response. Unlike a uniformly timed observer, a job using a state-dependent retry policy may mostly see crowded states.

### 5.3.4 When the two averages agree

Under a stationary ergodic law and integrable observable, the long-run time average equals the expectation under the stationary ensemble. A system with two absorbing modes selected at startup is a counterexample without ergodicity: each run sees one mode forever, while replicas average their initial mix.

### 5.3.5 Measuring with event-driven simulation

For each transition, add (now−previous) times the old state before modifying it. Clip the first and last intervals after warm-up and at the horizon. Estimate uncertainty using independent replications or carefully chosen batch means; treating thousands of correlated waiting times as independent yields misleadingly narrow intervals.

### 5.3.6 Per-job time versus time-average occupancy

Record dᵢ−aᵢ for each completed job to estimate response. This is a customer average; the area under Q(t) measures occupancy and can be cross-checked against response and throughput under Little's law. Ending measurement with unfinished long jobs can bias completion-only mean response downward, especially on short observation windows.

## 5.4 Where to go next for simulation evidence

Study regenerative cycles when the model regularly returns to a reset state. Otherwise use diagnostics for mixing, multiple starting configurations, and sensitivity to observation length. Do not delete a single fixed warm-up and assume all designs have then converged.

## 5.5 Practice with a state trace


**Q:** Occupancy equals 0 on [0,4), 3 on [4,5), and 1 on [5,8). What does a uniformly timed observer see on average? **A:** (0×4+3×1+1×3)/8=0.75 jobs. Averaging the three state values would give 4/3 instead.
