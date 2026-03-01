.PHONY: deb pkg

APP_NAME := rustyrss
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
ARCH := $(shell dpkg --print-architecture)
PKG_NAME := $(APP_NAME)_$(VERSION)_$(ARCH)
STAGE_DIR := /tmp/$(PKG_NAME)
OUT_DIR := packages
OUT_FILE := $(OUT_DIR)/$(PKG_NAME).deb

deb:
	cargo build --release
	rm -rf "$(STAGE_DIR)"
	mkdir -p "$(STAGE_DIR)/DEBIAN"
	mkdir -p "$(STAGE_DIR)/usr/bin"
	mkdir -p "$(STAGE_DIR)/usr/share/applications"
	mkdir -p "$(STAGE_DIR)/usr/share/icons/hicolor/48x48/apps"
	mkdir -p "$(STAGE_DIR)/usr/share/icons/hicolor/128x128/apps"
	mkdir -p "$(STAGE_DIR)/usr/share/icons/hicolor/256x256/apps"
	install -m 755 "target/release/$(APP_NAME)" "$(STAGE_DIR)/usr/bin/$(APP_NAME)"
	install -m 644 "com.rustyrss.app.desktop" "$(STAGE_DIR)/usr/share/applications/com.rustyrss.app.desktop"
	install -m 644 "rustyrss.png" "$(STAGE_DIR)/usr/share/icons/hicolor/48x48/apps/rustyrss.png"
	install -m 644 "rustyrss.png" "$(STAGE_DIR)/usr/share/icons/hicolor/128x128/apps/rustyrss.png"
	install -m 644 "rustyrss.png" "$(STAGE_DIR)/usr/share/icons/hicolor/256x256/apps/rustyrss.png"
	printf "Package: rustyrss\nVersion: %s\nSection: net\nPriority: optional\nArchitecture: %s\nMaintainer: RustyRSS Developers <noreply@example.com>\nDescription: GTK4/libadwaita RSS reader\n RustyRSS is a GTK4/libadwaita RSS reader that supports direct RSS/Atom feeds,\n GReader API (FreshRSS), and Fever API.\n" "$(VERSION)" "$(ARCH)" > "$(STAGE_DIR)/DEBIAN/control"
	printf "#!/bin/sh\nset -e\nif command -v gtk-update-icon-cache >/dev/null 2>&1; then\n  gtk-update-icon-cache -f -t /usr/share/icons/hicolor >/dev/null 2>&1 || true\nfi\n" > "$(STAGE_DIR)/DEBIAN/postinst"
	printf "#!/bin/sh\nset -e\nif command -v gtk-update-icon-cache >/dev/null 2>&1; then\n  gtk-update-icon-cache -f -t /usr/share/icons/hicolor >/dev/null 2>&1 || true\nfi\n" > "$(STAGE_DIR)/DEBIAN/postrm"
	chmod 755 "$(STAGE_DIR)/DEBIAN/postinst" "$(STAGE_DIR)/DEBIAN/postrm"
	mkdir -p "$(OUT_DIR)"
	dpkg-deb --build --root-owner-group "$(STAGE_DIR)" "$(OUT_FILE)"
	@echo "Built $(OUT_FILE)"

pkg:
	cargo build --release
	PKGDEST=$(CURDIR)/packages makepkg -sf
	@echo "Built packages/rustyrss-$(VERSION)-1-x86_64.pkg.tar.zst"
