# 13. A Markovian Single Server and What Arrivals See

A stable queue need not be a short queue. This chapter turns the spare service rate into a latency estimate, then explains when the distribution sampled by arrivals is the same as the distribution sampled by a clock.

## 13.1 The exponential single-server model

Let jobs arrive as a Poisson process of rate λ, receive independent exponential service of rate μ, and wait in an unlimited FCFS queue. The population N includes the customer in service. Transitions n → n+1 have rate λ; n → n−1 has rate μ only for n>0. Number in system is a sufficient state because residual exponential service does not depend on elapsed service.

The stationary crossing rates between n and n+1 match: πₙλ = πₙ₊₁μ. For ρ=λ/μ<1, normalization gives πₙ=(1−ρ)ρⁿ, E[N]=ρ/(1−ρ), and P(N≥m)=ρᵐ. At ρ≥1 these weights cannot be normalized. A finite simulated run may still report a latency; that is not a stationary estimate.

With throughput λ, E[T]=E[N]/λ=1/(μ−λ), including service. E[Wq]=E[T]−1/μ. Use this model for an interpretable baseline, not for guarantees about workloads with deterministic batches, heavy tails, or highly correlated service.

## 13.2 Turning the model into sizing estimates

An inference microservice completes exponentially distributed requests at μ=125 jobs/s and receives λ=100 jobs/s. Mean service is 8 ms, but mean response is 40 ms and mean queueing delay 32 ms. With the same server at λ=115, mean response becomes 100 ms. The smaller spare rate, not the increase in mean service demand, drives the difference.

For FCFS M/M/1 specifically, a job seeing n customers has n+1 exponential stages left, including its own. Averaging this conditional transform over the arrival-view geometric law gives an exponential response time with rate μ−λ. Hence the first configuration’s model p99 response is ln(100)/25≈184 ms. This conclusion is stronger than Little’s law and does not follow from the mean alone.

## 13.3 When arrival sampling matches clock sampling

Poisson Arrivals See Time Averages (PASTA) applies to an external constant-intensity Poisson arrival stream and a pre-arrival state that cannot anticipate future arrivals. Conditional on the past, the probability of an arrival in the next small interval is λ dt to first order, whether the system is empty or full. Thus a state that occupies a fraction πₙ of time receives that fraction of arrivals in the long run, under the usual stationary/ergodic assumptions.

Record queue length just **before** the arrival if measuring what customers see. Recording it just after shifts the count by one in an unbounded accepted-arrival queue. Also distinguish attempted arrivals from admitted ones: attempts see full states, admissions never do. A closed client population or deterministic periodic probing need not satisfy PASTA. For example, a deterministic cycle with one job every four seconds and a deterministic three-second service is busy 75% of the time but each arrival finds an empty system.

## 13.4 What to read next

Use the proof of Little’s law in Chapter 6 to distinguish population accounting from arrival-epoch sampling. For multiple servers, move to Chapter 14; for nonexponential service and residual-work bias, compare Chapter 23. Look at arrival timestamps before applying any Poisson baseline; arrivals in synchronized bursts can dominate a tail percentile even when the measured rate fits.

## 13.5 Practice and answers

**Q.** Two FCFS M/M/1 deployments offer mean responses of 20 ms and 40 ms. Can utilization be inferred from those measurements alone?

**A.** No. The observations determine spare rates of 50/s and 25/s, not λ or μ individually. Given the same μ=100/s, the implied utilizations would be 0.5 and 0.75.

**Q.** If 12% of time the system is full, do 12% of successful arrivals observe it full?

**A.** No. For external Poisson attempts, approximately 12% of attempts see that state; the successful subset is conditioned on admission and sees it 0% of the time.
