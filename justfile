# Justfile

install-dx:
    @which dx > /dev/null || (echo "Installing Dioxus CLI..." && cargo install dioxus-cli --version 0.7.7)
    # if install fails, run this first...
    # sudo apt install libssl-dev pkg-config


serve: install-dx
    dx serve --package frontend
