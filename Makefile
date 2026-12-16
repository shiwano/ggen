.PHONY: build format lint test openapi licenses package image image-check image-clean ab engine clean gc

BACKEND ?= $(or $(GGEN_BACKEND),$(if $(filter Darwin,$(shell uname -s)),metal,cpu))
CARGO_FEATURES = $(if $(filter-out cpu,$(BACKEND)),--features "$(BACKEND)")
CHECK_BACKEND = $(if $(and $(GGEN_BACKEND),$(filter-out $(GGEN_BACKEND),$(BACKEND))),$(error BACKEND=$(BACKEND) needs the $(BACKEND) dev shell, not $(GGEN_BACKEND)))
BASE ?= main
CASES ?=
MODEL_DIR ?= $(CURDIR)/models
AB_BASE = target/ab-base
ENGINE_DIR = engines/$(if $(filter sd.cpp,$(ENGINE)),stable-diffusion.cpp,$(ENGINE))
ENGINE_REPO = $(notdir $(patsubst %/,%,$(dir $(URL:.git=))))/$(notdir $(URL:.git=))
MARKDOWN = $(shell git ls-files --cached --others --exclude-standard '*.md' ':!:licenses' ':!:clients/typescript')
CONTAINER ?= $(if $(shell command -v docker),docker,podman)
OXFMT = clients/typescript/node_modules/.bin/oxfmt -c clients/typescript/.oxfmtrc.json

build:
	$(CHECK_BACKEND)
	cargo build --release --locked $(CARGO_FEATURES)

format:
	cargo fmt --all $(if $(CHECK),--check)
	cd clients/typescript && { [ -d node_modules ] || npm ci; }
	$(OXFMT) $(if $(CHECK),--check,--write) $(MARKDOWN)

lint:
	cargo clippy --locked --all-targets -- -D warnings
	cargo clippy --locked --all-targets --no-default-features -- -D warnings

test:
	$(CHECK_BACKEND)
	cargo test --locked $(CARGO_FEATURES)

openapi:
	UPDATE_OPENAPI=1 UPDATE_DOCS=1 cargo test --locked --no-default-features --test openapi --test docs
	cd clients/typescript && { [ -d node_modules ] || npm ci; } && npm run generate
	ruby clients/ruby/scripts/generate.rb
	cd clients/go && go generate ./...
	python3 clients/python/scripts/generate.py
	cd clients/rust && UPDATE_KINDS=1 cargo test --locked --test kinds
	cd clients/csharp && dotnet run scripts/Generate.cs
	cmake -S clients/cpp -B clients/cpp/build && cmake --build clients/cpp/build --target generate
	cd clients/java && ./gradlew --no-daemon generate
	php clients/php/scripts/generate.php

licenses:
	UPDATE_LICENSES=1 cargo test --locked --no-default-features --test licenses

ab:
	$(CHECK_BACKEND)
	base=$$(git merge-base "$(BASE)" HEAD) && \
	git worktree prune && \
	{ [ -d $(AB_BASE) ] || git worktree add --detach $(AB_BASE) $$base; } && \
	git -C $(AB_BASE) checkout -q --detach $$base && \
	git -C $(AB_BASE) submodule update --init --recursive && \
	{ [ -z "$$(git -C $(AB_BASE) status --porcelain)" ] || { echo "$(AB_BASE) has local changes" >&2; exit 1; }; } && \
	cargo build --release --locked --target-dir target $(CARGO_FEATURES) && \
	(cd $(AB_BASE) && cargo build --release --locked --target-dir target $(CARGO_FEATURES)) && \
	python3 tests/models/ab.py --base $(AB_BASE)/target/release/ggen --head target/release/ggen \
		--base-label "$$(git rev-parse --short $$base)" \
		--head-label "$$(git rev-parse --short HEAD)$$(git diff --quiet HEAD || echo +dirty)" \
		--backend "$(BACKEND)" --model-dir "$(MODEL_DIR)" $(foreach case,$(CASES),--case $(case)) \
		$(if $(RESERVE_MIB),--reserve-mib "$(RESERVE_MIB)") --out tests/models/out

engine:
	$(if $(filter sd.cpp audio.cpp,$(ENGINE)),,$(error ENGINE must be sd.cpp or audio.cpp))
	$(if $(REF),,$(error REF is required))
	$(if $(filter audio.cpp,$(ENGINE)),git diff --quiet HEAD -- build.rs)
	$(if $(URL),git submodule set-url $(ENGINE_DIR) $(URL))
	git -C $(ENGINE_DIR) fetch --tags
	git -C $(ENGINE_DIR) checkout $(REF)
	git -C $(ENGINE_DIR) submodule update --init --recursive
	$(if $(filter audio.cpp,$(ENGINE)),sed -i.bak "s:-DAUDIOCPP_VERSION=[^\"]*:-DAUDIOCPP_VERSION=$$(git -C $(ENGINE_DIR) describe --tags --match 'v*' --always):" build.rs && rm build.rs.bak)
	git commit $(ENGINE_DIR) $(if $(URL),.gitmodules) $(if $(filter audio.cpp,$(ENGINE)),build.rs) -m "engine: $(if $(URL),Switch $(ENGINE) to $(ENGINE_REPO) at,Update $(ENGINE) to) $(REF)"

clean:
	cargo clean
	nix store gc
	git worktree prune
	rm -rf dist tests/models/out
	find . -name __pycache__ -type d -not -path './engines/*' -prune -exec rm -rf {} +

gc:
	nix store gc

export BACKEND
package:
	python3 scripts/build_archive.py

image:
	python3 scripts/image.py build --backend $(BACKEND)
	python3 scripts/image.py load --backend $(BACKEND) --container $(CONTAINER)

image-check: image
	python3 scripts/image.py check --backend $(BACKEND) --container $(CONTAINER)

image-clean:
	python3 scripts/image.py clean --container $(CONTAINER)
