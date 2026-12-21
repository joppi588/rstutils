#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "Usage: $0 <data/file.rst>" >&2
    exit 2
fi

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
data_dir="$root/data"
output_dir="$root/crates/rstu_doctree/tests/expected_xml"

case "$1" in
    /*) source=$1 ;;
    data/*) source="$root/$1" ;;
    *) source="$data_dir/$1" ;;
esac
source=$(realpath -e -- "$source")
case "$source" in
    "$data_dir/"*.rst) [[ -f "$source" ]] || { echo "Not a file: $source" >&2; exit 1; } ;;
    *) echo "Source must be an .rst file inside $data_dir" >&2; exit 1 ;;
esac

output="$output_dir/${source#"$data_dir"/}"
output="${output%.rst}.xml"
case "$(realpath -m -- "$output")" in
    "$(realpath -m -- "$output_dir")/"*) ;;
    *) echo "Output must be inside $output_dir" >&2; exit 1 ;;
esac
mkdir -p -- "$(dirname -- "$output")"
uv run --locked --project "$root" python -c '
import sys
from pathlib import Path
from docutils.frontend import get_default_settings
from docutils.parsers.rst import Parser
from docutils.utils import new_document

settings = get_default_settings(Parser)
settings.legacy_ids = False
document = new_document("test data", settings)
Parser().parse(Path(sys.argv[1]).read_text(encoding="utf-8"), document)
print(document.pformat(), end="")
' "$source" > "$output"
echo "$output"
