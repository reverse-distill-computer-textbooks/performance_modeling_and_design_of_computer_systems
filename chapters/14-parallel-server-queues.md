# 14. Pooled Servers With and Without Waiting

When incoming requests can share a pool, the important design choice is whether an arrival that finds every server busy waits or is rejected. Both systems have simple population dynamics but different normalizations and different costs.

## 14.1 Reversing a continuous-time chain

For a stationary CTMC, detailed balance means πᵢqᵢⱼ=πⱼqⱼᵢ for every state pair. It says that edge traffic, not just total flow into a state, is balanced. This is sufficient for stationarity and characterizes time reversibility for a stationary chain. A nearest-neighbor birth–death chain admits the convenient weights πₙ₊₁/πₙ=bₙ/dₙ₊₁, subject to normalization. A directed cycle can have a stationary distribution without satisfying detailed balance; do not apply this recurrence to a generic network graph.

## 14.2 Erlang loss model

M/M/k/k has k identical exponential servers, capacity k and no waiting. For n<k births have rate λ, and for 1≤n≤k deaths have rate nμ. With a=λ/μ offered Erlangs, πₙ is proportional to aⁿ/n!. Erlang B is πₖ, and is the loss probability of Poisson **attempts** by PASTA. Goodput is λ(1−B); busy servers average a(1−B). The finite system stays stationary even when a>k, but then loss may be unacceptable. For large k use B₀=1, Bⱼ=aBⱼ₋₁/(j+aBⱼ₋₁) instead of calculating factorials.

A three-slot decoder pool facing a=2 has B=4/19≈21.1%; at λ=2/s it admits about 1.58 jobs/s. This is a drop baseline, not a model for callers that immediately retry and distort the offered traffic.

## 14.3 Erlang delay model

M/M/k has an unlimited waiting room. At n≥k, aggregate service saturates at kμ. Set ρ=a/k and require ρ<1. Below k use weights aⁿ/n!; from k onward use (aᵏ/k!)ρⁿ⁻ᵏ. Erlang C is the chance an arrival waits: normalize the tail weight (aᵏ/k!)/(1−ρ) by its sum with the weights below k. Mean queueing wait is C/(kμ−λ), and mean response adds 1/μ. For standard FCFS the positive waiting tail is P(Wq>t)=C exp[−(kμ−λ)t]. These are delay metrics; C is not the probability of dropping.

At a=2, k=3, μ=1/s, normalizing gives C=4/9 and E[Wq]=4/9 s. Service still averages one second. Moving from the loss model to this queue prevents deliberate rejection but changes the offered user experience from blocking to potentially large waits.

## 14.4 Comparing three uses of a server budget

Compare (1) k individually queued unit-rate workers with random uniform routing, (2) k such workers drawing from one queue, and (3) one hypothetical k-times-faster worker. In the first design each M/M/1 queue receives λ/k and can be idle while another has a backlog; the second recovers stranded capacity. The third also **shortens individual service time** if a task genuinely scales with the worker, so it is not equivalent to pooling. With three unit-rate servers, λ=2/s, the corresponding response means in that idealization are 3 s, 13/9 s, and 1 s. A faster single worker can be impossible for nonparallelizable requests or may sacrifice fault isolation; check whether the claimed speedup is real before comparing.

## 14.5 Further study

Use Chapter 15 when you need to select k instead of analyze a fixed k. Read Chapter 16 for how the single-server departure process enables network reasoning. For production pools, separately test routing imbalance, breakdowns, admission policy, and service distributions.

## 14.6 Practice and answers

**Q.** What happens if a=3 and k=3?

**A.** The loss model is finite and still computable, with nonzero blocking. The unlimited waiting model has no stationary population distribution; the constant tail weights do not sum.

**Q.** Why does one common queue not increase the speed of a CPU-bound request after it has started?

**A.** Pooling reduces idle capacity coexisting with queued work; it does not change the per-worker service distribution. Service rate and delay-before-service are distinct knobs.
