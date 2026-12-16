APP_ID          := io.github.solarpush.RegionToShare
MANIFEST_LOCAL  := $(APP_ID).local.yml
MANIFEST_DEPLOY := $(APP_ID).yml
BUILDDIR        := build-flatpak
VERSION         ?= 3.0.0
FLATPAK_BUILDER   := $(shell command -v flatpak-builder 2>/dev/null || echo "flatpak run org.flatpak.Builder")
CONTAINER_RUNTIME := $(shell command -v podman 2>/dev/null || command -v docker 2>/dev/null || echo "podman")
SNAP_BUILDDIR     := /tmp/region-to-share-snap-build
SNAP_IMAGE        := ghcr.io/canonical/snapcraft:9_core24
SNAP_TTY          := $(shell [ -t 0 ] && echo "-it")

.PHONY: help deps cargo-sources build install run clean uninstall validate lint \
        build-native test package-kde package-gnome package-snap package-flatpak install-kde install-gnome doctor set-version

help: ## Affiche cette aide
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) \
		| awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-18s\033[0m %s\n", $$1, $$2}'

# ── Build Natif & Tests ────────────────────────────────────────────────────────

build-native: ## Compile le binaire natif `region-to-share` (release)
	cargo build --release -p region-cli

test: ## Exécute tous les tests du workspace
	cargo test --workspace

doctor: ## Exécute le diagnostic système (Wayland Portal v6, KDE, PipeWire, FFmpeg)
	cargo run -p region-cli -- doctor

set-version: ## Synchronise VERSION partout (ex: make set-version VERSION=3.0.1)
	python3 scripts/set-version.py "$(VERSION)"

# ── Composants KDE Plasma 6 & GNOME Shell ─────────────────────────────────────

package-kde: ## Construit l'archive .plasmoid distribuable pour KDE Store / Discover
	mkdir -p dist
	rm -f dist/org.kde.plasma.regiontoshare-$(VERSION).plasmoid
	cd integrations/kde-plasmoid && zip -r ../../dist/org.kde.plasma.regiontoshare-$(VERSION).plasmoid .
	@echo "✓ Created dist/org.kde.plasma.regiontoshare-$(VERSION).plasmoid"

package-gnome: ## Construit le zip distribuable pour extensions.gnome.org (EGO)
	mkdir -p dist
	rm -f dist/region-to-share@solarpush.github.io-$(VERSION).shell-extension.zip
	glib-compile-schemas integrations/gnome-extension/schemas || true
	cd integrations/gnome-extension && zip -r ../../dist/region-to-share@solarpush.github.io-$(VERSION).shell-extension.zip .
	@echo "✓ Created dist/region-to-share@solarpush.github.io-$(VERSION).shell-extension.zip"

install-kde: ## Installe le Plasmoid KDE Plasma 6 + service D-Bus localement
	cargo run -p region-cli -- integrate install-kde

install-gnome: ## Installe l'extension GNOME Shell + service D-Bus localement
	cargo run -p region-cli -- integrate install-gnome

# ── Snap (core24) ──────────────────────────────────────────────────────────────

package-snap: ## Construit le paquet .snap (core24) dans dist/ via Podman/Docker
	rm -rf $(SNAP_BUILDDIR) 2>/dev/null || $(CONTAINER_RUNTIME) unshare rm -rf $(SNAP_BUILDDIR)
	mkdir -p $(SNAP_BUILDDIR) dist
	rsync -a \
		--exclude='/target' \
		--exclude='/.git' \
		--exclude='/.flatpak-builder' \
		--exclude='/$(BUILDDIR)' \
		--exclude='/dist' \
		--exclude='/site' \
		--exclude='/videos' \
		--exclude='/parts' \
		--exclude='/stage' \
		--exclude='/prime' \
		--exclude='/*.snap' \
		./ $(SNAP_BUILDDIR)/
	python3 $(SNAP_BUILDDIR)/scripts/set-version.py "$(VERSION)"
	$(CONTAINER_RUNTIME) run --rm $(SNAP_TTY) \
		--security-opt label=disable \
		-v $(SNAP_BUILDDIR):/project \
		$(SNAP_IMAGE) pack
	cp -f $(SNAP_BUILDDIR)/region-to-share_$(VERSION)_amd64.snap dist/
	rm -rf $(SNAP_BUILDDIR) 2>/dev/null || $(CONTAINER_RUNTIME) unshare rm -rf $(SNAP_BUILDDIR)
	@echo "✓ Created dist/region-to-share_$(VERSION)_amd64.snap"

# ── Flatpak ────────────────────────────────────────────────────────────────────

deps: ## Installe le SDK Flatpak + extensions
	flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo || true
	flatpak install --user -y flathub \
		org.freedesktop.Platform//25.08 \
		org.freedesktop.Sdk//25.08 \
		org.freedesktop.Sdk.Extension.rust-stable//25.08 \
		org.freedesktop.Sdk.Extension.llvm20//25.08 \
		org.flatpak.Builder

cargo-sources: ## Régénère cargo-sources.json depuis Cargo.lock
	flatpak-cargo-generator Cargo.lock -o cargo-sources.json

build: ## Build Flatpak local sans installer
	$(FLATPAK_BUILDER) --force-clean $(BUILDDIR) $(MANIFEST_LOCAL)
	@rm -rf .flatpak-builder/build

install: ## Build + installe Flatpak en mode user
	$(FLATPAK_BUILDER) --force-clean --user --install $(BUILDDIR) $(MANIFEST_LOCAL)
	@rm -rf .flatpak-builder/build

package-flatpak: ## Construit un bundle .flatpak installable manuellement dans dist/
	mkdir -p dist
	$(FLATPAK_BUILDER) --disable-rofiles-fuse --force-clean --user --repo=flatpak-repo $(BUILDDIR) $(MANIFEST_LOCAL)
	flatpak build-bundle flatpak-repo dist/region-to-share-$(VERSION)-x86_64.flatpak $(APP_ID) \
		--runtime-repo=https://flathub.org/repo/flathub.flatpakrepo
	@rm -rf .flatpak-builder/build flatpak-repo
	@echo "✓ Created dist/region-to-share-$(VERSION)-x86_64.flatpak"

build-deploy: ## Build avec le manifest de déploiement Flathub
	$(FLATPAK_BUILDER) --force-clean $(BUILDDIR) $(MANIFEST_DEPLOY)
	@rm -rf .flatpak-builder/build

install-deploy: ## Build + install avec le manifest de déploiement Flathub
	$(FLATPAK_BUILDER) --force-clean --user --install $(BUILDDIR) $(MANIFEST_DEPLOY)
	@rm -rf .flatpak-builder/build

run: ## Lance l'app Flatpak installée
	flatpak run $(APP_ID)

run-build: build ## Lance directement depuis le builddir local
	$(FLATPAK_BUILDER) --run $(BUILDDIR) $(MANIFEST_LOCAL) region-to-share

validate: ## Valide le fichier metainfo avec appstreamcli
	appstreamcli validate --pedantic $(APP_ID).metainfo.xml

lint: ## Vérifie le manifest de déploiement avec flatpak-builder-lint
	flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest $(MANIFEST_DEPLOY)

clean: ## Supprime builddir, cache Flatpak, build Snap temporaire et dist/
	rm -rf $(BUILDDIR) .flatpak-builder flatpak-repo dist
	rm -rf $(SNAP_BUILDDIR) 2>/dev/null || $(CONTAINER_RUNTIME) unshare rm -rf $(SNAP_BUILDDIR) || true

uninstall: ## Désinstalle l'app Flatpak
	flatpak uninstall --user -y $(APP_ID)
