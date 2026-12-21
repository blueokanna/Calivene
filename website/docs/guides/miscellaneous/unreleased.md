# Use unreleased version

This page documents how to use the unreleased version of calivene
(e.g. the version on master branch, or your custom local fork of it).

Suppose you have cloned the `calivene` GitHub repository
and put it in `/path/to/your/calivene`. Then:

* Change `calivene.yaml` and set `local: true`.
* Set the Rust `calivene` dependency path in `Cargo.toml` to `/path/to/your/calivene`, the checkout root. Use that path for any `calivene` build dependency with `codegen` as well.
* Change `pubspec.yaml` calivene dependency.
* Run `cargo run --manifest-path /path/to/your/calivene/Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate` instead
  of `calivene_codegen generate`

