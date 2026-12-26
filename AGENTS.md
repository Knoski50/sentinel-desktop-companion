# Sentinel development policy

Apply these defaults to all future Sentinel updates.

- Prioritize credit efficiency. Reuse relevant findings and avoid redundant investigation or duplicate test runs.
- Limit verification to targeted functional tests, necessary regression checks and standard release validation appropriate to the change.
- Skip comprehensive benchmarks, Wine performance simulations, extended stress tests and repeated resource measurements unless the user explicitly requests them.
- Perform general performance optimization or benchmarking only when explicitly requested.
- For seasonal animation stutter, use minimal frame-timing diagnostics only when needed to identify the root cause. Stop collecting timing data once the cause is established.
