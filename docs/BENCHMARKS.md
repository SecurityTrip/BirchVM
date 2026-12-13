# Measurement protocol

No throughput or board memory measurements are published. The differential
suite measures correctness. For future timings, record the commit, CPU,
toolchain, build profile, limits and exact input. Measure parsing separately
from execution, warm up the host JVM and verify every result. Report repeated
samples and peak storage. Do not compare a CLI process launch with an
in-process VM invocation.
