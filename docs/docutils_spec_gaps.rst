Docutils reStructuredText Coverage
==================================

(Working document, AI-generated. To be deleted finally)


Known specification gaps
------------------------

Syntax and parsing
~~~~~~~~~~~~~~~~~~

* **Whitespace**: tabs are expanded at fixed eight-column stops, but form
  feeds and vertical tabs are not converted to spaces as specified.  There is
  no configurable tab width in the parser.
  (`Preprocessing <../crates/rstu_parser/src/preprocess.rs>`_,
  `parser configuration <../crates/rstu_config/src/parser.rs>`_.)
* **Sections and transitions**: adornments are limited to the recommended
  character set rather than all printable ASCII punctuation; for example,
  ``!!!!!`` is not recognized as a section underline.  A title underline
  shorter than its title and unequal overline/underline lengths are accepted.
  Conversely, rstu accepts three-character transition markers instead of
  requiring four.
  (`Lexer <../crates/rstu_lexer/src/token.rs>`_;
  `section parser <../crates/rstu_parser/src/parsers/section.rs>`_;
  `deviations <rst_deviations.md>`_.)
* **Field lists**: field names containing inline markup or escaped colons,
  such as ``:A\: B:``, are not recognized as field markers.  Ordinary field
  bodies default to raw text rather than parsed body elements; the library
  can opt individual field names into RST parsing via ``free_field_units``.
  (`Field token <../crates/rstu_lexer/src/token.rs>`_,
  `field parser <../crates/rstu_parser/src/parsers/lists/field.rs>`_,
  `configuration <../crates/rstu_config/src/parser.rs>`_.)
* **Enumerated lists**: ``1.`` followed by ``3.`` remains a single list,
  whereas the spec starts a new list.  The lexer also does not recognize
  four-digit Arabic enumerators such as ``1000.`` or Roman numerals such as
  ``MMMM.``; both are within the spec's ranges.  The spec's two-line
  ``A. Einstein`` paragraph example instead produces an error.
  Non-breaking-space cases are also marked unsupported in the tests.
  (`Enumerated-list parser <../crates/rstu_parser/src/parsers/lists/enumerated.rs>`_,
  `disabled cases <../crates/rstu_parser/tests/test_parser_lists.rs>`_.)
* **Option lists**: some valid option forms are not recognized, including
  numeric short options such as ``-2`` and angle-bracket arguments attached
  to long options such as ``--source-url=<URL>``.
  (`Option token <../crates/rstu_lexer/src/token.rs>`_,
  `option-list cases <../crates/rstu_parser/tests/test_parser_lists.rs>`_.)
* **Tables**: grid and simple tables are recognized, but their cell contents
  remain raw text rather than being parsed as miniature documents containing
  body elements.  Several table and malformed-table cases remain disabled.
  (`Grid parser <../crates/rstu_parser/src/parsers/tables/grid.rs>`_,
  `simple parser <../crates/rstu_parser/src/parsers/tables/simple.rs>`_,
  `table tests <../crates/rstu_parser/tests/test_parser_tables.rs>`_.)
* **Indirect hyperlink targets**: a quoted indirect reference beginning on
  the line after its target marker is not parsed as a quoted reference; the
  AST reference name retains the quotes and trailing underscore.
  (`Target parser <../crates/rstu_parser/src/parsers/targets.rs>`_.)
  For example::

      .. _alias:
         `another target`_

* **Character-level inline markup**: the
  ``character_level_inline_markup`` setting is not implemented.  The
  corresponding Rust cases are ignored.
  (`Character-level tests <../crates/rstu_parser/tests/test_parser_character_level_inline_markup.rs>`_.)
* **Escaping and indentation**: escaped whitespace is retained rather than
  removed in the cases described by the deviations document, and indentation
  is based on the first indent rather than the minimum common indent.  The
  deviations document also records restrictions on interpreted-text
  backquotes, block-quote attribution, line blocks, and quoted targets.
  (`Deviations <rst_deviations.md>`_.)
* **Measures and units**: image ``height`` and ``width`` accept only positive
  integer ``px`` values, not the spec's decimal, unitless, or other CSS length
  values.  For example, ``:width: 1.5em`` and ``:width: 42`` produce an error.
  (`Unit parser <../crates/rstu_parser/src/parsers/units.rs>`_,
  `default directive configuration <../crates/rstu_config/src/default_directives.yaml>`_.)

Document processing and diagnostics
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

* **Directives and interpreted roles**: rstu records generic directive and
  interpreted-text nodes; it does not execute Docutils directive handlers or
  role transformations.  Unknown directives and roles are not reported as
  Docutils system-message errors.  The default directive configuration
  specifies content/field parsing for only ``code``, ``figure``, ``image``,
  ``note``, ``role``, and ``rubric``; other directive bodies default to raw
  content.  Directive-specific semantics such as includes, images, math,
  raw output, and role definitions are therefore not equivalent to Docutils.
  (`Directive parser <../crates/rstu_parser/src/parsers/directives.rs>`_,
  `inline parser <../crates/rstu_parser/src/parsers/inline_markup.rs>`_,
  `default configuration <../crates/rstu_config/src/default_directives.yaml>`_.)
* **Document title and bibliographic fields**: the optional Docutils
  DocTitle and DocInfo transforms, including bibliographic field conversion
  and RCS keyword cleanup, are not performed on the AST.
  (`CLI conversion <../crates/rstu/src/main.rs>`_,
  `AST node classes <../crates/rstu_ast/src/nodes.rs>`_.)
* **References, footnotes, and substitutions**: syntax nodes are parsed, but
  the CLI does not resolve hyperlink targets and aliases, apply implicit
  target conflict rules, match anonymous links, number footnotes, or expand
  substitutions and detect substitution cycles.  These are processing gaps,
  not a claim that the corresponding markup is unrecognized.
  (`Reference parser <../crates/rstu_parser/src/parsers/hyperlink_reference.rs>`_,
  `CLI conversion <../crates/rstu/src/main.rs>`_.)
* **Error handling**: rstu returns its own diagnostics and stops on a fatal
  parse error, rather than producing Docutils ``system_message`` and
  ``problematic`` nodes with Docutils recovery behavior.
  (`Parser entry point <../crates/rstu_parser/src/lib.rs>`_.)

Known test-coverage gaps
------------------------

Some converted cases are commented out or ignored, which identifies missing
regression coverage rather than proving each underlying feature is absent:

* The default inline-recognition-rule suite is ignored; character-level
  inline tests are also ignored.
  (`Recognition rules <../crates/rstu_parser/tests/test_parser_inline_markup_rules.rs>`_,
  `character-level tests <../crates/rstu_parser/tests/test_parser_character_level_inline_markup.rs>`_.)
* Disabled cases remain for field, enumerated and option lists; tables;
  simple and phrase references; targets; interpreted text; inline literals;
  and substitution definitions.
  (`Lists <../crates/rstu_parser/tests/test_parser_lists.rs>`_,
  `tables <../crates/rstu_parser/tests/test_parser_tables.rs>`_,
  `references <../crates/rstu_parser/tests/test_parser_inline_reference.rs>`_,
  `targets <../crates/rstu_parser/tests/test_parser_targets.rs>`_,
  `interpreted text <../crates/rstu_parser/tests/test_parser_interpreted.rs>`_,
  `inline literals <../crates/rstu_parser/tests/test_parser_inline_markup.rs>`_,
  `substitutions <../crates/rstu_parser/tests/test_parser_substitutions.rs>`_.)

Untransformed Docutils test modules
-----------------------------------

The following test modules in ``docutils/test/test_parsers/test_rst`` have not
been transformed into Rust parser tests yet.

Top-level parser tests
~~~~~~~~~~~~~~~~~~~~~~

* ``test_SimpleTableParser.py``
* ``test_east_asian_text.py``
* ``test_interpreted_fr.py``
* ``test_line_length_limit.py``
* ``test_line_length_limit_default.py``
* ``test_misc.py``
* ``test_root_prefix.py``
* ``test_source_line.py``

Directive tests
~~~~~~~~~~~~~~~

* ``test_directives/test_admonitions.py``
* ``test_directives/test_admonitions_de.py``
* ``test_directives/test_admonitions_dummy_lang.py``
* ``test_directives/test_block_quotes.py``
* ``test_directives/test_class.py``
* ``test_directives/test_code_long.py``
* ``test_directives/test_code_none.py``
* ``test_directives/test_compound.py``
* ``test_directives/test_container.py``
* ``test_directives/test_contents.py``
* ``test_directives/test_date.py``
* ``test_directives/test_decorations.py``
* ``test_directives/test_default_role.py``
* ``test_directives/test_figures.py``
* ``test_directives/test_include.py``
* ``test_directives/test_line_blocks.py``
* ``test_directives/test_math.py``
* ``test_directives/test_meta.py``
* ``test_directives/test_parsed_literals.py``
* ``test_directives/test_raw.py``
* ``test_directives/test_replace.py``
* ``test_directives/test_replace_fr.py``
* ``test_directives/test_role.py``
* ``test_directives/test_rubrics.py``
* ``test_directives/test_sectnum.py``
* ``test_directives/test_sidebars.py``
* ``test_directives/test_tables.py``
* ``test_directives/test_target_notes.py``
* ``test_directives/test_title.py``
* ``test_directives/test_topics.py``
* ``test_directives/test_unicode.py``
* ``test_directives/test_unknown.py``
