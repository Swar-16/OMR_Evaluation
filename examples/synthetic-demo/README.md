# Synthetic End-to-End OMR Demonstration

This guide provides a reproducible, self-contained demonstration of OMNISCAN's complete Optical Mark Recognition (OMR) processing pipeline on a synthetic answer sheet.

No external dataset downloads, network access, or specialized scanning hardware are required. All image generation, registration, bubble sampling, candidate identification, and assessment scoring execute locally and deterministically.

---

## Directory Contents

| File | Format | Purpose |
| :--- | :--- | :--- |
| `synthetic_sheet.png` | PNG (2480x3508 Grayscale) | Clean synthetic 30-question answer sheet matching `synthetic-standard-30q-v1`. |
| `answer_key.json` | JSON (`omniscan-answer-key-v1`) | Assessment marking key with standard scoring rules (+4.000 / -1.000). |
| `candidate_roster.csv` | CSV (`candidate_id,roll_number,name`) | Candidate registration roster mapping ID `104251` to Alex Smith. |
| `ground_truth.json` | JSON | Authoritative expected recognition and evaluation results for automated audit. |
| `../generate_synthetic_sheet.rs` | Rust Binary Script | Self-contained generator used to produce `synthetic_sheet.png`. |

---

## Processing Pipeline Walkthrough

OMNISCAN executes through five strict architectural phases:

1. **Pre-flight Image Validation**: Validates image container format, dimensional bounds (up to 15,000 px), and heap allocation limits.
2. **Template Inspection**: Verifies normalized JSON template geometry, fiducial marker targets, bubble bounds, and grid coordinates.
3. **Registration & Rectification**: Locates four corner fiducials, solves projective transform via Direct Linear Transformation (DLT), verifies numerical conditioning ($\kappa(A) \le 10^8$, $\text{RMSE} \le 5.0\text{ px}$), and performs bilinear resampling to canonical coordinates.
4. **Sampling & Classification**: Measures ink darkness across candidate ID grids and question option bubbles against Otsu/adaptive thresholds and winning-margin boundaries.
5. **Assessment Evaluation**: Evaluates recognized options against the validated answer key using fixed-point millimark arithmetic, producing question-level marks and audit flags.

---

## Step-by-Step Execution Guide

Run the following commands from the repository root:

### 1. Build the Application

Ensure the release binary is compiled:

```powershell
cargo build --release
```

### 2. Validate Scan Dimensions and Allocation Constraints

Verify that `synthetic_sheet.png` satisfies container integrity and heap allocation limits without executing full recognition:

```powershell
cargo run --release -- validate-image examples/synthetic-demo/synthetic_sheet.png
```

Expected output:
```text
Image Validation: PASSED
  Path:               examples/synthetic-demo/synthetic_sheet.png
  Dimensions:         2480 x 3508 px
  Pixel Format:       Gray8
  Channels:           1
  Dimension Limits:   Satisfied (max 15000 px)
  Allocation Limit:   Satisfied (max 120.00 MB)
```

### 3. Inspect and Validate Template Geometry

Inspect the 30-question synthetic layout template:

```powershell
cargo run --release -- inspect-template configs/templates/synthetic-standard-30q-v1.json
```

Expected output:
```text
Template ID:       synthetic-standard-30q-v1
Name:              Synthetic Standard 30-Question Template
Schema Version:    1
Page Dimensions:   2480 x 3508 (Aspect Ratio: 0.7070, Portrait)
Registration:      4 markers (strategy: FiducialMarkers)
Candidate ID:      Configured (6 columns x 10 rows, digits 0-9)
Sections:          1 section(s)
Questions Total:   30 questions (single_choice: 30, multiple_select: 0)
Status:            VALID (all constraints and bounds verified)
```

### 4. Execute Full Processing Pipeline

Process the synthetic scan with candidate roster mapping and answer-key evaluation:

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json `
  -m examples/synthetic-demo/candidate_roster.csv `
  -o examples/synthetic-demo/output `
  --overwrite
```

### 5. Inspect Generated Artifacts

The `output/` directory will contain four diagnostic and analytical artifacts:

| Output File | Description | Key Observations |
| :--- | :--- | :--- |
| `rectified.png` | Resampled $2480 \times 3508$ grayscale image | Perfectly aligned and normalized image canvas ready for sampling. |
| `overlay.png` | Diagnostic RGB verification image | Green circles: selected bubbles.<br>Blue circles: unselected/blank bubbles.<br>Orange circles: candidate ID grid markings.<br>Red markers: detected fiducials. |
| `results.json` | Optical recognition report (`omniscan-recognition-report-v2`) | Decoded candidate ID `104251` (resolved to `CS-2026-042`, Alex Smith, 99.9% confidence). Question statuses: 28 Selected, 1 Blank, 1 Ambiguous. |
| `evaluation.json` | Academic evaluation report (`omniscan-evaluation-report-v1`) | Total awarded: `102.000` / `120.000` (85.000%). Breakdown: 26 Correct, 2 Incorrect, 1 Unattempted, 1 Ambiguous. Outcome: `review_required`. |

### 6. Perform Offline Standalone Evaluation

To demonstrate architectural decoupling between optical recognition and grading, re-evaluate the recognized `results.json` offline without reading any image files:

```powershell
cargo run --release -- evaluate `
  examples/synthetic-demo/output/results.json `
  -k examples/synthetic-demo/answer_key.json `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -o examples/synthetic-demo/output/offline_evaluation.json `
  --overwrite
```

Notice that `offline_evaluation.json` and `evaluation.json` are bit-for-bit identical.

---

## Detailed Evaluation Breakdown

The synthetic examination is deliberately configured to demonstrate diverse academic evaluation conditions:

1. **Standard Correct Responses (26 questions)**:
   - Example: Q01 marked B, expected B. Awarded: `+4.000`.
2. **Incorrect Responses with Negative Marking (2 questions)**:
   - Example: Q27 marked A, expected B. Penalty awarded: `-1.000`.
   - Example: Q28 marked C, expected D. Penalty awarded: `-1.000`.
3. **Unattempted Blank Question (1 question)**:
   - Example: Q15 has no marks. Unattempted marks awarded: `0.000`.
4. **Optical Ambiguity / Proctor Review (1 question)**:
   - Example: Q20 has both A and C filled with equal density. Under single-choice rules, the winning margin is zero (`< 0.15`), classifying the response as `Ambiguous (InsufficientMargin)`.
   - Score awarded: `0.000`. Flagged: `review_required: true`.
   - Overall sheet outcome is escalated to `review_required` to prevent silent misgrading.

Total score calculation:
$$\text{Awarded Marks} = (26 \times 4.000) + (2 \times -1.000) + (1 \times 0.000) + (1 \times 0.000) = 104.000 - 2.000 = 102.000$$
$$\text{Max Marks} = 30 \times 4.000 = 120.000$$
$$\text{Score Percentage} = \frac{102.000}{120.000} \times 100\% = 85.000\%$$

---

## Automated Verification

The entire synthetic demonstration is tested as part of the automated regression suite:

```powershell
cargo test --test synthetic_demo_e2e_tests
```

This test programmatically validates:
- Image validation and template inspection return code 0.
- `process` and `evaluate` outputs match `ground_truth.json` field-for-field.
- Offline evaluation generates bit-for-bit identical results to embedded evaluation.
