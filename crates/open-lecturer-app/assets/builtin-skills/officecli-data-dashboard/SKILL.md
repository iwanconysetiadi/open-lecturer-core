---
name: officecli-data-dashboard
description: "Use this skill to build a multi-element Excel dashboard â€” Dashboard sheet on open, multiple formula-driven KPI cards, multiple charts, sparklines, and conditional formatting â€” from CSV or tabular input. Trigger on: 'dashboard', 'KPI dashboard', 'analytics dashboard', 'executive dashboard', 'metrics dashboard', 'CSV to dashboard', 'data visualization'. Output is a single .xlsx. Scene-layer on officecli-xlsx: inherits every xlsx hard rule. DO NOT invoke for: a single budget tracker / one-sheet CSV-with-formatting (use xlsx), a 3-statement / DCF / LBO financial model (use financial-model), a weekly report with â‰¤ 1 chart and < 10 rows (use xlsx)."
---

> **âš ï¸ Platform note â€” read before running any command.** The shell snippets in this skill are written for **macOS / Linux** (bash/zsh). Always check which OS you are on first. On **Windows** do **not** run them verbatim â€” the underlying tool/CLI commands are usually cross-platform, but the surrounding shell syntax is not. Translate it to PowerShell before running:
>
> | bash (macOS / Linux)                | PowerShell (Windows)                                                                |
> | ----------------------------------- | ----------------------------------------------------------------------------------- |
> | `a && b`                            | run as two steps, or `a; if ($?) { b }`                                             |
> | `cat <<'EOF' \| tool â€¦` (heredoc) | write the text to a temp file, then pipe/pass that file to the tool                 |
> | `VAR=$(cmd)` â€¦ `$VAR`             | `$VAR = cmd` â€¦ `$VAR`                                                             |
> | `cmd > /dev/null`                   | `cmd > $null`                                                                       |
> | `â€¦ \| grep PAT`                   | `â€¦ \| Select-String PAT`                                                          |
> | `â€¦ \| jq â€¦`                     | `â€¦ \| ConvertFrom-Json`, then read the fields                                     |
> | `python3 x.py`                      | `python x.py` (or `py x.py`)                                                        |
> | `~/dir`, `/tmp`                     | `$env:USERPROFILE\dir`, `$env:TEMP`                                                 |
> | `cp` / `mkdir -p` / `rm -rf`        | `Copy-Item` / `New-Item -ItemType Directory -Force` / `Remove-Item -Recurse -Force` |
>
> If a command has no obvious Windows equivalent, prefer the built-in file/HTTP tools over raw shell.

# Data Dashboard (scene-layer on officecli-xlsx)

A dashboard is not "a spreadsheet with charts". It is a composition: **one Dashboard sheet the user lands on** with formula-driven KPI cards, cell-range-linked charts, sparklines, and semantic conditional formatting. Everything else (raw data, aggregations) is upstream infrastructure the user should never need to open. This skill teaches the composition pattern. Everything about the xlsx engine â€” cells, formulas, batch JSON, shell quoting, validate, HTML preview â€” comes from `officecli-xlsx` and is not re-taught here.

## Setup

If `officecli` is missing:

- **macOS / Linux**: `curl -fsSL https://d.officecli.ai/install.sh | bash`
- **Windows (PowerShell)**: `irm https://d.officecli.ai/install.ps1 | iex`

Verify with `officecli --version` (open a new terminal if PATH hasn't picked up). If install fails, download a binary from https://github.com/iOfficeAI/OfficeCLI/releases.

## âš ï¸ Help-First Rule

**When a prop name, enum value, or alias is uncertain, consult help before guessing.**

```bash
officecli help xlsx                          # element list
officecli help xlsx chart                    # full schema for charts
officecli help xlsx sparkline                # sparklines
officecli help xlsx conditionalformatting    # all CF rule types
```

Help reflects the installed CLI version. When this skill and help disagree, **help wins**. DeferredAddKeys (`combosplit`, `holesize`) work on `add` only â€” see Reference.

## Mental Model & Inheritance

This skill **inherits every xlsx hard rule** from `officecli-xlsx` â€” shell quoting, zero formula errors, visual delivery floor, batch JSON shape (`{"command":"set"|"add","path":...,"props":{...}}` â€” key is `command`, NOT `action`), batch JSON dotted-name rule, chart data-feed forms, batch+resident limits, `validate` discipline. Read officecli-xlsx first; honour those rules, do not re-teach them here.

**Reverse handoff â€” do NOT use this skill when:**

- The ask is a **single-sheet CSV-with-formatting tracker** (no Dashboard sheet, no KPI cards, â‰¤ 1 chart) â†’ go back to `officecli-xlsx`.
- The ask is a **3-statement / DCF / LBO financial model** with blue-inputs / black-formulas / cross-sheet drivers â†’ use `officecli-financial-model`.
- The ask is a **weekly status report** with one SUMIF summary and one chart over < 10 rows â†’ `officecli-xlsx`.

This skill only accepts: "a Dashboard sheet the user opens first, multiple KPI cards, multiple charts, some CF / sparklines".

## Shell & Execution Discipline

â†’ see officecli-xlsx Â§Shell & Execution Discipline for the baseline (quoting, heredoc for `!`, incremental execution).

Two increments specific to dashboards:

- **Long chart `add` commands exceed 180 chars.** Always split across lines with trailing `\`; never pack a chart command onto a single line. The longer the command, the higher the chance a shell-escape bug hides inside it.
- **Multi-instance counts use `query --json | jq length`, never `raw-get | grep -c`.** Example: `officecli query "$FILE" chart --json | jq '.data.results | length'` for "how many charts do I have?".

## Core Principles

Five non-negotiable principles. If any one is violated the output is not a dashboard, it is a spreadsheet that happens to have a chart.

1. **Formula-driven KPIs.** Every KPI value on the Dashboard sheet is a formula â€” `SUM`, `AVERAGE`, `IFERROR((...-...)/...,0)`, whatever â€” referring to cells on the Data / Summary sheet. Never hardcode a computed number. When the underlying data changes tomorrow, KPIs update on open.

2. **Cell-range references for charts.** Every chart series reads from a cell range: `series1.values="Sheet1!B2:B13"`. Inline `data="Revenue:100,200,300"` is for a 5-minute demo, not a delivered dashboard. The one exception: data requires an aggregation Excel cannot express (rare) â€” document the exception in a comment cell.

3. **Dashboard-first architecture.** KPI label cells, KPI value cells, charts, sparklines all live on the **Dashboard** sheet â€” the single sheet a user lands on. Raw imports and `SUMIFS` rollups live on Data / Summary sheets, upstream of the Dashboard. The user should never need to switch tabs to find the answer.

4. **Visible cells only for chart sources.** LibreOffice does not evaluate formulas in hidden columns or hidden sheets at render time. A chart whose `series1.values` points at a hidden-column `SUMIFS` renders blank. Pattern: aggregate into a **visible** Summary sheet, point charts at Summary cells, hide only helper columns that are not chart sources.

5. **Data-size-aware complexity.** A 10-row dataset does not get 5 KPIs and 4 charts. A 200-row dataset does not get 1 KPI and 1 chart. Scale up the composition with the input (table in Â§Design Ideas). Overbuilding is as wrong as underbuilding.

## Requirements

All `officecli-xlsx` requirements apply (â†’ see officecli-xlsx Â§Requirements for Outputs). Dashboards add these:

- **Dashboard sheet is the active tab on open.** Confirm 0-based sheet index with `officecli query "$FILE" sheet` BEFORE filling `activeTab="N"`. Never guess the index.
- **`calc.fullCalcOnLoad=true`.** Set via `officecli set "$FILE" / --prop calc.fullCalcOnLoad=true`. Do NOT `raw-set` `<calcPr>` â€” it produces duplicate elements that fail validate.
- **Refresh downstream cachedValue after every upstream edit.** `fullCalcOnLoad=true` schedules runtime recalc only; it does NOT refresh build-time `cachedValue`. After `set B=100 â†’ set E==B+D â†’ fix B=150`, E is stale until you re-issue E's formula (or close/reopen). Stale cache ships "Net Change = 0" to the board.
- **Every chart has a descriptive title and every series has a name.** `"Series1"` in a legend is unfinished work.
- **Every KPI value cell has a formula.** Verifiable: `officecli query "$FILE" 'Dashboard!:has(formula)' --json | jq '.data.results | length'` should equal your planned KPI count.
- **Header row fill on every data sheet.** Data sheet, Summary sheet, and any secondary data sheet need row 1 filled (e.g., `fill=1F3864 + font.color=FFFFFF + font.bold=true`).
- **10+ rows on Data sheet â†’ â‰¥ 1 CF rule on a numeric column.** A 20-row table with zero visual scanning aid is a quality miss.
- **Dashboard value columns sized to the widest expected cachedValue â€” not a fixed 22.** Rule of thumb at 24pt bold + currency numFmt: `width â‰ˆ ceil((visible_chars + 2) Ã— 1.3)`. A KPI holding `Â¥1,958,414,250` (14 visible chars with currency + commas) needs `width â‰¥ 28`; a 4-digit KPI still needs `width â‰¥ 22` as the floor. Hardcoding `22` for a 10+ digit KPI is how `###` ships to the user.
- **Sparkline row height â‰¥ 20.** A sparkline in a default 15pt row is a flat squiggle â€” set `/Dashboard/row[N] height=22` (or 24 when paired with a 24pt KPI value cell in the same row).
- **Print deliverables set `_xlnm.Print_Area` scoped to Dashboard** + hide non-Dashboard sheets + add `<pageSetup fitToPage/>`. Without all three, the print pipeline emits every sheet and Dashboard lands on page 2+. See Â§Print-ready delivery for the exact commands.

## Quick Start

Minimal viable dashboard: 12-month revenue CSV â†’ 4 KPIs + 1 line chart + activeTab + fullCalcOnLoad. Adapt the numbers, don't copy-paste blind. Broken into phases so a single failed phase is obvious.

**Phase 1 â€” Data sheet: create, import, format.**

```bash
FILE=my_dashboard.xlsx
officecli create "$FILE"
officecli import "$FILE" /Sheet1 --file sales.csv --header
officecli set "$FILE" '/Sheet1/col[A]' --prop width=12
officecli set "$FILE" '/Sheet1/col[B]' --prop width=15
officecli set "$FILE" '/Sheet1/B2:B13' --prop numFmt='$#,##0'
officecli set "$FILE" '/Sheet1/A1:B1' --prop fill=1F3864 --prop font.color=FFFFFF --prop font.bold=true
```

**Phase 2 â€” Dashboard sheet + one KPI card.**

```bash
officecli add "$FILE" / --type sheet --prop name=Dashboard
officecli set "$FILE" '/Dashboard/col[A]' --prop width=22
officecli set "$FILE" '/Dashboard/col[B]' --prop width=12
officecli set "$FILE" /Dashboard/A1 --prop value="Total Revenue" --prop font.size=9 --prop font.color=666666 --prop bold=true
officecli set "$FILE" /Dashboard/A2 --prop 'formula==SUM(Sheet1!B2:B13)' --prop numFmt='$#,##0' --prop font.size=24 --prop bold=true --prop font.color=2E7D32
```

**Phase 3 â€” Sparkline + chart.**

```bash
officecli add "$FILE" /Dashboard --type sparkline --prop cell=B2 --prop range='Sheet1!B2:B13' --prop type=line --prop color=4472C4 --prop highPoint=true --prop highMarkerColor=FF0000
officecli add "$FILE" /Dashboard --type chart \
  --prop chartType=line \
  --prop title="Revenue Trend" \
  --prop series1.name="Revenue" \
  --prop series1.values='Sheet1!B2:B13' \
  --prop series1.categories='Sheet1!A2:A13' \
  --prop preset=dashboard --prop axisNumFmt='$#,##0' \
  --prop x=0 --prop y=5 --prop width=10 --prop height=15
```

**Phase 4 â€” fullCalcOnLoad â†’ activeTab (LAST) â†’ close â†’ validate.**

```bash
officecli set "$FILE" / --prop calc.fullCalcOnLoad=true

# Resolve Dashboard's 0-based index from the actual sheet list â€” never hardcode.
DASH_IDX=$(officecli query "$FILE" sheet --json \
  | jq '[.data.results[].path] | index("/Dashboard")')
officecli raw-set "$FILE" /workbook --xpath "//x:sheets" --action insertbefore \
  --xml "<bookViews xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><workbookView activeTab=\"$DASH_IDX\" /></bookViews>"
officecli close "$FILE"
officecli validate "$FILE"
```

Verified end-to-end on a 12-row revenue CSV: `validate` reports no errors, Dashboard opens first, `Dashboard/A2.cachedValue` resolves (2,075,000 for the test data), chart renders with values linked.

## Design Ideas

Options, not templates. The user's data and audience drive the choices.

### Layout patterns (pick one, stay consistent)

**Pattern 1 â€” executive summary** (board packs): KPI strip A1:H4, charts stack from row 6.

```
â”Œ KPI1 â”‚ KPI2 â”‚ KPI3 â”‚ KPI4 â”  rows 1-4
â”œâ”€â”€â”€â”€â”€â”€â”´â”€â”€â”€â”€â”€â”€â”´â”€â”€â”€â”€â”€â”€â”´â”€â”€â”€â”€â”€â”€â”¤
â”‚     Chart 1 (wide)        â”‚  rows 6-18
â”œâ”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”¬â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”¤
â”‚   Chart 2     â”‚  Chart 3  â”‚  rows 20-32
```

**Pattern 2 â€” ops console** (live ops): KPIs down A:B, charts fill C:L.

```
â”‚ KPI1 â”‚                   â”‚
â”‚ KPI2 â”‚    Chart 1        â”‚  rows 1-12
â”‚ KPI3 â”‚                   â”‚
â”‚ KPI4 â”œâ”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”¤
â”‚ KPI5 â”‚    Chart 2        â”‚  rows 14-26
```

**Pattern 3 â€” scorecard** (â‰¥ 6 KPIs, no dominant chart): grid of 2Ã—3 cards (label / value / sparkline).

```
â”‚ KPI1 â”‚ KPI2 â”‚ KPI3 â”‚  rows 1-4
â”‚ KPI4 â”‚ KPI5 â”‚ KPI6 â”‚  rows 5-8
```

### Complexity scaling by data size

| Rows     | KPIs  | Charts | Sparklines                     | CF rules | Preset      |
| -------- | ----- | ------ | ------------------------------ | -------- | ----------- |
| < 10     | 1â€“2 | 1      | skip                           | 0â€“1    | `minimal`   |
| 10â€“50  | 2â€“3 | 2      | only if sequential time-series | 1â€“2    | `dashboard` |
| 50â€“200 | 3â€“5 | 2â€“3  | only if sequential time-series | 2â€“3    | `dashboard` |
| 200+     | 3â€“5 | 3      | only if sequential time-series | 3â€“4    | `dashboard` |

### Chart type selection

| Data pattern                               | Chart type                               | Notes                                                                               |
| ------------------------------------------ | ---------------------------------------- | ----------------------------------------------------------------------------------- |
| Trend over time, one series                | `line`                                   | Add `trendline=linear` to show direction on noisy series                            |
| Trend over time, multiple components       | `line` (multi-series) or `columnStacked` | Stacked when components sum to a meaningful total                                   |
| Comparison across categories in time order | `column`                                 | Not `bar` â€” horizontal bars break left-to-right time reading                      |
| Part-of-whole breakdown                    | `doughnut`                               | Prefer over `pie`: `chartType=pie` has a known LibreOffice blank-render regression  |
| Budget vs actual                           | `combo` with `combosplit=1`              | First series as bars, rest as lines                                                 |
| Correlation                                | `scatter`                                | X-axis via `categories` / `series1.categories` â€” `series1.xValues` is UNSUPPORTED |

### Preset options

`--prop preset=<name>` on every chart. Options: `minimal`, `dashboard`, `corporate`, `magazine`, `colorful`, `monochrome`, `dark`. Pick one and stay consistent across all charts on a single Dashboard â€” mixing presets reads as accidental.

### Conditional formatting â€” semantic colors

Four CF rule types; each uses `--type <shorthand>` at `add` time:

| Intent                       | `--type`     | Typical props                                                                                                                                               |
| ---------------------------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Magnitude bar (sales, spend) | `databar`    | `sqref=B2:B13 color=4472C4` â€” explicit `min=0 max=<plausible>` recommended for predictable scaling, but omitting them is valid (defaults to data min/max) |
| Heat map (rates, growth)     | `colorscale` | `sqref=D2:D13 mincolor=FFCDD2 midcolor=FFFFFF maxcolor=C8E6C9`                                                                                              |
| Status indicator             | `iconset`    | `sqref=E2:E13 iconset=3Arrows` â€” see help for the full enum                                                                                               |
| Custom business rule         | `formulacf`  | `sqref=B2:B13 'formula=$B2>=100000' fill=C8E6C9 font.color=2E7D32` â€” `font.bold` works on CF too                                                          |

Semantic colors to stay consistent within a dashboard:

- good / positive: fill `C8E6C9`, font `2E7D32`
- bad / negative: fill `FFCDD2`, font `C62828`
- neutral: fill `F5F5F5`, font `666666`

### KPI card anatomy

A card is a label cell + a value cell. The label is small gray (font.size=9, font.color=666666, bold); the value is large bold (font.size=24, bold=true, numFmt, font.color signals tone). One row of light fill (e.g. `F0F4FF`) across the card area gives the "card" read without building merged-cell scaffolds. Value column width must be sized to the largest cachedValue â€” never narrower than 22, often 26â€“32 for 8+ digit currency (see Requirements).

### Chart width budget by title length

At the `dashboard` preset's default title font, the chart plot-box width (in column units) must stay ahead of the title string, or the title clips mid-word. Rule of thumb: `chart.width â‰¥ ceil(title.length Ã— 0.18)`. A 35-character title ("Department: Year-End Headcount vs Attrition Rate") needs `width â‰¥ 7`; be safer and use 10â€“12. If the anchor cannot be widened, shorten the title to â‰¤ 25 characters â€” clipped titles in a board-ready deliverable are indefensible.

`officecli get chart[N]` exposes numeric `width` (e.g. `width=480pt`) alongside `anchor` (e.g. `"A6:K21"`) at `.data.results[0].format`. Either is usable for Gate 2 â€” derive column span from anchor letters (Aâ†’K = 10 cols) when you need a column-unit budget.

### Print-ready delivery (board-pack / investor-send / one-pager)

Triggers: ask contains "print" / "ä¸€é¡µ" / "è‘£äº‹ä¼š" / "æŠ•èµ„äºº". Four artefacts on the Dashboard sheet; non-Dashboard sheets hidden so the print pipeline emits one page only.

```bash
# 1. Print_Area scoped to Dashboard (xlnm convention).
officecli add "$FILE" / --type namedrange --prop name=_xlnm.Print_Area --prop scope=Dashboard --prop 'refersTo=Dashboard!$A$1:$H$36'
# 2. fit-to-page on Dashboard.
officecli raw-set "$FILE" /Dashboard --xpath "//x:worksheet" --action prepend --xml '<sheetPr xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><pageSetUpPr fitToPage="1"/></sheetPr>'
# 3. Landscape page setup.
officecli raw-set "$FILE" /Dashboard --xpath "//x:sheetData" --action insertafter --xml '<pageSetup orientation="landscape" paperSize="9" fitToWidth="1" fitToHeight="1"/>'
# 4. Hide non-Dashboard sheets â€” Print_Area scope alone does NOT stop the print pipeline from emitting every visible sheet.
for S in Sheet1 Summary; do
  officecli raw-set "$FILE" /workbook --xpath "//x:sheet[@name='$S']" --action setattr --xml "state=hidden" || true
done
```

Delete any `Print_Area` set on Data / Summary sheets â€” conflicting scopes emit multi-page output.

## QA (REQUIRED â€” Delivery Gate)

**Assume there are problems. Your job is to find them.** A chart that was rendered does not mean a chart that was meaningful. "validate pass" is not delivery; "the Dashboard sheet reads like someone who knows the business made it" is delivery.

### Minimum cycle before "done"

Inherit the xlsx baseline (`view issues`, formula error queries, `validate`, HTML preview scan): â†’ see officecli-xlsx Â§QA minimum cycle.

Then run the dashboard-specific Delivery Gates. Each gate uses **COUNT-then-if** pattern with a `.data.*` wrapper â€” never chain `&& echo OK || echo FAIL`.

**Gate 1 â€” KPI formula coverage.** Every planned KPI cell must carry a formula. Adjust `-lt 2` to your plan (4 KPIs â†’ `-lt 4`).

```bash
KPI_FORMULAS=$(officecli query "$FILE" 'Dashboard!:has(formula)' --json | jq '.data.results | length')
[ "$KPI_FORMULAS" -lt 2 ] && { echo "REJECT Gate 1: $KPI_FORMULAS formula cells on Dashboard"; exit 1; }
```

**Gate 2 â€” Chart count matches plan, every chart has data + plausible title width.**

```bash
CHART_COUNT=$(officecli query "$FILE" chart --json | jq '.data.results | length')
[ "$CHART_COUNT" -lt 1 ] && { echo "REJECT Gate 2: zero charts"; exit 1; }
col_num () { local c=$1 n=0; for ((k=0;k<${#c};k++)); do n=$((n*26+$(printf '%d' "'${c:$k:1}")-64)); done; echo "$n"; }
for i in $(seq 1 "$CHART_COUNT"); do
  JSON=$(officecli get "$FILE" "/Dashboard/chart[$i]" --json)
  SC=$(echo "$JSON" | jq -r '.data.results[0].format.seriesCount // 0')
  TITLE=$(echo "$JSON" | jq -r '.data.results[0].format.title // ""')
  ANCHOR=$(echo "$JSON" | jq -r '.data.results[0].format.anchor // ""')
  [ "$SC" = "0" ] || [ -z "$TITLE" ] && { echo "REJECT Gate 2: chart[$i] seriesCount=$SC title='$TITLE'"; exit 1; }
  [ -z "$ANCHOR" ] && continue
  LCOL=$(echo "${ANCHOR%%:*}" | sed 's/[0-9]*$//'); RCOL=$(echo "${ANCHOR##*:}" | sed 's/[0-9]*$//')
  SPAN=$(( $(col_num "$RCOL") - $(col_num "$LCOL") + 1 ))
  MIN=$(( (${#TITLE} * 18 + 99) / 100 ))
  [ "$SPAN" -lt "$MIN" ] && { echo "REJECT Gate 2: chart[$i] title=${#TITLE} chars needs width â‰¥ $MIN, anchor spans $SPAN"; exit 1; }
done
```

Narrower titles at preset `minimal` / `magazine` may clip earlier than the 0.18 factor â€” spot-check.

**Gate 3 â€” Chart series names populated (no "Series1" in legend).**

```bash
for i in $(seq 1 "$CHART_COUNT"); do
  BAD=$(officecli get "$FILE" "/Dashboard/chart[$i]" --json | jq '[.data.results[0].children[]? | select(.type == "series") | select((.format.name // "") | test("^Series[0-9]+$"; "i"))] | length')
  [ "$BAD" -gt 0 ] && { echo "REJECT Gate 3: chart[$i] has $BAD auto-named series"; exit 1; }
done
```

**Gate 4 â€” CF rules on Data sheet (10+ rows).**

```bash
CF_COUNT=$(officecli query "$FILE" conditionalformatting --json | jq '.data.results | length')
[ "$CF_COUNT" -lt 1 ] && { echo "REJECT Gate 4: zero CF rules on 10+ row data sheet"; exit 1; }
```

Note: `query conditionalformatting` is the canonical element name; `query cf` returns 0 (not an alias).

**Gate 5 â€” activeTab and fullCalcOnLoad set.** Compare against real Dashboard index (Dashboard-at-index-0 is a true pass).

```bash
DASH_IDX=$(officecli query "$FILE" sheet --json | jq '[.data.results[].path] | index("/Dashboard")')
ACTIVE=$(officecli get "$FILE" /workbook --json | jq '.data.results[0].format.activeTab // -1')
FULLCALC=$(officecli get "$FILE" /workbook --json | jq -r '.data.results[0].format["calc.fullCalcOnLoad"] // false')
[ "$ACTIVE" != "$DASH_IDX" ] && { echo "REJECT Gate 5: activeTab=$ACTIVE Dashboard=$DASH_IDX"; exit 1; }
[ "$FULLCALC" != "true" ] && { echo "REJECT Gate 5: calc.fullCalcOnLoad=$FULLCALC â€” stale caches will ship"; exit 1; }
```

**Gate 6 â€” Placeholder sweep.** No build-time tokens in rendered output.

```bash
LEAKS=$(officecli view "$FILE" text 2>/dev/null | grep -niE '\{\{|\$fy\$|<TODO>|xxxx|TBD' | wc -l | tr -d ' ')
[ "$LEAKS" -gt 0 ] && { echo "REJECT Gate 6: $LEAKS placeholder tokens"; exit 1; }
```

**Gate 7 â€” Visual delivery floor (ported from xlsx).** Run `officecli view "$FILE" html` and Read the returned HTML path. Confirm:

- No `###` in any Dashboard or Data cell (columns too narrow).
- No truncated KPI labels, sheet tab names, or chart titles.
- No placeholder tokens rendered as text (`$fy$24`, `{var}`, `<TODO>`, `xxxx`).
- Pie / doughnut slices render with distinct fill colors (if collapsed in LibreOffice, verify in the user's target viewer before declaring broken â€” â†’ see officecli-xlsx Â§Known Issues/Renderer caveats).
- No empty chart anchors â€” every chart has a visible, plausible plot.
- Dashboard sheet opens first (tab highlighted, active area scrolled to top).

If `view html` is blocked (renderer conflict, headless, port busy), Gate 7 is still **mandatory** â€” run ALL fallback checks:

```bash
# a) Token / ### sweep.
officecli view "$FILE" text 2>/dev/null | grep -nE '###|\{\{|<TODO>|\$fy\$|xxxx' && { echo "REJECT Gate 7: tokens or ### present"; exit 1; }
# b) Per-KPI: cachedValue length Ã— coef must fit col width. coef=0.55 fit-to-page, 0.85 otherwise.
for CELL in A2 C2 E2 G2; do
  CV=$(officecli get "$FILE" "/Dashboard/$CELL" --json | jq -r '.data.results[0].format.cachedValue // .data.results[0].text // ""')
  W=$(officecli get "$FILE" "/Dashboard/col[${CELL%%[0-9]*}]" --json | jq -r '.data.results[0].format.width // 0')
  CAP=$(echo "$W * 0.55" | bc -l | awk '{print int($1)}')
  [ "${#CV}" -gt "$CAP" ] && { echo "REJECT Gate 7: $CELL '$CV' (${#CV} chars) > cap $CAP"; exit 1; }
done
# c) Rerun Gate 2 title Ã— 0.18 â‰¤ anchor span.  d) Log which fallback was used and why.
```

Gate 7 must **NEVER** be skipped â€” skipping ships `###` to the user.

If scene keywords include print / ä¸€é¡µ / board / æŠ•èµ„äºº / è‘£äº‹ä¼š, extend Gate 7 with a structural print-scope check:

```bash
if echo "$USER_REQ" | grep -qiE 'print|ä¸€é¡µ|æŠ•èµ„äºº|è‘£äº‹ä¼š|board'; then
  # Every non-Dashboard sheet must be hidden or veryHidden.
  # query sheet --json carries the name in .preview (no .name/.state); visibility lives in
  # each sheet's own get .format.hidden (absent => visible), so iterate + probe per sheet.
  LEAKING=""
  while IFS=$'\t' read -r SPATH SNAME; do
    [ "$SNAME" = "Dashboard" ] && continue
    HIDDEN=$(officecli get "$FILE" "$SPATH" --json | jq -r '.data.results[0].format.hidden // false')
    [ "$HIDDEN" != "true" ] && LEAKING="$LEAKING $SNAME"
  done < <(officecli query "$FILE" 'sheet' --json | jq -r '.data.results[] | [.path, .preview] | @tsv')
  [ -n "$LEAKING" ] && { echo "REJECT Gate 7 print-scope: visible non-Dashboard sheet(s):$LEAKING â€” hide before delivery"; exit 1; }
  # Dashboard must carry an explicit Print_Area named range.
  PA=$(officecli query "$FILE" 'namedrange[name="_xlnm.Print_Area"]' --json | jq '.data.results | length')
  [ "$PA" -ge 1 ] || { echo "REJECT Gate 7 print-scope: no _xlnm.Print_Area set"; exit 1; }
fi
```

The user opens the file in their target viewer (Office / WPS / Numbers) for the final print preview â€” the skill does not render export artefacts.

**Gate 8 â€” Formula sanity (cachedValue real, not stale/error).** `fullCalcOnLoad=true` refreshes at runtime, NOT build-time cache â€” so every formula cell must carry a non-empty, non-zero, non-error `cachedValue` now.

```bash
for CELL in A2 C2 E2 G2; do
  JSON=$(officecli get "$FILE" "/Dashboard/$CELL" --json)
  [ -z "$(echo "$JSON" | jq -r '.data.results[0].format.formula // ""')" ] && continue
  CV=$(echo "$JSON" | jq -r '.data.results[0].format.cachedValue // ""')
  case "$CV" in
    "" | "0" | "#DIV/0!" | "#REF!" | "#N/A" | "#VALUE!" | "#NAME?" | "null")
      echo "REJECT Gate 8: $CELL cachedValue='$CV' â€” re-issue formula or close+reopen"; exit 1 ;;
  esac
done
```

If a KPI is genuinely zero (e.g. "terminations this quarter" = 0), whitelist it in the loop and document â€” default assumption is "zero is broken".

If anything fails, fix at source, re-run the full cycle.

### Honest limits

Scatter charts do not accept `series1.xValues` (UNSUPPORTED) â€” feed the x-axis via `categories` / `series1.categories`. LibreOffice chart color drift / pie-slice collapse / checkbox double-box are viewer artifacts â€” spot-check in Office / WPS / Numbers first.

## Reference

- **Shorthand `--type` at `add`:** `chart`, `sparkline`, `databar`, `colorscale`, `iconset`, `formulacf`. CF rules map to `help xlsx conditionalformatting`; path suffix `/Sheet/cf[N]`.
- **Full schemas live in help:** `officecli help xlsx chart` / `sparkline` / `conditionalformatting`. This skill does not mirror them.
- **DeferredAddKeys (add-only):** `combosplit`, `holesize`. See D-1. (`preset`, `trendline`, `referenceline`, `axisNumFmt` now work on `set` too â€” help shows `[add/set]`.)
- **Build order:** charts + sparklines + CF + tabColors first â†’ `calc.fullCalcOnLoad=true` via high-level `set` â†’ `raw-set activeTab` **LAST** (after all sheets exist).

## Known Issues & Pitfalls

### Dashboard-specific

| #    | Issue                                                                                                                                                                                                                                                                   | Mitigation                                                                                                                                                                                                                                                                                                                              |
| ---- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| D-1  | `combosplit` is a DeferredAddKey â€” works on `add` only. (`preset`, `referenceline`, `trendline`, `axisNumFmt` now apply on `set` too â€” help shows `[add/set]`.)                                                                                                     | Set `combosplit` at `add` time; cannot apply after the fact â€” remove + re-add. The other four can be applied or changed post-creation via `set`.                                                                                                                                                                                      |
| D-2  | `referenceline` format is `value:color:label:dash` (color BEFORE label). `"0:Break-Even:FF0000:dash"` fails `Invalid color value`.                                                                                                                                      | Order is value, color, label, dash.                                                                                                                                                                                                                                                                                                     |
| D-3  | Scatter charts do NOT accept `series1.xValues` (UNSUPPORTED). Feed the x-axis through `categories` / `series1.categories`.                                                                                                                                              | `--prop series1.categories="Sheet1!A2:A13"` (or `--prop categories="Sheet1!A2:A13"`)                                                                                                                                                                                                                                                    |
| D-4  | `formulacf` honors `font.bold` / `font.italic` (written to the dxf font and surfaced on readback), alongside `fill` and `font.color`.                                                                                                                                   | Use any of `fill` / `font.color` / `font.bold` / `font.italic` to signal a CF rule.                                                                                                                                                                                                                                                     |
| D-5  | Dashboard column widths default to 8.43 â€” KPI values at 24pt bold show `###`                                                                                                                                                                                          | Size by cachedValue bracket: 4â€“6 digits â†’ 22â€“24; 7â€“9 digits (million) â†’ 26â€“30; 10+ digits (äº¿ / billion) â†’ 32â€“36; ç™¾äº¿ / 10-digit + currency symbol + fit-to-page landscape â†’ **40â€“44**. Formula `ceil((visible_chars+2)*1.3)` is a starting point; always verify via Gate 7 fallback b). Sparkline columns: 12. |
| D-6  | `raw-set activeTab` must be the LAST mutation. Inserting before all sheets exist shifts indices.                                                                                                                                                                        | Finish all sheets / charts / CF / sparklines / tabColors, then `raw-set`.                                                                                                                                                                                                                                                               |
| D-7  | `calc.fullCalcOnLoad` via `raw-set` creates duplicate `<calcPr>` â†’ validate fails                                                                                                                                                                                     | Use `officecli set "$FILE" / --prop calc.fullCalcOnLoad=true`.                                                                                                                                                                                                                                                                          |
| D-8  | LibreOffice does not evaluate hidden-column formulas at render â†’ charts referencing hidden cells render blank                                                                                                                                                         | Aggregate into a visible Summary sheet, chart reads from Summary. Hide only columns that are not chart sources.                                                                                                                                                                                                                         |
| D-9  | `chartType=pie` blank-renders in LibreOffice                                                                                                                                                                                                                            | Use `doughnut` as the safe substitute for part-of-whole breakdowns.                                                                                                                                                                                                                                                                     |
| D-10 | `SUMIFS` / `AVERAGEIFS` with date criteria fails silently if the criterion is a string                                                                                                                                                                                  | Wrap with `DATE()` or `DATEVALUE()`: `=SUMIFS(B2:B13,A2:A13,DATE(2025,1,5))`.                                                                                                                                                                                                                                                           |
| D-11 | Summary sheet percentage formulas display as raw decimals (0.098) without `numFmt`                                                                                                                                                                                      | Set `numFmt="0.0%"` at the same `set` call as the formula.                                                                                                                                                                                                                                                                              |
| D-12 | `import --header` sets freeze + AutoFilter but does NOT set column widths.                                                                                                                                                                                              | Set widths on `col[]`. `numFmt` on a `col[]` path now applies a column-level style (`<col s=...>`, schema-valid, reads back as `numberformat`); it formats blank cells in the column. Cells with their own style still need a per-cell-range `numFmt`.                                                                                  |
| D-13 | Sparkline `highpoint` is a bool (highlight on/off), not a color. `--prop highpoint=FF0000` errors `Invalid boolean value`                                                                                                                                               | `--prop highPoint=true --prop highMarkerColor=FF0000`. Same pattern for lowPoint / firstPoint / lastPoint and their \*MarkerColor.                                                                                                                                                                                                      |
| D-14 | Sparkline cross-sectional data is meaningless (a region or department has no ordering)                                                                                                                                                                                  | Skip sparklines unless rows are a sequential time-series (dates, months, quarters).                                                                                                                                                                                                                                                     |
| D-15 | Empty chart `add` is rejected (`Chart requires a 'data' property`) at the CLI layer â€” legacy skills that relied on silent accept will fail here                                                                                                                       | Always provide `series1.values=` / `dataRange=` / inline `data=` at chart `add` time. Treat Gate 2 seriesCount check as a belt-and-braces verification.                                                                                                                                                                                 |
| D-16 | `fullCalcOnLoad=true` guarantees a **runtime** recalc when the end user opens the file; it does NOT refresh the build-time `cachedValue` in XML. Build sequence `set B=100 â†’ set E==B+D â†’ fix B=150` leaves `E.cachedValue` stale (board sees "Net Change = 0").    | After all upstream edits are final, re-issue every downstream formula (`officecli set "$FILE" /Sheet/E2 --prop formula==B2+D2`) OR `close` + re-open the file. Gate 8 verifies.                                                                                                                                                         |
| D-17 | The built-in calc engine does NOT evaluate `SUMPRODUCT` with array-predicate form `SUMPRODUCT((A2:A97=X)*C2:C97*D2:D97)` â€” cachedValue stays `0`/`null`, Gate 8 rejects. Runtime Excel / WPS compute fine, but board-delivered XLSX with stale cache still ships `0`. | Rewrite as helper column + `SUMIF`: `F2==C2*D2` on source sheet, then `=SUMIF(B:B, "Region X", F:F)`. Or pre-aggregate in Summary sheet and chart from there.                                                                                                                                                                           |

### Inherited (pointer only)

Cross-sheet `!` trap, batch + resident for formulas, `labelRotation` on axis-by-role, `chartType=pareto`, `validate` while resident, data bar without explicit `min`/`max`, chart `anchor` / series immutability after create â†’ see officecli-xlsx Â§Known Issues.
