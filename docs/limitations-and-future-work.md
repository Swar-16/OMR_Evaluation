# OMNISCAN Limitations and Future Work

## 1. Introduction

OMNISCAN is designed as a local-first, configurable Optical Mark Recognition (OMR) system.

The current implementation focuses on the core workflow:

1. Validating an input answer-sheet image.
2. Detecting registration markers.
3. Correcting geometric distortion.
4. Recognizing marked responses.
5. Decoding candidate identifiers.
6. Evaluating responses against an answer key.
7. Generating structured reports and diagnostic artifacts.

The project establishes a foundation for a more comprehensive OMR platform. However, the current academic MVP deliberately limits its scope to a reproducible local command-line workflow.

This document identifies the present limitations and outlines possible directions for further development.

---

## 2. Current Scope

The implemented application provides the following capabilities:

| Area | Current capability |
|---|---|
| Image input | PNG and JPEG image validation |
| Preprocessing | Grayscale conversion, Otsu thresholding, adaptive Gaussian thresholding |
| Sheet alignment | Four-point fiducial detection and perspective rectification |
| Recognition | Bubble sampling, classification, and response aggregation |
| Candidate identification | Candidate ID grid decoding |
| Candidate mapping | CSV roster reconciliation |
| Answer keys | JSON and CSV ingestion |
| Evaluation | Configurable marking and fixed-point score arithmetic |
| Reporting | Recognition results, diagnostics, and evaluation output |
| Standalone evaluation | Evaluation from previously generated recognition results |
| Demonstration | Self-contained synthetic end-to-end workflow |

The application is intended to process individual answer-sheet images through its implemented processing workflow.

---

## 3. Current Limitations

### 3.1 Image Format Support

The current workflow is designed around single-page PNG and JPEG images.

It does not currently provide complete support for:

- PDF documents.
- Multi-page TIFF files.
- Multi-page document processing.
- Automatic page extraction.
- Document-level processing workflows.

This means that scanned examination documents in PDF form may need to be converted into supported image files before processing.

**Future direction:**

Introduce a document-ingestion layer that can extract pages from supported document formats and submit each page to the existing image-processing pipeline.

---

### 3.2 Fiducial Marker Dependency

The current alignment workflow relies on four perimeter registration markers.

These markers provide geometric reference points for estimating the projective transformation.

Consequently, the system may not be able to align a sheet reliably when:

- One or more markers are missing.
- Markers are heavily damaged.
- Markers are obscured.
- The image is cropped beyond the supported geometry.
- The detected configuration is geometrically inconsistent.

**Future direction:**

Investigate alternative registration methods, including:

- Partial-marker alignment.
- Contour-based page-boundary detection.
- Feature-based registration.
- Template-assisted geometric alignment.
- Robust estimation with outlier rejection.

Any alternative should preserve explicit alignment validation rather than accepting unreliable transformations.

---

### 3.3 Template Calibration

OMNISCAN uses configurable templates to represent sheet geometry.

However, configurable geometry does not automatically imply that every possible answer-sheet design is supported.

A template must satisfy the assumptions and validation rules of the implemented processing pipeline.

The system also does not currently claim universal calibration across arbitrary printed forms.

**Future direction:**

Develop a template-authoring and calibration workflow that can help users:

- Define question regions.
- Configure option positions.
- Specify candidate identification grids.
- Define registration markers.
- Validate geometric consistency.
- Preview the resulting layout.

A visual template editor could eventually make template creation more accessible to non-technical users.

---

### 3.4 Real-World Recognition Validation

The committed synthetic demonstration provides a reproducible test fixture with known expected outputs.

It is useful for validating the software pipeline, but it does not establish general recognition accuracy on real examination sheets.

Real-world scans may introduce additional challenges:

- Uneven illumination.
- Paper texture.
- Printing defects.
- Scanner noise.
- Camera perspective distortion.
- Low-contrast marks.
- Erasures.
- Overwritten responses.
- Ink bleeding.
- Handwriting and non-uniform marking patterns.

**Future direction:**

Build a representative real-world dataset with manually verified ground truth.

The dataset should cover different scanning conditions, marking instruments, paper types, and answer-sheet designs.

Recognition thresholds should be calibrated using a training or calibration subset and evaluated independently on held-out samples.

---

### 3.5 Directory-Level Batch Processing

The CLI currently exposes a `batch` subcommand.

However, the complete directory-level batch-processing workflow is not implemented.

The presence of the command and its arguments should not be interpreted as a completed bulk-processing capability.

**Future direction:**

Implement batch processing with:

- Directory traversal.
- Supported-image filtering.
- Per-image processing.
- Per-image error reporting.
- Output isolation.
- Batch-level summaries.
- Recovery from individual file failures.
- Configurable concurrency.

A batch workflow should ensure that a failure in one image does not silently invalidate the results of other images.

---

### 3.6 Dataset Benchmarking

The CLI also exposes a `benchmark` subcommand, but the full dataset-level benchmark execution workflow remains incomplete.

This is separate from the preprocessing command's own benchmark mode.

**Future direction:**

Implement a dataset benchmark pipeline that can:

- Load a dataset manifest.
- Resolve image and annotation paths.
- Process each image.
- Compare predictions against ground truth.
- Calculate recognition metrics.
- Aggregate results.
- Export machine-readable benchmark reports.

A benchmark should distinguish between question-level accuracy, option-level classification, candidate identification, and final score agreement.

---

### 3.7 Command-Line Interface

The current application is a command-line tool.

Although this provides a lightweight and reproducible workflow, it may be less accessible to users unfamiliar with terminal commands.

**Future direction:**

Develop a graphical interface for:

- Selecting input images.
- Loading templates.
- Managing answer keys.
- Previewing rectified sheets.
- Inspecting recognized responses.
- Reviewing ambiguous questions.
- Exporting evaluation reports.

A GUI should remain a separate presentation layer over the existing processing and domain modules.

---

### 3.8 Persistence and Database Integration

The current MVP uses local files for configuration, input, and output.

It does not provide database-backed storage for:

- Examination sessions.
- Candidate records.
- Historical evaluation results.
- Processing logs.
- Template versions.
- User accounts.

**Future direction:**

A future system could introduce persistent storage for examination workflows and historical records.

Database integration should be optional and should not compromise the ability to run the core processing pipeline locally.

---

### 3.9 No Machine-Learning Subsystem in the MVP

The current recognition workflow is based on image-processing and deterministic classification logic.

It does not require a trained machine-learning model for its core operation.

This makes the current workflow easier to inspect and reproduce, but it also means that recognition behavior depends on the implemented image-processing assumptions and configured thresholds.

**Future direction:**

Machine learning could be investigated for specific difficult recognition tasks, such as:

- Distinguishing faint marks from background noise.
- Handling unusual marking patterns.
- Detecting erasures.
- Improving recognition under challenging illumination.
- Classifying damaged or partially obscured regions.

Any learned component should be evaluated against a representative dataset and compared with the existing deterministic baseline.

It should not be introduced merely for architectural complexity.

---

## 4. Proposed Future Development

The following directions describe possible extensions rather than completed functionality.

### 4.1 Complete Batch Processing

Implement the existing batch command and add robust directory-level execution.

Potential capabilities:

- Recursive or configurable directory traversal.
- Parallel image processing.
- Per-image status tracking.
- Failure isolation.
- Consolidated results.

### 4.2 Complete Dataset Benchmarking

Implement the benchmark command using manifests and ground-truth annotations.

Potential evaluation measures:

- Option-level precision and recall.
- Question-level exact-match accuracy.
- Blank detection accuracy.
- Multiple-mark detection accuracy.
- Ambiguity rate.
- Candidate ID decoding accuracy.
- Final score agreement.

### 4.3 Expand Input Support

Add PDF and multi-page document ingestion.

The document layer should convert pages into the existing supported image representation before invoking the OMR pipeline.

### 4.4 Improve Alignment Robustness

Investigate methods for sheets with damaged, missing, or partially obscured fiducial markers.

Alternative registration methods should be tested against the current four-marker baseline.

### 4.5 Template Authoring Interface

Introduce a template editor to reduce the effort required to configure new answer-sheet layouts.

The editor should validate the geometry before a template is used for recognition.

### 4.6 Human-in-the-Loop Review

Introduce an optional review workflow for uncertain recognition results.

A reviewer could inspect:

- Ambiguous responses.
- Multiple-mark responses.
- Low-confidence candidate identifiers.
- Suspected alignment problems.

The corrected response could then be passed to the evaluation stage.

This would preserve the distinction between automated recognition and human verification.

### 4.7 Persistent Examination Management

Introduce optional database-backed storage for examination sessions, candidate records, templates, and evaluation history.

The local processing engine should remain usable independently of the persistence layer.

### 4.8 Performance Optimization

Investigate performance improvements after establishing a representative benchmark dataset.

Potential areas include:

- Efficient image-buffer management.
- Reduced intermediate allocations.
- Parallel processing across independent sheets.
- Improved diagnostic-output handling.
- Memory-aware batch scheduling.

Performance changes should be validated against the same correctness tests and benchmark datasets.

---

## 5. Suggested Development Roadmap

The following roadmap is a proposed sequence, not a commitment that these features are already implemented.

| Stage | Proposed work | Expected outcome |
|---|---|---|
| 1 | Complete batch processing | Reliable directory-level processing |
| 2 | Implement dataset benchmarking | Quantitative recognition evaluation |
| 3 | Build a real-world validation dataset | Evidence of practical recognition performance |
| 4 | Add PDF and multi-page ingestion | Broader input support |
| 5 | Improve alignment robustness | Better handling of imperfect scans |
| 6 | Add human review workflow | Manual correction of uncertain results |
| 7 | Develop a GUI and template editor | Improved usability |
| 8 | Introduce optional persistence | Examination and result management |
| 9 | Investigate selective ML integration | Potential improvement on difficult cases |

The order can be adjusted based on evaluation findings and user requirements.

---

## 6. Design Principles for Future Extensions

Future development should preserve the architectural principles established by the current implementation.

### 6.1 Preserve Modularity

New features should be introduced through clearly defined module boundaries.

For example, PDF ingestion should not require the recognition module to understand PDF internals.

### 6.2 Preserve Local-First Processing

The core OMR workflow should remain executable locally.

External services may be added as optional integrations rather than mandatory dependencies.

### 6.3 Preserve Explainability

Recognition outputs should retain diagnostic information.

Uncertain optical measurements should not be converted into confident answers without sufficient evidence.

### 6.4 Preserve Deterministic Evaluation

The assessment layer should continue to use explicit marking rules and predictable arithmetic.

Changes to scoring should be independently tested.

### 6.5 Validate Before Expanding

New capabilities should be supported by automated tests and representative validation data.

In particular, claims about real-world accuracy should be based on measured results rather than synthetic examples alone.

---

## 7. Conclusion

The current OMNISCAN implementation establishes a modular local OMR processing and evaluation workflow.

Its primary limitations concern input-format coverage, reliance on four registration markers, real-world validation, incomplete batch and benchmark execution, and the absence of graphical and persistent examination-management interfaces.

These limitations define a practical direction for future development.

The immediate priority should be to complete batch processing and dataset benchmarking, followed by validation on representative real-world answer sheets.

This approach allows the project to grow from a reproducible academic MVP into a more comprehensive OMR platform without compromising the clarity and testability of its existing processing pipeline.

## Related Documentation

- [Getting Started](getting-started.md)
- [System Architecture](system-architecture.md)
- [Implementation Details](implementation-details.md)
- [Algorithms and Methodology](algorithms-and-methodology.md)
- [Testing and Validation](testing-and-validation.md)
- [CLI Reference](cli-reference.md)
- [User Manual](user-manual.md)
- [Template Format](template-format.md)
- [Answer Key Format](answer-key-format.md)
- [Academic Report](academic-report.md)