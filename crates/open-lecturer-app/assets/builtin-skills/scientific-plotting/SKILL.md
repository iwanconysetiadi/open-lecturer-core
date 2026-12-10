---
name: scientific-plotting
description: Plan, analyze, and produce reproducible scientific plots from supplied data, with appropriate statistics, uncertainty, and publication-ready export guidance. Gunakan saat tugas melibatkan scientific plotting.
---

# Scientific plotting

## Purpose

Turn a research question and dataset into a clear, honest, reproducible figure. Choose a plot because it answers the question; do not make a chart merely because a template is available. This skill guides analysis and plotting work. It does not itself install a plotting library, launch a desktop application, or guarantee that a requested format can be exported in the current environment.

## When to use

Use for exploratory and publication figures, including scatter and line plots, distributions, categorical comparisons, time series, calibration, residuals, uncertainty plots, parameter sweeps, and multi-panel figures. For deeper statistical inference, use the mapped statistical-analysis and scientific-validation skills as appropriate.

## Before plotting

Establish a compact **figure contract**:

- research question and intended reader;
- data source and the file/sheet/table used;
- variables, units, groups, sample size, and observational unit;
- whether values are raw, aggregated, normalized, transformed, or modeled;
- uncertainty meaning (SD, SE, confidence interval, credible interval, measurement uncertainty, or other);
- required layout, dimensions, accessibility needs, and export formats.

Inspect column names, data types, missingness, duplicate records, ranges, units, category levels, and time/order fields before choosing a visual. Preserve raw data. Keep filtering, aggregation, exclusions, unit conversions, and transformations explicit and reversible. If an ambiguity could change the conclusion, ask; otherwise make a clearly labeled exploratory draft and state the assumption.

## Choose the visual form

Match the chart to the variable types and question:

| Question or data shape                     | Starting point                                   | Check                                                                 |
| ------------------------------------------ | ------------------------------------------------ | --------------------------------------------------------------------- |
| Relationship between two numeric variables | Scatter plot                                     | Show observations; add a fitted curve only when justified             |
| Change over ordered time or condition      | Line with points                                 | Preserve order and sampling gaps; do not connect unrelated categories |
| Distribution                               | Histogram, density, ECDF, or box/violin plot     | State binning or summary definition; show sample size where useful    |
| Compare groups                             | Strip/swarm plus summary, or interval plot       | Avoid hiding individual observations behind bars                      |
| Repeated measures or paired samples        | Paired points/lines or an appropriate model plot | Preserve pairing and subject structure                                |
| Model fit or calibration                   | Data with fit and uncertainty; residual panel    | Report model, fit range, and residual diagnostic                      |
| Multiple outcomes or conditions            | Small multiples or a clearly organized panel     | Keep scales comparable when comparison depends on them                |

These are starting points, not rigid rules. Use bars for quantities with a meaningful zero/baseline or for clearly defined summaries; explain the summary and show uncertainty or individual observations when appropriate. Avoid 3D, decorative effects, unnecessary dual axes, unexplained smoothing, and truncated ranges that exaggerate differences.

## Extended scientific plot families

Select these only when the data structure and research question support them:

- **Heatmap or image plot:** a regularly indexed 2D grid, matrix, or spatial field. State what each axis and color value represents; include a color bar with units and a meaningful range. Do not interpolate across missing cells without disclosure.
- **Contour plot:** levels of a continuous response over two numeric dimensions. Define contour levels and interpolation; show measured points or grid resolution when needed to distinguish observation from interpolation.
- **3D surface or scatter:** a meaningful response over two predictors when depth adds information. Prefer an accompanying 2D projection or contour view if perspective hides values; do not use 3D for decoration.
- **Polar plot:** angle is a real cyclic variable, such as direction or phase. State the angular convention and zero direction.
- **Ternary plot:** three nonnegative components constrained to a constant total. Verify normalization and explain the vertices and scale.
- **Waterfall/stacked profile:** ordered spectra, profiles, or time slices. Make offsets and normalization explicit; avoid implying that vertical offset is measured magnitude.
- **Bubble/size encoding:** a third numeric variable represented by marker area or radius. Specify which mapping is used and keep size differences perceptible.
- **Small multiples:** repeated measurements over groups, locations, or conditions. Keep panel ordering and scales explicit; share axes only when direct comparison is intended.

For binned displays, record bin width/edges and whether counts are raw, normalized, or density. For interpolated fields, disclose the method and distinguish measured samples from estimated regions. For maps, spectrograms, or image-like data, preserve coordinate orientation and spatial/time scale.

## Analysis and visual encoding

- Label every axis with quantity and unit. Define abbreviations, transformations, normalization, and reference levels in the caption.
- Use color, shape, and line style consistently. Do not rely on color alone; check contrast, color-vision accessibility, and grayscale legibility where relevant.
- Make sample size and aggregation level visible when they affect interpretation. Do not imply independent observations when data are clustered or repeated.
- For error bars or bands, name what they represent and how they were calculated. Do not use SD, SE, and confidence intervals interchangeably.
- State the model or summary behind a trend line. Report relevant fit parameters and uncertainty only when actually computed; do not infer statistical significance from visual overlap.
- Use log scales only when appropriate to the measurement and question; label them clearly and explain handling of zero/negative values.
- Keep a reasonable number of series and annotations. Use direct labels or a legible legend, sensible tick density, and enough whitespace for the figure's intended size.
- For multi-panel layouts, use consistent units, scales, panel labels, and a reading order. Do not compare panels with different scales as if they shared one.

## Reproducible workflow

1. Inspect the dataset and report data-quality issues that affect the plot.
2. Confirm the figure contract and choose chart type(s), encodings, and statistical summaries.
3. Create a draft using only available tools and dependencies. Keep source data unchanged.
4. Record the script/notebook, software/library versions if available, data source, transformations, parameters, random seed when relevant, and export settings.
5. Review the rendered result at its intended dimensions. Check labels, units, clipped content, missing groups, uncertainty, legends, axis range, visual accessibility, and agreement with the source data.
6. Export only requested formats. Prefer a vector format (SVG/PDF) for line art when supported; use raster formats at an appropriate resolution for pixel-based imagery or when requested. Never claim a format was produced unless the export succeeded.

## Output contract

When files are requested and the environment supports them, provide:

- the figure in the requested format(s);
- its editable source (script or notebook) when requested or useful for continued work;
- a concise caption stating the variables, units, groups, sample size/summary, uncertainty definition, and transformations needed to interpret it;
- a brief provenance note with the source data and any important exclusions or assumptions.

Do not create an arbitrary directory tree or extra export formats. For a chat-only request, return the plot plan, interpretation, or code appropriate to the request without claiming to have rendered a figure.

## Quality and integrity checks

Before delivery, verify that plotted values correspond to the selected data; units are dimensionally consistent; sorting/grouping is intentional; missing or excluded data are disclosed; uncertainty is correctly described; the chosen range does not hide meaningful values; and the caption does not claim more than the analysis supports. Separate descriptive observations from statistical inference. Flag limitations and assumptions. Do not fabricate measurements, error bars, fits, significance, or tool execution.

## Handoff to other assistants

Use Gita for plot design, rendering, and figure quality. For inferential tests or model choice, bring in Sita's statistical-analysis workflow; for parameter estimation, use the curve-fitting skill; for checking scientific claims and dimensions, use scientific-validation. Keep the dataset and figure contract consistent across handoffs.

## Inspiration and attribution

This Open Lecturer skill is an original workflow informed by the user's requested plotting references: [Graphitum](https://github.com/jatismarsaha/graphitum) and [KDE LabPlot](https://github.com/KDE/labplot). The goal is to adapt useful scientific-plotting ideas to Open Lecturer's existing stack and Python-oriented workflow. No source code, assets, or documentation from those projects is bundled or copied. LabPlot describes itself as data-visualization and analysis software and lists plotting, statistics, fitting, notebooks, and data import/export among its project capabilities; that describes LabPlot, not functionality already present in Open Lecturer.
