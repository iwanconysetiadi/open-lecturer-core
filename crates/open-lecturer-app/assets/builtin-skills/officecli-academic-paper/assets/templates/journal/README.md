# Open Lecturer journal templates — Word

Default `.docx` manuscripts for this app, one file per venue style. They are
**layout imitations for drafting**, not the publishers' official Word
templates and not a compliance certificate. When a journal supplies its own
template, that template wins.

| File                 | Page   | Columns | Body font             | Margins (L/T)  |
| -------------------- | ------ | ------- | --------------------- | -------------- |
| `umum.docx`          | A4     | 1       | Cambria 11 pt         | 2.54 / 2.54 cm |
| `ieee.docx`          | Letter | 2       | Times New Roman 10 pt | 1.59 / 1.91 cm |
| `elsevier.docx`      | A4     | 1       | Times New Roman 12 pt | 2.54 / 2.54 cm |
| `springer-lncs.docx` | A4     | 1       | Times New Roman 10 pt | 4.4 / 5.2 cm   |
| `acm.docx`           | Letter | 1       | Times New Roman 10 pt | 2.54 / 2.54 cm |
| `apa7.docx`          | Letter | 1       | Times New Roman 12 pt | 2.54 / 2.54 cm |
| `aps-aip.docx`       | Letter | 2       | Times New Roman 10 pt | 1.76 / 1.91 cm |
| `acs.docx`           | Letter | 1       | Times New Roman 12 pt | 2.54 / 2.54 cm |

Every file carries the same outline: title, authors, affiliation, email,
abstract, keywords, numbered sections (Introduction, Method, Results and
Discussion, Conclusion), a table, and a reference list.

## How to use

1. Pick the file that matches the target venue; `umum.docx` is the default
   when the venue does not dictate a layout.
2. Copy it into the project and rewrite the text with `officecli set`
   (`/body/p[N]` paths). Keep the existing paragraph styles so the layout
   survives.
3. Replace every placeholder (author, affiliation, email, illustrative
   numbers, sample reference) and delete sections the manuscript does not
   need.
4. Check column count and margins after editing — multi-column sections are
   easy to lose when inserting new paragraphs by hand.

## Rules

- Do not present an imitation as the official template or as publisher
  compliance.
- Keep Times New Roman for the venue files and Cambria only in `umum.docx`.
- Equations are plain text in these files; for numbered equations prefer the
  LaTeX sibling template.
- Word files are for venues that require `.docx`; the LaTeX templates in
  `document-export/assets/templates/journal/` are the default for layout
  fidelity.
