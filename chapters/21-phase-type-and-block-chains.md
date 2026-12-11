# 21. Workload variability as a block Markov chain

A phase model trades a one-dimensional state for exponential clocks, retaining Markov analysis even when service is not memoryless. A repeating queue level can then be solved with matrices rather than by choosing an arbitrary maximum queue length.

## 21.1 Build service durations from Markov phases

A phase-type service time is absorption time in a finite CTMC. With initial row β, transient subgenerator T, and ones vector 1, P(S>t)=β exp(Tt)1; mean is β(−T)⁻¹1. Exponential stages in series yield Erlang if their rates match and hypoexponential otherwise. An initial choice among exponential branches yields a hyperexponential. Series stages can reduce variation below exponential; mixtures can yield a larger second moment at the same mean.

## 21.2 Track unfinished work without tracking its age

For an M/PH/1 FIFO queue, use (n,i), where n is the number present and i is the active service phase for n≥1. An arrival raises the level without resetting i. A transient phase transition preserves n. On absorption, the departure lowers n and, if any customer remains, its service starts with the phase distribution β. At n=0 there is no service phase. Confusing arrival with phase reset would shorten or prolong the job already running and change the queue.

## 21.3 From a geometric tail to a matrix tail

For repeating nearest-neighbor levels, let row-oriented QBD generator blocks A₊, A₀, A₋ describe transitions up, within, and down the level. Seek stationary rows πₙ₊₁=πₙR in the repeating region. Interior balance yields A₊+RA₀+R²A₋=0. Choose the minimal nonnegative solution, impose boundary balance separately, and require summability (typically spectral radius ρ(R)<1 in the irreducible positive-recurrent case). One-dimensional homogeneous birth–death is the special case R=λ/μ.

## 21.4 Time-varying arrival load with a Markov environment

Use a stochastic environment to let the instantaneous arrival rate change across long operating periods. This models correlation without pretending that the average arrival rate doubles as a pointwise rate. A fixed daily schedule is time-inhomogeneous instead; use transient or periodic analysis if the clock phase cannot sensibly be represented by a stationary modulating chain.

### 21.4.1 Add a load regime to each level

Consider busy and quiet regimes with arrival rates λᴴ and λᴸ. Exponential transitions between regimes and exponential service make (n,regime) a CTMC. Holding both rates and their stationary mixture fixed while slowing regime switching preserves average arrival intensity but lengthens busy spells. This is why mean rate alone cannot predict a backlog distribution.

### 21.4.2 Write the block generator and boundary

Let D be the regime generator and Λ=diag(λᴸ,λᴴ). For one server with rate μ, interior blocks are A₊=Λ, A₋=μI, A₀=D−Λ−μI. At zero, use D−Λ within the boundary and Λ upward, because empty systems do not complete service. Check that every complete generator row sums to zero; off-diagonal entries must be nonnegative.

### 21.4.3 Solve the matrix polynomial and verify it

A basic fixed-point scheme is R₀=0, Rₖ₊₁=(A₊+Rₖ²A₋)(−A₀)⁻¹ where the transient within-level block is invertible. Numerically solve linear systems rather than explicitly forming inverse matrices. Check nonnegativity, the fixed-point residual, and ρ(R). Near critical load convergence may be slow, so a tiny change in consecutive iterates does not alone certify the tail estimate.

### 21.4.4 Normalize at the empty boundary

For the example whose level-0 and level-1 upward and downward links equal the interior links, solve π₀[(D−Λ)+R A₋]=0, then normalize π₀(I−R)⁻¹1=1. If the boundary has a different number of phases, solve for π₀ and π₁ jointly and start the matrix series at level 1. Boundary conditions rule out spurious solutions even when interior equations fit.

### 21.4.5 Extract delay and load metrics

For πₙ=π₀Rⁿ, P(empty)=π₀1 and E[N]=π₀R(I−R)⁻²1. In a lossless stable system, use E[T]=E[N]/λ̄ with λ̄ from the regime stationary probabilities. A randomly selected arrival sees a rate-biased regime mixture, not the time mixture: weight each state by its λᵢ. A fast regime may therefore dominate experienced delays despite occupying a minority of time.

## 21.5 Choose a richer state only as needed

A service phase and a load phase can both be tracked, giving state (n,i,j), but their Cartesian product makes the blocks larger. Batch arrivals can jump multiple levels and invalidate the tridiagonal structure. When richer states are necessary, decide whether to use a more general block method, controlled truncation with sensitivity checks, or discrete-event simulation.

## 21.6 Reading path: from fits to validation

A fitted phase-type model should reproduce the summaries that matter to the decision: service mean sets load, second moment affects FCFS waiting, and distinct time scales govern busy-period behavior. Validate against measured occupancy and delay, not only against the service histogram. A finite phase model may approximate a heavy tail over observed ranges without reproducing its unbounded asymptotics.

## 21.7 Practice: match a first and a second moment

Two independent exponential stages with rate 4 have total mean 0.5 and variance 0.125. Compare a single exponential with the same mean. **Answer:** Its rate is 2 and variance 0.25. At the same arrival rate both models have equal utilization, but the two-stage model has smaller E[S²], so its M/G/1 FCFS mean wait is lower.

**Check your understanding.** What does setting n=0 imply for the active service phase? It disappears; environment phases may continue evolving while no job is in service.
