# Open Lecturer journal templates — LaTeX

Default manuscript templates for this app: one folder per venue style, each
with `main.tex` (preamble + front matter), `isi.tex` (body), and
`pustaka.bib` (bibliography). Copy the whole folder into the project, keep
`\input{isi}` and `\bibliography{pustaka}` relative, and write the manuscript
inside `isi.tex`.

| Folder          | Class             | Compile order                       | Notes                                                                                                                                                 |
| --------------- | ----------------- | ----------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `umum/`         | `article`         | `pdflatex` ×2                       | Default when the target journal does not dictate a class. Uses `gaya-publikasi.tex` (A4, 25 mm margin, Palatino + Helvetica headings, card abstract). |
| `ieee/`         | `IEEEtran`        | `pdflatex`, `bibtex`, `pdflatex` ×2 | Journal mode; switch to `[conference]` for proceedings.                                                                                               |
| `elsevier/`     | `elsarticle`      | `pdflatex`, `bibtex`, `pdflatex` ×2 | Preprint layout, `elsarticle-num` style.                                                                                                              |
| `elsevier/cas/` | `cas-dc`/`cas-sc` | `pdflatex`, `bibtex`, `pdflatex` ×2 | `cas-sc` one column, `cas-dc` two columns, `cas-model2-names` style; CAS also wants a highlights block.                                               |
| `springer/`     | `llncs`           | `pdflatex`, `bibtex`, `pdflatex` ×2 | LNCS proceedings, **not** a journal class.                                                                                                            |
| `acm/`          | `acmart`          | `pdflatex`, `bibtex`, `pdflatex` ×2 | `manuscript,review` options; change the option set for the venue (e.g. `acmsmall`).                                                                   |
| `apa7/`         | `apa7`            | `pdflatex`, `biber`, `pdflatex` ×2  | Bibliography goes through `biblatex`/biber, not `bibtex`.                                                                                             |
| `aps-aip/`      | `revtex4-2`       | `pdflatex`, `bibtex`, `pdflatex` ×2 | APS default (`aps,prb`); AIP journals use `[aip,jap]`.                                                                                                |
| `acs/`          | `achemso`         | `pdflatex`, `bibtex`, `pdflatex` ×2 | Journal name comes from the class option (`journal=jacsat`).                                                                                          |

The publisher classes ship with TeX Live `texlive-publishers` / MiKTeX
`acmart`, `ieeetran`, `elsarticle`, `els-cas-templates`, `llncs`, `apa7`,
`revtex`, `achemso`. Individual styles pull extra packages (for example
`acmart` needs `comment.sty`); if a package is missing, report it and install
nothing without the user's permission.

## Rules

- Keep the venue class and its options; do not swap `IEEEtran` for `article`
  just because it compiles faster.
- One manuscript per folder; do not merge two styles into one preamble.
- Metadata (authors, affiliations, emails, funding) only from the user.
- The bundled placeholder text is illustrative — replace it, never ship it.
- Check the venue's author guidelines before submission; these templates are
  starting points, not a compliance certificate.
