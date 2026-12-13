
build:
	cargo build --release

doc:
	cargo doc --release --no-deps
	cargo doc --release --no-deps -p serde -p serde_json -p thirtyfour -p tokio
