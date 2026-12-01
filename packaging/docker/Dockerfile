# 404ME MCP server in a container, for registries that test MCP servers automatically
# (Glama) and for people who prefer containers. It installs the released command line
# program after checking it against the release's SHA256SUMS.
#
#   docker build -t 404me packaging/docker
#   docker run -i --rm -v 404me-data:/data -e FOUR04ME_DB_KEY=<64 hex> 404me
#
# There is no keychain in a container: the database key comes from FOUR04ME_DB_KEY.
# The image has a throwaway demo key and an empty database so automated checks can
# start the server; for real use pass your own key and keep /data in a volume.
# Debian 13: the v1.0.0-alpha.1 Linux program needs glibc 2.39 or newer.
FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0

ARG VERSION=v1.0.0-alpha.1
ARG TARGET=x86_64-unknown-linux-gnu

RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl libdbus-1-3 \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /tmp/404me
RUN curl -fsSLO "https://github.com/DamienDrash/404me/releases/download/${VERSION}/404me-${VERSION}-${TARGET}.tar.gz" \
 && curl -fsSLO "https://github.com/DamienDrash/404me/releases/download/${VERSION}/SHA256SUMS" \
 && sha256sum -c --ignore-missing SHA256SUMS \
 && tar -xzf "404me-${VERSION}-${TARGET}.tar.gz" \
 && install -m 0755 404me /usr/local/bin/404me \
 && rm -rf /tmp/404me

RUN useradd --create-home --uid 10001 app && mkdir /data && chown app /data
USER app
WORKDIR /home/app

# Demo key for automated checks only (not a secret: the database is empty).
ENV FOUR04ME_HOME=/data \
    FOUR04ME_DB_KEY=0000000000000000000000000000000000000000000000000000000000000000
RUN 404me init

ENTRYPOINT ["404me"]
CMD ["mcp"]
