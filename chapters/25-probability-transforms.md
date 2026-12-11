# 25. Use transforms to combine random quantities

Transforms encode a distribution in a function of a dummy variable. They turn sums, mixtures, and random counts into algebra, but only if one keeps track of which conditional independence or moment each step needs.

## 25.1 Encode counts and times with different transforms

For a nonnegative integer N, the probability generating function is G(z)=E[zᴺ], a power series with the probabilities as coefficients. For a nonnegative time T, the Laplace transform is L(s)=E[e⁻ˢᵀ] for s≥0. A deterministic 3-second service yields L(s)=exp(−3s); a rate-μ exponential gives μ/(μ+s). Check whether the variable being transformed is a count or a duration before manipulating the arguments.

## 25.2 Read moments from derivatives

When moments exist, E[Tᵏ]=(−1)ᵏL⁽ᵏ⁾(0⁺). For counts, G′(1)=E[N] and G″(1)=E[N(N−1)], so Var(N)=G″(1)+G′(1)−G′(1)². For N=0 or 2 with equal probability, G(z)=(1+z²)/2; G′(1)=1 and G″(1)=1, giving variance 1. Existence of L(s) for s>0 does not guarantee a finite derivative at zero.

## 25.3 Separate mixtures from independent sums

A service that chooses type A with probability p has L(s)=pLₐ(s)+(1−p)Lᵦ(s); no product is involved. If A and B are independent sequential service stages, the total A+B instead has transform Lₐ(s)Lᵦ(s). With dependency, the expectation of e⁻ˢᴬe⁻ˢᴮ need not factor. A job that is either two seconds or six seconds differs from one that always completes both stages.

## 25.4 Condition to handle random numbers of stages

Given N=n independent identically distributed durations Tᵢ, and a count independent of them, the conditional transform of their sum is L(s)ⁿ, so the unconditional transform is Gₙ(L(s)). If each completed stage loops back independently with probability r, the number of stages has PGF (1−r)z/(1−rz), for 0≤r<1. Size-dependent stopping usually breaks this compositional shortcut.

## 25.5 Transform the M/M/1 response distribution

In a stable FCFS M/M/1, PASTA makes an arrival see a geometric count N with ratio ρ=λ/μ. Memorylessness and FCFS make the response given N=n Erlang with n+1 rate-μ phases. Averaging yields L(s)=(μ−λ)/(μ−λ+s), hence total response is exponential of rate μ−λ. Waiting alone differs: it has a probability mass 1−ρ at zero. These identities are stationary, not predictions for a freshly started queue.

## 25.6 Count random arrivals over a random time

For an independent rate-λ Poisson process and a duration T, the count A over T has conditional PGF exp(−λT(1−z)). Therefore Gₐ(z)=Lₜ(λ(1−z)). For deterministic T=2 and λ=3, this recovers a Poisson count of mean 6. Independence cannot be assumed if T was chosen by observing the very same process, such as waiting for its first arrival.

## 25.7 Check limits and numerical evaluation

A normalized transform has G(1)=L(0)=1. For nonnegative times, L(s) is nonincreasing and tends to P(T=0) as s grows. For a count transform with analytic series near zero, coefficient [zⁿ]G(z) recovers P(N=n). Avoid subtracting nearly equal floating-point numbers when evaluating at z≈1; use analytic limits or series when computing moments and stability checks.

## 25.8 Reading path: avoid needless inversion

If the decision only needs mean delay, derive it by differentiating or by Little's law instead of inverting a transform numerically. To estimate a quantile, verify positivity and normalization and benchmark the inversion against a known distribution and a simulation. A fitted curve that matches pointwise values of L(s) can still produce inaccurate tail quantiles.

## 25.9 Practice: verify compound-count variability

Let T have mean 2, variance 1, and be independent of a rate-3 Poisson process. Find mean and variance of its arrival count A(T). **Answer:** E[A(T)]=6, while conditional variance and variance of conditional mean give Var(A(T))=3×2+9×1=15. Random observation duration makes the count overdispersed relative to Poisson with the same mean.

**Check your understanding.** Which operation represents selecting a stage versus taking it in sequence? A random choice is a weighted sum of transforms; independent sequential durations are multiplied.
