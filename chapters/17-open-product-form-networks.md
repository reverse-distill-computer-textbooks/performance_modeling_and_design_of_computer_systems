# 17. Open Queueing Networks and Product Form

Feedback cycles do not stop you from computing stationary occupancies in a Jackson network. They do stop a naïve proof that simply treats every internal arrival process as an independent external load generator.

## 17.1 Defining the open network

Use external independent Poisson input rates eᵢ, single FCFS exponential servers μᵢ, infinite waiting rooms, and memoryless routing after service. A completion at i moves to j with probability pᵢⱼ or leaves with the remaining probability pᵢ₀. The substochastic routing chain must be open in the relevant communicating portion: jobs eventually leave and the visit totals are finite. Population vector n describes the CTMC because both service and external arrival clocks are memoryless.

## 17.2 Counting arrivals without claiming independence

The traffic equations are λⱼ=eⱼ+Σᵢλᵢpᵢⱼ. These are mean rate balances, not a statement about independent increments of an internal stream. A quick feedback job can rejoin its own queue; its next arrival then depends on departure history and state. In a single node with same-node revisits, feedback events do not change occupancy but do count service visits and affect service-visit throughput. Keep job-level admissions, visit-level arrivals and departures separate.

## 17.3 Computing occupancy and end-to-end means

If ρᵢ=λᵢ/μᵢ<1 at every relevant node, the stationary joint distribution is π(n)=∏ᵢ(1−ρᵢ)ρᵢⁿⁱ. Thus Nᵢ are independent at a stationary time, with mean ρᵢ/(1−ρᵢ). This does **not** make the full sample paths independent. With no net loss or replication, divide Σ E[Nᵢ] by Σ eᵢ to obtain the overall mean end-to-end response across external jobs.

For e₁=4/s, e₂=0, p₁₂=1/2 and p₂₁=1/4, λ₁=32/7 and λ₂=16/7 visits/s. If μ₁=8/s and μ₂=4/s, both utilizations are 4/7 and both mean occupancies are 4/3. The mean external response is (8/3)/4=2/3 s. Dividing total occupancy by total **visit** arrivals would answer a different question.

## 17.4 Local balance rather than pairwise reversal

Substitute the product candidate into global balance and group flows by the node whose arrival or completion is being accounted for. For nⱼ>0, incoming rates from eⱼ and routed moves into j yield a factor (eⱼ+Σᵢλᵢpᵢⱼ)/ρⱼ=μⱼ once ratios of product probabilities are used. The remaining entry/exit terms match because total exterior entry equals total exterior departure. If routing includes self loops, write them as cancelling flux terms or remove them consistently. Directed routing can violate pairwise detailed balance; product form is compatible with nonreversibility. Verify the boundary indicators nⱼ>0 in this proof, since absent predecessors contribute no flux.

## 17.5 Further study

Chapter 16 gives the simpler acyclic route to network analysis. In Chapter 18 use several traffic equations per center to retain class information. In Chapter 19 the fixed population removes independence of center counts and requires a different normalization.

## 17.6 Practice and answers

**Q.** A service receives 20 external jobs/s and every completed visit retries with probability 0.75. What service-visit rate is offered?

**A.** λ=20+0.75λ gives 80 visits/s under the stationary, no-drop model. A capacity of 60 visits/s is insufficient even though it exceeds external arrivals.

**Q.** Can mutually independent queue lengths in stationarity imply mutually independent queue-length time series?

**A.** No. A joint distribution at one time doesn't specify lagged dependencies. A departure from one center that instantly enters another couples the series even in a valid product-form network.
