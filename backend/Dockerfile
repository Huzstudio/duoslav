# syntax=docker/dockerfile:1
FROM rust:1-slim-bookworm AS build
WORKDIR /app
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/build.rs ./build.rs
COPY backend/src ./src
COPY backend/migrations ./migrations
COPY backend/content ./content
RUN --mount=type=cache,id=duoslav-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=duoslav-cargo-target,target=/app/target \
    CARGO_BUILD_JOBS=4 cargo build --locked --release && cp target/release/duoslav-api /usr/local/bin/duoslav-api

FROM debian:bookworm-slim AS speech-build
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl cmake g++ make && rm -rf /var/lib/apt/lists/*
WORKDIR /speech
RUN curl --fail --location https://github.com/ggml-org/whisper.cpp/archive/2eeeba56e9edd762b4b38467bab96c2517163158.tar.gz | tar -xz --strip-components=1 \
    && cmake -B build -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF -DBUILD_SHARED_LIBS=OFF -DWHISPER_BUILD_TESTS=OFF \
    && cmake --build build --target whisper-cli -j 2

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl ffmpeg && rm -rf /var/lib/apt/lists/*
COPY --from=build /usr/local/bin/duoslav-api /usr/local/bin/duoslav-api
COPY --from=speech-build /speech/build/bin/whisper-cli /usr/local/bin/whisper-cli
USER 65534:65534
ENV BIND_ADDR=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["duoslav-api"]
