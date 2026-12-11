# 24. Routing tasks among parallel servers

How work reaches the server matters as much as how the server orders its waiting jobs. A dispatcher can pool spare capacity, steer around congestion, or isolate large jobs; the right comparison depends on what the dispatcher knows and the cost of acting on it.

## 24.1 FCFS farms: share queues or separate by size

A single common FIFO queue sends a waiting job to the next available identical server, avoiding the case where a job waits behind busy neighbors while some server elsewhere is idle. Independent random dispatch needs less coordination but can strand work. Size-based isolation can protect small jobs from the residual work of giants, at the price of possibly wasting capacity on one class while another grows; each dedicated queue must be stable under its own work rate. If the dispatcher sees queue lengths only, two queues of length one can still represent 1 ms versus 1 s of backlog.

## 24.2 PS farms: weigh demand and variability differently

Under ideal PS, a small job gets some service immediately alongside a large one, but each competing job reduces its share. Under independent Poisson dispatch to identical PS nodes, conditioning on job size x gives E[T|S=x]=x/(1−ρᵢ) at node i under standard M/G/1/PS assumptions. Unequal routing raises induced load differences. Round-robin dispatch reduces arrival-count variation but its per-server streams generally are not Poisson even if the external stream is, so one cannot plug the routed intensity into a Poisson formula without qualification.

## 24.3 Optimize under the actual operating constraints

Suppose two identical FCFS servers each have capacity one, and small jobs (work 0.25) and large jobs (work 2) arrive at 2.4/s and 0.45/s. Dedicated loads are 0.6 and 0.9. Although both queues are stable, the large queue's mean wait is 9 under its deterministic-service model. Uniform random dispatch reduces each load to 0.75 and gives mean wait (2.4×0.25²+0.45×2²)/(4×0.25)=1.95, but tiny jobs now join a mixed queue and wait much longer than the 0.1875 in the dedicated tiny queue. Compare overall means, per-class SLOs, energy, state-read cost, and possible load drift before choosing a design.

## 24.4 Reading path: policies under missing information

Try shared queue, uniform random, join-shortest of a small random sample, and least advertised backlog in a trace replay. Charge the policies for stale information, queue probes, batching, and any movement of warmed state. If work estimates are noisy, compare with the same test using only count signals. For heterogeneous machines, convert backlog into estimated time before comparing machines.

## 24.5 Practice: catch a locally unstable pool

Two unit-capacity FCFS servers get total external work 1.5 per second. One popular routing key contributes 1.1, and the other keys together contribute 0.4. Can static whole-key pinning stabilize the farm? **Answer:** No placement can fit the hot key on a single server; aggregate spare capacity cannot rescue a local load above one. Partition the key, speed up that node, or otherwise move some work before applying steady-state formulas.

**Check your understanding.** When is a queue length a poor predictor of waiting? When residual jobs have heterogeneous sizes, when capacity differs across machines, or when sampled queue state is stale.
