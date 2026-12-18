.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1655 demo
grafico:
	./bin/ara1655 grafico assets/grafico.svg
serve:
	./bin/ara1655 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1655 grafico .check-grafico.svg
	diff assets/grafico.svg .check-grafico.svg
	rm -f .check-grafico.svg
	./bin/ara1655 demo > /dev/null
	./bin/ara1655 kinetics exemplo/enzima.json > /dev/null
clean:
	rm -rf target __pycache__ node_modules bin/.ara1655-bin .check-grafico.svg
	find . -name __pycache__ -type d -prune -exec rm -rf {} + 2>/dev/null || true
