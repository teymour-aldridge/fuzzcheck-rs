cargo install --path cargo-fuzzcheck --force && \
cd usage_tests/json && \
cargo fuzzcheck tests::fuzz
