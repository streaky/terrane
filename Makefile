CARGO ?= cargo
PREFIX ?= $(or $(CARGO_INSTALL_ROOT),$(HOME)/.local)

.PHONY: build build-cli build-language-server install install-cli install-language-server

build:
	$(CARGO) build --locked --release -p terrane-cli -p terrane-language-server

build-cli:
	$(CARGO) build --locked --release -p terrane-cli

build-language-server:
	$(CARGO) build --locked --release -p terrane-language-server

install: install-cli install-language-server

install-cli:
	$(CARGO) install --locked --root "$(PREFIX)" --path crates/terrane-cli

install-language-server:
	$(CARGO) install --locked --root "$(PREFIX)" --path crates/terrane-language-server
