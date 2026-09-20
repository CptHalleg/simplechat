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

profile-server level="debug":
    cd profile-server && sqlx migrate run
    cd profile-server && cargo sqlx prepare
    cd profile-server && RUST_LOG={{level}} cargo run --package profile-server

chat-server level="debug":
    cd chat-server && sqlx migrate run
    cd chat-server && cargo sqlx prepare
    cd chat-server && RUST_LOG={{level}} cargo run

community-server level="debug":
    cd community-server && sqlx migrate run
    cd community-server && cargo sqlx prepare
    cd community-server && RUST_LOG={{level}} cargo run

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
    
    . ./profile-server/.env && \
    psql \
        --host "${PWD}/postgres" \
        --dbname "postgres" \
        --set=user_password="$USER_PASSWORD" \
        --file=profile-server/init.sql

    . ./chat-server/.env && \
    psql \
        --host "${PWD}/postgres" \
        --dbname "postgres" \
        --set=user_password="$USER_PASSWORD" \
        --file=chat-server/init.sql
    

    . ./community-server/.env && \
    psql \
        --host "${PWD}/postgres" \
        --dbname "postgres" \
        --set=user_password="$USER_PASSWORD" \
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
