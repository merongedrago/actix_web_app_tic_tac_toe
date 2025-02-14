# Build stage
FROM rust:1-slim-bookworm AS builder
WORKDIR /code

# Download crates-io index and fetch dependency code.
# This step avoids needing to spend time on every build downloading the index
# which can take a long time within the docker context. Docker will cache it.
COPY Cargo.toml Cargo.lock ./
RUN cargo fetch

# Copy app files
COPY src ./src
COPY static ./static

# Compile app
RUN cargo build --release

# Run stage
FROM bitnami/minideb:bookworm
WORKDIR /app

# Copy server binary from build stage
COPY --from=builder /code/target/release/meron_gedrago_mini_project_4 /app/meron_gedrago_mini_project_4

# Copy static files
COPY --from=builder /code/static /app/static

# Indicate what port the server is running on
EXPOSE 5050

# Run server
CMD [ "/app/meron_gedrago_mini_project_4" ]