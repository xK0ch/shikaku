FROM rust:1.100.1-alpine AS build
WORKDIR /app

RUN rustup target add wasm32-unknown-unknown && \
    wget -qO /tmp/trunk.tar.gz https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-unknown-linux-musl.tar.gz && \
    echo "4a90216d93c553f3d8b7401fce0dee588e0fb1eb1c6a379ebac81fabe820f25b  /tmp/trunk.tar.gz" | sha256sum -c - && \
    tar -xzf /tmp/trunk.tar.gz -C /usr/local/bin/

COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo test --release --locked
COPY index.html favicon.svg ./
COPY fonts ./fonts
RUN trunk build --release --locked

FROM nginx:1.31.11-alpine
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /app/dist /usr/share/nginx/html
EXPOSE 80
