# 11. Exponential clocks and Poisson counts

The exponential distribution describes a waiting time, while the Poisson distribution describes a count. A Poisson process links them; do not infer that process just from seeing a Poisson-like histogram in one fixed window.

## 11.1 From a constant hazard to a waiting time

If the instantaneous completion hazard is a constant λ>0, survival solves S′(t)=−λS(t) with S(0)=1, giving S(t)=exp(−λt), density λ exp(−λt), mean 1/λ, variance 1/λ². A 4/s clock has mean waiting 250 ms, not a promise to complete exactly every 250 ms.

## 11.2 Why an exponential clock forgets age

Pr(T>s+t given T>s)=Pr(T>t). If timeouts were deterministic rather than exponential, a 990 ms old request with a 1 s timeout would have only 10 ms left. Constant hazard makes it possible to retain only what phase or state a job occupies, not how long it has occupied that phase.

## 11.3 Fine discrete ticks approximate continuous clocks

With independent tick success probability λδ for λδ≤1, no success during roughly t/δ ticks has probability (1−λδ)ᵗ⁄ᵟ → exp(−λt) as δ→0. Alternatively, choosing 1−exp(−λδ) matches exponential survival at tick boundaries exactly; simultaneous clocks can still tie in a tick model.

## 11.4 Competing independent clocks

If Tᵢ has rate λᵢ, minimum T has rate Σλᵢ. Winner i occurs with probability λᵢ/Σλⱼ independently of the winning time (joint density λᵢ exp(−tΣλⱼ)). With independent repair and failure rates 2 and 6 per hour, the next event has mean wait 7.5 minutes, and repair wins with probability 1/4. The maximum of those clocks is not exponential.

## 11.5 The counting process

A homogeneous Poisson process starts at zero, has stationary independent increments, and counts N(t) ∼ Poisson(λt). Its interarrival times are independent Exp(λ). With λ=3/s, a 2 s count has mean and variance 6 and zero-event probability exp(−6). Avoid assuming stationarity in a system with pronounced day/night traffic; use a time-dependent intensity when increments can still be modeled as independent.

## 11.6 Superposing separate arrival streams

Adding independent homogeneous Poisson streams yields a Poisson stream with total rate. A packet duplicated to a second monitor is not an independent stream: adding its duplicate makes counts even over each window, a direct contradiction with nonzero Poisson probabilities for odd counts.

## 11.7 Independent markings split a stream

Assign each Poisson arrival independently to one of m outputs with probabilities pᵢ. The output streams are independent Poisson with rates λpᵢ, as can be checked by factoring the joint PGF of counts over a window. If you condition on the common total, the category counts become dependent; if routing uses queue length rather than independent marks, the theorem does not apply.

## 11.8 What arrival epochs look like given a count

Conditional on N(t)=n, the arrival epochs in [0,t] have the law of sorted independent Uniform(0,t) samples. For two arrivals in a 10-second interval, the probability both are in the first half is 1/4. Unconditional spacings are independent exponential; spacings conditional on the number by t are dependent because their total including the terminal gap is fixed.

## 11.9 Independent practice

A Poisson service receives 24 jobs per minute. Independent 25% marking sends 6/minute to class A and 18/minute elsewhere. Show that no A arrivals in 30 s has probability exp(−3); then compute the probability of no A arrivals given exactly 12 total in 30 s, (3/4)¹². Explain why these need not match.

**Exam Q&A**

**Q:** Can a Poisson process have independent increments but time-varying rate? **A:** Yes. A nonhomogeneous Poisson process can have independent increments with mean ∫λ(u)du over each interval, but it lacks stationary increments unless the intensity is constant almost everywhere.
