# Use unreleased version

This page documents how to use the unreleased version of calivene
(e.g. the version on master branch, or your custom local fork of it).

Suppose you have cloned the `calivene` GitHub repository
and put it in `/path/to/your/calivene`. Then:

* Change `calivene.yaml` and set `local: true`.
* Change `Cargo.toml`'s `calivene` dependency.
* Change `pubspec.yaml` calivene dependency.
* Run `cargo run --manifest-path /path/to/your/calivene/frb_codegen/Cargo.toml -- generate` instead
  of `calivene_codegen generate`

