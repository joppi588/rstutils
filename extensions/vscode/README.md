# RST Utils for VS Code

The desktop extension checks the active reStructuredText editor using `rstu`.
It shows warnings and errors in the editor and Problems panel. Checks use
unsaved text, run when the editor becomes active, and run 300 ms after the
last edit. Diagnostics are cleared when switching away. The parser reports
warnings and at most one fatal error per check.

Install `rstu` with `cargo install rstu` using a version that supports
`rstu check - --output json`. Ensure `rstu` is on VS Code's PATH, or set
`rstu.executablePath` to its executable path. The current published version
may not yet include this interface; during development use `cargo install
--path crates/rstu` from the repository root.

## Development

From this directory, run `npm install`, `npm run build`, and `npm test`.
To include the tests that invoke the real parser, first run `cargo build -p
rstu` at the repository root, then run `RSTU_BIN=../../target/debug/rstu npm
test` from this directory (use an absolute path on Windows).
Open this directory in VS Code and run **Extension Development Host** (F5)
to try the extension. To install it into another desktop VS Code instance,
package this directory as a VSIX using `@vscode/vsce` and install the VSIX.
The installed `rstu` executable is separate from the extension.

To rebuild and reinstall both the local `rstu` executable and the extension,
run `./scripts/reinstall-vscode-extension.sh` from the repository root. Then
run **Developer: Reload Window** in VS Code. If `rstu.executablePath` is set,
ensure it points to the installed executable.
