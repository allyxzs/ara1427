# ARA 1427 Astronaut Training Log (Rust, std only)
.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1427 demo
serve: build
	./bin/ara1427 serve
grafico: build
	./bin/ara1427 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1427 grafico /tmp/ara1427-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1427-grafico-check.svg
	./bin/ara1427 demo > /dev/null
	./bin/ara1427 assess exemplo/training.json > /dev/null
clean:
	cargo clean
