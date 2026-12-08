FROM rust

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

EXPOSE 8081

CMD ["./target/release/snowflake"]