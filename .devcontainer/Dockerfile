FROM mcr.microsoft.com/devcontainers/rust:1

# Install REUSE CLI for SPDX/license compliance workflows.
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl python3-venv reuse ripgrep \
    && rm -rf /var/lib/apt/lists/*

RUN curl -LsSf https://astral.sh/uv/install.sh | env UV_INSTALL_DIR=/usr/local/bin sh \
    && uv venv /opt/pre-commit \
    && uv pip install --python /opt/pre-commit/bin/python pre-commit

ENV PATH="/opt/pre-commit/bin:${PATH}"


# Persist zsh history in a mounted volume across container rebuilds.
RUN mkdir -p /commandhistory \
    && chown vscode:rustlang /commandhistory \
    && printf '\nHISTFILE=/commandhistory/.zsh_history\nHISTSIZE=20000\nSAVEHIST=20000\nsetopt APPEND_HISTORY\nsetopt INC_APPEND_HISTORY\nsetopt SHARE_HISTORY\nsetopt HIST_IGNORE_DUPS\nsetopt HIST_IGNORE_SPACE\nsetopt HIST_REDUCE_BLANKS\n' >> /home/vscode/.zshrc \
    && chown vscode:rustlang /home/vscode/.zshrc

# Add gray inline history suggestions and allow accepting them with the right arrow.
RUN git clone --depth 1 https://github.com/zsh-users/zsh-autosuggestions \
        /home/vscode/.oh-my-zsh/custom/plugins/zsh-autosuggestions \
    && printf '\nsource $HOME/.oh-my-zsh/custom/plugins/zsh-autosuggestions/zsh-autosuggestions.zsh\nZSH_AUTOSUGGEST_HIGHLIGHT_STYLE="fg=8"\nbindkey "^[[C" autosuggest-accept\nbindkey "^[OC" autosuggest-accept\n' >> /home/vscode/.zshrc \
    && chown -R vscode:rustlang /home/vscode/.oh-my-zsh/custom /home/vscode/.zshrc


# Pin Rust toolchain and include rustfmt so cargo fmt is available by default.
RUN rustup toolchain install 1.97 --profile minimal \
    && rustup component add rustfmt --toolchain 1.97 \
    && rustup component add rust-src --toolchain 1.97 \
    && rustup component add clippy --toolchain 1.97 \
    && rustup component add llvm-tools-preview --toolchain 1.97\
    && rustup default 1.97

# Install cargo-nextest for aggregated Rust test execution and summaries.
RUN cargo install --locked cargo-nextest

# Install cargo-edit for the set-version command.
RUN cargo install --locked cargo-edit --version 0.13.13

# Install cargo-llvm-cov for coverage.
RUN cargo install cargo-llvm-cov


RUN chown -R vscode:rustlang /usr/local/cargo
