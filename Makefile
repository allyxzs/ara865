# ARA 865 — Sound Design
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara865 demo

serve: build
	./bin/ara865 serve

grafico: build
	./bin/ara865 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara865 grafico /tmp/grafico-865.svg
	diff assets/grafico.svg /tmp/grafico-865.svg
	./bin/ara865 sintetizar --json exemplo/receita-demo.json --saida /tmp/ara865-check.wav

clean:
	cargo clean
