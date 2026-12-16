# ARA 943 — Jailbreak Lab
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara943 demo

grafico: build
	./bin/ara943 grafico assets/grafico.svg

serve: build
	./bin/ara943 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara943 grafico /tmp/grafico-943.svg
	diff assets/grafico.svg /tmp/grafico-943.svg

clean:
	cargo clean
