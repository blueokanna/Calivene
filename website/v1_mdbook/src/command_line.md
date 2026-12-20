# Command line arguments

Simply add `--help` to see full documentation. The following is a snapshot when running the command with `--help`:

```shell
$ calivene_codegen --help
{{#include help.txt}}
```

## `calivene_serve`

```shell
$ dart run calivene_serve --help
{{#include help.serve.txt}}
```

## Configuration files

You can run `calivene_codegen` with no arguments, provided any of these files exists in the working directory (in order of priority):

- `.calivene.yml`
- `.calivene.yaml`
- `.calivene.json`

The codegen will try to read a configuration from these files. Otherwise, you can pass to the CLI any YAML file that contains the config.
The same arguments from the CLI are accepted, but they will be in snake_case.

```yaml
# in .calivene.yml
rust_input:
  - path/to/api.rs
dart_output:
  - path/to/bridge_generated.dart
```

Similarly, if you're calling `calivene_codegen` from the root of your Dart project, you can also fill in your config
under the `calivene` entry in `pubspec.yaml`:

```yaml
# put this somewhere in your pubspec.yaml
calivene:
  rust_input:
    - path/to/api.rs
  dart_output:
    - lib/src/bridge_generated.dart
```