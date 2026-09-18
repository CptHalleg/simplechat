default:
    @just --choose

setup:
    -cp -n .env.example .env

    rustup target add wasm32-unknown-unknown

    cargo install sqlx-cli
    cargo install cargo-watch

    # trunk doesnt compile with the latest gcc versions so just download the precompiled binary
    cargo install cargo-binstall
    cargo binstall trunk

    # you need to install postgres yourselfe

    just db-reset

chat-server level="debug":
    . ./.env && \
    export DATABASE_URL="postgresql://simplechat_chat_user:${CHAT_USER_PASSWORD}@localhost:5432/simplechat_chat" &&\
    export RUST_LOG={{level}} &&\
    sqlx migrate run --source chat-server/migrations && \
    cargo run --package chat-server

profile-server level="debug":
    . ./.env && \
    export DATABASE_URL="postgresql://simplechat_profile_user:${PROFILE_USER_PASSWORD}@localhost:5432/simplechat_profile" &&\
    export RUST_LOG={{level}} &&\
    sqlx migrate run --source profile-server/migrations && \
    cargo run --package profile-server

community-server level="debug":
    . ./.env && \
    export DATABASE_URL="postgresql://simplechat_community_user:${COMMUNITY_USER_PASSWORD}@localhost:5432/simplechat_community" &&\
    export RUST_LOG={{level}} &&\
    sqlx migrate run --source community-server/migrations && \
    cargo run --package community-server

client level="debug":
    RUST_LOG={{level}} \
    cargo run --package client

web:
    trunk serve

db-start:
    tmux new-session -d -s simplechat-db \
        'postgres -D ./postgres -k .'

db-stop:
    -pg_ctl -D ./postgres -o "-k ." stop
    -tmux kill-session -t simplechat-db

db-reset:
    just db-stop

    # this removes the entire local postgres-folder and so completly resets everything.
    rm -r ./postgres
    initdb --locale=C ./postgres

    # start db so we can insert new stuff. this commands finishes when the db is started so we dont need to wait.
    pg_ctl -D ./postgres -o "-k ." start

    . ./.env && \
    psql \
        --host "${PWD}/postgres" \
        --dbname "postgres" \
        --set=user_password="$PROFILE_USER_PASSWORD" \
        --file=profile-server/init.sql && \
    psql \
        --host "${PWD}/postgres" \
        --dbname "postgres" \
        --set=user_password="$CHAT_USER_PASSWORD" \
        --file=chat-server/init.sql && \
    psql \
        --host "${PWD}/postgres" \
        --dbname "postgres" \
        --set=user_password="$COMMUNITY_USER_PASSWORD" \
        --file=community-server/init.sql

    # stop db again so we can start it again properly in the tmux session
    pg_ctl -D ./postgres -o "-k ." stop

overview:
    just overview-stop
    tmux has-session -t simplechat-overview 2>/dev/null || \
        tmux new-session -d -s simplechat-overview:0.0 'just client; exec "$SHELL"' && \
        tmux split-window -h -t simplechat-overview:0.0 'just profile-server; exec "$SHELL"' && \
        tmux split-window -v -t simplechat-overview:0.1 'just chat-server; exec "$SHELL"'
    
    tmux attach -t simplechat-overview

overview-stop:
    -tmux kill-session -t simplechat-overview
