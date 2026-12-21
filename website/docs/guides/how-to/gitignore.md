# Git Ignore

Since it is asked in upstream issue #1765,
here is suggestions about which files should or should not be in version control.

* Auto-generated code (`lib/src/rust/*`, `rust/src/calivene_generated*`, `calivene_generated.h`, ...):
  Feel free to gitignore it and execute `calivene_codegen generate` to generate them back.
  Alternatively, they can also be inside version control and there is also no problem.
* Scaffold code (e.g. `rust_builder`, ...): They need to be version controlled.
