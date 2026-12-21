# Provide parameters

It is equivalent to provide a parameter using the three approaches below.

In addition, you can provide configs by both configuration file / pubspec.yaml and command line at the same time.
The latter takes precedence when in conflict.

## Configuration file

The suggested mode to run `calivene_codegen`,
is to create `calivene.yaml` configuration file,
and invoke command line without arguments.

All these file names work
(though I personally suggest to use `calivene.yaml`,
because it matches the Flutter convention, the "`pubspec.yaml`"):

<details>
<summary>Full name list</summary>

- `.calivene.yml`
- `.calivene.yaml`
- `.calivene.json`
- `calivene.yml`
- `calivene.yaml` (suggested)
- `calivene.json`

</details>

The `calivene_codegen create/integrate` already creates a configuration file for you,
which is often sufficient.

The parameter names are the same as the one shown in command line help,
except that there are no `no_` negations here.
You can also refer to the fields of
[`calivene::codegen::Config`](https://github.com/blueokanna/Calivene/blob/main/frb_codegen/src/library/codegen/config/config.rs)
for parameter names.
Anyway, if a wrong name is provided, it will be immediately recognized and reported.

## Command line arguments

For example, suppose you want to provide `rust_input` argument,
then just do `--rust-input your_value`.

## Inside `pubspec.yaml`

Similarly, if you're calling `calivene_codegen` from the root of your Dart project,
you can also fill in your config under the `calivene` entry in `pubspec.yaml`:

```yaml
# put this somewhere in your pubspec.yaml
calivene:
  rust_input: crate::api
  rust_root: rust/
  dart_output: lib/src/rust
  # ...
```

