# Justfile

install-dx:
    @which dx > /dev/null || (echo "Installing Dioxus CLI..." && cargo install dioxus-cli --version 0.7.7 --locked) || \
    (echo if install fails, run this first... &&\
    echo sudo apt install libssl-dev pkg-config)


serve: install-dx
    dx serve --package frontend


install-sqlx:
    @cargo sqlx --version > /dev/null || (echo "Installing sqlx cli..." && cargo install sqlx-cli --version 0.8.6)


add-migrate filename: install-sqlx
    cargo sqlx migrate add {{filename}}
