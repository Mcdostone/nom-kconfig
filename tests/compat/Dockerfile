# Reference Kconfig parsers, each one built from the sources of its project.
FROM debian:trixie-slim AS base
RUN apt-get update \
    && apt-get install -y --no-install-recommends bison ca-certificates flex gcc git libc6-dev python3 \
    && rm -rf /var/lib/apt/lists/*
# Usage: fetch <repository> <tag> <directory>...
RUN printf '%s\n' '#!/bin/sh' 'set -e' \
    'git clone --quiet --depth 1 --filter=blob:none --sparse --branch "$2" "$1" /src' \
    'cd /src && shift 2 && git sparse-checkout set "$@"' > /usr/local/bin/fetch \
    && chmod +x /usr/local/bin/fetch

FROM base AS linux
ARG LINUX_VERSION=v7.4
RUN fetch https://github.com/torvalds/linux.git "$LINUX_VERSION" scripts/kconfig scripts/include
WORKDIR /src/scripts/kconfig
RUN flex -o lexer.lex.c -L lexer.l \
    && bison -o parser.tab.c --defines=parser.tab.h -t -l parser.y \
    && gcc -w -O2 -D_GNU_SOURCE -I. -I../include -o /conf \
        conf.c confdata.c expr.c lexer.lex.c menu.c parser.tab.c preprocess.c symbol.c util.c

FROM base AS coreboot
ARG COREBOOT_VERSION=26.12
RUN fetch https://github.com/coreboot/coreboot.git "$COREBOOT_VERSION" util/kconfig
WORKDIR /src/util/kconfig
RUN flex -o lexer.lex.c -L lexer.l \
    && bison -o parser.tab.c --defines=parser.tab.h -t -l parser.y \
    && gcc -w -O2 -D_GNU_SOURCE -I. -o /conf \
        conf.c confdata.c expr.c lexer.lex.c menu.c parser.tab.c preprocess.c symbol.c util.c

FROM base AS uboot
ARG UBOOT_VERSION=v2026.10
RUN fetch https://github.com/u-boot/u-boot.git "$UBOOT_VERSION" scripts/kconfig
WORKDIR /src/scripts/kconfig
# zconf.tab.c includes the other sources.
RUN flex -o zconf.lex.c -L zconf.l \
    && bison -o zconf.tab.c -t -l zconf.y \
    && gcc -w -O2 -D_GNU_SOURCE -I. -o /conf conf.c zconf.tab.c

FROM base AS zephyr
ARG ZEPHYR_VERSION=v4.5.1
RUN fetch https://github.com/zephyrproject-rtos/zephyr.git "$ZEPHYR_VERSION" scripts/kconfig

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends python3 \
    && rm -rf /var/lib/apt/lists/*
COPY --from=linux /conf /opt/linux/conf
COPY --from=uboot /conf /opt/uboot/conf
COPY --from=coreboot /conf /opt/coreboot/conf
COPY --from=zephyr /src/scripts/kconfig /opt/zephyr/scripts/kconfig
COPY zephyr_conf.py /opt/
# Variables used by the scenarios.
ENV SRCARCH=x86 BOARD=nrf52840dk/nrf52840
