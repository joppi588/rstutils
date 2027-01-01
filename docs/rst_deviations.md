This document lists deviations from the docutils parser implementation.

# Directives
rstu_parser does not support syntax extension via directives.
Rationale: Allowing arbitrary syntax extension is a powerful tool, but it prevents building a universal rst parser.
Directives content is not parsed by default but can be configured as rst.
If post-processing is needed (e.g. type checking of arguments) this should be implemented
in a separate transform module, taking the abstract syntax tree as input.

Consequences:
- If configured as rst, directive bodies are parsed as sub-documents.
  New section hierarchy is started.

# Other parser behavior changes
All of these are believed to be non-critical. A few might be considered bug fixes.

- Allowed section/transition markers: restrict to the "recommended" set.
  "..." is not a section marker but always plain text.
- Field lists:
  Standard field names only allow [A-Za-z0-9_-]
  Extra characters [ +/\] are accepted but will raise a deprecation warning.
  Rationale: Field names are like identifiers.
  Free fields default to rst; directive fields default to raw. Both can be configured
  as raw, rst, or values with an optional unit. Invalid values raise a parser error.
- Bullet list:
  Indentation must align with the last paragraph
  ([bullet_13.rst](../data/lists/bullet_list/todo/bullet_13.rst), TODO: tbc could be interpreted as a definition list)
- Block quotes:
  * Attribution markers must be followed by a space to avoid confusion with long options.
  * The parser treats attributions like other body elements.
    Checks regarding multiple / outside block quote / not ending a block quote are left to the
    subsequent processing tools (linter, renderer)
    Use empty comments (`..`) to explicitely split block quotes.
- Indentation: The first indent defines the block indent, not the smallest.
  Workaround: use empty comments
  see test cases outdenting_01, outdenting_02
- Line blocks:
  * First indent defines the block indent.
  * Representation: The first line is a direct child of the line block, even if nested line blocks follow.
- Inline markup
  * Asterisks-only surrounded emphasis markers need to be escaped (see emphasis_06.rst) to avoid confusion with section marker.
    Asterisks inside emphasis or strong markup should be escaped in general.
  * Substitution definitions without closing | are treated as ordinary paragraph and will not  cause an error.
  * Escaped whitespace is treated as whitespace and not removed: e.g. inline_markup/embedded_aliases_07.rst
- targets:
  * Quoted indirect references must start after the colon, starting on the next line is not supported.


# Spec relaxations
- Enumerated list:
    * Auto in between explicit markers is accepted.
      (test case docutils_mixed_auto_and_explicit, docutils does not accept that.)
    * empty items are allowed, e.g. 05_empty_item_no_blank
- Transitions are 3+ characters, not 4+ as in the original spec.
- whitespaces in uris are accepted, see tests\data\inline_markup\embedded_uris_07.rst
- Block quotes, literal blocks, line blocks, and definition lists:
  Final blank line if not required if there is a dedent beyond the block indent.
  Rationale: Dedent clearly marks the end of the block.

# Interpretations
Things that would be according to the spec book but not to the python parser implementation:
- Substitution definitions:
  * Missing :: or missing directive name are treated as a comments.
- character_level_inline_markup setting is not implemented and uses the default behavior.
  Test fixtures are included for completeness but not executed.


# Proposals
