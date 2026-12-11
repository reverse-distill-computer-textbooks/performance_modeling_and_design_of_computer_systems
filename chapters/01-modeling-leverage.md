# 1. Getting leverage from queueing models

A capacity plan is a prediction about work that has not yet arrived. Queueing models connect individual service requirements and timing to that prediction. Start with simple models for insight and add realism only where it could change the decision.

## 1.1 What queueing models describe

A queue forms when demand and immediately available capacity do not line up. A service model identifies where work waits, what resource serves it, what limits admission, and how contenders are scheduled. Distinguish time waiting from time in service: a job arriving at time 2, starting at 5 and finishing at 8 waits 3 units and spends 6 in the system. In a multi-stage system, the overall time includes delays at every modeled stage. **When to use:** before adding workers, determine whether a bottleneck is service, contention, routing, or a separate upstream resource.

## 1.2 Decisions that benefit from queueing math

Two workstation designs both finish 60 tasks/hour on average, but a 5-minute synchronized burst sends 15 tasks. A single deterministic worker completing one task/minute clears the burst in 15 minutes if they all arrive together; a held reserve of identical workers shortens that tail without changing long-run demand. A different fix spreads requests in time, reducing the queue without adding CPU. The example isolates a lever: compare timing or capacity while holding workload definition fixed, then validate the prediction against traces.

**Q:** If the measured service rate doubles during idle periods, does that help the synchronized burst? **A:** Not unless the capacity increase exists while the work is queued. Offered work, available capacity, and completed work are separate measurements.
