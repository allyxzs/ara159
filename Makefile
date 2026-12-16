# ARA 159 — Braille & Leitura Tátil
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara159 demo

serve: build
	./bin/ara159 serve

grafico: build
	./bin/ara159 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara159 grafico grafico-check.svg
	diff assets/grafico.svg grafico-check.svg
	rm -f grafico-check.svg
	./bin/ara159 demo > /dev/null
	./bin/ara159 arquivo exemplo/texto.json > /dev/null

clean:
	cargo clean
