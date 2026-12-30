# RST Utils for VS Code

The desktop extension checks the active reStructuredText editor using `rstu check`.
The Marketplace packages for Linux (x64 and arm64) include `rstu`. To use a
different executable, set `rstu.executablePath`. If no executable is bundled,
`rstu` must be on your PATH.

NOTE: This extension is an early prototype.
Please don't give a bad rating but rather report bugs under https://github.com/joppi588/rstutils/issues

## Development

To rebuild and reinstall both the local `rstu` executable and the extension,
run `./scripts/reinstall-vscode-extension.sh` from the repository root. Then
run **Developer: Reload Window** in VS Code. If `rstu.executablePath` is set,
ensure it points to the installed executable.
