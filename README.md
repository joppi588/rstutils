# Tools to process RST files

- Parser
- Linter
- Formatter
- Language Server

Written in rust

Standing on the shoulders of giants:
- ruff
- docutils

# Quick start
```
cargo install rstu
rstu convert -o yaml <some_file.rst>
```

The [VS Code extension](extensions/vscode/README.md) shows parser diagnostics
for the active RST editor. Its Linux packages include the `rstu` executable.

# What does "rstu" stand for?

Pick one:
- "Uh, u was just the next letter in the alphabet."
- "Rust was already taken, so I permuted the letters."
- "RST Utils."

# Note
Early development stage.
Currently parser only, rst spec only partially implemented.
Changelog will be added once the parser supports all features.
