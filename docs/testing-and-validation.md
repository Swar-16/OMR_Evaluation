# OMNISCAN Testing and Validation

## 1. Introduction

Testing is an important part of OMNISCAN because an error in any processing stage can affect the final assessment result.

For example:

- Incorrect image decoding can corrupt the input.
- Incorrect fiducial detection can produce an invalid alignment.
- Incorrect rectification can shift bubble coordinates.
- Incorrect bubble classification can change a student's response.
- Incorrect answer-key handling can produce an invalid score.

OMNISCAN uses a layered testing approach to validate individual components as well as the integrated processing workflow.

The project also includes a self-contained synthetic demonstration that exercises the application without requiring an external dataset or physical scanner.

This document describes the testing strategy, validation workflow, quality gates, and current limitations.

---

## 2. Testing Objectives

The testing strategy focuses on five objectives.

### 2.1 Component Correctness

Verify that individual modules behave according to their intended responsibilities.

Examples include:

- Geometric calculations.
- Template validation.
- Image preprocessing.
- Fiducial detection.
- Bubble sampling.
- Candidate identification.
- Answer-key parsing.
- Score calculation.

### 2.2 Pipeline Integration

Verify that the major processing stages work together.

A component may pass its isolated tests but still fail when integrated with other components.

Integration testing helps detect these problems.

### 2.3 Input Validation

Verify that invalid or unsupported inputs are rejected appropriately.

Examples include:

- Invalid image paths.
- Unsupported image formats.
- Invalid template definitions.
- Malformed answer keys.
- Invalid candidate mapping files.

### 2.4 Output Consistency

Verify that generated artifacts are structurally valid and contain the expected information.

### 2.5 Reproducibility

Provide a demonstration that can be executed locally using files committed to the repository.

The demonstration should not depend on external datasets, network services, or manually prepared scanner output.

---

## 3. Testing Layers

The test suite is organized around the application's major components.

| Testing layer | Main objective |
|---|---|
| Unit testing | Validate individual functions and domain operations |
| Component testing | Validate behavior within a subsystem |
| Integration testing | Validate interactions between subsystems |
| End-to-end testing | Exercise a complete application workflow |
| Regression testing | Detect unintended behavior changes |

### 3.1 Unit Tests

Unit tests focus on small, isolated operations.

Examples include:

- Geometric calculations.
- Coordinate transformations.
- Template constraints.
- Classification decisions.
- Fixed-point arithmetic.
- Answer-key validation.

These tests help identify errors close to their source.

### 3.2 Component Tests

Component-level tests verify the behavior of larger subsystems.

Examples include:

- Fiducial candidate detection.
- Bubble measurement.
- Candidate ID decoding.
- Roster mapping.
- Evaluation logic.

### 3.3 Integration Tests

Integration tests verify that multiple modules work together through their defined interfaces.

For example, recognition results must be represented in a form that the evaluation module can consume.

Similarly, template geometry must be interpreted consistently by alignment and recognition.

### 3.4 End-to-End Tests

End-to-end tests exercise the application through a complete workflow.

The synthetic demo provides a reproducible fixture for this purpose.

---

## 4. Synthetic Demonstration Dataset

OMNISCAN includes a synthetic demonstration under:

```text
examples/synthetic-demo/
```

The demonstration is designed to validate the complete local workflow.

It includes:

- A generated answer-sheet image.
- A corresponding template.
- An answer key.
- Candidate roster information.
- Expected ground-truth responses.

The synthetic image is generated locally and does not require an external dataset, network download, or physical scanner.

### 4.1 Synthetic Sheet Characteristics

The demonstration sheet has the following characteristics:

| Property | Value |
|---|---:|
| Image dimensions | 2480 × 3508 pixels |
| Image representation | Gray8 PNG |
| Number of questions | 30 |
| Options per question | 4 |
| Option labels | A, B, C, D |
| Question arrangement | 3 columns of 10 |
| Registration markers | 4 |
| Candidate identifier | 6 digits |

The corresponding template is:

```text
configs/templates/synthetic-standard-30q-v1.json
```

### 4.2 Candidate Roster

The synthetic demonstration includes a CSV roster that maps the decoded candidate identifier to a candidate record.

The example record is:

| Field | Value |
|---|---|
| Candidate ID | `104251` |
| Roll number | `CS-2026-042` |
| Name | `Alex Smith` |

These are synthetic demonstration values, not real student records.

### 4.3 Answer Key

The demonstration uses:

```text
examples/synthetic-demo/answer_key.json
```

The marking configuration includes:

- Correct response: +4 marks.
- Incorrect response: -1 mark.

The example is intended to exercise recognition and evaluation behavior, including blank and ambiguous responses.

---

## 5. End-to-End Validation Workflow

The synthetic demonstration can be executed from the repository root.

### Step 1: Build the Application

```powershell
cargo build --release
```

This verifies that the application and its dependencies compile in release mode.

### Step 2: Validate the Synthetic Image

```powershell
cargo run --release -- validate-image `
  examples/synthetic-demo/synthetic_sheet.png
```

This checks whether the image can be read and passes the application's image validation.

### Step 3: Inspect the Template

```powershell
cargo run --release -- inspect-template `
  configs/templates/synthetic-standard-30q-v1.json
```

This loads the template and checks its geometry.

### Step 4: Process the Sheet

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json `
  -m examples/synthetic-demo/candidate_roster.csv `
  -o examples/synthetic-demo/output `
  --overwrite
```

The processing workflow performs image preparation, alignment, rectification, recognition, candidate identification, and evaluation.

### Step 5: Inspect Generated Artifacts

The output directory contains the processing artifacts:

```text
examples/synthetic-demo/output/
├── rectified.png
├── overlay.png
├── diagnostics.json
├── results.json
└── evaluation.json
```

The generated artifacts allow the processing result to be inspected beyond the final score.

### Step 6: Run Standalone Evaluation

The recognition output can also be evaluated independently:

```powershell
cargo run --release -- evaluate `
  examples/synthetic-demo/output/results.json `
  -k examples/synthetic-demo/answer_key.json `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -o examples/synthetic-demo/output/offline_evaluation.json `
  --overwrite
```

This demonstrates that evaluation can be performed from an existing recognition report without processing the original image again.

---

## 6. Ground-Truth Validation

The synthetic demonstration includes:

```text
examples/synthetic-demo/ground_truth.json
```

This file contains the expected outputs for the demonstration.

The end-to-end tests use the ground truth to verify that the generated recognition and evaluation results match the expected behavior.

This is important because successful execution alone does not establish correctness.

A command may complete without an error while still producing an incorrect response.

Ground-truth comparison provides a stronger validation mechanism for the synthetic fixture.

### 6.1 Recognition Validation

Recognition results are compared against the expected responses.

The comparison helps detect errors in:

- Question identification.
- Option identification.
- Blank-response handling.
- Multiple-mark handling.
- Ambiguity handling.

### 6.2 Evaluation Validation

The evaluation output is checked against the expected assessment result.

The standalone evaluation test also verifies consistency between the evaluation generated during processing and the evaluation generated independently from the recognition report.

This checks that the two execution paths produce consistent results for the fixture.

---

## 7. Expected Synthetic Demonstration Results

The synthetic fixture is designed to exercise several response states rather than containing only perfectly filled answers.

The expected evaluation includes:

| Metric | Expected result |
|---|---:|
| Total questions | 30 |
| Correct responses | 26 |
| Incorrect responses | 2 |
| Blank responses | 1 |
| Ambiguous responses | 1 |
| Score | 102 / 120 |
| Percentage | 85% |

The candidate identifier is decoded as:

```text
104251
```

The roster maps this identifier to:

```text
CS-2026-042 — Alex Smith
```

### 7.1 Why Include Ambiguous Responses?

A realistic recognition system should not be forced to make a confident decision when the optical evidence is insufficient.

The synthetic fixture includes an ambiguous response to exercise this behavior.

It also includes a blank response and incorrect answers.

This helps verify that the application distinguishes different response states rather than treating every non-correct response as equivalent.

---

## 8. End-to-End Test Coverage

The synthetic demonstration has dedicated end-to-end tests in:

```text
tests/synthetic_demo_e2e_tests.rs
```

The test file contains three tests covering:

1. Synthetic image validation.
2. Synthetic template inspection.
3. Full processing and ground-truth validation, including standalone evaluation consistency.

These tests provide an automated way to verify the synthetic demonstration.

The exact assertions and comparison fields should be interpreted from the test implementation.

---

## 9. Running the Test Suite

Run all tests:

```powershell
cargo test
```

Run tests across all targets:

```powershell
cargo test --all-targets
```

Run a specific integration test:

```powershell
cargo test --test synthetic_demo_e2e_tests
```

Run a particular test by name:

```powershell
cargo test synthetic_demo
```

The test suite should be run after changes to processing, recognition, template handling, or evaluation logic.

---

## 10. Development Quality Gates

OMNISCAN uses standard Rust tooling to maintain code quality.

### 10.1 Formatting

```powershell
cargo fmt --check
```

This checks whether the source follows Rust formatting conventions.

### 10.2 Static Analysis

```powershell
cargo clippy --all-targets --all-features -- -D warnings
```

This runs Clippy and treats warnings as errors.

### 10.3 Compilation

```powershell
cargo build --release
```

This verifies that the release build succeeds.

### 10.4 Automated Tests

```powershell
cargo test
```

This runs the project's automated tests.

The four checks together provide a practical quality gate:

- Formatting.
- Static analysis.
- Compilation.
- Test execution.

---

## 11. Regression Testing Strategy

Changes to one subsystem can affect other parts of the pipeline.

For example:

- Changing fiducial detection may affect alignment.
- Changing homography estimation may affect bubble coordinates.
- Changing sampling geometry may affect classification.
- Changing classification thresholds may affect question aggregation.
- Changing response states may affect evaluation.
- Changing score representation may affect report serialization.

For this reason, changes should be validated at multiple levels.

A recommended development sequence is:

1. Run the tests for the modified subsystem.
2. Run relevant integration tests.
3. Run the complete test suite.
4. Execute the synthetic demonstration.
5. Inspect generated diagnostic artifacts.
6. Verify that the expected evaluation remains consistent.

This helps detect regressions that isolated unit tests might not expose.

---

## 12. Interpreting Test Results Correctly

A passing test suite establishes that the tested behaviors satisfy their assertions.

It does not automatically establish that the application will recognize every real-world OMR sheet accurately.

The distinction is important.

### 12.1 What the Synthetic Demo Establishes

The synthetic demo provides evidence that:

- The committed demonstration inputs can be processed locally.
- The template can be loaded and inspected.
- The processing workflow can generate its expected artifacts.
- Recognition and evaluation can be checked against known synthetic ground truth.
- Standalone evaluation can reproduce the expected result for the fixture.

### 12.2 What It Does Not Establish

The synthetic demo does not establish:

- Accuracy across arbitrary real-world answer sheets.
- Robustness to every scanner or camera.
- Generalization to different printing conditions.
- Performance on every paper quality or marking instrument.
- A statistically representative recognition accuracy.

Those claims require evaluation on representative real-world datasets.

### 12.3 Recommended Future Validation

A future real-world validation study should include:

- Multiple printers and scanners.
- Different paper and printing conditions.
- Multiple marking instruments.
- Different levels of mark intensity.
- Erasures and overwritten responses.
- Skewed and perspective-distorted images.
- Partially damaged sheets.
- Human-verified ground-truth annotations.

Useful evaluation measures include:

- Per-option classification precision and recall.
- Question-level exact-match accuracy.
- Blank-response detection accuracy.
- Multiple-mark detection accuracy.
- Ambiguity rate.
- Candidate ID decoding accuracy.
- Final score agreement with manually evaluated sheets.

The dataset should be separated into calibration and held-out evaluation sets so that thresholds are not tuned against the same samples used to report final performance.

---

## 13. Current Testing Limitations

The current testing strategy is centered on software correctness and a self-contained synthetic workflow.

The repository does not claim a statistically validated real-world recognition accuracy.

The directory-level `batch` and dataset-level `benchmark` commands are not fully implemented. Their presence in the CLI should not be interpreted as evidence of completed batch or benchmark validation.

The preprocessing command's own benchmark mode is a separate capability.

---

## 14. Conclusion

OMNISCAN uses layered testing to validate its geometry, image-processing, recognition, candidate identification, and evaluation components.

The synthetic end-to-end demonstration adds an important reproducibility layer by providing known inputs and expected outputs.

Together, these tests help establish that the implemented workflow behaves consistently for the committed fixture.

Real-world recognition performance remains a separate empirical question that requires representative datasets and independent ground-truth evaluation.

## Related Documentation

- [Getting Started](getting-started.md)
- [System Architecture](system-architecture.md)
- [Implementation Details](implementation-details.md)
- [Algorithms and Methodology](algorithms-and-methodology.md)
- [CLI Reference](cli-reference.md)
- [User Manual](user-manual.md)
- [Template Format](template-format.md)
- [Answer Key Format](answer-key-format.md)
- [Academic Report](academic-report.md)