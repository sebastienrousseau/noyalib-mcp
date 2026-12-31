# SPDX-FileCopyrightText: 2026 Noyalib
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Developer tasks. `make` runs the same gates CI runs, in the same order
# a contributor should run them before pushing.

CARGO ?= cargo
INSTALL ?= install
PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin
MANDIR ?= $(PREFIX)/share/man/man1
DESTDIR ?=

.PHONY: all check clippy test fmt doc deny vet audit reuse spell demo man man-check install uninstall clean

all: fmt check clippy test

check:
	$(CARGO) check --all-targets --all-features --locked

clippy:
	$(CARGO) clippy --all-targets --all-features --locked -- -D warnings

test:
	$(CARGO) test --all-features --locked

fmt:
	$(CARGO) fmt --all -- --check

doc:
	RUSTDOCFLAGS="-D warnings" $(CARGO) doc --no-deps --all-features --locked

deny:
	$(CARGO) deny check

vet:
	$(CARGO) vet --locked

audit:
	$(CARGO) audit

reuse:
	reuse lint

spell:
	codespell

demo: ## Generate terminal demo GIF using VHS
	vhs .github/demo.tape

# The page is written by hand, as the server reads its own arguments; the
# test compares it with `noyalib-mcp --help`.
man:
	$(CARGO) test --locked --test man

# Installs into an empty folder and checks the page there with man.
man-check:
	rm -rf target/stage
	$(MAKE) DESTDIR=target/stage PREFIX=/usr install
	./scripts/check-man.sh target/stage/usr

install:
	$(CARGO) build --release --locked
	$(INSTALL) -d "$(DESTDIR)$(BINDIR)" "$(DESTDIR)$(MANDIR)"
	$(INSTALL) -m 755 target/release/noyalib-mcp "$(DESTDIR)$(BINDIR)/noyalib-mcp"
	$(INSTALL) -m 644 docs/noyalib-mcp.1 "$(DESTDIR)$(MANDIR)/noyalib-mcp.1"

uninstall:
	rm -f "$(DESTDIR)$(BINDIR)/noyalib-mcp" "$(DESTDIR)$(MANDIR)/noyalib-mcp.1"

clean:
	$(CARGO) clean
