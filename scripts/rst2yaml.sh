#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $0 <input.rst> [output.yaml] [rstu options...]" >&2
    exit 2
}

[[ $# -ge 1 ]] || usage

input=$1
shift

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
root=$(cd -- "$script_dir/.." && pwd -P)
manifest_path="$root/Cargo.toml"

if [[ $# -gt 0 && $1 != -* ]]; then
    output=$1
    shift
else
    data_dir="$root/data"
    output_dir="$root/crates/rstu_parser/tests/expected_yaml"
    input=$(realpath -e -- "$input")
    case "$input" in
        "$data_dir/"*.rst) [[ -f "$input" ]] || { echo "Not a file: $input" >&2; exit 1; } ;;
        *) echo "Default output requires an .rst file inside $data_dir; specify an output path for other inputs" >&2; exit 1 ;;
    esac
    output="$output_dir/${input#"$data_dir"/}"
    output="${output%.rst}.yaml"
    case "$(realpath -m -- "$output")" in
        "$(realpath -m -- "$output_dir")/"*) ;;
        *) echo "Output must be inside $output_dir" >&2; exit 1 ;;
    esac
    mkdir -p -- "$(dirname -- "$output")"
fi

rstu_options=("$@")

temporary_output=$(mktemp "${output}.tmp.XXXXXX")
trap 'rm -f -- "$temporary_output"' EXIT

cargo run --quiet --manifest-path "$manifest_path" --bin rstu -- \
    convert --debug "$input" --output yaml "${rstu_options[@]}" > "$temporary_output"
mv -- "$temporary_output" "$output"
