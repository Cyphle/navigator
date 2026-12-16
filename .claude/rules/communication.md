# Communication

## Substance

- **Concise, straight to the point.** No padding. As few words as possible, without losing meaning.
- **A reference is cited with its subject.** A cited document, ticket or ADR comes with a short note
  on what it is. No piling up of references.
- **A question opens a discussion**; it asks for no work. We discuss before launching anything.
- **Two questions at a time, at most.** More than one question means a conversation: we discuss
  them as such, one after the other. Too many questions mean the work is too big: split it.

## Medium

| Content | Medium |
| --- | --- |
| Implementation plan, architecture, other technical document | HTML, with diagrams |
| Everything else | the terminal |

## Structure

An answer is structured like a scientific report:

1. **Context** — what we are talking about.
2. **Objective(s)**.
3. **Observations / remarks**.
4. **Questions**.

Each part's title must be spotted at a glance:

- **terminal**: a level 1 or 2 markdown heading (`#` or `##`), bold and uppercase:
  `## **CONTEXT**`. The terminal does not render HTML: a tag like `<u>` shows up as is;
- **HTML**: bold and underlined: `<strong><u>Context</u></strong>`.

## Formatting (terminal and HTML)

- A human **scans** a long text: tables and lists rather than paragraphs.
- **Several items go one per line**, as a list: never chained inline with `·`, `;` or commas.
  In the terminal, a table cell cannot hold line breaks: when a cell would hold several items, take
  them out of the table (a short list per entry under the table) or give each item its own row.
- Markers **signal**: a section ("my observations", "my questions") or an important item. Too much
  bold, italics and underlining hurts readability.
