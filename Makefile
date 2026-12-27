# Makefile for building and installing nice-plug CLAP plugins into ~/.clap
#
# Usage:
#   make                      # build and install the latest step (step-08-building)
#   make STEP=step-03-parameters  # build and install a specific step
#   make build                # build all steps
#   make install              # install the selected step into ~/.clap
#   make clean                # remove build artifacts

# Which step to build/install by default
STEP ?= step-08-building

# Plugin metadata (matches the CLAP_ID / NAME in each step's lib.rs)
PLUGIN_NAME := Tutorial Plugin
VENDOR      := Tutorial

# CLAP bundle directory (no quotes here — shell commands quote where needed)
HOME_CLAP_DIR := $(HOME)/.clap
BUNDLE_DIR    := $(HOME_CLAP_DIR)/$(PLUGIN_NAME).clap
CONTENTS_DIR  := $(BUNDLE_DIR)/Contents
PLUGIN_FILE   := $(CONTENTS_DIR)/$(PLUGIN_NAME).clap

# The .so file produced by cargo (hyphens in crate name become underscores)
SO_NAME := lib$(subst -,_,$(STEP)).so
SO_PATH := target/release/$(SO_NAME)

# All step directories
STEPS := step-01-project-setup \
         step-02-minimal-plugin \
         step-03-parameters \
         step-04-dsp \
         step-05-presets \
         step-06-transport \
         step-07-gui \
         step-08-building

.PHONY: all build install clean help $(STEPS)

all: install

# Build the selected step in release mode
build:
	@echo "Building $(STEP) in release mode..."
	cargo build --release -p $(STEP)

# Install the built plugin into ~/.clap/<Plugin Name>.clap/Contents/<Plugin Name>.clap
install: build
	@echo "Installing '$(PLUGIN_NAME)' into '$(BUNDLE_DIR)'..."
	@mkdir -p "$(CONTENTS_DIR)"
	@cp "$(SO_PATH)" "$(PLUGIN_FILE)"
	@echo "Done. Carla scans '$(HOME_CLAP_DIR)' automatically."

# Install a specific step
$(STEPS):
	@$(MAKE) STEP=$@ install

# Build all steps
build-all:
	@for step in $(STEPS); do \
		echo "=== Building $$step ==="; \
		cargo build --release -p $$step || exit 1; \
	done

clean:
	@echo "Cleaning..."
	cargo clean
	@rm -rf target

help:
	@echo "Usage: make [target] [STEP=<step>]"
	@echo ""
	@echo "Targets:"
	@echo "  all          Build and install the selected step (default: $(STEP))"
	@echo "  build        Build the selected step in release mode"
	@echo "  install      Build and install the selected step into ~/.clap"
	@echo "  build-all    Build all steps"
	@echo "  clean        Remove build artifacts"
	@echo ""
	@echo "Steps:"
	@echo "  $(subst $(space),$(newline)  ,$(STEPS))"
	@echo ""
	@echo "Example: make STEP=step-03-parameters install"
