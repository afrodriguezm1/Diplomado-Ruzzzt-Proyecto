# Build stage
FROM rust:slim-trixie as builder

WORKDIR /app

# accept the build argument
ARG DATABASE_URL

ENV DATABASE_URL=$DATABASE_URL

COPY . . 

RUN cargo build --release

# Production stage
FROM rust:slim-trixie

WORKDIR /usr/local/bin

COPY --from=builder /app/target/release/api .

CMD ["./api"]