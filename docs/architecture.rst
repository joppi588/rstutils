Architecture
============

Functional/Logical
------------------

* Parser - Syntactic analysis
* Format checker - Semantic analysis and auto-correct
* Reference checker
* Transformation - Output
* Language Server

Design considerations
---------------------

Make or buy
~~~~~~~~~~~~~~

* Option 1: Build on top of an existing package.
* Option 2: Start from scratch while reading the existing packages.

Rationale, to my best knowledge:

* ``rst_parser``: Limitations of the pest-parser approach (section stack, RST error detection).
* `sphinx-ultra <https://github.com/salioglu/sphinx-ultra>`_: Monolithic, architecture coupled with Sphinx.
* Doctree-based approaches contain a lot of interpretation already, beyond pure syntax analysis, and are not round-trip capable.

So I started from scratch.

Parsing approach
~~~~~~~~~~~~~~~~~~
Use multiple logically separated stages, each producing a unique data structure and increasing the level of abstraction.
- Preprocessing (String -> String)
- Lexer (String -> Token Stream)
- Parser (Token Stream -> abstract syntax tree)
- Transform (AST -> Doctree)

Benefit: Reduced complexity, maintenance, allow data analysis after each level.
Drawback: For special cases, the next abstraction level has to revert some decisions made at the lower level.

Preprocessing
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Spaces at line end do not hold semantic information and shall be removed.
Each RST file shall end in a newline.
Tabs are replaced by spaces.




Lexer approach
~~~~~~~~~~~~~~~~~

Use one character of context before and after the token.

**Drawback: Information leakage.**

The tokenizer and parser share information, e.g. the knowledge that a bullet list marker will be followed by a newline or space. This creates a dependency between the modules: if the lexer is updated, the parser needs to be checked as well. This dependency can sometimes be made explicit by parsing adjacent token pairs rather than single tokens.

**Ambiguous tokenization:**

The URI token may consume characters that are also inline markup delimiters. For example, in ``**example:**``, the URI matcher can include the final ``**``, even though it closes strong markup.

Option 1: Resolve the ambiguity in the parser.

While parsing strong/emphasized text, recognize when a URI token ends with a valid ``**``/``*`` closing delimiter and split it into URI text and a strong-end delimiter.
This keeps the lexer stateless and limits the special handling to the parser context where the delimiter has meaning.
The parser then can modify the `token stream`_ accordingly.

Option 2: Preserve competing tokenization paths.

The lexer could retain alternative tokenizations, such as a complete URI token versus ordinary text followed by a strong-end token. The parser would select the path that fits its context. Because alternatives may start and end at different positions, this requires a token lattice or equivalent branching/backtracking mechanism rather than simply choosing among token kinds at one cursor.

Decision: Use Option 1. It addresses the known ambiguity locally and avoids adding general branching to tokenization and parsing. Option 2 remains a possible direction if similar context-dependent tokenization ambiguities become common.

Token stream
~~~~~~~~~~~~~~~

Tokens can be split (e.g. dedents, URI), deleted and new ones can be inserted (e.g. synthetic indents).

In-place modification introduces some kind of ``state``, which is usually an anti-pattern. However, the cursor only moves forward, and only unprocessed sections are modified. So data is used only once; this is acceptable.

AST and Doctree
~~~~~~~~~~~~~~~~~~

We first use an abstract syntax tree to parse the structure of the document (e.g. directives, indented blocks, ...).

This step is beneficial because:

* The doctree according to Docutils is already at a semantic level. For example, a bullet list with mixed markers should be allowed and eventually reformatted automatically, while the doctree requires a uniform marker already.
* The AST should allow round-tripping.
* The AST focuses on pure syntax representation. Cross-referencing, reference auto-numbering, and validation are separate.

The transformation of the AST into a doctree is done in a later transformation step.

Implementation:

* Option 1: Specialized nodes for element types (inheritance-like).
* Option 2: Generic node with an attribute for element type (composition).

Decision: Use composition.

Rationale: A simpler AST definition.


Parser approach
~~~~~~~~~~~~~~~~~~

Top-down:

* Level 1: Document structure (sections), with one-line lookahead.
* Level 2: Recursive body elements.

This represents the language structure.



Error handling while parsing
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Error messages shall contain line and column numbers.

Option 1: One error type per ``Err`` statement.
Option 2: One error type per parsing subfunction, with further specialization via error messages.

Decision: Option 1. Error messages are created using the ``Display`` trait. This has smaller overhead.

Warnings/Errors
~~~~~~~~~~~~~~~~~~

* Token Stream: Tokenization will be error-free (literal char as last resort), but interpretation issues can happen at token level already (e.g. 1-char indents are likely typos).
* Parser: Only emit errors, since syntax is ideally unambiguous.

  * Exception: Enumerated lists, where the parser needs to decide whether alphabet ``I`` continues an enum list or Roman numeral ``1`` starts a new list.

* Format checker: Mainly warnings, with auto-correction proposals where feasible.
* Reference checker: Errors for non-existing targets; warnings for likely mistyped targets.

Generally speaking, warnings represent interpretation and decisions, which are on a semantic level. Interpretation shall follow the principle of least surprise.

Blank lines and indentation
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

* Blank lines before an indent are interpreted as indented, except after a bullet list item, field list item, or directive.
* Blank lines before a dedent are interpreted as dedented.

So technically, indented blocks can be surrounded by blank lines, and indents and dedents are treated upstream.


Format checker
~~~~~~~~~~~~~~~~~~

Technically: Write back ``.rst`` from an eventually modified AST.

TODO: Some elements contain the trailing newline, some do not. Make this consistent.

Architectural drivers
---------------------

* Development speed, especially bug fixes: Maintainability is key.
* Execution speed.
* Easy installation with a low entry hurdle.
