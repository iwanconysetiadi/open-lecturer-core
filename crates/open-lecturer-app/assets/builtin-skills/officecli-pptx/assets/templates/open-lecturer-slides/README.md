# Open Lecturer Slides — PowerPoint

Default PowerPoint look for Open Lecturer decks: 16:9 (720 × 405 pt),
white background, one accent gradient per deck, neutral rounded cards and
Arial throughout. Two reference decks are bundled.

| File                    | Palette                         |
| ----------------------- | ------------------------------- |
| `lecture.pptx`          | teal `00796B` → blue `0A4FD0`   |
| `academic-seminar.pptx` | blue `0A4FD0` → violet `7B3FE4` |

Open them with `officecli view <file> text` / `officecli get <file> /` to
read exact geometry, or with PowerPoint to see the result.

## Design tokens (verified from the bundled decks)

| Token              | Value                                         |
| ------------------ | --------------------------------------------- |
| Slide size         | 720 × 405 pt (16:9)                           |
| Theme colours      | dk1 `1D1D1F`, dk2 `6E6E73`, lt2 `F5F5F7`      |
| Accent 1 / 2       | per deck (see table above)                    |
| Typeface           | Arial, regular and bold                       |
| Kicker             | 14 pt bold, accent colour                     |
| Slide title        | 32 pt bold, `1D1D1F`                          |
| Body               | 17 pt (min 18 pt for new copy)                |
| Caption / footer   | 10 pt, `6E6E73`                               |
| Card corner radius | roundRect, adj ≈ 18824 (≈ 4 mm)               |
| Card fill          | `F5F5F7`, no outline                          |
| Accent panel       | linear gradient accent → accent2, radius 4 mm |
| Cover motif        | baked image: concentric rings on the panel    |
| Slide number       | bottom-right, 10 pt, `6E6E73`                 |

## How to use

These decks are shape-positioned (not placeholder-layout) examples, so use
them in one of two ways:

1. **Fixed deck length** — copy the closest example, then rewrite the text
   of existing shapes with `officecli set` and delete slides you do not
   need. The theme, master, and gradients survive because the file itself
   is kept.
2. **New slides** — build the slide with `officecli add`, reusing the
   tokens above: same margins (54 pt left/right), same card geometry, same
   type scale, same accent pair. Do not mix a second palette in.

`officecli dump` → `officecli batch` is **not** a reliable slide-duplication
path for these decks (absolute shape paths and `raw-set` parts collide; a
tested replay failed atomically). Add a fresh slide and draw its shapes from
the token table instead.

## Constraints

- One idea per slide; title at least 2× body size.
- The bundled decks measure title 32 pt / body 17 pt. Those are the values
  the examples actually use; do not silently drift to another scale. If a
  new slide needs more room, split it rather than shrinking type.
- Never introduce a third accent colour or a second typeface.
- Keep the accent gradient to one large panel per slide, not as text fill.
- Run a visual check (`officecli view <file> annotated`) before delivering.
