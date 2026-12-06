dev:
    cargo b
    cargo b --examples
    cargo t
    cargo fmt
    just doc

doc:
    cargo doc -p rv8803