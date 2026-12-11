# Configuration options

(Currently, configuration is hard-coded in rstu_config crate)

## Parser

The parser comes with minimum configuration options, the

- Indent/Dedent grace [uint]: Ignore relative indents/dedents smaller than the values.
  Note: Indents of 1 (e.g. in section titles) will be ignored, indent by 2
  If the grace is used, a warning is issued.
- Rst directives [list<string>]: By default, directive content is passed through as raw text. directives listed here are processed by the rst parser.
