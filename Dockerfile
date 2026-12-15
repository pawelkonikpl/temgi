# Build stage
FROM rust:1.97-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
# Cache dependencies separately from the application code.
RUN mkdir src && echo "fn main() {}" > src/main.rs && touch src/lib.rs \
    && cargo build --release && rm -rf src
COPY src ./src
COPY migrations ./migrations
RUN touch src/main.rs src/lib.rs && cargo build --release

# Runtime stage: no extra packages needed (plain TCP to Postgres, no outbound TLS).
FROM debian:bookworm-slim
COPY --from=build /app/target/release/temgi /usr/local/bin/temgi
COPY web /srv/temgi/web
ENV PORT=3000 WEB_DIR=/srv/temgi/web
EXPOSE 3000
CMD ["temgi"]
