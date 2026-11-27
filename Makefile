PREFIX ?= $(HOME)/.local
MANDIR ?= $(PREFIX)/share/man/man1
BIN_NAME = lines 

install:
	cargo install --path . --root $(PREFIX)
	install -Dm644 man/$(BIN_NAME).1 $(MANDIR)/$(BIN_NAME).1

uninstall:
	cargo uninstall $(BIN_NAME) --root $(PREFIX)
	rm -f $(MANDIR)/$(BIN_NAME).1
