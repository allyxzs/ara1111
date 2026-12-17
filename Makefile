.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1111 demo
serve: build
	./bin/ara1111 serve
grafico: build
	./bin/ara1111 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1111 grafico /tmp/ara1111-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1111-grafico-check.svg
	./bin/ara1111 demo > /dev/null
	./bin/ara1111 plan exemplo/rotina.json > /dev/null
clean:
	cargo clean
