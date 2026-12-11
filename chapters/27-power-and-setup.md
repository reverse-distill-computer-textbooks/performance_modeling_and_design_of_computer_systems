# 27. Power management with wake-up delays

A server can consume power while idle yet still respond immediately. Turning it off saves idle power, but the first arrival—and any arrivals during wake-up—must wait. Measure time in each state and delay per job separately: they have different denominators.

## 27.1 Choosing what to optimize

A defensible objective might minimize mean watts subject to a p95 response-time target, or compare average power and mean delay as a pair. Model active service, ready-but-idle, off, and setup power separately; specify whether the power readings cover just the CPU or the whole box. Use an immediate shutdown model if transitions are cheap and permitted; if frequent state changes wear hardware or violate timing, consider a delayed idle timer instead. A box drawing 75 W in setup and 5 W off can save average energy yet expose bursts to the full setup delay.

## 27.2 Calculating a busy period

For Poisson arrivals at rate λ and i.i.d. service S, let ρ = λE[S] < 1. Think of the arrivals during the first service as children that in turn generate further work. Conditioning on S gives E[B] = E[S] + ρE[B], so E[B] = E[S]/(1−ρ) for the time to empty from one new job. Starting with k fresh independent jobs gives mean kE[B], not kE[S]. For the Laplace transform β, conditioning on Poisson offspring yields β(s) = S̃(s + λ(1−β(s))). Use this when evaluating activity bursts, not as the distribution of an individual job's completion time.

## 27.3 Adding a startup state

Under immediate shutoff at empty, wait an Exp(λ) time for the trigger, spend deterministic time d setting up, then drain the jobs that accumulated. The expected starting backlog is 1+λd. The mean full cycle is (1/λ+d)/(1−ρ). For time fractions divide the expected rewards in one cycle by this number: service fraction ρ; setup fraction d/E[cycle]; off fraction (1/λ)/E[cycle]. A job arriving in setup sees the **remaining** setup plus previously queued work. Don't add a full wake penalty to every arrival, or charge it only to the trigger.

## 27.4 Ready mode versus shutdown

Take λ = 2/s, E[S] = 0.2 s, d = 0.1 s, and 100/30/5/70 W for busy/ready/off/setup. Keeping the server ready draws 100×0.4 + 30×0.6 = 58 W on average. Shutting down gives a one-second mean cycle: busy 0.4 s, off 0.5 s, setup 0.1 s; average power becomes 49.5 W. This is a saving of 8.5 W, not yet a recommendation: test whether the actual response distribution meets budget. If setup cost is high or burst arrivals are correlated, rebuild the model before inferring savings.

## 27.5 What to consult next

Look for workload traces reporting idle stretches, startup duration, and power at the same measurement boundary. Use regenerative simulation to validate transitions and latency quantiles when adding timers or variable setup. The model above assumes arrivals do not slow down when the server is off.

## 27.6 Original practice

**Q:** In the worked example, how many jobs arrive per average cycle and what fraction of jobs trigger a shutdown recovery? **A:** The mean is λE[cycle] = 2; each cycle has one trigger, so the long-run fraction is 1/2. The setup **time** fraction remains only 0.1. This distinction explains how a short setup state can affect many jobs.
