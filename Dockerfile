FROM debian:bookworm-slim AS toolchain
RUN apt-get update && apt-get install -y --no-install-recommends \
    nasm binutils make gcc libc6-dev python3 strace gdb ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 1000 learner
WORKDIR /lab
FROM toolchain AS compiled
COPY --chown=learner:learner Makefile ./
COPY --chown=learner:learner examples/ examples/
COPY --chown=learner:learner samples/ samples/
COPY --chown=learner:learner tests/examples.py tests/examples.py
RUN chown learner:learner /lab
USER learner
RUN make && make c
FROM compiled AS lab
RUN make test && make test-c
CMD ["/bin/sh"]
