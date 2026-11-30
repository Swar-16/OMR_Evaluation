# OMNISCAN User Manual

## 1. Introduction

OMNISCAN is a local-first, template-driven Optical Mark Recognition (OMR) application. It processes scanned answer sheets, identifies marked responses, decodes candidate identifiers, and optionally evaluates recognized answers against an answer key.

The application is designed around a configurable sheet template rather than a single hard-coded answer-sheet layout.

This manual explains how to use the currently implemented functionality through the command-line interface.

### 1.1 What OMNISCAN can do

- Validate input images.
- Preprocess images using Otsu and adaptive Gaussian thresholding.
- Load and validate OMR sheet templates.
- Detect registration fiducials and align answer sheets.
- Rectify perspective-distorted sheets.
- Recognize marked answer options.
- Identify blank and ambiguous responses.
- Decode candidate identifiers.
- Map decoded identifiers to a candidate roster.
- Evaluate recognized responses using configurable marking rules.
- Generate structured JSON reports and visual diagnostic artifacts.

### 1.2 Current scope

The current application supports individual answer-sheet processing.

The `batch` and `benchmark` commands are exposed in the CLI but are not yet operational. A graphical interface, database integration, and cloud processing are outside the current implementation scope.

---

## 2. Understanding the Input Files

Before processing an answer sheet, prepare the required input files.

### 2.1 Answer-sheet image

The image is the scanned or photographed answer sheet to be processed.

The application expects a readable raster image supported by the configured OpenCV image-decoding functionality.

For reliable processing, use an image that:

- Contains the complete answer sheet.
- Has sufficient resolution to distinguish individual bubbles.
- Does not have severe motion blur.
- Preserves the visible registration fiducials.
- Does not have excessive cropping or obstruction.

The current synthetic example uses a 2480 × 3508 grayscale PNG image.

### 2.2 Template configuration

The template describes the geometry and structure of the answer sheet.

It defines information such as:

- Page dimensions and orientation.
- Registration fiducial locations.
- Candidate identifier grid.
- Question sections.
- Question and option locations.
- Bubble geometry.

The supplied example template is:

```text
configs/templates/synthetic-standard-30q-v1.json
```

It describes a synthetic sheet with:

- 30 questions.
- Four options per question: A, B, C, and D.
- Three question columns.
- Four registration fiducials.
- A six-digit candidate identifier grid.

A template must correspond to the layout of the input sheet. Using an unrelated template can result in incorrect geometric mapping and recognition.

### 2.3 Answer key

The answer key specifies the correct response for each question and the associated marking rules.

The synthetic demonstration provides:

```text
examples/synthetic-demo/answer_key.json
```

Its marking scheme awards:

- +4 marks for a correct response.
- -1 mark for an incorrect response.
- 0 marks for a blank or unattempted response.

The answer key can be supplied during recognition or used later through the standalone evaluation command.

### 2.4 Candidate roster

An optional candidate roster maps decoded candidate identifiers to candidate information.

The synthetic demonstration provides:

```text
examples/synthetic-demo/candidate_roster.csv
```

It maps candidate ID `104251` to:

- Roll number: `CS-2026-042`
- Name: `Alex Smith`

Candidate mapping is optional. Recognition can be performed without a roster.

---

## 3. Initial Validation

It is good practice to validate the input image and template before processing.

### 3.1 Validate the image

Run:

```powershell
cargo run --release -- validate-image `
  examples/synthetic-demo/synthetic_sheet.png
```

This checks the image's format, dimensions, and readability.

If validation fails, inspect the input file before proceeding.

### 3.2 Inspect the template

Run:

```powershell
cargo run --release -- inspect-template `
  configs/templates/synthetic-standard-30q-v1.json
```

This loads the template and verifies its structure and geometry constraints.

Review the reported page dimensions, fiducial configuration, candidate ID grid, sections, and question layout.

---

## 4. Image Preprocessing

Preprocessing can be performed independently to inspect how an image responds to different thresholding techniques.

Run:

```powershell
cargo run --release -- preprocess `
  examples/synthetic-demo/synthetic_sheet.png `
  --output examples/synthetic-demo/preprocessing `
  --method both
```

The command converts the image to grayscale and applies both Otsu and adaptive Gaussian thresholding.

### 4.1 Otsu thresholding

Otsu thresholding calculates a global threshold from the image intensity distribution.

It is useful when the foreground and background are reasonably separable across the page.

### 4.2 Adaptive Gaussian thresholding

Adaptive Gaussian thresholding calculates local thresholds using a Gaussian-weighted neighborhood.

It can be useful when illumination varies across different regions of the sheet.

### 4.3 Inspecting preprocessing outputs

The preprocessing output directory contains diagnostic images and a JSON report.

These artifacts help inspect the quality of the input and the effect of thresholding.

Preprocessing is a diagnostic step; the `process` command also performs its own image-processing workflow.

---

## 5. Processing an Answer Sheet

The `process` command is the main entry point for individual-sheet recognition.

### 5.1 Basic processing

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json
```

The command processes one image using the specified template.

### 5.2 Processing with answer-key evaluation

To perform recognition and evaluation in one operation:

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json
```

### 5.3 Processing with candidate mapping

To map a decoded candidate identifier to roster information:

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json `
  -m examples/synthetic-demo/candidate_roster.csv `
  -o examples/synthetic-demo/output `
  --overwrite
```

The `--overwrite` option allows existing output artifacts to be replaced.

### 5.4 Recognition workflow

At a high level, the processing pipeline performs the following operations:

1. Loads and decodes the input image.
2. Detects registration fiducial candidates.
3. Groups and identifies the fiducials required for alignment.
4. Estimates the geometric transformation.
5. Rectifies the sheet into canonical template coordinates.
6. Maps question and option regions using the template.
7. Samples bubble regions and classifies their fill states.
8. Aggregates the classifications into question responses.
9. Identifies blank or ambiguous responses.
10. Decodes the candidate identifier.
11. Optionally maps the identifier to roster information.
12. Optionally evaluates the responses against an answer key.

---

## 6. Understanding Recognition Results

Recognition results are stored in a structured JSON file.

The result represents the system's interpretation of the answer sheet, independently of the answer key.

### 6.1 Selected responses

A selected response indicates that the recognition pipeline identified an option as marked.

### 6.2 Blank responses

A blank response indicates that no option was recognized as selected.

Blank responses are distinct from incorrect responses. Their score depends on the configured marking rules.

### 6.3 Ambiguous responses

An ambiguous response indicates that the system could not confidently distinguish the intended answer.

For example, a question with two marked options may be treated as ambiguous rather than arbitrarily selecting one.

Ambiguous responses should be reviewed rather than automatically interpreted as valid selections.

### 6.4 Candidate identification

The candidate identifier is decoded from the configured candidate ID grid.

If a roster is supplied, the decoded identifier can be matched to candidate details.

---

## 7. Understanding Output Artifacts

The processing pipeline can generate several output artifacts.

| Artifact | What it represents |
|---|---|
| `rectified.png` | Geometrically aligned sheet |
| `overlay.png` | Visual diagnostic representation of the processing results |
| `diagnostics.json` | Processing and diagnostic information |
| `results.json` | Structured recognition results |
| `evaluation.json` | Evaluation report when an answer key is supplied |

The actual output paths depend on the command's output configuration.

### 7.1 Rectified image

The rectified image shows the sheet after geometric alignment and perspective correction.

It provides a useful visual check that the sheet has been mapped into the expected canonical geometry.

### 7.2 Diagnostic overlay

The overlay helps inspect the relationship between detected regions and the original sheet.

It is useful when investigating fiducial detection, geometric alignment, and response recognition.

### 7.3 Diagnostics JSON

The diagnostics report provides structured information about processing operations and their results.

It is intended to support inspection and debugging without requiring users to infer every processing decision from the final response JSON.

### 7.4 Recognition results JSON

This is the machine-readable output of the recognition stage.

It can be passed directly to the standalone `evaluate` command.

### 7.5 Evaluation report

The evaluation report contains the scoring outcome based on the supplied answer key and marking rules.

---

## 8. Independent Answer Evaluation

Recognition and evaluation are separate operations.

This separation is useful when an answer key changes after recognition has already been performed.

For example, a user may recognize an answer sheet once and evaluate the resulting responses against different answer keys without reprocessing the image.

Run:

```powershell
cargo run --release -- evaluate `
  examples/synthetic-demo/output/results.json `
  -k examples/synthetic-demo/answer_key.json `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -o examples/synthetic-demo/output/offline_evaluation.json `
  --overwrite
```

The standalone evaluator:

- Reads the recognition results JSON.
- Loads the answer key.
- Optionally validates the key against the supplied template.
- Applies the configured marking rules.
- Produces an evaluation report.

It does not require the original scanned image or execute the recognition pipeline.

---

## 9. Synthetic Demonstration

The repository includes a self-contained demonstration under:

```text
examples/synthetic-demo/
```

It contains:

| File | Purpose |
|---|---|
| `synthetic_sheet.png` | Generated answer-sheet image |
| `answer_key.json` | Expected answers and marking rules |
| `candidate_roster.csv` | Candidate ID-to-roster mapping |
| `ground_truth.json` | Authoritative expected recognition and evaluation outputs |
| `README.md` | Demonstration-specific instructions |
| `output/` | Reference processing artifacts |

### 9.1 Demonstration characteristics

The synthetic sheet has:

- 30 questions.
- Four options per question.
- Three question columns.
- Four registration fiducials.
- A six-digit candidate identifier.

The demonstration uses a marking scheme of +4 for correct answers, -1 for incorrect answers, and 0 for blank or unattempted answers.

### 9.2 Expected evaluation example

The supplied synthetic demonstration contains:

| Result category | Count |
|---|---:|
| Correct | 26 |
| Incorrect | 2 |
| Blank | 1 |
| Ambiguous | 1 |
| Total questions | 30 |

The expected score is:

\[
26(4)+2(-1)+1(0)+1(0)=102
\]

The maximum possible score is:

\[
30(4)=120
\]

Therefore:

\[
\text{Percentage}=\frac{102}{120}\times100=85\%
\]

The example includes an ambiguous response requiring review. Its result is not silently converted into a valid selection.

These values describe the supplied synthetic example, not a claim about accuracy on real-world scanned answer sheets.

---

## 10. Recommended Operational Practices

For dependable operation:

1. Use a template that accurately describes the physical answer-sheet layout.
2. Preserve all registration fiducials in the input image.
3. Validate images before processing large collections.
4. Inspect the rectified image when alignment is uncertain.
5. Review ambiguous responses before finalizing assessment results.
6. Keep recognition results and evaluation reports for traceability.
7. Retain the answer key and template used for each evaluation.
8. Avoid overwriting original input images with generated artifacts.

OMNISCAN is designed to produce explainable processing artifacts. Users should inspect diagnostic outputs when the recognition result is unexpected.

---

## 11. Current Limitations

The current implementation has the following scope limitations:

- Processing is focused on individual answer sheets.
- The `batch` command is not yet operational.
- The dataset-level `benchmark` command is not yet operational.
- No graphical user interface is provided.
- No database-backed result management is provided.
- No cloud processing service is provided.
- No ML-based recognition subsystem is included.
- Real-world accuracy has not been established through a calibrated external dataset.

The synthetic demonstration validates the implemented workflow against known generated inputs. It should not be interpreted as a substitute for evaluation on diverse real-world scans.

---

## 12. Related Documentation

- [Getting Started](getting-started.md)
- [CLI Reference](cli-reference.md)
- [Template Format](template-format.md)
- [Answer Key Format](answer-key-format.md)
- [System Architecture](system-architecture.md)
- [Algorithms and Methodology](algorithms-and-methodology.md)
- [Implementation Details](implementation-details.md)
- [Testing and Validation](testing-and-validation.md)
- [Academic Report](academic-report.md)
