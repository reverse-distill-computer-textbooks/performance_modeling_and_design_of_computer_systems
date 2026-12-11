# 4. Generating service and arrival variates

The simulator is only as sound as the transformation from uniform numbers to the workload. Check both support and empirical moments. Use separate reproducible streams where your model assumes independent draws, and compare alternative designs using matched workload samples.

## 4.1 Mapping uniform samples through a CDF

For U uniform on (0,1), the generalized inverse X = inf{x : F(x)≥U} has CDF F. The proof is P(X≤x)=P(U≤F(x))=F(x). This works even when F has jumps or flat portions. An exact inverse costs a single uniform draw, but expensive numerical inversion may make an alternate sampler attractive.

### 4.1.1 Inversion for a smooth CDF

For exponential rate μ, F(t)=1−exp(−μt), so X=−log(1−U)/μ. In Python prefer -math.log1p(-u)/mu to avoid subtracting from 1 before taking the log; exclude u=1. At u=0.75 with μ=2/s, the output is log(4)/2≈0.693 s.

### 4.1.2 Inversion for a probability table

If job sizes 1, 4, 11 have masses 0.5, 0.35, 0.15, cumulative endpoints are 0.5, 0.85, 1; u=0.82 maps to size 4. For a long immutable table, binary search gives O(log n) each draw after constructing its cumulative thresholds. Guard against a floating-point total that ends just below 1.

## 4.2 Drawing from an easy proposal and filtering

Pick proposal g that covers target f, and a constant M with f(x)≤Mg(x). Draw X from g and an independent U; accept if U≤f(X)/(Mg(X)). The accepted density is proportional to g(x) times the acceptance probability, hence exactly f after normalization. With normalized f and g, expected attempts are M.

### 4.2.1 The proposal method on a finite support

For target masses (0.6,0.3,0.1) use a proposal uniform on three outcomes. Then M=1.8 and acceptance probabilities are 1, 1/2, 1/6. The overall acceptance chance is 5/9, so histogram tests must distinguish proposals from accepted values.

### 4.2.2 An envelope for continuous values

To sample a triangular density f(x)=2x on [0,1], propose X uniform and accept when an independent Y≤X. Geometrically this keeps points in a triangle of half the unit square. The accepted X has mean 2/3; naive uniform draws would have mean 1/2. Inversion √U is simpler for this target, but envelopes still work when the inverse is unavailable.

### 4.2.3 Diagnosing troublesome envelopes

A Gaussian proposal cannot dominate a polynomial-tailed target at all large |x|, no matter how good its fit near the mode. A repair is to choose a heavier-tailed proposal, or partition the support and certify a bound on every interval. Never clip a ratio exceeding 1 and call the result exact: the accepted density changes.

## 4.3 What to study after basic samplers

Compare inversion, rejection, and discrete table methods on setup time, draw time, and failure modes. A comparison should include extreme quantiles and seed-repeatability, not just a histogram of typical values. For very rare simulation events, standard sampling may spend almost all draws observing ordinary cases.

## 4.4 Practice on accepted samples


**Q:** An acceptance-rejection envelope uses a normalized target and M=4. How many proposal draws are needed on average for 100 accepted jobs? **A:** 400; the count fluctuates. Computing a mean over the first 100 proposals would characterize g, not f.
