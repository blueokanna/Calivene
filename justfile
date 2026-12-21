default:
    @echo 'Please use ./calivene_dev (or ./calivene_dev.bat) instead.'

# Please put most scripts in `calivene_dev`.
# here are only some ad-hoc scripts, seldomly executed ones,
# or lightweight scripts that is much easier to implement with justfile

# Execute the in-tree version of `calivene_codegen`
codegen *args:
    cd "{{invocation_directory()}}" && \
        cargo run \
        --manifest-path "{{justfile_directory()}}/Cargo.toml" \
        --no-default-features --features codegen --bin calivene_codegen \
        -- {{args}}

# rsync code from my host to VM
_rsync_ubuntu:
    #!/usr/bin/env bash
    set -euxo pipefail
    function run_rsync() {
        rsync -rtDvPL --filter=':- .gitignore' --exclude='.git' \
            --no-p --no-g --chmod=ugo=rwX \
            ./ ubuntu:~/calivene
    }
    run_rsync; fswatch -o ./ | while read f; do run_rsync; done

_port_forward_ubuntu:
    ssh -L 8181:localhost:8181 ubuntu -N

[no-cd]
_expand *args:
    cargo expand --config 'build.rustflags="--cfg calivene_expand"' {{args}}
