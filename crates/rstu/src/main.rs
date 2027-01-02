// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use clap::{Parser, Subcommand, ValueEnum};
use std::io::Read;

#[derive(Parser, Debug)]
#[command(name = "rstu")]
struct Cli {
    /// Log parsing progress to stderr.
    #[arg(long, global = true)]
    debug: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Version,
    Check {
        #[arg(allow_hyphen_values = true)]
        file: String,
        #[arg(long, value_enum, default_value = "text")]
        output: CheckOutputFormat,
    },
    Format {
        file: String,
        #[arg(long)]
        output: Option<OutputFormat>,
    },
    Convert {
        file: String,
        #[arg(short, long, value_enum, default_value = "json")]
        output: OutputFormat,
        #[arg(long, value_name = "BOOL", action = clap::ArgAction::Set)]
        prefer_block_scalars: Option<bool>,
    },
}

#[derive(Clone, Debug, ValueEnum)]
enum OutputFormat {
    JSON,
    YAML,
    RST
}

#[derive(Clone, Debug, ValueEnum)]
enum CheckOutputFormat {
    Text,
    Json,
}

fn check(file: &str, output: CheckOutputFormat) -> i32 {
    let input = if file == "-" {
        let mut input = String::new();
        std::io::stdin().read_to_string(&mut input).map(|_| input)
    } else {
        std::fs::read_to_string(file)
    };
    let input = match input {
        Ok(input) => input,
        Err(error) => {
            eprintln!("error: cannot read {file}: {error}");
            return 2;
        }
    };

    let parsed = rstu_parser::parse_with_defaults(&input);
    let diagnostics = parsed
        .diagnostics
        .warnings
        .iter()
        .map(|warning| ("warning", warning))
        .chain(
            parsed
                .diagnostics
                .error
                .iter()
                .map(|error| ("error", error)),
        );

    match output {
        CheckOutputFormat::Text => {
            for (severity, diagnostic) in diagnostics {
                println!(
                    "{}:L{}C{}-L{}C{}: {} {}: {}",
                    file,
                    diagnostic.pos_start.line,
                    diagnostic.pos_start.column,
                    diagnostic.pos_end.line,
                    diagnostic.pos_end.column,
                    severity,
                    diagnostic.code,
                    diagnostic.message
                );
            }
        }
        CheckOutputFormat::Json => {
            let diagnostics: Vec<_> = diagnostics
                .map(|(severity, diagnostic)| {
                    serde_json::json!({
                        "severity": severity,
                        "code": diagnostic.code.as_str(),
                        "message": diagnostic.message,
                        "pos_start": {
                            "line": diagnostic.pos_start.line,
                            "column": diagnostic.pos_start.column,
                        },
                        "pos_end": {
                            "line": diagnostic.pos_end.line,
                            "column": diagnostic.pos_end.column,
                        },
                    })
                })
                .collect();
            println!("{}", serde_json::json!({ "diagnostics": diagnostics }));
        }
    }

    i32::from(parsed.diagnostics.error.is_some())
}

fn main() {
    let cli = Cli::parse();

    if cli.debug {
        env_logger::Builder::new()
            .filter_module("rstu_parser", log::LevelFilter::Debug)
            .filter_module("rstu_lexer", log::LevelFilter::Debug)
            .format_timestamp(None)
            .format_target(false)
            .init();
    }

    match cli.command {
        Commands::Version => {
            println!("rstu {}", env!("CARGO_PKG_VERSION"));
        }
        Commands::Check { file, output } => {
            std::process::exit(check(&file, output));
        }
        Commands::Format { file, output } => {
            let option_value = output
                .map(|value| format!("{value:?}").to_lowercase())
                .unwrap_or_else(|| "none".to_string());

            println!("Subcommand format, option file={file}, output={option_value}");
        }
        Commands::Convert {
            file,
            output,
            prefer_block_scalars,
        } => {
            if prefer_block_scalars.is_some() && !matches!(output, OutputFormat::YAML) {
                eprintln!("error: --prefer-block-scalars requires --output yaml");
                std::process::exit(2);
            }

            let input = std::fs::read_to_string(&file).unwrap_or_else(|error| {
                eprintln!("error: cannot read {file}: {error}");
                std::process::exit(1);
            });

            let parsed = rstu_parser::parse_with_defaults(&input);
            for warning in &parsed.diagnostics.warnings {
                eprintln!("warning: {file}: {warning}");
            }

            if let Some(error) = &parsed.diagnostics.error {
                eprintln!("error: failed to parse {file}: {error}");
                std::process::exit(1);
            }

            let Some(document) = parsed.ast else {
                eprintln!("error: failed to parse {file}: no AST was produced");
                std::process::exit(1);
            };

            let serialized = match output {
                OutputFormat::JSON => serde_json::to_string(&rstu_ast::AstNode::to_json(&document))
                    .expect("AST serialization should not fail"),
                OutputFormat::YAML => rstu_ast::AstNode::to_yaml_with_options(
                    &document,
                    prefer_block_scalars.unwrap_or(true),
                )
                .unwrap_or_else(|error| {
                    eprintln!("error: failed to serialize {file}: {error}");
                    std::process::exit(1);
                }),
                        OutputFormat::RST => {
                            rstu_ast::AstNode::to_rst(&document).unwrap_or_else(|error| {
                                eprintln!("error: failed to serialize {file}: {error}");
                                std::process::exit(1);
                            })
                        }
            };
            print!("{serialized}");
        }
    }
}
