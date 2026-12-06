dev:
    cargo b
    cargo b --examples
    cargo t
    cargo fmt

doc:
    cargo doc -p rv8803