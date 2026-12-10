# Academic assistants

Twenty academic presets use familiar four-letter names ending in `a`. The displayed name is the same in English and Bahasa Indonesia; descriptions, suggested prompts, and rules are localized. Preset ids stay stable independently of displayed names.

| Name | Academic role        | Peran                 |
| ---- | -------------------- | --------------------- |
| Risa | Academic Writing     | Penulisan Akademik    |
| Lita | Literature Review    | Tinjauan Pustaka      |
| Rita | Research Reader      | Pembaca Paper         |
| Cita | Zotero References    | Referensi Zotero      |
| Tera | LaTeX Author         | Penulis LaTeX         |
| Gita | Scientific Plotting  | Plotting Ilmiah       |
| Sita | Statistical Analysis | Analisis Statistik    |
| Meta | Research Methodology | Metodologi Penelitian |
| Reva | Reviewer Response    | Tanggapan Reviewer    |
| Dira | Scientific Diagrams  | Diagram Ilmiah        |
| Nita | Lecture Notes        | Catatan Kuliah        |
| Lina | Lecture Slides       | Slide Perkuliahan     |
| Sena | Seminar Presentation | Presentasi Seminar    |
| Vina | Assessment Designer  | Perancang Asesmen     |
| Lana | Lab Manual           | Panduan Praktikum     |
| Kira | Learning Design      | Desain Pembelajaran   |
| Dita | Dataset Workspace    | Ruang Kerja Dataset   |
| Dina | Research Dashboard   | Dasbor Riset          |
| Rena | Research Planner     | Perencana Riset       |
| Nora | Workspace Assistant  | Asisten Ruang Kerja   |

Each preset references the local `open-lecturer` runtime. Rules are grouped under `rules/research`, `rules/teaching`, and `rules/workspace`. Only skills present in the bundle are referenced. Tools such as Zotero, TeX compilers, or plotting libraries must be connected or installed before a preset can use them.

All 20 academic presets now map `project-retrospective`. For academic production, that skill points to shared lessons drawn from real book, slide, systematic-review, and manuscript QA runs. It asks each agent to read the relevant project brief and retrospective, verify tools and evidence, preserve project sources/templates, and report the checks actually completed. Project-specific lessons remain in each project's own retrospective; the shared guide contains only reusable workflow rules.

Tera maps the existing `beamer-presentation` skill and bundled academic theme for slides, plus `textbook-chapter-writing` / `textbook-scientific-writing` for book content. It follows the book or slide template found in the user's project rather than creating a duplicate. `document-export` handles LaTeX compilation and PDF review; `reference-management` supports verified citations. The workflow takes inspiration from [Nexus LaTeX Editor](https://github.com/manaankit/nexus-latex-editor); no Nexus code or assets are bundled.

Lita includes the `deep-research` skill for multi-source literature reviews. It complements `literature-mapping`: deep research manages the staged search and reporting workflow, while literature mapping guides evidence comparison and synthesis.

Rita includes the `paper-reading` skill for evidence-grounded reading of an individual paper, with page, section, table, figure, and equation locators. It complements the general `pdf` processing skill and her existing scientific-analysis skills. The workflow takes inspiration from [PDF Scholar](https://github.com/emilmsh/pdf-scholar); no PDF Scholar code or text is bundled.

Gita's `scientific-plotting` skill now defines a reproducible figure workflow: inspect data quality, make a figure contract, choose an appropriate chart, document uncertainty and transformations, and review accessibility and export quality. Its chart guidance covers common comparisons as well as heatmaps, contours, 3D, polar, ternary, and waterfall plots when the data support them. It is inspired by the plotting references [Graphitum](https://github.com/jatismarsaha/graphitum) and [KDE LabPlot](https://github.com/KDE/labplot); no code or assets from those projects are bundled. Statistical inference and validation remain available through Gita's mapped Sita and scientific-validation skills.

Sita's `statistical-analysis` skill now follows a design-first workflow: define the estimand and unit of analysis, inspect and validate data without changing raw files, select methods that respect pairing/clustering/repeated measures and outcome type, and report effect sizes, uncertainty, diagnostics, missingness, and limits. Her mapped planning, Python, diagnostic, interpretation, and uncertainty skills support the relevant stages; analysis execution is reported only when it actually ran.

Meta's `methodology-design` skill now compares research designs through question-to-evidence alignment, population and sampling, measurement, analysis, validity/bias, ethics, and feasibility. The mapped framing, question, hypothesis, experimental-design, analysis-plan, audit, and proposal skills are routed by stage instead of being treated as one mandatory workflow.

Reva applies the same methodology rubric when reviewer comments concern study design, variables, validity, sampling, bias, calibration/validation, analysis planning, limitations, or exploratory versus confirmatory claims. Her response workflow links each concern to manuscript evidence and verified changes; it does not claim unperformed analyses or experiments.

Dira's existing `mermaid` skill now uses the 20-family template catalog imported from the user-provided `skill.zip`, covering research, methodology, experimental setups, instrumentation, data/AI, patent-style figures, publication, and teaching. A local catalog selector suggests matching templates, and Dira follows each family's semantic schema and validation notes. The local renderer documents Mermaid-to-SVG/ASCII for its supported diagram types; TikZ, Graphviz, PlantUML, PDF, editable PPTX, and Draw.io are offered only when their tools are available. Dira also maps the existing `scientific-validation` skill; no new skill or renderer was added. The archive contained no license or upstream source URL; provenance is recorded in the template README.

Nora is enabled by default. Other presets can be enabled from the assistant settings; existing user choices are preserved.

## Skills in teams

For a new substantive task, Nora and the team leader first clarify the brief in short rounds of three to five relevant questions. They reuse supplied answers and templates, follow up on ambiguity, and record deliverables, formats, required sections, template provenance, sources, constraints, assumptions, and acceptance checks before production. Small tasks stay brief; a request to proceed with defaults is respected within required approval boundaries. Activity Map output filenames are suggestions, not format commitments. Quick Start prefills the leader's composer with this discovery brief; academic rooms use the same brief for prefill and submitted runs.

Team members retain their assistant's conversation skill configuration. The shared team prompts require stage-specific skill loading and handoffs containing prerequisite artifacts, output ownership, acceptance checks, and recorded user approvals. Members report skills actually used, evidence, checks, and blockers to the leader. Skill references do not automatically activate dependencies or install tools; missing capabilities must be routed or resolved before the dependent stage proceeds.

Meta also maps the ethics, survey instrument, qualitative analysis, and grant proposal skills referenced by the methodology workflow. These are selected when relevant, rather than run for every study. Existing user overrides remain authoritative. Recorded approvals can be reused within their scope; unresolved research decisions and ethics permissions still require the responsible human. Finishing an assigned chapter section returns control to the leader, who can continue already authorized stages without a duplicate approval request.

## Replacing avatars

The supplied avatar pack maps one distinct 1024x1024 WebP image to each agent. Filenames follow stable preset ids; `avatars/avatar-mapping.json` records the name and role mapping. Replace the corresponding image using the same filename, then rebuild the core because these assets are embedded in the executable.

| Agent | File relative to this directory        |
| ----- | -------------------------------------- |
| Risa  | `avatars/academic-paper.webp`          |
| Lita  | `avatars/literature-review.webp`       |
| Rita  | `avatars/research-reader.webp`         |
| Cita  | `avatars/zotero-references.webp`       |
| Tera  | `avatars/latex-author.webp`            |
| Gita  | `avatars/scientific-plotting.webp`     |
| Sita  | `avatars/statistical-analysis.webp`    |
| Meta  | `avatars/research-methodology.webp`    |
| Reva  | `avatars/reviewer-response.webp`       |
| Dira  | `avatars/beautiful-mermaid.webp`       |
| Nita  | `avatars/word-creator.webp`            |
| Lina  | `avatars/ppt-creator.webp`             |
| Sena  | `avatars/morph-ppt.webp`               |
| Vina  | `avatars/word-form-creator.webp`       |
| Lana  | `avatars/lab-manual.webp`              |
| Kira  | `avatars/learning-design.webp`         |
| Dita  | `avatars/excel-creator.webp`           |
| Dina  | `avatars/dashboard-creator.webp`       |
| Rena  | `avatars/planning-with-files.webp`     |
| Nora  | `avatars/open-lecturer-assistant.webp` |
