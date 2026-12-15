# ARA 807 — Roteiros
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara807 demo

serve: build
	./bin/ara807 serve

grafico: build
	./bin/ara807 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara807 grafico /tmp/grafico-807.svg
	diff assets/grafico.svg /tmp/grafico-807.svg

clean:
	cargo clean
