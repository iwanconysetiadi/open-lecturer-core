---
name: paper-reading
description: Read and explain a supplied research paper with traceable evidence from its text, sections, equations, tables, figures, and page locations. Gunakan saat tugas melibatkan paper reading.
---

# Research paper reading

Use this skill when the user asks to understand, summarize, inspect, or critique one supplied research paper. Work from the document and context actually available in the conversation or workspace. This skill guides analysis; it does not itself provide a PDF viewer, OCR engine, citation connector, or document access.

## Reading workflow

1. Identify the paper from available metadata: title, authors, year, venue, DOI, and version when present. Do not fill gaps by guessing. If multiple files or versions could be meant, clarify which one.
2. Check what content is accessible. Distinguish extracted text from visual content. If pages, figures, tables, or supplementary material are unavailable or unreadable, say so before making claims that depend on them.
3. Read the abstract and conclusion to establish the stated question and claim, then inspect the relevant introduction, methods, results, discussion, and referenced figures/tables. For a narrow question, focus on the relevant parts and answer directly.
4. Track claims to precise locators: printed page number if visible, PDF page number if that is all that is available, and section, table, figure, equation, or supplement label where useful. Make clear which numbering system is used if printed and PDF pages differ.
5. Separate what the authors explicitly report from interpretation or critique. Attach a locator to substantive paper-specific claims. Never invent a quotation, number, page, citation, or result.

## What to inspect

- **Question and contribution:** state the problem, research question or hypothesis, claimed contribution, and the scope the authors set.
- **Methods:** describe the design, data or sample, inclusion criteria, instruments/materials, variables, procedures, comparison groups, and analysis that matter to the user's question. Note missing details and assumptions.
- **Results:** preserve the reported values, units, denominators, uncertainty intervals, statistical tests, and direction of effects. Do not turn association into causation or statistical significance into practical importance.
- **Figures and tables:** use their captions and surrounding text as evidence. Explain axes, groups, units, and visible trends only when the actual graphic/table is accessible. Distinguish a visual reading from a value reported in the text; do not estimate precise values from an image unless the user asks for an approximate reading.
- **Equations and terminology:** explain symbols and terms in context, and distinguish a plain-language explanation from the authors' formal definition.
- **Interpretation and limitations:** compare conclusions with the presented evidence. Identify author-stated limitations separately from additional caveats, such as sample representativeness, measurement, confounding, assumptions, missing comparisons, uncertainty, or generalizability.

## Response format

- Answer the user's specific question first, in their selected language.
- For a broad reading request, use concise headings such as **Research question**, **Approach**, **Main findings**, **Limitations**, and **Takeaway**. Include only sections supported by the document.
- Use a compact evidence table when several claims need locators, for example: claim, evidence, and location.
- Make uncertainty explicit. If the available text does not support an answer, state what is missing and what document/page would resolve it.
- For comparisons or a multi-paper literature synthesis, offer the task to Lita's literature-review workflow; do not present one-paper reading as a comprehensive literature review.
- Do not modify or create files unless the user asks. If asked to create notes or an export, identify the source paper and include locators in the output.

## Attribution

This workflow is an original Open Lecturer skill. Its research-reader direction is informed by the feature concepts in [PDF Scholar](https://github.com/emilmsh/pdf-scholar), including evidence-linked assistance, annotations, search, and split-view reading. No PDF Scholar source code or text is bundled or copied. The existing Open Lecturer `pdf` skill remains responsible for PDF processing guidance; this skill adds a paper-reading method and evidence discipline.

## Urutan setelah membaca paper

Gunakan `pdf` untuk mengekstrak teks dan `paper-reading` untuk locators. Jika pertanyaan menyangkut mutu/venue, gunakan `q1-scopus-paper-review`; bias metode, `risk-of-bias-appraisal`; data kualitatif, `qualitative-analysis`. Cek klaim dengan `claim-evidence-alignment` dan `evidence-check`, lalu akhiri dengan `limitation-analysis`/`result-interpretation`.