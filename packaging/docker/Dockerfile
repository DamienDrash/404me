# 404ME MCP server in a container, for registries that test MCP servers automatically
# (Glama) and for people who prefer containers. It installs the released command line
# program after checking it against the release's SHA256SUMS.
#
#   docker run -i --rm -v 404me-data:/data -e FOUR04ME_DB_KEY=<64 hex> ghcr.io/damiendrash/404me
#   docker build -t 404me packaging/docker      # or build it yourself
#
# There is no keychain in a container: the database key comes from FOUR04ME_DB_KEY.
# The image holds no key and no database; entrypoint.sh creates the database with your
# key on the first start. Keep /data in a volume, and keep the key: it unlocks the data.
# Debian 13 (glibc 2.41); the Linux program needs glibc 2.35 or newer.
FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0

ARG VERSION=v1.0.0-rc.1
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

COPY --chmod=0755 entrypoint.sh /usr/local/bin/404me-entrypoint
ENV FOUR04ME_HOME=/data
VOLUME /data

ENTRYPOINT ["404me-entrypoint"]
CMD ["mcp"]
