# Format Warnings

Collection only - to be implemented in rstu-check
Template:
- **Description**
  - File: `test_case.rst`
  - Fix: Fix by ...
  - Auto-fix: yes/no


## General Warnings

### Sections

- **Section marker shorter than title**
  - File: `section_headers`
  - Fix: Align with title length
  - Autofix: yes

- **Section marker length unbalanced** (if both over/under)
  - File: `section_headers`
  - Fix: Min possible (see above)
  - Autofix: yes

- **Empty section title**
  - File: `section_headers_14.rst`
  - Fix: n/a

- **Inconsistent section marker order or missing section level**
  - File: `section_headers_18.rst`
  - Fix: Use standard order / Use order defined first
  - Autofix: yes

### Blank lines

- **Explicit markup ends without a blank line; unexpected unindent.**
  - Files: `comments_04`, `substitution_definitions_10`
  - Fix: Insert blank line

- **Missing blank line after various elements**
  - File: `indent_04b.rst`
  - Fix: insert blank line

- **Missing blank line before literal block**
  Interpreted as definition list, find on token stream level
  - File: `indented_03.rst`, `definition_03.rst`
  - Fix: insert blank line

- **Missing blank line before list**
  Misinterpreted as Paragraph, recognize by two consecutive list markers at newline in the token stream.
  - File: `tbd`
  - Fix: insert blank line

- **Missing blank line before line block**
  - File: `line_block_10.rst`
  - Fix: insert blank line


### Various

- **Empty citation**
  - File: `citations_05`
  - Fix: n/a


- **Definition list inside bullet list**
  - File: `definition_16.rst`
  - Fix: Correct indentation

- **Field characters**
  Allow usage of extra characters such as ``/``, but issue a deprecation warning
  - File:
  - Fix:


## Directive Specific Warnings

- **Image directive does not allow content** (except blank line)
  - File: `substitution_definitions_05.rst`
  - Fix: Insert comment marker / dedent / insert empty comment

- **Duplicate substitutions**
  - File: `substitution_definitions_09.rst`
  - Fix: enumerate

- **References are not allowed as directive arguments.**
  - File: `substitution_definitions_11`
  - Fix: n/a

- **Incomplete directives become comments.**
  - File: `substitution_definitions_10`
  - Fix: n/a
