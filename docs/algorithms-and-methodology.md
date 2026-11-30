# OMNISCAN: Algorithms and Methodology

## 1. Introduction

OMNISCAN uses a deterministic computer-vision pipeline to process scanned Optical Mark Recognition (OMR) answer sheets.

The methodology is organized around five major problems:

1. Detecting and correcting geometric distortions in scanned sheets.
2. Locating and measuring answer bubbles.
3. Classifying optical marks while preserving uncertainty.
4. Decoding candidate identifiers.
5. Evaluating recognized responses using deterministic scoring rules.

The system uses template-driven geometry, OpenCV-based image processing, explicit recognition states, and fixed-point arithmetic.

The central design objective is to make recognition decisions explainable and reproducible rather than relying on opaque predictions.

---

## 2. Overall Methodology

The processing methodology can be represented as:

```mermaid
flowchart TD
    A["Input Scan"] --> B["Image Validation"]
    B --> C["Grayscale Conversion"]
    C --> D["Binarization"]
    D --> E["Fiducial Detection"]
    E --> F["Geometric Grouping"]
    F --> G["Homography Estimation"]
    G --> H["Perspective Rectification"]
    H --> I["Template-Based Region Mapping"]
    I --> J["Concentric Bubble Sampling"]
    J --> K["Bubble Classification"]
    K --> L["Question-Level Aggregation"]
    J --> M["Candidate ID Decoding"]
    L --> N["Recognition Report"]
    M --> N
    N --> O["Answer-Key Evaluation"]
    O --> P["Evaluation Report"]
```

Each stage has a distinct responsibility. The output of one stage becomes the input to the next.

---

## 3. Image Ingestion and Preprocessing

### 3.1 Image Validation

Before image processing begins, the input image is checked for supported format, dimensions, and readability.

The current implementation supports single-page PNG and JPEG raster images.

Validation is important because image dimensions directly affect memory consumption and processing cost.

An image that exceeds configured limits should be rejected before expensive processing operations are performed.

### 3.2 Grayscale Conversion

A color image contains multiple channels, whereas the primary OMR task is concerned with the darkness of printed and handwritten marks.

The image is therefore converted to grayscale.

A commonly used luminance conversion is:

\[
I(x,y)=0.299R(x,y)+0.587G(x,y)+0.114B(x,y)
\]

where:

- \(R\) is the red-channel intensity.
- \(G\) is the green-channel intensity.
- \(B\) is the blue-channel intensity.
- \(I\) is the resulting grayscale intensity.

The conversion reduces the image to a single intensity channel and simplifies subsequent thresholding and optical analysis.

### 3.3 Otsu Global Thresholding

Otsu thresholding automatically selects a global threshold that separates foreground and background intensity distributions.

Let the grayscale image contain intensity levels from \(0\) to \(L-1\).

For a candidate threshold \(t\), the pixels are divided into two classes:

- \(C_0\): intensities from \(0\) to \(t\).
- \(C_1\): intensities from \(t+1\) to \(L-1\).

Otsu's method selects the threshold that maximizes the between-class variance:

\[
\sigma_B^2(t)=
\omega_0(t)\omega_1(t)
\left[\mu_0(t)-\mu_1(t)\right]^2
\]

where:

- \(\omega_0,\omega_1\) are the probabilities of the two classes.
- \(\mu_0,\mu_1\) are their mean intensities.

The selected threshold is used to produce a binary image.

Global thresholding is useful when illumination is reasonably consistent across the sheet.

### 3.4 Adaptive Gaussian Thresholding

A single global threshold may not work well when the scanned sheet contains uneven illumination or local intensity variation.

Adaptive thresholding calculates a threshold using a local neighborhood.

In adaptive Gaussian thresholding, the local weighted mean is calculated using Gaussian weights.

Conceptually:

\[
T(x,y)=G(x,y)-C
\]

where:

- \(G(x,y)\) is the Gaussian-weighted local mean.
- \(C\) is a configurable constant.

The pixel is classified relative to this local threshold.

The adaptive method is intended to handle spatially varying illumination better than a single global threshold.

### 3.5 Preprocessing Diagnostics

OMNISCAN exports diagnostic images and JSON telemetry for preprocessing.

The available preprocessing methods include:

- Otsu thresholding.
- Adaptive Gaussian thresholding.
- Both methods together.

The preprocessing command also supports a benchmark mode for repeated preprocessing measurements.

This benchmark mode is distinct from the currently incomplete dataset-level `benchmark` command.

---

## 4. Fiducial Detection and Localization

### 4.1 Why Fiducials Are Needed

Scanned answer sheets may contain:

- Rotation.
- Translation.
- Skew.
- Perspective distortion.

Even a small geometric displacement can cause an OMR system to sample the wrong region.

OMNISCAN uses four perimeter fiducial markers to establish the relationship between the scanned sheet and its canonical template geometry.

The template describes the expected marker positions.

The imaging subsystem detects their corresponding locations in the input image.

### 4.2 Candidate Detection

The fiducial detection stage identifies possible marker regions in the preprocessed image.

The detector evaluates geometric properties of candidate regions to distinguish plausible markers from unrelated image content.

The implementation uses OpenCV contour-based image analysis and geometric filtering.

Candidate localization also uses image moments to estimate marker centers with subpixel precision.

Subpixel localization is useful because transformation accuracy depends on the precision of the detected marker coordinates.

### 4.3 Geometric Grouping

Detecting four individual marker candidates is not sufficient.

The system must determine which candidates form a geometrically plausible four-marker configuration.

The grouping stage evaluates candidate combinations against expected geometric relationships.

The goal is to identify a configuration consistent with the template's perimeter marker arrangement.

This step reduces the likelihood that unrelated contours will be used as registration points.

### 4.4 Alignment Validation

A geometrically plausible marker arrangement is required before rectification can proceed.

The alignment subsystem validates the selected configuration and reports failures when the detected geometry is unsuitable.

This is important because an incorrect registration can distort every downstream bubble measurement.

---

## 5. Homography Estimation

### 5.1 Projective Transformation

A scanned sheet may not be perfectly parallel to the scanner or camera plane.

A projective transformation, represented by a homography, can model perspective distortion between two planar coordinate systems.

The transformation is represented by a \(3\times3\) matrix:

\[
H=
\begin{bmatrix}
h_{11}&h_{12}&h_{13}\\
h_{21}&h_{22}&h_{23}\\
h_{31}&h_{32}&h_{33}
\end{bmatrix}
\]

A point in the source image is represented in homogeneous coordinates:

\[
\mathbf{p}=
\begin{bmatrix}
x\\y\\1
\end{bmatrix}
\]

Its transformed point is:

\[
\mathbf{p}'\sim H\mathbf{p}
\]

After homogeneous normalization:

\[
x'=\frac{h_{11}x+h_{12}y+h_{13}}
{h_{31}x+h_{32}y+h_{33}}
\]

\[
y'=\frac{h_{21}x+h_{22}y+h_{23}}
{h_{31}x+h_{32}y+h_{33}}
\]

A homography has eight independent degrees of freedom because its nine coefficients are defined only up to a common scale.

Four corresponding point pairs provide the constraints needed to estimate it, assuming a non-degenerate configuration.

### 5.2 Estimation Method

OMNISCAN estimates the projective transformation from the detected fiducial locations and their expected template locations.

The alignment implementation includes a Direct Linear Transform (DLT)-based homography estimation approach and numerical conditioning checks.

The estimated matrix maps the scanned sheet into the canonical template coordinate system.

### 5.3 Why Homography Instead of Simple Rotation?

A rotation or affine transformation can model certain geometric distortions, but it cannot represent general perspective effects.

A homography supports projective transformations of a planar surface.

This makes it more suitable for correcting sheets captured with perspective distortion.

---

## 6. Perspective Rectification

Once the homography has been estimated, the input image is warped into the canonical sheet coordinate system.

For each output pixel, the transformation determines the corresponding location in the source image.

The resulting image is called the rectified canonical sheet.

### 6.1 Interpolation

A transformed coordinate may not fall exactly on an integer source pixel.

Interpolation is therefore required to estimate the pixel intensity.

The process command supports:

- Nearest-neighbor interpolation.
- Bilinear interpolation.
- Bicubic interpolation.

Each method represents a different trade-off between computational cost and image reconstruction smoothness.

### 6.2 Border Handling

Some output pixels may map outside the source image.

OMNISCAN supports configurable border handling:

- White border fill.
- Replication of border pixels.

These choices influence the appearance of regions near the image boundary.

### 6.3 Canonical Coordinate System

After rectification, the sheet is represented in the coordinate system described by its template.

This is a critical architectural step.

The recognition subsystem can now use normalized template coordinates without repeatedly estimating the original scan's rotation or perspective distortion.

---

## 7. Template-Based Region Mapping

The template defines the geometric positions of:

- Registration markers.
- Candidate identifier bubbles.
- Question regions.
- Answer-option bubbles.

These positions are expressed using normalized geometry.

A normalized coordinate can be converted to pixel coordinates using:

\[
x_p=x_nW
\]

\[
y_p=y_nH
\]

where:

- \(x_n,y_n\) are normalized coordinates.
- \(W,H\) are the canonical image dimensions.
- \(x_p,y_p\) are pixel coordinates.

The same principle applies to normalized sizes.

This approach separates the logical sheet layout from the image resolution.

The recognition algorithms therefore operate against the configured template rather than relying on hard-coded pixel positions for every sheet.

---

## 8. Concentric Bubble Sampling

### 8.1 Motivation

A printed OMR bubble usually has a circular or elliptical outline.

A naive measurement of the entire bubble region may count the printed outline as student ink.

This can cause an unmarked option to appear darker than it actually is.

OMNISCAN addresses this problem using concentric sampling zones.

### 8.2 Interior Core and Boundary Ring

The bubble region is divided conceptually into:

1. **Interior core:** The central region used to measure the student's mark.
2. **Boundary ring:** The surrounding region used to characterize local background and printed boundary behavior.

The interior core is the primary source of evidence for fill classification.

The boundary ring helps distinguish the printed bubble outline from the interior mark.

### 8.3 Background Estimation

The sampling subsystem estimates local background information.

This is important because the same physical pencil mark may produce different intensity measurements under different scanning and illumination conditions.

Using local background information makes the measurement more meaningful than relying only on an absolute intensity threshold.

### 8.4 Optical Measurement

The sampled pixel intensities are used to estimate how strongly the bubble interior is filled.

The resulting measurement is passed to the classification stage.

The sampling subsystem is designed to reduce interference from the printed boundary.

---

## 9. Bubble Classification Using Hysteresis

### 9.1 Classification Problem

For each answer option, the system must determine whether the bubble is:

- Filled.
- Blank.
- Uncertain.

A single threshold can be sensitive to small changes in optical measurements.

Hysteresis classification uses separate decision boundaries to reduce unstable classification around a single threshold.

### 9.2 Hysteresis Principle

Conceptually, two thresholds define three regions:

\[
T_{\text{low}}<T_{\text{high}}
\]

A measurement clearly below one boundary may be classified as blank, while a measurement clearly above the other may be classified as filled.

Measurements in the intermediate region are treated as uncertain.

The exact direction of the inequalities depends on the optical measurement convention used by the implementation.

The important property is that the system does not force every measurement into a binary decision.

### 9.3 Why an Uncertain State Matters

Consider two answer bubbles with very similar optical measurements.

If the system always chooses the darker one, it may create a false sense of certainty.

By retaining uncertainty, OMNISCAN can flag the response for review.

This is particularly important for:

- Light pencil marks.
- Erased marks.
- Damaged bubbles.
- Poor image quality.
- Closely competing selections.

---

## 10. Question-Level Response Aggregation

Bubble classification produces an optical state for each option.

However, the final answer belongs to the entire question.

The aggregation stage combines the option states into a question-level response.

### 10.1 Response States

The recognition system distinguishes the following question-level states:

| State | Meaning |
|---|---|
| `Selected` | A response has been identified |
| `Blank` | No option has been selected |
| `Multiple` | Multiple options have been marked |
| `Ambiguous` | The optical evidence is insufficient for a reliable decision |

### 10.2 Ambiguity Preservation

The aggregation stage considers the classifications of competing options and the separation between their measurements.

When the evidence is insufficient, the response is preserved as ambiguous rather than being converted into an arbitrary selection.

This makes recognition reports more suitable for human review.

### 10.3 Recognition Output

The aggregation stage contributes question-level responses to the structured recognition report.

The report also preserves relevant recognition diagnostics and confidence information.

---

## 11. Candidate Identifier Decoding

### 11.1 Grid Representation

Candidate identification is performed using a configurable grid of digit bubbles.

Each column represents a decimal digit.

The system samples the bubbles in each column and classifies their optical states.

### 11.2 Column Classification

A valid digit column should provide sufficient evidence for one digit.

A column containing no valid selection or conflicting selections cannot safely be interpreted as an ordinary digit.

The decoder preserves such conditions instead of silently constructing an identifier.

### 11.3 Roster Resolution

After decoding, the identifier can optionally be matched against a candidate roster supplied as CSV.

The roster provides the relationship between an identifier and candidate information such as roll number and name.

The mapping operation is separate from optical decoding:

\[
\text{Bubble Grid}
\rightarrow
\text{Decoded Identifier}
\rightarrow
\text{Roster Lookup}
\]

This separation makes it possible to test decoding and identity resolution independently.

---

## 12. Deterministic Assessment Evaluation

### 12.1 Recognition and Evaluation Are Separate

Recognition determines what the student appears to have marked.

Evaluation determines how those responses should be scored.

These are different responsibilities.

A recognition report can be evaluated later using a different answer key without processing the original image again.

### 12.2 Fixed-Point Arithmetic

Ordinary floating-point arithmetic can introduce small representation and accumulation errors.

For academic scoring, exact and reproducible score calculations are desirable.

OMNISCAN uses integer millimarks.

The scale is:

\[
1\text{ mark}=1000\text{ millimarks}
\]

For example:

\[
4\text{ marks}=4000\text{ millimarks}
\]

\[
-1\text{ mark}=-1000\text{ millimarks}
\]

A score can be accumulated using integer addition:

\[
S_{\text{total}}=\sum_{i=1}^{n}S_i
\]

where each \(S_i\) is an integer number of millimarks.

The resulting score is serialized as an exact decimal string.

### 12.3 Marking Rules

The answer key defines the correct responses and the marking rules.

The evaluation engine compares recognized responses against the answer key and calculates the corresponding score.

The implementation supports:

- Correct-answer awards.
- Incorrect-answer penalties.
- Unattempted-question baselines.
- Multiple-select partial-credit policies.

### 12.4 Partial-Credit Policies

Multiple-select questions require more careful treatment than ordinary single-choice questions.

The evaluation subsystem supports four partial-credit policies.

The selected policy determines how partially correct selections are scored.

The exact policy definitions and configuration values should be read from the answer-key implementation and its schema documentation rather than inferred from their names.

### 12.5 Standalone Evaluation

The `evaluate` command accepts an existing recognition results JSON file and an answer key.

It produces an evaluation report without needing the original scan.

This makes re-evaluation possible when marking rules or answer keys change.

---

## 13. Diagnostic Outputs and Explainability

OMNISCAN produces structured outputs and visual artifacts to make processing decisions inspectable.

The principal artifacts include:

| Artifact | Purpose |
|---|---|
| `rectified.png` | Canonical sheet after perspective correction |
| `overlay.png` | Visual representation of recognition and diagnostic information |
| `diagnostics.json` | Processing and recognition diagnostic information |
| `results.json` | Structured recognition report |
| `evaluation.json` | Assessment evaluation report |

These artifacts provide different forms of evidence.

For example:

- The rectified image allows geometric alignment to be inspected.
- The overlay allows recognition regions and classifications to be examined visually.
- The JSON reports allow downstream evaluation and programmatic inspection.

This is an important part of the system's explainability strategy.

---

## 14. Methodological Limitations

The current implementation has several limitations that must be considered when interpreting results.

### 14.1 Template Dependency

The processing pipeline depends on a valid template describing the sheet geometry.

A template must correctly represent the physical answer sheet.

### 14.2 Four-Fiducial Requirement

The current alignment approach requires four perimeter fiducial markers.

Sheets without the required marker configuration are outside the current alignment scope.

### 14.3 Single-Page Raster Input

The current implementation processes single-page PNG and JPEG images.

PDF containers and multi-page document processing are not supported by the current input pipeline.

### 14.4 Recognition Calibration

Optical recognition behavior depends on image quality, template geometry, sampling configuration, and classification parameters.

Synthetic demonstrations and automated tests establish controlled behavior, but they do not establish general accuracy on arbitrary real-world examination sheets.

### 14.5 Dataset-Level Evaluation

Real-world recognition accuracy requires representative scanned sheets and reliable ground-truth annotations.

The current academic demonstration should not be interpreted as a completed real-world dataset calibration study.

### 14.6 Deferred Functionality

Directory-level batch processing and dataset-level benchmark execution remain incomplete.

The registered `batch` and `benchmark` CLI commands should not be presented as fully operational capabilities.

---

## 15. Summary

OMNISCAN combines classical computer-vision techniques with explicit domain models and deterministic evaluation.

Its methodology follows a structured sequence:

1. Validate and preprocess the input image.
2. Detect and localize fiducial markers.
3. Estimate a projective transformation.
4. Rectify the sheet into canonical template coordinates.
5. Sample bubble interiors using concentric regions.
6. Classify optical measurements while preserving uncertainty.
7. Aggregate option states into question responses.
8. Decode candidate identifiers and optionally resolve them against a roster.
9. Evaluate recognized responses using fixed-point scoring.

The combination of geometric correction, uncertainty-aware recognition, modular processing, and deterministic evaluation forms the technical foundation of OMNISCAN.

## Related Documentation

- [System Architecture](system-architecture.md)
- [Template Format](template-format.md)
- [Answer Key Format](answer-key-format.md)
- [CLI Reference](cli-reference.md)
- [User Manual](user-manual.md)
- [Testing and Validation](testing-and-validation.md)
- [Implementation Details](implementation-details.md)
- [Academic Report](academic-report.md)