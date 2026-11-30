# OMNISCAN Implementation Details

## 1. Introduction

OMNISCAN is implemented as a modular Rust application using the Rust 2021 Edition.

The implementation combines:

- Rust for application logic and domain modeling.
- OpenCV for image-processing operations.
- Serde for structured data serialization and deserialization.
- JSON and CSV for external configuration and data exchange.
- Clap for command-line argument parsing.
- Strongly typed errors for predictable failure handling.

The project follows a local-first design. Its core processing workflow runs locally and does not require a remote service, external database, or network connection during normal execution.

This document describes the implementation organization and the responsibilities of its major components.

---

## 2. Technology Stack

| Technology | Role |
|---|---|
| Rust 2021 | Primary programming language |
| OpenCV 4.x | Image decoding, processing, and geometric transformations |
| `opencv` 0.102 | Rust bindings for OpenCV |
| `clap` 4.5 | Command-line interface and argument parsing |
| `serde` 1.0 | Serialization and deserialization |
| `serde_json` 1.0 | JSON configuration and report handling |
| `csv` 1.3 | CSV input processing |
| `thiserror` 2.0 | Typed error definitions |

The project uses the following Cargo dependency configuration:

```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
csv = "1.3"
opencv = { version = "0.102", default-features = false, features = ["imgcodecs", "imgproc"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
thiserror = "2.0"
```

The OpenCV dependency enables the `imgcodecs` and `imgproc` features rather than enabling every available OpenCV module.

This keeps the native dependency surface focused on the image operations required by the application.

---

## 3. Project Structure

The application source is organized into domain-oriented modules.

```text
OMR_Evaluation/
│
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── README.md
├── LICENSE
│
├── configs/
│   └── templates/
│
├── examples/
│   └── synthetic-demo/
│
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── cli.rs
│   ├── error.rs
│   │
│   ├── core/
│   ├── layout/
│   ├── imaging/
│   │   └── alignment/
│   ├── recognition/
│   ├── candidate/
│   ├── evaluation/
│   ├── manifest/
│   └── labels/
│
├── tests/
│
└── docs/
```

### 3.1 Application Entry Points

**`src/main.rs`**

The executable entry point.

It starts the command-line application and delegates command handling to the CLI layer.

**`src/lib.rs`**

The library entry point.

It exposes the application modules so that the implementation can be organized into reusable components and exercised by tests.

**`src/cli.rs`**

Defines command-line arguments and subcommands and coordinates their execution.

**`src/error.rs`**

Provides shared application error definitions.

---

## 4. Domain and Geometry Implementation

### 4.1 Core Module

**Location:** `src/core/`

The core module provides foundational geometric types.

Examples include:

- `Point2D`
- `Size2D`
- `Rect`
- `Circle`
- Page orientation types

These types represent geometry independently of OpenCV.

The use of project-owned geometric representations avoids exposing native computer-vision types throughout the application.

### 4.2 Layout Module

**Location:** `src/layout/`

The layout module implements the template domain.

Its responsibilities include:

- Template data models.
- Question and option layouts.
- Candidate identifier geometry.
- Registration marker definitions.
- Template JSON deserialization.
- Structural and geometric validation.

Templates are external configuration files rather than hard-coded layouts.

This allows the processing pipeline to use different supported sheet configurations without changing the recognition algorithms.

---

## 5. Image Representation and OpenCV Integration

### 5.1 Imaging Module

**Location:** `src/imaging/`

The imaging module contains the OpenCV-facing implementation.

Its responsibilities include:

- Image decoding.
- Input validation.
- Grayscale conversion.
- Binary image generation.
- Fiducial detection.
- Geometric alignment.
- Perspective rectification.
- Diagnostic image generation.

### 5.2 Project-Owned Image Types

The implementation uses project-owned image abstractions, including:

| Type | Purpose |
|---|---|
| `ImageBuffer` | General image-buffer representation |
| `GrayImage` | Grayscale image representation |
| `BinaryImage` | Binary image representation |

These abstractions establish a boundary between native OpenCV operations and the rest of the application.

In particular, the recognition and evaluation layers should work with application-level representations rather than directly manipulating OpenCV's native `cv::Mat` objects.

The binary-image convention used by the domain model is:

- `0`: foreground ink.
- `255`: background paper.

Maintaining this convention consistently is important for thresholding, sampling, and classification.

### 5.3 OpenCV Feature Selection

The Cargo dependency enables:

```toml
features = ["imgcodecs", "imgproc"]
```

The `imgcodecs` feature supports image input and output.

The `imgproc` feature provides the image-processing operations needed by the application.

The OpenCV dependency is configured with default features disabled to avoid unnecessary modules.

---

## 6. Alignment Implementation

**Location:** `src/imaging/alignment/`

The alignment subsystem is responsible for converting detected fiducial positions into a valid geometric transformation.

Its implementation is organized around:

- Fiducial candidate detection.
- Geometric grouping.
- Homography estimation.
- Alignment validation.
- Pipeline coordination.

### 6.1 Fiducial Detection

The detector identifies possible registration markers from image contours.

Candidate regions are evaluated using geometric characteristics before being accepted as plausible markers.

The detector also estimates marker centers using image moments.

### 6.2 Geometric Grouping

The grouping stage evaluates combinations of detected candidates.

The objective is to find a geometrically consistent set of four perimeter markers.

### 6.3 Homography Estimation

The homography component estimates a projective transformation between the detected marker coordinates and the expected template coordinates.

The transformation is then used by the rectification stage.

### 6.4 Validation

Alignment validation checks whether the selected geometric configuration is suitable for downstream processing.

Invalid alignment must be treated as a processing failure rather than allowing unreliable geometry to propagate into recognition.

---

## 7. Recognition Implementation

**Location:** `src/recognition/`

The recognition module interprets optical measurements from the rectified image.

Its responsibilities include:

1. Mapping normalized template geometry to image coordinates.
2. Sampling bubble interiors.
3. Estimating local background information.
4. Classifying bubble states.
5. Aggregating option classifications.
6. Producing recognition diagnostics.

### 7.1 Sampling

The implementation uses concentric sampling regions.

The interior core measures the student's mark, while the surrounding boundary region helps account for the printed bubble outline and local background.

This reduces the risk of classifying a printed boundary as a filled response.

### 7.2 Classification

The classification stage uses hysteresis-based decision logic.

It preserves an uncertain state when the optical measurement does not provide sufficient evidence for a confident filled or blank classification.

### 7.3 Aggregation

The aggregation stage converts option-level classifications into question-level response states.

The recognition model distinguishes selected, blank, multiple-mark, and ambiguous responses.

The result is represented in the structured recognition report.

---

## 8. Candidate Identification Implementation

**Location:** `src/candidate/`

The candidate module handles candidate ID decoding and optional roster mapping.

Its responsibilities include:

- Candidate grid geometry.
- Digit-column sampling.
- Digit classification.
- Identifier decoding.
- CSV roster parsing.
- Identity resolution.

The separation between decoding and roster mapping is intentional.

The decoder determines the identifier represented by the marked grid. The mapping subsystem resolves that identifier against the supplied candidate records.

This makes it possible to test the two operations independently.

---

## 9. Evaluation Implementation

**Location:** `src/evaluation/`

The evaluation module implements the assessment domain.

Its responsibilities include:

- Answer-key parsing.
- Answer-key validation.
- Template cross-validation.
- Marking rules.
- Fixed-point score arithmetic.
- Partial-credit handling.
- Evaluation report generation.

### 9.1 Answer-Key Formats

The implementation supports JSON and CSV answer-key ingestion.

The ingestion layer converts external data into validated application-level answer-key representations.

### 9.2 Fixed-Point Score Representation

Scores are represented internally using integer millimarks.

\[
1\text{ mark}=1000\text{ millimarks}
\]

For example:

\[
4\text{ marks}=4000\text{ millimarks}
\]

This allows score accumulation using integer arithmetic.

The resulting values are serialized as decimal strings to preserve exact score representation.

### 9.3 Standalone Evaluation

The evaluation module can consume an existing recognition report.

This supports re-evaluation without repeating image decoding, alignment, sampling, or recognition.

The CLI exposes this workflow through the `evaluate` command.

---

## 10. Manifest and Ground-Truth Implementation

### 10.1 Manifest Module

**Location:** `src/manifest/`

The manifest module handles dataset manifest parsing and validation.

It also includes path-security validation to help prevent unsafe path references.

This provides a foundation for controlled dataset organization and future benchmark workflows.

### 10.2 Labels Module

**Location:** `src/labels/`

The labels module handles ground-truth annotation parsing.

Ground-truth data provides expected responses for validation and testing.

It is important to distinguish the existence of manifest and label parsing from full benchmark execution: the dataset-level `benchmark` CLI command remains a stub.

---

## 11. Serialization and Data Exchange

OMNISCAN uses JSON and CSV for external data exchange.

### 11.1 JSON

JSON is used for:

- Template configurations.
- JSON answer keys.
- Recognition reports.
- Evaluation reports.
- Diagnostic output.

Serde provides the serialization and deserialization framework.

The application uses `serde_json` to read and write JSON representations.

### 11.2 CSV

CSV is used for:

- Candidate roster data.
- CSV answer keys.

The `csv` crate handles tabular input parsing.

Using standard external formats makes the application easier to inspect and integrate with other tools.

---

## 12. Error Handling

OMNISCAN uses typed error definitions and explicit validation boundaries.

The `thiserror` crate supports the definition of structured Rust errors.

Errors can originate from different stages, including:

- Input image decoding.
- Image validation.
- Template parsing.
- Template validation.
- Alignment.
- Recognition.
- Candidate decoding.
- Answer-key ingestion.
- Evaluation.
- Output generation.

The objective is to prevent invalid inputs or failed processing stages from being silently treated as successful results.

Error handling is particularly important in OMR because a failure in an early stage can invalidate all subsequent measurements.

For example, an unsuccessful alignment must not be treated as a valid canonical image.

---

## 13. Output Generation

The CLI coordinates the export of generated artifacts.

Depending on the selected command and options, the processing workflow can produce:

| Artifact | Description |
|---|---|
| `rectified.png` | Rectified canonical sheet |
| `overlay.png` | Diagnostic visualization |
| `diagnostics.json` | Processing and recognition diagnostics |
| `results.json` | Structured recognition results |
| `evaluation.json` | Assessment evaluation results |

The process command also supports explicit output paths for individual artifacts.

The `--overwrite` flag controls whether existing output paths may be replaced.

The standalone evaluation command can write a separate evaluation report.

---

## 14. Testing Organization

**Location:** `tests/`

The project uses Rust's testing framework for unit and integration testing.

The test suite covers multiple layers of the implementation.

Representative test areas include:

| Area | Testing focus |
|---|---|
| Core geometry | Geometric primitives and coordinate behavior |
| Template validation | Parsing, structural validation, and geometry bounds |
| Image decoding | Supported formats and input limits |
| Preprocessing | Grayscale conversion and thresholding |
| Fiducial detection | Marker detection and localization |
| Alignment | Grouping, homography, and rectification |
| Bubble geometry | Normalized coordinate mapping |
| Bubble sampling | Concentric sampling and background estimation |
| Classification | Optical fill-state decisions |
| Aggregation | Question-level response states |
| Candidate decoding | Digit-column classification |
| Candidate mapping | CSV ingestion and identity resolution |
| Answer-key ingestion | JSON and CSV parsing |
| Evaluation | Marking rules and score calculations |
| CLI integration | Command execution and output artifacts |

### 14.1 Running Tests

Run the complete test suite:

```powershell
cargo test
```

To run tests across all targets:

```powershell
cargo test --all-targets
```

### 14.2 Formatting

Check Rust formatting:

```powershell
cargo fmt --check
```

Apply formatting:

```powershell
cargo fmt
```

### 14.3 Linting

Run Clippy across targets and features:

```powershell
cargo clippy --all-targets --all-features -- -D warnings
```

These commands form part of the project's development quality checks.

---

## 15. Build and Toolchain Configuration

### 15.1 Rust Toolchain

The repository includes `rust-toolchain.toml`:

```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
targets = ["x86_64-pc-windows-msvc"]
```

This declares the stable Rust toolchain and the components used by the project.

### 15.2 Cargo Lockfile

`Cargo.lock` records the resolved dependency versions.

It helps make builds reproducible by keeping the dependency resolution consistent across environments.

### 15.3 Native OpenCV Dependency

Because the application uses native OpenCV libraries, building the project requires a compatible OpenCV installation and Rust binding-generation environment.

The required environment configuration is operating-system dependent.

Refer to [Getting Started](getting-started.md) for the setup procedure.

---

## 16. Current Implementation Boundaries

The current application is a local-first, single-sheet OMR CLI.

The following features are not part of the implemented academic MVP:

- Graphical user interface.
- Web application.
- Database-backed persistence.
- Cloud execution.
- Machine-learning inference.
- Fully implemented directory-level batch processing.
- Dataset-level benchmark execution.

The `batch` and `benchmark` subcommands are registered in the CLI, but their full execution workflows remain incomplete.

The preprocessing command's own benchmark mode is a separate implemented capability.

These distinctions are important when describing the current implementation to reviewers.

---

## 17. Conclusion

OMNISCAN uses a modular Rust implementation to separate image processing, geometry, recognition, candidate identification, and assessment evaluation.

Its implementation emphasizes:

- Clear module responsibilities.
- Controlled integration with native OpenCV operations.
- Template-driven geometry.
- Explicit recognition uncertainty.
- Deterministic fixed-point scoring.
- Structured data exchange.
- Automated testing.

This architecture provides a foundation for extending the application while keeping the current academic deliverable focused on a reproducible local OMR workflow.

## Related Documentation

- [Getting Started](getting-started.md)
- [System Architecture](system-architecture.md)
- [Algorithms and Methodology](algorithms-and-methodology.md)
- [CLI Reference](cli-reference.md)
- [User Manual](user-manual.md)
- [Template Format](template-format.md)
- [Answer Key Format](answer-key-format.md)
- [Testing and Validation](testing-and-validation.md)
- [Academic Report](academic-report.md)