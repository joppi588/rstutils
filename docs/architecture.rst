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
Add blank lines before and after.


Lexer approach
~~~~~~~~~~~~~~~~~

Use one character of context before and after the token.

**Drawback: Information leakage.**

The tokenizer and parser share information, e.g. the knowledge that a bullet list marker will be followed by a newline or space. This creates a dependency between the modules: if the lexer is updated, the parser needs to be checked as well. This dependency can sometimes be made explicit by parsing adjacent token pairs rather than single tokens.

**Ambiguous tokenization:**

Token might change their meanings depending on the context.
For example, in ``**ftp://**``, the URI matcher can include the final ``**``, even though it closes strong markup.

Option 1: Shrink the context captured by the token and shift processing to the parser.

Option 2: Create special extra tokens making the ambiguities explicit.

Option 3: Resolve the ambiguity in the parser.

While parsing text, recognize when an ambiguous token should be interpreted differently and update the token stream.
This keeps the lexer stateless and limits the special handling to the parser context where the delimiter has meaning.
The parser then can modify the `token stream`_ accordingly.

Option 4: Preserve competing tokenization paths.

Option 5: Accept the limitation. In the above example, hyperlinks in strong format are simply not accepted.

**Escaped characters**

Escaped characters create a two-character context. The lexer replaces the second character by a ``\`` to indicate the correct
context to the next token.

Token stream
~~~~~~~~~~~~~~~

Tokens can be split (e.g. dedents, URI), deleted and new ones can be inserted (e.g. synthetic indents).

In-place modification of the stream introduces some kind of ``state``, which is usually an anti-pattern.
However, the cursor only moves forward, and only unprocessed sections are modified. So data is used only once; this is acceptable.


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

Directives
~~~~~~~~~~~~

* **Option 1:**
  Allow to specify the parsing approach on a high level ("rst" or "raw").
* **Option 2:**
  Allow to specify the format in detail

  - rst, raw text for directive content
  - rst, raw text, number, number+unit for directive options

* **Option 3:**
  Always parse directive options and content as raw content.

Option 3 would require to call the rst parser again for rst content, so we exclude this.

Architectural drivers:

- Syntax should be unambiguous. Minimal parser configuration is key.
- Don't want to configure the same entity in multiple places (for parser / linter)
- Use a single parser at least for built-in directives.

Decision: Option 2 with defaults (rst for free fields, raw for directive options)

Error/ warning handling for directives:

* **Option 1:** Deviations from the config trigger errors.
* **Option 2:** Fall back to raw parsing and trigger a warning.

Option 2 is more flexible. We could later implement the option to configure some parsing as "strict",
without option to fallback to raw. For now, we use option 1 without specifying the exact units.


Format checker
~~~~~~~~~~~~~~~~~~

Technically: Write back ``.rst`` from an eventually modified AST.

TODO: Some elements contain the trailing newline, some do not. Make this consistent.

Architectural drivers
---------------------

* Development speed, especially bug fixes: Maintainability is key.
* Execution speed.
* Easy installation with a low entry hurdle.
