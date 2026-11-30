# OMNISCAN CLI Reference

This document describes the command-line interface (CLI) exposed by OMNISCAN `0.1.0`.

The CLI is built with Rust and Clap. It provides commands for image validation, preprocessing, template inspection, single-sheet recognition, and answer-key evaluation.

> **Implementation status:** The `batch` and `benchmark` subcommands are registered but are not operational. The `--benchmark` option of the `preprocess` command is implemented and is separate from the `benchmark` subcommand.

## 1. General Usage

```text
omniscan <COMMAND> [OPTIONS]
```

The available commands are:

| Command | Description | Status |
|---|---|---|
| `validate-image` | Validate an input image | Implemented |
| `preprocess` | Convert an image to grayscale, threshold it, and export diagnostics | Implemented |
| `inspect-template` | Load and inspect a template definition | Implemented |
| `process` | Process one answer sheet through the recognition pipeline | Implemented |
| `evaluate` | Evaluate previously recognized responses against an answer key | Implemented |
| `batch` | Batch-process images in a directory | Stub |
| `benchmark` | Benchmark a dataset manifest | Stub |

Display general or command-specific help:

```powershell
cargo run --release -- --help
cargo run --release -- process --help
```

When using the compiled executable directly:

```powershell
.\target\release\omniscan.exe --help
```

## 2. `validate-image`

### Purpose

Checks whether an input image can be used by the application. It validates the image format, dimensions, and readability.

### Syntax

```text
omniscan validate-image <IMAGE>
```

### Arguments

| Argument | Required | Description |
|---|---|---|
| `IMAGE` | Yes | Path to the image file |

### Example

```powershell
cargo run --release -- validate-image examples/synthetic-demo/synthetic_sheet.png
```

This command is useful as an initial input check before running preprocessing or recognition.

It does not perform sheet alignment, bubble recognition, or answer evaluation.

## 3. `preprocess`

### Purpose

Runs the image preprocessing pipeline independently of the complete OMR recognition workflow.

The pipeline performs:

1. Image decoding.
2. Conversion to grayscale.
3. Global Otsu thresholding, adaptive Gaussian thresholding, or both.
4. Diagnostic image export.
5. Structured JSON telemetry generation.

### Syntax

```text
omniscan preprocess <IMAGE> --output <OUTPUT> [OPTIONS]
```

### Arguments

| Argument | Required | Description |
|---|---|---|
| `IMAGE` | Yes | Input image path |
| `-o, --output` | Yes | Output directory for diagnostic artifacts |

### Options

| Option | Default | Description |
|---|---:|---|
| `-m, --method` | `both` | Thresholding method: `otsu`, `adaptive`, or `both` |
| `--block-size` | `21` | Neighborhood size for adaptive Gaussian thresholding; must be odd and greater than 1 |
| `--c` | `10.0` | Constant subtracted from the Gaussian-weighted local mean |
| `--benchmark` | Disabled | Runs repeated preprocessing measurements |
| `--benchmark-iterations` | `10` | Number of measured benchmark iterations |
| `-h, --help` | — | Displays command help |

### Thresholding methods

**Otsu thresholding (`otsu`)**

Uses a global threshold selected from the image intensity histogram. It is suitable when foreground and background intensities are reasonably separable.

**Adaptive Gaussian thresholding (`adaptive`)**

Computes a spatially varying threshold using a Gaussian-weighted neighborhood. It is useful when illumination varies across the image.

**Both (`both`)**

Runs both thresholding methods and exports their respective diagnostic images.

### Examples

Run both thresholding methods:

```powershell
cargo run --release -- preprocess `
  examples/synthetic-demo/synthetic_sheet.png `
  --output examples/synthetic-demo/preprocessing
```

Run only Otsu thresholding:

```powershell
cargo run --release -- preprocess `
  examples/synthetic-demo/synthetic_sheet.png `
  --output examples/synthetic-demo/preprocessing-otsu `
  --method otsu
```

Run adaptive Gaussian thresholding with custom parameters:

```powershell
cargo run --release -- preprocess `
  examples/synthetic-demo/synthetic_sheet.png `
  --output examples/synthetic-demo/preprocessing-adaptive `
  --method adaptive `
  --block-size 31 `
  --c 15.5
```

Run preprocessing benchmarks with 25 measured iterations:

```powershell
cargo run --release -- preprocess `
  examples/synthetic-demo/synthetic_sheet.png `
  --output examples/synthetic-demo/preprocessing-benchmark `
  --method both `
  --benchmark `
  --benchmark-iterations 25
```

### Output artifacts

The preprocessing pipeline generates diagnostic images and a JSON report in the specified output directory.

| Artifact | Description |
|---|---|
| `grayscale.png` | Grayscale representation of the input |
| `otsu.png` | Otsu-thresholded binary image, when selected |
| `adaptive.png` | Adaptive Gaussian binary image, when selected |
| `diagnostics.json` | Versioned preprocessing diagnostics and timing information |

The diagnostics report includes image metadata, selected parameters, stage-level timing measurements, and optional benchmark statistics.

### Preprocessing benchmark mode

The preprocessing benchmark mode is implemented independently of the dataset-level `benchmark` command.

It performs two warm-up iterations before the requested measured iterations. Warm-up measurements are excluded from the reported latency statistics.

The benchmark summary includes:

- Number of warm-up iterations.
- Number of measured iterations.
- Throughput in images per second.
- Minimum, median, mean, and maximum latency.
- Method-specific timing statistics where available.

These measurements concern the preprocessing pipeline; they should not be interpreted as complete OMR recognition throughput.

## 4. `inspect-template`

### Purpose

Loads a template JSON file, validates its structure and geometric constraints, and prints a human-readable summary.

### Syntax

```text
omniscan inspect-template <TEMPLATE>
```

### Arguments

| Argument | Required | Description |
|---|---|---|
| `TEMPLATE` | Yes | Path to the template configuration JSON |

### Example

```powershell
cargo run --release -- inspect-template `
  configs/templates/synthetic-standard-30q-v1.json
```

The summary describes information such as:

- Template identifier and name.
- Page dimensions and orientation.
- Registration/fiducial configuration.
- Candidate ID grid configuration.
- Sections and question counts.
- Question and option structures.

Invalid template definitions or geometry constraints produce an error.

## 5. `process`

### Purpose

Processes a single answer-sheet image through the primary OMR recognition pipeline.

The processing workflow includes:

1. Input image decoding.
2. Fiducial candidate detection and grouping.
3. Geometric alignment and homography estimation.
4. Perspective rectification.
5. Template-based question and option mapping.
6. Bubble sampling and classification.
7. Response aggregation and ambiguity handling.
8. Candidate ID decoding.
9. Optional candidate roster reconciliation.
10. Optional answer-key evaluation.

### Syntax

```text
omniscan process <IMAGE> --template <TEMPLATE> [OPTIONS]
```

### Arguments

| Argument | Required | Description |
|---|---|---|
| `IMAGE` | Yes | Path to the input answer-sheet image |
| `-t, --template` | Yes | Path to the template JSON |

### Options

| Option | Default | Description |
|---|---|---|
| `-o, --output` | Not specified | Output directory |
| `--rectified-output` | Not specified | Explicit path for the rectified image |
| `--diagnostics-output` | Not specified | Explicit path for processing diagnostics JSON |
| `--results-output` | Not specified | Explicit path for recognition results JSON; `--responses-output` is an alias |
| `--overlay-output` | Not specified | Explicit path for the visual diagnostic overlay |
| `-k, --answer-key` | Not specified | Answer-key JSON or CSV path |
| `--allow-partial-key` | Disabled | Allows evaluation with a partial answer key |
| `--evaluation-output` | Not specified | Explicit path for the evaluation report |
| `-m, --candidate-mapping` | Not specified | Candidate roster CSV path |
| `--binarization` | `otsu` | Binarization method: `otsu` or `adaptive` |
| `--interpolation` | `bilinear` | Rectification interpolation: `nearest`, `bilinear`, or `bicubic` |
| `--border-mode` | `white` | Border handling: `white` or `replicate` |
| `--overwrite` | Disabled | Allows existing output artifacts to be overwritten |
| `-h, --help` | — | Displays command help |

### Basic recognition example

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json
```

### Recognition with evaluation

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json
```

### Recognition with candidate mapping and explicit output directory

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json `
  -m examples/synthetic-demo/candidate_roster.csv `
  -o examples/synthetic-demo/output `
  --overwrite
```

### Recognition without an answer key

When no answer key is supplied, the command performs recognition and produces the recognition results. Evaluation is not performed.

### Recognition with an answer key

When an answer key is supplied, the command additionally performs evaluation and can produce an evaluation report.

### Output artifacts

Depending on the selected output configuration, the command can generate:

| Artifact | Description |
|---|---|
| Rectified image | Perspective-corrected sheet in canonical template geometry |
| Diagnostics JSON | Alignment and processing diagnostics |
| Recognition results JSON | Structured recognized responses and candidate information |
| Overlay image | Visual representation of detections and recognition results |
| Evaluation JSON | Question-level and aggregate scoring report, when evaluation is requested |

Use the explicit output flags when a particular artifact path is required. Use `--overwrite` when intentionally replacing existing artifacts.

## 6. `evaluate`

### Purpose

Evaluates an existing recognition results JSON file against an answer key.

This command separates assessment scoring from image recognition. It can be used to re-evaluate previously recognized responses without processing the original scan again.

### Syntax

```text
omniscan evaluate <RESULTS_FILE> --answer-key <ANSWER_KEY> [OPTIONS]
```

### Arguments

| Argument | Required | Description |
|---|---|---|
| `RESULTS_FILE` | Yes | Recognition results/responses JSON file |

### Options

| Option | Default | Description |
|---|---|---|
| `-k, --answer-key` | Required | Answer-key JSON or CSV file |
| `-t, --template` | Not specified | Optional template JSON for template-level key validation |
| `-o, --output` | Not specified | Explicit evaluation report output path |
| `--allow-partial-key` | Disabled | Allows a partial answer key |
| `--overwrite` | Disabled | Allows an existing output report to be overwritten |
| `-h, --help` | — | Displays command help |

### Example

```powershell
cargo run --release -- evaluate `
  examples/synthetic-demo/output/results.json `
  -k examples/synthetic-demo/answer_key.json `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -o examples/synthetic-demo/output/offline_evaluation.json `
  --overwrite
```

### Important characteristics

- Does not require the original image.
- Does not run image decoding or perspective rectification.
- Does not invoke the recognition pipeline.
- Can optionally validate the answer key against a template.
- Supports independent re-evaluation of previously recognized responses.

This is useful when an answer key changes but the recognized responses remain valid.

## 7. `batch` — Not Yet Implemented

### Purpose

The command interface is intended for processing multiple answer sheets from a directory.

### Syntax

```text
omniscan batch <INPUT_DIR> --template <TEMPLATE> --output-dir <OUTPUT_DIR> [OPTIONS]
```

### Arguments and options

| Argument / option | Required | Description |
|---|---|---|
| `INPUT_DIR` | Yes | Directory containing answer-sheet images |
| `-t, --template` | Yes | Template configuration JSON |
| `-k, --answer-key` | No | Answer-key JSON |
| `-o, --output-dir` | Yes | Destination for batch reports and diagnostics |

### Implementation status

**Stub — not operational.**

The current command parses the arguments and prints the supplied paths. It does not execute the per-image processing loop or generate aggregate CSV/JSON reports.

Do not use this command for actual batch evaluation. Process individual sheets with `process` instead.

## 8. `benchmark` — Not Yet Implemented

### Purpose

The command interface is intended to benchmark a dataset described by a manifest.

### Syntax

```text
omniscan benchmark <MANIFEST> --template <TEMPLATE>
```

### Arguments and options

| Argument / option | Required | Description |
|---|---|---|
| `MANIFEST` | Yes | Dataset benchmark manifest JSON |
| `-t, --template` | Yes | Template configuration JSON |

### Implementation status

**Stub — not operational.**

The current command parses the manifest and template paths and prints a status message. It does not load the dataset or execute benchmark measurements.

For preprocessing performance measurements, use the implemented `preprocess --benchmark` option instead.

## 9. Output and File Safety

OMNISCAN generates machine-readable JSON reports and visual diagnostic images.

The main output categories are:

| Category | Typical artifacts |
|---|---|
| Preprocessing | Grayscale image, binary images, preprocessing diagnostics |
| Recognition | Rectified image, recognition JSON, overlay, processing diagnostics |
| Evaluation | Evaluation JSON report |

The exact output paths depend on the command options.

### Overwrite behavior

Commands that expose `--overwrite` protect existing output artifacts by default. Specify `--overwrite` when intentional replacement is required.

The input scan should be treated as immutable. Output paths should not be configured to replace the original input image.

## 10. Exit Status and Error Handling

Successful commands return a successful process exit status.

Invalid input, malformed configuration, unsupported files, or processing failures are reported as errors rather than being treated as successful operations.

When integrating OMNISCAN into scripts, check the process exit status instead of relying only on printed output.

Example:

```powershell
cargo run --release -- validate-image `
  examples/synthetic-demo/synthetic_sheet.png

if ($LASTEXITCODE -ne 0) {
    Write-Error "Image validation failed."
    exit $LASTEXITCODE
}
```

## 11. Recommended Workflow

For an individual answer sheet, the recommended workflow is:

```text
validate-image
      |
      v
inspect-template
      |
      v
preprocess (optional diagnostic step)
      |
      v
process
      |
      +---- Recognition results
      |
      +---- Optional evaluation
                   |
                   v
              Evaluation report
```

For independent re-evaluation, use:

```text
Existing recognition results
             |
             v
          evaluate
             |
             v
       Evaluation report
```

## 12. Related Documentation

- [Getting Started](getting-started.md)
- [User Manual](user-manual.md)
- [Template Format](template-format.md)
- [Answer Key Format](answer-key-format.md)
- [System Architecture](system-architecture.md)
- [Algorithms and Methodology](algorithms-and-methodology.md)
- [Implementation Details](implementation-details.md)
- [Testing and Validation](testing-and-validation.md)
- [Academic Report](academic-report.md)
