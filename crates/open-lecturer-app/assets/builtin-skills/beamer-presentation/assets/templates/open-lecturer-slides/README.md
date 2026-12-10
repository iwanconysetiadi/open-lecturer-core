# Open Lecturer Slides — LaTeX (Beamer)

Default presentation template. 16:9 Beamer deck authored on a fixed
160 × 90 mm TikZ canvas, so every slide is laid out in absolute millimetres
instead of Beamer's default layouts. Compile with XeLaTeX; two passes are
required because the canvas anchors to `current page`.

## Files

| File                   | Role                                                      |
| ---------------------- | --------------------------------------------------------- |
| `gaya.tex`             | Style layer: fonts, colours, canvas, helper macros        |
| `identitas.tex`        | Author and institute metadata (fill once per deck)        |
| `lecture.tex`          | Worked example, teal/blue palette (`00796B` / `0A4FD0`)   |
| `academic-seminar.tex` | Worked example, blue/violet palette (`0A4FD0` / `7B3FE4`) |

Copy `gaya.tex` and `identitas.tex` into the deck folder next to the main
`.tex`, then load them with relative paths:

```latex
\documentclass[aspectratio=169,11pt]{beamer}
\definecolor{aksen}{HTML}{00796B}    % primary accent
\definecolor{aksendua}{HTML}{0A4FD0} % secondary accent
\input{gaya}\input{identitas}
\begin{document}
\halamanjudul{PERTEMUAN 5}{Judul slide.}{Subjudul satu baris.}
```

`aksen` and `aksendua` must be defined **before** `\input{gaya}`; the style
layer does not define them so each deck can choose its palette.

## Palette

| Token      | Hex      | Use                                  |
| ---------- | -------- | ------------------------------------ |
| `tinta`    | `1D1D1F` | Body text, titles                    |
| `redup`    | `6E6E73` | Captions, footers, secondary text    |
| `kartu`    | `F5F5F7` | Neutral card fill                    |
| `aksen`    | per deck | Kicker, highlights, numbers mid-flow |
| `aksendua` | per deck | Gradient partner                     |

Background is white; glass/gradient panels use `\kotakwarna` (accent →
secondary gradient at 60°).

## Helpers

| Macro                                    | Purpose                                       |
| ---------------------------------------- | --------------------------------------------- |
| `\begin{kanvas}`                         | 160 × 90 mm coordinate canvas for one slide   |
| `\kepala{kicker}{title}`                 | Kicker at y=82, title at y=76.5               |
| `\kotak{x}{y}{x2}{y2}`                   | Neutral rounded card (`kartu`, 4 mm radius)   |
| `\kotakwarna{x}{y}{x2}{y2}`              | Accent gradient card                          |
| `\kaki{caption}`                         | Footer caption at left, frame number at right |
| `\halamanjudul{kicker}{title}{subtitle}` | Full cover slide                              |
| `\huruf{size}{leading}`                  | Font size/leading shorthand                   |

## Typography

Helvetica (`helvet`) with `\familydefault` set to sans, so the same metric
family is used everywhere. Cover title 30/34 bold, slide title 22/25 bold,
kicker 9/11 bold, body 11/16, footnote 6.5/8, large numbers 28–54 bold.

## Constraints

- Keep the canvas at 160 × 90 mm; do not mix in default Beamer frames
  without `[plain]` — they add their own margins and clash with the canvas.
- One message per slide. Prefer one large number, card row, or figure over
  a dense bullet list.
- Do not introduce a new palette or font without the user's instruction.
- Compile twice; check the second-pass PDF for overlap and clipping.
