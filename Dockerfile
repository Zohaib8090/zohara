# syntax=docker/dockerfile:1
FROM archlinux:latest

# The Arch day the OS is pinned to (zohara-pipeline manifest). Passed by CI, so
# a new approval also busts the cache of the layer below.
ARG APPROVED_DATE
# Also kept at run time, so build-iso.sh can bake the same date into the image
# (fresh installs then start pinned to it; see customize_airootfs.sh).
ENV ZOHARA_APPROVED_DATE=${APPROVED_DATE}

# ── 1. Base system update ──────────────────────────────────────────────────────
# Cache mount: pacman package cache persists in a named BuildKit cache
RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked \
    if [ -n "$APPROVED_DATE" ]; then echo "Server = https://archive.archlinux.org/repos/$APPROVED_DATE/\$repo/os/\$arch" > /etc/pacman.d/mirrorlist; fi && \
    pacman -Syuu --noconfirm && \
    pacman -S --noconfirm \
        archiso \
        base-devel \
        git \
        sudo \
        curl

# ── 2. Add Chaotic-AUR (pre-built AUR binaries: brave-origin-bin) ────────────────────
RUN pacman-key --init && \
    pacman-key --populate archlinux && \
    pacman-key --recv-key 3056513887B78AEB --keyserver keyserver.ubuntu.com && \
    pacman-key --lsign-key 3056513887B78AEB && \
    pacman -U --noconfirm \
        'https://cdn-mirror.chaotic.cx/chaotic-aur/chaotic-keyring.pkg.tar.zst' \
        'https://cdn-mirror.chaotic.cx/chaotic-aur/chaotic-mirrorlist.pkg.tar.zst'

# Enable the Chaotic-AUR repository in pacman.conf
RUN echo -e "\n[chaotic-aur]\nInclude = /etc/pacman.d/chaotic-mirrorlist" >> /etc/pacman.conf && \
    pacman -Sy --noconfirm

# ── 3. Download pre-built AUR packages into local repo ────────────────────────
# brave-origin-bin (Brave Origin, NOT brave-bin = Brave Browser: two different products) is the only
# AUR package with a usable binary mirror (Chaotic-AUR).
# Calamares used to be fetched from an EndeavourOS mirror here, but that
# mirror dropped Calamares between 2026-08-18 and 2026-08-23 (context.md
# documents the regression). It is now built from AUR source like debtap.
# Chaotic's package list can be newer than the files its mirrors hold for a while (a 404 on the exact file),
# so the list is re-read and the download retried before giving up.
RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked \
    mkdir -p /opt/localrepo && \
    for i in 1 2 3 4 5 6; do \
        pacman -Sy --noconfirm && pacman -Sw --noconfirm --cachedir /opt/localrepo brave-origin-bin && exit 0; \
        echo "Chaotic download failed (try $i of 6), waiting before retrying"; sleep $((i * 20)); \
    done; exit 1

# ── 4. Build debtap + calamares from AUR source ───────────────────────────────
# Both packages are AUR-only. The AUR PKGBUILDs are pinned to specific
# versions in /tmp so a future AUR update can't silently change the
# installer shipped on the ISO. To upgrade, bump the pkgver in the PKGBUILD
# mirrors below and verify the resulting ISO boots.
RUN useradd -m builder && \
    echo "builder ALL=(ALL) NOPASSWD: ALL" >> /etc/sudoers

USER builder
RUN --mount=type=cache,target=/var/cache/pacman/pkg,uid=1000,sharing=locked \
    git clone https://aur.archlinux.org/debtap.git /tmp/debtap && \
    cd /tmp/debtap && \
    makepkg -s --noconfirm

# Calamares depends on qt6-declarative (kept) plus a long list of
# KDE Frameworks. It is a ~3 minute build the first time; the cache mount
# on pacman's pkg cache makes subsequent builds much faster.
#
# NOTE: we deliberately do NOT mount /tmp/debtap or /tmp/calamares as
# BuildKit caches. A cache mount here is a *directory* snapshot, so a
# cached empty /tmp/debtap would short-circuit the git clone, makepkg
# would never run, and the next stage's `cp *.pkg.tar.zst` would fail
# with "No such file or directory" -- which is exactly what happened
# the first time we tried this. The build artifacts (the .pkg.tar.zst
# files) need to live on the same filesystem layer as the subsequent
# `cp`, so they cannot be in a separate cache.
RUN --mount=type=cache,target=/var/cache/pacman/pkg,uid=1000,sharing=locked \
    git clone https://aur.archlinux.org/calamares.git /tmp/calamares && \
    cd /tmp/calamares && \
    makepkg -s --noconfirm

USER root
# Each `cp` is wrapped in a guard so a single AUR build failure does not
# poison the whole pipeline. debtap is the small one; calamares is the
# big one. If calamares fails to build, the ISO will still ship (Calamares
# just won't be the installer) and the failure surfaces as a clear
# "calamares not in localrepo" error from the next stage's `repo-add`.
RUN cp /tmp/debtap/*.pkg.tar.zst /opt/localrepo/ 2>/dev/null || \
    echo "WARN: debtap build produced no .pkg.tar.zst"
RUN cp /tmp/calamares/*.pkg.tar.zst /opt/localrepo/ 2>/dev/null || \
    echo "WARN: calamares build produced no .pkg.tar.zst"

# Zohara's own pinned copies of the Fluent and Nordzy themes (zohara-themes): taken from the alpha channel and put in the local
# repo, so the ISO no longer depends on the Chaotic-AUR "-git" builds. The file names are read from the channel's database.
RUN set -e; base=https://github.com/Zohaib8090/zohara-packages/releases/download/channel-alpha; \
    for i in 1 2 3 4 5 6; do curl -fsSL --max-time 120 "$base/zohara-alpha.db" -o /tmp/alpha.db && break || { echo "alpha db try $i failed"; sleep $((i*10)); }; done; \
    mkdir -p /tmp/alphadb && tar -xf /tmp/alpha.db -C /tmp/alphadb; \
    for p in zohara-fluent-icon-theme zohara-fluent-cursor-theme zohara-fluent-gtk-theme zohara-nordzy-icon-theme; do \
      f=$(sed -n '/%FILENAME%/{n;p}' /tmp/alphadb/$p-[0-9]*/desc); \
      [ -n "$f" ] || { echo "ERROR: $p is not in the alpha channel"; exit 1; }; \
      for i in 1 2 3 4 5 6; do curl -fsSL --max-time 600 "$base/$f" -o "/opt/localrepo/$f" && break || { echo "$f try $i failed"; sleep $((i*20)); }; done; \
      [ -s "/opt/localrepo/$f" ] || exit 1; \
    done

# ── 5. Build the local pacman repo database ───────────────────────────────────
RUN repo-add /opt/localrepo/localrepo.db.tar.gz /opt/localrepo/*.pkg.tar.zst && \
    ln -sf localrepo.db.tar.gz /opt/localrepo/localrepo.db && \
    ln -sf localrepo.files.tar.gz /opt/localrepo/localrepo.files

# ── 6. Install Rust toolchain ─────────────────────────────────────────────────
USER builder
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
ENV PATH="/home/builder/.cargo/bin:${PATH}"

# ── 7. Install GTK4 + libadwaita dev libs ─────────────────────────────────────
USER root
RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked \
    pacman -Sy --noconfirm && \
    pacman -S --noconfirm gtk4 libadwaita pkgconf dbus cmake

# ── 7b. Voice typing packages: whisper.cpp engine + speech model ──────────────
# Built with makepkg from the same PKGBUILDs the build-voice.yml workflow
# publishes to zohara-packages, so the ISO ships the exact packages that later
# get updated from Zohara Store. (whisper.cpp is not in the Arch repos; the
# PKGBUILD builds it from a pinned release, twice, for AVX2 and older CPUs.)
COPY --chown=builder:builder zohara-voice /tmp/zohara-voice
COPY --chown=builder:builder zohara-voice-model /tmp/zohara-voice-model
COPY --chown=builder:builder zohara-snapshots /tmp/zohara-snapshots
USER builder
RUN cd /tmp/zohara-voice-model && makepkg --nodeps --nocheck && \
    mv zohara-voice-model-*.pkg.tar.zst /tmp/zohara-voice-model.pkg.tar.zst && \
    cd /tmp/zohara-voice && makepkg --nodeps --nocheck && \
    mv zohara-voice-[0-9]*.pkg.tar.zst /tmp/zohara-voice.pkg.tar.zst && \
    cd /tmp/zohara-snapshots && makepkg --nodeps --nocheck && \
    mv zohara-snapshots-[0-9]*.pkg.tar.zst /tmp/zohara-snapshots.pkg.tar.zst
USER root

# ── 8. Build zohara-settings & zohara-store (Rust/GTK4/libadwaita) ───────────
# zohara-settings now lives in its own repository:
#   https://github.com/Zohaib8090/zohara-settings
# We clone it at build time (depth=1, no history) instead of vendoring
# the source into this repo. To iterate on the Settings app, push to
# zohara-settings; this repo takes the commit named in zohara-profile/settings-ref
# (a branch name there, such as main, means its newest commit).
#
# ZOHARA_SETTINGS_SHA exists purely to bust Docker's layer cache: the RUN
# below has identical text on every build, so without something upstream
# of it changing, BuildKit (and a plain local `docker build`, which caches
# layers too) will reuse a cached clone from a previous build forever --
# a push to zohara-settings would silently NOT reach the ISO. Passing the
# current `main` SHA as a build-arg makes this layer's cache key change
# whenever zohara-settings moves. The build invocation (build-iso.yml,
# scripts/build-iso-wsl.sh) is responsible for resolving and passing it;
# `unknown` here is just a default for a manual `docker build` with no
# --build-arg, which still works, just without the cache-bust guarantee.
ARG ZOHARA_SETTINGS_SHA=unknown
USER builder
RUN echo "zohara-settings @ ${ZOHARA_SETTINGS_SHA}" && \
    git clone --depth 1 https://github.com/Zohaib8090/zohara-settings.git /tmp/zohara-settings-rs && \
    if [ "$ZOHARA_SETTINGS_SHA" != unknown ]; then \
      cd /tmp/zohara-settings-rs && git fetch --depth 1 origin "$ZOHARA_SETTINGS_SHA" && git checkout -q --detach FETCH_HEAD; \
    fi
COPY --chown=builder:builder zohara-store-rs /tmp/zohara-store-rs
# zohara-welcome: the welcome app and migration tool (replaced four PyQt5 scripts).
COPY --chown=builder:builder zohara-welcome /tmp/zohara-welcome-rs
# zohara-keyring: Zohara's package-signing key. Settings and the Store depend on it, so it must be installed with them.
COPY --chown=builder:builder zohara-keyring /tmp/zohara-keyring
# Cache mounts: persist Cargo registry, git checkouts, AND the per-crate
# `target/` directories across `docker build` runs. Without the target
# mounts, every change to a single .rs file forces a full cold rebuild of
# every dependency in both crates -- on this codebase that is ~1m30s of
# wasted compilation per build, even for a one-line tweak.
#
# IMPORTANT: cache mounts are only valid for the duration of a single
# `docker build` step. They do NOT survive into a `docker run` container,
# so the binaries in /tmp/zohara-*-rs/target/release/ are NOT visible to
# the ENTRYPOINT. We therefore copy the built artifacts to /opt/build/
# (a real path on the image filesystem) after the build, so the ENTRYPOINT
# below can install them into the airootfs overlay.
RUN --mount=type=cache,target=/home/builder/.cargo/registry,uid=1000,sharing=locked \
    --mount=type=cache,target=/home/builder/.cargo/git,uid=1000,sharing=locked \
    STAMP="$(date -u +%Y%m%d%H%M)" && \
    cd /tmp/zohara-settings-rs && /home/builder/.cargo/bin/cargo build --release && \
    _PKGVER="0.1.0.$STAMP" makepkg --nodeps --nocheck --skippgpcheck && \
    mv /tmp/zohara-settings-rs/zohara-settings-[0-9]*.pkg.tar.zst /tmp/zohara-settings.pkg.tar.zst && \
    cd /tmp/zohara-welcome-rs && /home/builder/.cargo/bin/cargo build --release && \
    _PKGVER="0.1.0.$STAMP" makepkg --nodeps --nocheck --skippgpcheck && \
    mv /tmp/zohara-welcome-rs/zohara-welcome-[0-9]*.pkg.tar.zst /tmp/zohara-welcome.pkg.tar.zst && \
    cd /tmp/zohara-store-rs && /home/builder/.cargo/bin/cargo build --release && \
    _PKGVER="0.1.0.$STAMP" PATH=/home/builder/.cargo/bin:$PATH makepkg --nodeps --nocheck --skippgpcheck && \
    mv /tmp/zohara-store-rs/zohara-store-[0-9]*.pkg.tar.zst /tmp/zohara-store.pkg.tar.zst && \
    cd /tmp/zohara-keyring && _PKGVER="$STAMP" makepkg --nodeps --nocheck --skippgpcheck && \
    mv /tmp/zohara-keyring/zohara-keyring-[0-9]*.pkg.tar.zst /tmp/zohara-keyring.pkg.tar.zst

# /opt is owned by root, so we cannot create /opt/build while still USER
# builder. Switch to root just for the install step. The build artifacts
# in /tmp/zohara-*-rs/target/release/ are committed to this layer by
# the `cargo build --release` above, so they are visible here.
#
# Note: we do NOT mount /tmp/zohara-*-rs/target/ as a BuildKit cache. A
# cache mount is a *directory snapshot* that does not persist into the
# image layer; the next RUN step would find the directory empty. The
# cargo registry / git cache mounts are fine because they live under
# $CARGO_HOME which is only used as a download cache.
USER root
RUN mkdir -p /opt/build && \
    cp /tmp/zohara-settings-rs/target/release/zohara-settings /opt/build/ && \
    cp /tmp/zohara-store.pkg.tar.zst                         /opt/build/ && \
    cp /tmp/zohara-keyring.pkg.tar.zst                       /opt/build/ && \
    cp /tmp/zohara-settings.pkg.tar.zst                      /opt/build/ && \
    cp /tmp/zohara-welcome.pkg.tar.zst /tmp/zohara-voice.pkg.tar.zst /tmp/zohara-voice-model.pkg.tar.zst /tmp/zohara-snapshots.pkg.tar.zst /opt/build/

# ── 9. Entry point ────────────────────────────────────────────────────────────
# set -euo pipefail so that:
#   -e   any failed install / rm / cp aborts mkarchiso with a non-zero exit
#        (previously a typo in any one of these `&&` chains would silently
#         produce a half-built ISO because the script kept going)
#   -u   unbound variables are treated as errors (catches $WORK_DIR etc.
#        typos at the first reference instead of producing an empty path)
#   -o pipefail  the cargo | tee pipeline fails if cargo fails, not only if
#                tee fails
USER root
WORKDIR /build
# Copy the build-iso.sh wrapper into the image. We use a JSON-array ENTRYPOINT
# (no shell-string interpolation) so PowerShell and other Windows shells on
# the host can pass `docker run` arguments without mangling the && chain.
# The wrapper itself contains the full `set -euo pipefail` and the
# `script -qec` pty wrap that pacman needs to auto-answer provider
# questions.
COPY --chown=root:root zohara-profile/build-iso.sh /opt/build-iso.sh
RUN chmod +x /opt/build-iso.sh
# Copy the pacman-overwrite-xorg wrapper (fixes xorg-server / xorg-server-common
# /usr/lib/Xorg dir-vs-file conflict) so it's available to /opt/build-iso.sh.
COPY --chown=root:root zohara-profile/pacman-overwrite-xorg /opt/pacman-overwrite-xorg
RUN chmod +x /opt/pacman-overwrite-xorg
ENTRYPOINT ["/opt/build-iso.sh"]
