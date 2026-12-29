FROM rust:1.92-slim-trixie AS build
WORKDIR /app

# Dependencies build against empty sources, so this layer is reused until the manifests change.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
    && cargo build --release --locked --bins && rm -r src

COPY build.rs ./
COPY migrations ./migrations
COPY src ./src
# Cargo compares timestamps, and copied files can be older than the placeholder build.
RUN touch src/main.rs src/lib.rs && cargo build --release --locked --bins

FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /app/target/release/taskapp /usr/local/bin/taskapp
ENV APP_HOST=0.0.0.0
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/taskapp"]
