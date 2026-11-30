# OMNISCAN System Architecture

## 1. Architectural Overview

OMNISCAN is implemented as a Rust modular monolith.

The architecture separates image-processing operations, geometric template definitions, recognition algorithms, candidate identification, and assessment evaluation into cohesive modules.

The primary design objective is to build an explainable OMR processing system in which each stage has a clearly defined responsibility and produces structured outputs that can be inspected independently.

The current academic implementation is a command-line application. The architecture avoids coupling the domain and evaluation logic directly to OpenCV so that non-image operations can be tested and executed independently.

### 1.1 Architectural Principles

The system follows these principles:

1. **Modular separation:** Each subsystem owns a specific area of functionality.
2. **Domain independence:** Core geometry, recognition decisions, candidate mapping, and scoring use project-owned domain types.
3. **Computer-vision isolation:** Native OpenCV operations are confined to the imaging subsystem.
4. **Configuration-driven geometry:** External JSON templates describe supported answer-sheet layouts.
5. **Uncertainty preservation:** Ambiguous responses are represented explicitly rather than being forced into arbitrary answers.
6. **Deterministic evaluation:** Fixed-point arithmetic is used for assessment scoring.
7. **Reproducibility:** Processing results and diagnostic information are exported as structured artifacts.

---

## 2. High-Level Processing Architecture

OMNISCAN operates through two major stages:

- **Recognition:** Converts an input scan into a structured representation of recognized responses and candidate identity.
- **Evaluation:** Compares the recognition report against an answer key and produces an assessment report.

These stages are deliberately decoupled.

```mermaid
flowchart TD
    A["Raw Input Scan (PNG/JPEG)"] --> B["Image Ingestion and Validation"]
    B --> C["Preprocessing and Binarization"]
    C --> D["Fiducial Detection and Grouping"]
    D --> E["Homography Estimation"]
    E --> F["Perspective Rectification"]
    F --> G["Rectified Canonical Sheet"]

    T["Normalized Template JSON"] --> D
    T --> E
    T --> H["ROI Mapping"]

    G --> H
    H --> I["Concentric Bubble Sampling"]
    I --> J["Bubble Classification"]
    J --> K["Question Response Aggregation"]
    J --> L["Candidate ID Decoding"]

    R["Candidate Roster CSV"] --> M["Identity Resolution"]
    L --> M

    K --> N["Sheet Recognition Report"]
    M --> N

    N --> O["Assessment Evaluation Engine"]
    AK["Answer Key (JSON/CSV)"] --> O
    O --> P["Assessment Evaluation Report"]
```

The recognition stage produces the data required by the evaluation stage. The evaluation stage does not need to reload the original scan or execute image-processing operations.

---

## 3. Repository Module Organization

The Rust source code is organized into the following modules:

```text
src/
├── main.rs
├── cli.rs
├── lib.rs
├── error.rs
│
├── core/
│
├── layout/
│
├── imaging/
│   └── alignment/
│
├── recognition/
│
├── candidate/
│
├── evaluation/
│
├── manifest/
│
└── labels/
```

### 3.1 Module Responsibilities

| Module | Source path | Responsibility |
|---|---|---|
| `core` | `src/core/` | Foundational geometric primitives and page orientation types |
| `layout` | `src/layout/` | Template models, question layouts, option geometry, validation, and JSON parsing |
| `imaging` | `src/imaging/` | OpenCV adapters, image decoding, preprocessing, alignment, rectification, and overlays |
| `recognition` | `src/recognition/` | Bubble sampling, background estimation, classification, aggregation, and recognition diagnostics |
| `candidate` | `src/candidate/` | Candidate ID decoding and roster mapping |
| `evaluation` | `src/evaluation/` | Answer-key ingestion, marking rules, fixed-point scoring, validation, and evaluation reports |
| `manifest` | `src/manifest/` | Dataset manifest parsing and path-security validation |
| `labels` | `src/labels/` | Ground-truth annotation parsing |
| `cli` | `src/cli.rs`, `src/main.rs` | CLI argument definitions, command routing, execution, and exit codes |

The following sections describe these boundaries in greater detail.

---

## 4. Core Domain Layer

**Location:** `src/core/`

The core module provides foundational geometric types used throughout the application.

Examples include:

- `Point2D`
- `Size2D`
- `Rect`
- `Circle`
- Page orientation types

These project-owned types provide a common representation for geometric information.

For example, normalized template coordinates can be represented without depending on OpenCV's native point or matrix structures.

This keeps the geometric domain model independent of the image-processing library.

### 4.1 Why a Separate Core Module?

Without a shared geometric layer, different modules might independently define their own coordinate representations.

That can lead to inconsistent conventions and unnecessary conversion logic.

A common core layer provides:

- Consistent coordinate representations.
- Reusable geometry operations.
- Lightweight unit testing.
- Reduced coupling to external libraries.

---

## 5. Template and Layout Layer

**Location:** `src/layout/`

The layout module represents the logical and geometric structure of an OMR answer sheet.

It is responsible for:

- Deserializing versioned JSON templates.
- Representing page geometry.
- Defining registration marker layouts.
- Defining candidate identifier geometry.
- Representing sections and questions.
- Representing answer-option positions.
- Validating geometric bounds and structural constraints.

### 5.1 Template as Configuration

Rather than hard-coding the position of every answer bubble in the recognition algorithm, OMNISCAN obtains those positions from an external template.

The template provides the geometric information needed to locate regions on the canonical sheet.

For example:

```text
configs/
└── templates/
    └── synthetic-standard-30q-v1.json
```

This separation allows the same processing algorithms to operate against different configured layouts, provided those layouts satisfy the supported template contract.

### 5.2 Template Validation

Validation is important because invalid geometry can cause downstream image-processing operations to inspect incorrect regions.

The layout subsystem checks template structure and geometric constraints before the configuration is used.

---

## 6. Imaging and Computer-Vision Layer

**Location:** `src/imaging/`

The imaging subsystem contains the native computer-vision operations.

It is implemented using OpenCV through the Rust `opencv` crate.

Its responsibilities include:

- Image decoding.
- Image validation.
- Grayscale conversion.
- Thresholding.
- Fiducial detection.
- Fiducial grouping.
- Homography estimation.
- Perspective rectification.
- Diagnostic overlay rendering.

### 6.1 Project-Owned Image Abstractions

OpenCV exposes native image structures such as `cv::Mat`.

OMNISCAN wraps image data using project-owned abstractions, including:

- `ImageBuffer`
- `GrayImage`
- `BinaryImage`

These abstractions provide a controlled boundary between native image operations and the rest of the application.

The recognition, candidate, layout, and evaluation modules do not directly depend on OpenCV's `cv::Mat` representation.

### 6.2 Image Ingestion

The image ingestion stage validates the supplied raster image before it is used by the processing pipeline.

The current implementation supports single-page PNG and JPEG raster inputs within configured image-size and allocation limits.

Unsupported container formats such as PDF and multi-page TIFF are outside the current input scope.

### 6.3 Preprocessing

The preprocessing subsystem performs:

1. Grayscale conversion.
2. Otsu global thresholding.
3. Adaptive Gaussian thresholding.
4. Diagnostic image generation.
5. Processing-time measurement.

Both thresholding approaches are available so that their behavior can be inspected under different image conditions.

### 6.4 Sheet Alignment

**Location:** `src/imaging/alignment/`

The alignment subsystem is responsible for identifying the geometric relationship between the scanned sheet and its template.

Its major components include:

| Component | Responsibility |
|---|---|
| `detector.rs` | Detect fiducial candidates and estimate their centers |
| `grouping.rs` | Group and score geometrically plausible marker configurations |
| `homography.rs` | Estimate geometric transformations |
| `validation.rs` | Validate alignment quality and signal failures |
| `pipeline.rs` | Coordinate the alignment pipeline |

The alignment pipeline uses the expected marker geometry from the template and the detected marker locations in the input image.

### 6.5 Homography and Perspective Rectification

A projective homography maps points between two coordinate systems.

In homogeneous coordinates:

\[
\lambda
\begin{bmatrix}
x'\\
y'\\
1
\end{bmatrix}
=
H
\begin{bmatrix}
x\\
y\\
1
\end{bmatrix}
\]

where:

- \(H\) is the estimated homography matrix.
- \((x,y)\) represents a point in the input image.
- \((x',y')\) represents its transformed location.
- \(\lambda\) is a scale factor.

The estimated transformation is used to rectify the sheet into canonical template coordinates.

The resulting image is the input to the downstream recognition stage.

---

## 7. Bubble Recognition Layer

**Location:** `src/recognition/`

The recognition subsystem interprets the optical state of answer bubbles.

It operates on the rectified image and the geometric regions supplied by the template.

Its major components include:

| Component | Source path | Responsibility |
|---|---|---|
| Geometry mapping | `geometry.rs` | Convert normalized template geometry into image regions |
| Bubble sampling | `sampling.rs` | Extract optical measurements using concentric sampling |
| Classification | `classification.rs` | Classify bubble fill states |
| Aggregation | `aggregation.rs` | Combine option classifications into question responses |
| Diagnostics | `diagnostics.rs` | Produce recognition telemetry and structured diagnostics |

### 7.1 Region Mapping

The template describes bubble centers and sizes using normalized geometry.

The recognition subsystem maps these positions into pixel coordinates on the rectified image.

This allows the same template geometry to be used independently of the original scan resolution.

### 7.2 Concentric Sampling

OMNISCAN uses concentric sampling regions to analyze bubble interiors.

The sampling design separates the interior core from the boundary ring.

This helps prevent the printed outline of a bubble from being mistaken for a student's pencil mark.

The subsystem also estimates local background information to improve the interpretation of optical measurements.

### 7.3 Bubble Classification

The classification stage uses hysteresis thresholding to distinguish bubble fill states.

The classification model includes:

- `Filled`
- `Blank`
- `Uncertain`

The `Uncertain` state is important because not every optical measurement should be converted into a definitive selection.

### 7.4 Response Aggregation

Individual bubble classifications are combined to determine the response for an entire question.

The aggregation stage distinguishes:

- `Selected`
- `Blank`
- `Multiple`
- `Ambiguous`

It also preserves confidence information and review conditions.

For example, multiple apparently filled options or insufficient separation between competing measurements can require manual review.

### 7.5 Recognition Diagnostics

The recognition subsystem produces structured telemetry, including stage timings and response information.

The current recognition report schema is:

```text
omniscan-recognition-report-v2
```

This report forms the interface between recognition and evaluation.

---

## 8. Candidate Identification Layer

**Location:** `src/candidate/`

Candidate identification is handled separately from question-response recognition.

The candidate subsystem is responsible for:

- Candidate ID grid geometry.
- Digit-column sampling.
- Digit classification.
- Candidate identifier decoding.
- Candidate roster ingestion.
- Identity resolution.

### 8.1 Candidate ID Decoding

The candidate identifier is represented through a configurable grid of digit bubbles.

The decoder examines each digit column and determines its optical state.

It supports explicit handling of uncertain, blank, and multiple-mark conditions rather than assuming every column contains one valid digit.

### 8.2 Candidate Roster Mapping

A decoded identifier can optionally be matched against a CSV candidate roster.

The mapping subsystem uses an identifier-to-candidate lookup.

Identity resolution distinguishes different outcomes, including successful mapping and conditions requiring review.

The roster is optional; candidate ID decoding can be performed without mapping the result to a candidate name or roll number.

### 8.3 Separation from Recognition

Candidate identification and question-response recognition share the rectified image and template geometry, but they represent different domain responsibilities.

Keeping them separate makes it possible to test candidate decoding independently of answer evaluation.

---

## 9. Assessment Evaluation Layer

**Location:** `src/evaluation/`

The evaluation subsystem converts recognized responses into academic scores.

It does not perform image decoding, preprocessing, or bubble recognition.

Its major responsibilities include:

- Answer-key domain models.
- JSON answer-key ingestion.
- CSV answer-key ingestion.
- Template cross-validation.
- Fixed-point score arithmetic.
- Marking rules.
- Partial-credit policies.
- Evaluation-state management.
- Evaluation report generation.

### 9.1 Answer-Key Ingestion

The evaluation module accepts answer keys in JSON and CSV formats.

The ingestion layer parses the external representation and constructs validated domain objects.

### 9.2 Fixed-Point Scoring

OMNISCAN represents scores using integer millimarks.

Conceptually:

\[
1\text{ mark}=1000\text{ millimarks}
\]

This avoids ordinary floating-point accumulation errors during scoring.

Scores are serialized as decimal strings to preserve their exact values.

### 9.3 Evaluation Engine

The evaluation engine compares recognized responses with the authoritative answer key.

It uses an explicit evaluation-state model to distinguish different response outcomes.

The implementation includes seven `EvaluationStatus` variants and four multiple-select partial-credit policies.

The evaluation subsystem also records aggregate results and review conditions.

### 9.4 Standalone Evaluation

The evaluation module can operate independently using a previously generated recognition report.

This is exposed through:

```text
omniscan evaluate
```

The standalone evaluation workflow does not need the original image or OpenCV processing.

This separation is useful when answer keys change or when an assessment needs to be regraded.

---

## 10. Dataset and Ground-Truth Support

Two additional modules support dataset preparation and validation.

### 10.1 Manifest Module

**Location:** `src/manifest/`

The manifest module represents dataset manifests and their records.

Its responsibilities include:

- Dataset manifest parsing.
- Dataset split representation.
- Record validation.
- Duplicate record detection.
- Path-security validation.

The path validation logic helps prevent unsafe paths, including absolute paths and path traversal through `..`.

### 10.2 Labels Module

**Location:** `src/labels/`

The labels module parses ground-truth annotations.

Ground truth provides an authoritative reference against which recognition outputs can be compared.

This is important for controlled testing and future dataset-level validation.

The presence of these modules does not mean that the `benchmark` command is fully implemented. Dataset-level benchmark execution remains deferred.

---

## 11. Command-Line Interface Layer

**Locations:**

```text
src/cli.rs
src/main.rs
```

The CLI layer is the entry point for user interaction.

It is responsible for:

- Defining command-line arguments.
- Parsing options and paths.
- Routing commands to their execution logic.
- Formatting command output.
- Returning appropriate process exit codes.

The application exposes the following commands:

| Command | Responsibility | Implementation status |
|---|---|---|
| `validate-image` | Validate an input image | Implemented |
| `preprocess` | Generate preprocessing diagnostics | Implemented |
| `inspect-template` | Inspect and validate a template | Implemented |
| `process` | Execute single-sheet recognition | Implemented |
| `evaluate` | Perform standalone evaluation | Implemented |
| `batch` | Process a directory of sheets | Deferred / incomplete |
| `benchmark` | Run dataset-level benchmarks | Stub |

The CLI is an interface to the processing modules; it does not replace their domain responsibilities.

---

## 12. End-to-End Data Flow

This section follows one answer sheet through the system.

### Step 1: Input and configuration

The user supplies:

- An input image.
- A template JSON file.
- Optionally, an answer key.
- Optionally, a candidate roster.

The CLI validates and routes these inputs to the relevant processing operations.

### Step 2: Image ingestion and preprocessing

The imaging subsystem decodes the raster image and performs the required preprocessing operations.

The image is converted into project-owned image representations.

### Step 3: Geometric alignment

The alignment pipeline detects fiducials, groups plausible candidates, estimates a homography, and rectifies the sheet.

The result is a canonical image whose geometry corresponds to the configured template.

### Step 4: Question-response recognition

The recognition subsystem maps option regions from the template to the rectified image.

It samples each bubble, classifies the optical state, and aggregates option states into question-level responses.

### Step 5: Candidate identification

The candidate subsystem decodes the candidate ID grid.

If a roster was supplied, the decoded identifier is resolved against the roster.

### Step 6: Recognition report

The question responses and candidate identity information are assembled into a structured recognition report.

The report preserves recognition states and diagnostic information.

### Step 7: Assessment evaluation

If an answer key was supplied, the evaluation subsystem consumes the recognition report and calculates the assessment outcome.

Otherwise, the recognition report can be evaluated later through the standalone `evaluate` command.

### Step 8: Output generation

The CLI exports the configured image and JSON artifacts, including rectified images, diagnostic overlays, recognition results, and optional evaluation reports.

---

## 13. Architectural Separation and Design Benefits

### 13.1 OpenCV Isolation

Native OpenCV types are contained within the imaging subsystem.

This prevents computer-vision implementation details from spreading into the domain and evaluation layers.

### 13.2 Independent Evaluation

The evaluation subsystem operates on structured recognition data rather than raw image buffers.

Consequently, regrading does not require repeating image processing.

### 13.3 Configurable Layouts

Templates externalize geometric information.

The algorithms can use the same layout contracts across different supported sheet configurations.

### 13.4 Explicit Uncertainty

Recognition uncertainty is represented through domain states and diagnostics.

This avoids silently converting weak optical evidence into a confident answer.

### 13.5 Testability

The module boundaries allow focused testing of:

- Geometric calculations.
- Template validation.
- Image processing.
- Bubble sampling and classification.
- Candidate decoding.
- Roster mapping.
- Answer-key parsing.
- Scoring and evaluation.

This reduces the need to exercise the entire image pipeline for every domain-level test.

---

## 14. Current Architectural Scope

The current implementation is a local-first Rust CLI.

The following features are outside the implemented academic MVP:

- Graphical user interface.
- Web application.
- Database-backed persistence.
- Cloud processing.
- Multi-user or multi-tenant operation.
- ML-based recognition.
- Fully implemented directory-level batch processing.
- Dataset-level benchmark execution.

The current architecture should therefore be understood as the implemented single-sheet processing system, not as a completed deployment platform.

Future interfaces could reuse the processing and domain modules, but no such interfaces are part of the current deliverable.

---

## 15. Related Documentation

- [Getting Started](getting-started.md)
- [User Manual](user-manual.md)
- [CLI Reference](cli-reference.md)
- [Template Format](template-format.md)
- [Answer Key Format](answer-key-format.md)
- [Algorithms and Methodology](algorithms-and-methodology.md)
- [Implementation Details](implementation-details.md)
- [Testing and Validation](testing-and-validation.md)
- [Academic Report](academic-report.md)