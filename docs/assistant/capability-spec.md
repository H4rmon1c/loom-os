# Candidate assistant capability invariants

This is a candidate specification for later Systems Lean work, not a machine-checked proof.

1. A provider cannot execute a capability.
2. Unknown capabilities are rejected.
3. Current capabilities accept no model-controlled arguments.
4. No registered capability mutates system state.
5. No capability executes after completion, cancellation, or failure.
6. Tool-call, event, text, evidence, and raw-observation sizes are bounded by trusted limits.
7. Evidence is distinct from model prose.
8. Untrusted observation text cannot create provider events.
9. Unsupported protocol versions are rejected.
10. Provider failure cannot become success.
11. The assistant has no privileged channel.
12. The assistant remains useful with deterministic fake and replay providers when live inference is unavailable.
