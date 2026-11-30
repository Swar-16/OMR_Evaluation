# OMNISCAN

**A Local-First, Template-Driven Optical Mark Recognition and Assessment System**

OMNISCAN is an open-source Optical Mark Recognition (OMR) system developed in Rust. It processes scanned examination answer sheets, detects registration markers, corrects perspective distortion, recognizes marked responses, identifies candidates, and evaluates answers against configurable answer keys.

The system is designed around three principles:

- **Deterministic processing:** Use explicit geometric and image-processing algorithms rather than opaque recognition models.
- **Explainable recognition:** Preserve ambiguous responses for human review instead of silently guessing.
- **Reliable assessment:** Use fixed-point arithmetic for deterministic scoring and reproducible results.

---

## 1. Project Overview

Traditional examination evaluation can involve substantial manual effort. Optical Mark Recognition automates the identification of filled bubbles on objective answer sheets.

However, real-world scans may contain skew, rotation, perspective distortion, uneven illumination, and ambiguous markings. A reliable OMR system must handle these conditions while keeping its recognition and scoring decisions auditable.

OMNISCAN addresses this problem through a modular, template-driven processing pipeline.

### Key capabilities

- Image validation and preprocessing.
- Otsu and adaptive Gaussian thresholding.
- Fiducial marker detection and geometric sheet alignment.
- Perspective correction using projective homography.
- Template-based bubble sampling and classification.
- Identification of candidate IDs using bubble grids.
- Candidate roster reconciliation using CSV files.
- Answer-key ingestion through JSON and CSV.
- Configurable marking schemes, including negative marking and partial credit.
- Structured JSON reports and visual diagnostic artifacts.
- Independent offline evaluation of previously recognized responses.

## 2. How It Works

OMNISCAN separates recognition from assessment.

```text
              INPUT ANSWER SHEET
                      |
                      v
             Image Validation
                      |
                      v
              Preprocessing
                      |
                      v
            Fiducial Detection
                      |
                      v
          Geometric Registration
                      |
                      v
          Perspective Rectification
                      |
                      v
             Bubble Sampling
                      |
                      v
          Response Classification
                      |
              +-------+-------+
              |               |
              v               v
       Candidate ID      Question Responses
         Decoding          Aggregation
              |               |
              v               |
       Roster Mapping          |
              |               |
              +-------+-------+
                      |
                      v
             Recognition Report
                      |
              +-------+-------+
              |               |
              v               v
          Answer Key      Recognition Data
              |               |
              +-------+-------+
                      |
                      v
             Evaluation Engine
                      |
                      v
             Evaluation Report
```

The recognition subsystem produces structured response data. The evaluation subsystem consumes that data independently, allowing an existing recognition report to be re-evaluated without processing the original image again.

## 3. Technology Stack

| Component | Technology |
|---|---|
| Programming language | Rust (2021 Edition) |
| Computer vision | OpenCV 4.x |
| CLI framework | Clap |
| Serialization | Serde and Serde JSON |
| CSV processing | csv crate |
| Error handling | thiserror |
| Build system | Cargo |

The project uses Rust for its core processing and domain logic, with native OpenCV operations isolated inside the imaging subsystem.

## 4. Repository Structure

```text
OMR_Evaluation/
├── configs/
│   └── templates/
├── examples/
│   ├── generate_synthetic_sheet.rs
│   └── synthetic-demo/
├── src/
│   ├── candidate/
│   ├── core/
│   ├── evaluation/
│   ├── imaging/
│   ├── labels/
│   ├── layout/
│   ├── manifest/
│   ├── recognition/
│   ├── cli.rs
│   ├── error.rs
│   ├── lib.rs
│   └── main.rs
├── tests/
├── docs/
├── Cargo.toml
├── Cargo.lock
└── README.md
```

The source code is organized into modules that separate image processing, geometric layout, recognition, candidate identification, and evaluation.

## 5. Getting Started

### Prerequisites

- Rust stable toolchain and Cargo.
- OpenCV 4.x development libraries.
- A compatible C++ compiler and the required OpenCV binding-generation dependencies.
- Windows 10/11 or a compatible Linux environment.

Refer to the [Getting Started Guide](docs/getting-started.md) for environment configuration and platform-specific OpenCV setup.

### Clone the repository

```powershell
git clone https://github.com/Swar-16/OMR_Evaluation.git
cd OMR_Evaluation
```

### Build

```powershell
cargo build --release
```

### Verify the application

```powershell
cargo run --release -- --help
```

## 6. Run the Synthetic Demonstration

The repository includes a self-contained synthetic examination sheet, template, answer key, candidate roster, and expected ground truth.

No external dataset or network connection is required to execute the demonstration.

### Inspect the template

```powershell
cargo run --release -- inspect-template configs/templates/synthetic-standard-30q-v1.json
```

### Validate the input image

```powershell
cargo run --release -- validate-image examples/synthetic-demo/synthetic_sheet.png
```

### Process the answer sheet

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json `
  -m examples/synthetic-demo/candidate_roster.csv `
  -o examples/synthetic-demo/output `
  --overwrite
```

### Inspect the results

The processing pipeline produces:

- `rectified.png` — perspective-corrected canonical sheet.
- `overlay.png` — visual diagnostic overlay.
- `diagnostics.json` — alignment and processing diagnostics.
- `results.json` — structured recognition report.
- `evaluation.json` — assessment evaluation report.

### Run standalone offline evaluation

```powershell
cargo run --release -- evaluate `
  examples/synthetic-demo/output/results.json `
  -k examples/synthetic-demo/answer_key.json `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -o examples/synthetic-demo/output/offline_evaluation.json `
  --overwrite
```

This demonstrates that grading can be performed independently of image recognition.

For the complete walkthrough, expected outputs, and evaluation breakdown, see the [Synthetic Demonstration Guide](examples/synthetic-demo/README.md).

## 7. Assessment and Scoring

OMNISCAN supports configurable marking rules, including:

- All-or-nothing scoring.
- Proportional strict scoring.
- Proportional scoring with penalty.
- Discrete per-option scoring.

Scores use integer millimark fixed-point arithmetic internally and are serialized as exact decimal strings.

The recognition system also distinguishes between selected, blank, multiple-marked, and ambiguous responses. Ambiguous responses can be flagged for human review rather than being automatically converted into an answer.

## 8. Testing

Run the complete test suite:

```powershell
cargo test --all-targets
```

The project includes unit and integration tests for geometric alignment, image preprocessing, bubble classification, candidate decoding, answer-key ingestion, evaluation, CLI workflows, and the synthetic end-to-end demonstration.

The current project test suite has **582 passing tests**, with no reported failures.

## 9. Current Scope and Limitations

The current implementation focuses on single-sheet, template-driven OMR processing.

Known limitations:

- Only supported single-page raster images are processed; PDF and multi-page document workflows are outside the current scope.
- Sheet alignment requires four fiducial markers defined in the template.
- Batch processing is not yet implemented; the `batch` command is currently incomplete.
- The `benchmark` command is currently a stub.
- Real-world dataset calibration and accuracy evaluation have not yet been established.
- The included synthetic demonstration validates a controlled, reproducible workflow, not generalization to arbitrary examination sheets.

OMNISCAN does not currently attempt automatic recognition of arbitrary, previously unseen answer-sheet layouts. A valid template is required.

## 10. Documentation

The documentation is organized to serve both application users and readers interested in the engineering implementation.

| Document | Purpose |
|---|---|
| Getting Started | Environment setup, dependencies, build, and first run |
| User Manual | How to configure and operate OMNISCAN |
| CLI Reference | Commands, arguments, and options |
| Template Format | Sheet geometry and template configuration |
| Answer Key Format | JSON/CSV answer keys and marking rules |
| System Architecture | Modules, responsibilities, and data flow |
| Algorithms and Methodology | Image processing, alignment, sampling, and classification |
| Implementation Details | Engineering decisions and implementation walkthrough |
| Testing and Validation | Test strategy and synthetic demonstration |
| Academic Report | Problem statement, methodology, results, and limitations |

## 11. Academic Scope

OMNISCAN is developed as an academic project exploring the application of computer vision, geometric transformations, deterministic classification, and software engineering principles to automated examination assessment.

The emphasis is on building a transparent and reproducible processing system rather than relying on a black-box machine-learning model.

Future extensions may include batch processing, real-world dataset validation, performance benchmarking, and support for additional assessment workflows.

---

## License

This project is distributed under the MIT License. See [LICENSE](LICENSE) for details.