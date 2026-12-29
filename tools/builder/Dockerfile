# The machine that checks main (README.md). Nothing secret goes in here.
FROM ubuntu:24.04
RUN apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
        ca-certificates curl git python3 build-essential pkg-config libasound2-dev libudev-dev clang lld \
        g++-mingw-w64-x86-64-posix mesa-vulkan-drivers libvulkan1 xvfb xauth libxkbcommon-x11-0 libxcursor1 libxi6 \
    && rm -rf /var/lib/apt/lists/*
RUN useradd --create-home --uid 1500 builder && install -d -o builder /work /results
USER builder
ENV RUSTUP_HOME=/work/rustup CARGO_HOME=/work/cargo PATH=/work/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
COPY build.py mark.py /builder/
CMD ["python3", "-u", "/builder/build.py"]
