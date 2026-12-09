.PHONY: build run test clean

build:
	cargo build --release

run:
	cargo run --release

test:
	cargo test
	python3 -m py_compile python/config_tool.py
	ruby -c ruby/theme_tool.rb
	cd go && go test ./... && go build -o /tmp/grandfetch-sysprobe ./sysprobe

clean:
	cargo clean
	rm -f /tmp/grandfetch-sysprobe
