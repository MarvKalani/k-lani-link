# Instrumentation image for synthetic tests; not a production relay image.
FROM python:3.15-slim@sha256:08a4c22c92b79ec821a7ad49768480039ee5b7accac3955228e75366e30abc8e
RUN apt-get update && apt-get install --no-install-recommends -y nginx iproute2 util-linux \
    && rm -rf /var/lib/apt/lists/*
COPY link-mailbox-bench /bench/link-mailbox-bench
COPY nginx.conf entrypoint.sh /bench/
ENTRYPOINT ["/bin/sh", "/bench/entrypoint.sh"]
