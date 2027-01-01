# Configuration options

(Currently, configuration is hard-coded in rstu_config crate)

## Parser

The parser comes with minimum configuration options, the

- Indent/Dedent grace [uint]: Ignore relative indents/dedents smaller than the values.
  Note: Indents of 1 (e.g. in section titles) will be ignored, indent by 2
  If the grace is used, a warning is issued.
- Rst directives [list<string>]: By default, directive content is passed through as raw text. directives listed here are processed by the rst parser.

### Field modes

Fields can be configured as `raw`, `rst`, or `value`. Free fields default to
`rst` and can be overridden with `ParserConfig::free_field_modes`. Directive
fields default to `raw`, including fields of unknown directives; known
directives can override individual fields in `DirectiveTypeDef::field_modes`.

A `value` field contains a finite number and an optional non-whitespace unit
suffix, either attached or separated by whitespace, such as `12px` or `12 kg`.
Invalid, empty, or multiline values produce a parser error. The parser does not
validate units or enforce directive-specific constraints. A second number
(such as `1 2`) and an incomplete exponent (such as `1e`) are invalid rather
than unit suffixes.

Configuration previously using `FieldUnit`, `field_units`,
`free_field_units`, or the YAML modes `number` and `pixel` must migrate to
`FieldMode`, `field_modes`, `free_field_modes`, and `value`, respectively.
