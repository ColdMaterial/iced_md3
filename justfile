doc-no-all-features:
	RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc --no-deps -p iced_m3 -p iced_md3_shapes -p iced_md3_theme -p motion_physics

doc:
	RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc --no-deps -p iced_m3 -p iced_md3_shapes -p iced_md3_theme -p motion_physics --all-features

open-doc:
	RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc --no-deps -p iced_m3 -p iced_md3_shapes -p iced_md3_theme -p motion_physics --all-features --open

fmt:
	cargo fmt --workspace

fmt-check:
	cargo fmt --check --all

test:
	cargo test --workspace
	cargo test --workspace --no-default-features

deny:
	cargo deny check

clippy:
	cargo clippy --workspace --all-targets --all-features -- -D warnings
	cargo clippy --workspace --all-targets --no-default-features -- -D warnings

check:
	just fmt-check
	just clippy
	just test
	just doc-no-all-features
	just doc
	just deny

wasm:
	trunk build --release

site: wasm
	RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc --no-deps -p iced_m3 -p iced_md3_shapes -p iced_md3_theme -p motion_physics --all-features
	mkdir -p publish/doc
	cp -r target/doc/. publish/doc/
	cp site/doc/index.html publish/doc/index.html
	cp site/style.css publish/style.css
	cp -r site/fonts publish/fonts
	cp site/index.html publish/index.html

serve-site: site
	python3 -m http.server 8000 --directory publish --bind 127.0.0.1

loc:
	cloc src/
