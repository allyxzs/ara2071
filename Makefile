.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2071 demo
serve: build
	./bin/ara2071 serve
grafico: build
	./bin/ara2071 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2071 grafico /tmp/ara2071-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2071-grafico-check.svg
	./bin/ara2071 demo > /dev/null
	./bin/ara2071 explain exemplo/bci.json > /dev/null
clean:
	cargo clean
