# Сборка: docker build -t jira-worklog .
# Запуск: docker run --rm \
#   -v ~/jira-worklog/worklog.csv:/data/worklog.csv:ro \
#   -v ~/.jira-worklog.conf:/root/.jira-worklog.conf:ro \
#   jira-worklog [--dry-run]
FROM rust:1-slim-bookworm AS builder
WORKDIR /build

# Кэшируем зависимости отдельно от кода
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs \
    && cargo build --release \
    && rm -rf src

COPY src ./src
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
# ca-certificates — на всякий случай; rustls использует встроенные корневые
# сертификаты, tzdata нужен chrono для Local::now() (таймзона в started)
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tzdata \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/target/release/jira-worklog /usr/local/bin/jira-worklog

VOLUME /data
ENTRYPOINT ["jira-worklog"]
CMD []