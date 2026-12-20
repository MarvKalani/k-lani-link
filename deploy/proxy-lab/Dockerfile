# Test instrumentation only. No production model or configuration is included.
FROM python:3.15-slim@sha256:08a4c22c92b79ec821a7ad49768480039ee5b7accac3955228e75366e30abc8e
RUN apt-get update && apt-get install --no-install-recommends -y iptables \
    && rm -rf /var/lib/apt/lists/* && mkdir -p /lab && chmod 0755 /lab
COPY --chmod=0755 k-lani-link /usr/local/bin/k-lani-link
COPY --chmod=0644 endpoint.py /lab/endpoint.py
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
ENTRYPOINT ["python3", "/lab/endpoint.py"]
