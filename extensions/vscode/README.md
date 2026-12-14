# RST Utils for VS Code

The desktop extension checks the active reStructuredText editor using `rstu`.

Install `rstu` with `cargo install rstu` using version >=0.0.22.
Ensure `rstu` is on VS Code's PATH, or set `rstu.executablePath` to its executable path.

NOTE: This extension is an early prototype.
Please don't give a bad rating but rather report bugs under https://github.com/joppi588/rstutils/issues

## Development

From this directory, run `npm install`, `npm run build`, and `npm test`.
To include the tests that invoke the real parser, first run `cargo build -p
rstu` at the repository root, then run `RSTU_BIN=../../target/debug/rstu npm
test` from this directory (use an absolute path on Windows).
Open this directory in VS Code and run **Extension Development Host** (F5)
to try the extension.

To rebuild and reinstall both the local `rstu` executable and the extension,
run `./scripts/reinstall-vscode-extension.sh` from the repository root. Then
run **Developer: Reload Window** in VS Code. If `rstu.executablePath` is set,
ensure it points to the installed executable.
