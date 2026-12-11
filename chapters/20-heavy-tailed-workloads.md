# 20. How heavy tails change systems decisions

A scheduler that sees only a mean is blind to how many jobs are cheap to move and how much work sits in the rare giant jobs. This chapter separates a workload observation, a statistical model, and the engineering decision that follows.

## 20.1 Why a running job might move

Migration avoids starting a whole second copy on an idle host, but moving working state costs time. Compare saved queueing delay or avoided future overload against transfer, warm-up, and interference costs. A running job that has lasted a long time need not be almost done: if X has an unbounded Pareto tail with index α > 1 and age a at or above its minimum, E[X−a | X>a] = a/(α−1). At α = 1.5, a process already running 8 minutes has 16 minutes of mean remaining work under the model. That is a prediction conditional on survival, not a claim that a given process grows as it runs.

## 20.2 Measuring process lifetimes

Record both start and end when modeling durations; clarify whether elapsed life or CPU service is relevant to the decision. Sampling active jobs at noon instead of tracking new starts favors long lifetimes. Logs stopped at midnight give right-censored observations, not exact durations. Plot survivor estimates on log–log axes, compare with alternatives such as a lognormal, and check whether the apparent power-law range persists in separate time windows.

## 20.3 Pareto tail and moment thresholds

For minimum xₘ and exponent α > 0, P(X>x) = (xₘ/x)ᵅ for x ≥ xₘ and f(x) = α xₘᵅ x⁻⁽ᵅ⁺¹⁾. Integrating xʳf(x) gives E[Xʳ] = αxₘʳ/(α−r) for r<α; the moment diverges otherwise. Thus α=1.5 allows a finite mean of 3xₘ but no finite variance. The q quantile is xₘ(1−q)⁻¹/ᵅ: at xₘ=1 and α=2.5, the 99th percentile is about 6.31 even though the mean is about 1.67.

## 20.4 A finite upper bound changes moments

Condition a Pareto draw on a≤X≤b, with a the original minimum. The density is αaᵅ x⁻⁽ᵅ⁺¹⁾/[1−(a/b)ᵅ] on [a,b]. All moments now exist; for r≠α the integral of xʳ⁻ᵅ⁻¹ is (bʳ⁻ᵅ−aʳ⁻ᵅ)/(r−α), and at r=α it is ln(b/a). Truncation by conditioning is not a hard timeout that maps all oversized samples to b: the latter puts a probability atom at b. Use the mechanism your data collection or system actually implements.

## 20.5 Heavy compared with an exponential

A Pareto tail decays as a power, and E[exp(tX)] is infinite for any t>0. Finite moments do not by themselves imply an exponential tail: a lognormal has all positive polynomial moments but no finite positive exponential moment. A bounded distribution can resemble a heavy tail over a meaningful range, yet is not mathematically heavy-tailed in the unbounded asymptotic sense. Report fitted range and uncertainty, especially before projecting a rare percentile past observed data.

## 20.6 When moving an active process pays

If a worker must drain a host, comparing age-conditioned remaining work to cold restart and migration costs can change its action. For example, 30 MB of state moved at 60 MB/s plus 0.2 s of warm-up costs at least 0.7 s before contention; shifting it is plausible if it saves several seconds of delay, not if it avoids only 0.3 s. Include pinning, destination load, and migration budget; test the policy against actual traces and against errors in age-conditioned estimates.

## 20.7 Look for tails, not universal laws

File sizes, request work, object popularity, and session lengths can exhibit skew, but they are different random variables. Chunk caps, workloads split by size class, and client cancellations can change the trend. Check which tail matters: a small fraction of CPU-hungry jobs can dominate utilization, while a different subset may determine the slowest user-facing responses.

## 20.8 Practice: contrast a tail with an observed maximum

Take a Pareto model with xₘ=1 and α=2. Find the probability of X>10 and mean remaining life at age 10. Then ask whether imposing a maximum size of 10 preserves either result. **Answer:** P(X>10)=0.01, while E[X−10 | X>10]=10. Under a size cap the first is zero and that conditional mean is undefined, since its event has probability zero.

**Check your understanding.** Why does a heavy-tailed distribution make the mean a poor stand-in for a typical job? Because rare large outcomes can dominate work and drag up the average without making a randomly chosen job large.
