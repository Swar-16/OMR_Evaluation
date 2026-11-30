# OMNISCAN Template Format

## 1. Overview

OMNISCAN uses JSON-based templates to describe the physical and logical layout of an Optical Mark Recognition (OMR) answer sheet.

A template provides the information required to map image regions to meaningful assessment elements, including:

- Page dimensions and orientation.
- Registration fiducial locations.
- Candidate identifier layout.
- Question sections and their organization.
- Individual question types.
- Option labels and bubble geometry.

The processing pipeline uses this configuration to locate and interpret answer regions after geometric alignment.

Templates are versioned through the `schema_version` field.

The repository currently includes one calibrated synthetic reference template:

```text
configs/templates/synthetic-standard-30q-v1.json
```

This document describes the structure of that template and the conventions represented by its fields.

---

## 2. Top-Level Structure

A template follows this general structure:

```json
{
  "schema_version": 1,
  "template_id": "synthetic-standard-30q-v1",
  "name": "Synthetic Standard 30-Question Template",
  "description": "Description of the answer-sheet layout",

  "page": {
    "reference_width": 2480,
    "reference_height": 3508,
    "aspect_ratio": 0.7070,
    "orientation": "portrait"
  },

  "registration": {
    "strategy": "fiducial_markers",
    "markers": []
  },

  "candidate_id": {},

  "sections": []
}
```

The top-level fields are:

| Field | Purpose |
|---|---|
| `schema_version` | Identifies the template schema version |
| `template_id` | Unique identifier for the template |
| `name` | Human-readable template name |
| `description` | Description of the sheet layout |
| `page` | Reference page geometry |
| `registration` | Registration strategy and fiducial definitions |
| `candidate_id` | Candidate identifier grid configuration |
| `sections` | Assessment sections and their questions |

The example above is a structural overview. For a complete working configuration, refer to the checked-in synthetic template.

---

## 3. Page Geometry

The `page` object defines the reference dimensions of the answer sheet.

Example:

```json
"page": {
  "reference_width": 2480,
  "reference_height": 3508,
  "aspect_ratio": 0.7070,
  "orientation": "portrait"
}
```

### 3.1 Reference dimensions

- `reference_width`: Reference page width in pixels.
- `reference_height`: Reference page height in pixels.
- `aspect_ratio`: Reference width-to-height ratio.
- `orientation`: Page orientation.

The aspect ratio is:

\[
\text{Aspect Ratio} =
\frac{\text{reference\_width}}
{\text{reference\_height}}
\]

For the synthetic template:

\[
\frac{2480}{3508} \approx 0.7070
\]

The reference dimensions define the canonical coordinate space used by the template.

They should not be confused with the dimensions of every input scan. A scanned image may have a different resolution or perspective, and the alignment stage maps it into the template's reference geometry.

---

## 4. Coordinate System

OMNISCAN templates use normalized coordinates for geometric positions.

The normalized coordinate space is:

\[
(x,y)\in[0,1]\times[0,1]
\]

The origin is at the top-left of the page:

- \(x=0\): Left edge.
- \(x=1\): Right edge.
- \(y=0\): Top edge.
- \(y=1\): Bottom edge.

<escape>For a reference page of width W and height H, a normalized point (x, y) corresponds approximately to the pixel location:</escape>

\[
X=xW,\qquad Y=yH
\]

For the synthetic page, a point at:

\[
(x,y)=(0.5,0.5)
\]

lies at the center of the reference page.

### 4.1 Why normalized coordinates?

Normalized coordinates make a template independent of the original scan resolution.

For example, the same normalized horizontal coordinate can be mapped to different pixel widths:

| Image width | Normalized x | Approximate pixel x |
|---:|---:|---:|
| 2480 | 0.5 | 1240 |
| 1240 | 0.5 | 620 |
| 3508 | 0.5 | 1754 |

The canonical reference dimensions remain the template's geometry; the normalized representation provides a consistent way to describe positions.

### 4.2 Geometric properties

A position and a size are not interchangeable.

- A point such as `center` identifies a location.
- A dimension such as `width` or `height` describes an extent.
- A `radius` describes the radius of a circular bubble.

When defining a template, keep the entire marker or bubble inside the page boundaries and avoid overlapping neighboring answer regions.

---

## 5. Registration Configuration

The `registration` object describes how the sheet is geometrically registered.

The synthetic template uses:

```json
"registration": {
  "strategy": "fiducial_markers",
  "markers": [
    {
      "id": "top_left",
      "center": { "x": 0.05, "y": 0.05 },
      "size": { "width": 0.025, "height": 0.025 },
      "shape": "square"
    },
    {
      "id": "top_right",
      "center": { "x": 0.95, "y": 0.05 },
      "size": { "width": 0.025, "height": 0.025 },
      "shape": "square"
    },
    {
      "id": "bottom_left",
      "center": { "x": 0.05, "y": 0.95 },
      "size": { "width": 0.025, "height": 0.025 },
      "shape": "square"
    },
    {
      "id": "bottom_right",
      "center": { "x": 0.95, "y": 0.95 },
      "size": { "width": 0.025, "height": 0.025 },
      "shape": "square"
    }
  ]
}
```

### 5.1 Registration strategy

`strategy` identifies the registration approach specified by the template.

The synthetic configuration uses:

```json
"strategy": "fiducial_markers"
```

### 5.2 Marker fields

Each marker has the following properties:

| Field | Meaning |
|---|---|
| `id` | Marker identifier |
| `center` | Normalized marker center |
| `size` | Normalized marker width and height |
| `shape` | Marker shape |

The example uses four square markers near the page corners.

### 5.3 Why fiducial markers?

A scanned or photographed answer sheet may contain:

- Rotation.
- Translation.
- Perspective distortion.
- Changes in scale.

The registration stage detects fiducial candidates and uses their geometric correspondence to estimate a transformation.

The resulting rectified image is mapped into the template's canonical coordinate space.

The template describes the expected marker geometry; the actual marker detection and alignment are performed by the image-processing pipeline.

---

## 6. Candidate Identifier Configuration

The `candidate_id` object describes the grid used to encode a candidate identifier.

The synthetic template defines:

```json
"candidate_id": {
  "id": "candidate_id",
  "digit_columns": 6,
  "digits_per_column": 10,
  "origin": { "x": 0.58, "y": 0.12 },
  "column_spacing": 0.045,
  "row_spacing": 0.012,
  "bubble_radius": 0.005
}
```

### 6.1 Field descriptions

| Field | Meaning |
|---|---|
| `id` | Identifier for the candidate ID region |
| `digit_columns` | Number of digit columns |
| `digits_per_column` | Number of possible digit positions in each column |
| `origin` | Normalized origin of the grid |
| `column_spacing` | Horizontal spacing between digit columns |
| `row_spacing` | Vertical spacing between digit positions |
| `bubble_radius` | Radius of each candidate-ID bubble |

For the supplied template:

- There are six digit columns.
- Each column represents one decimal digit.
- Each column has ten possible digit positions, representing 0 through 9.

Therefore, the grid can represent a six-digit identifier.

For example:

```text
Candidate ID: 104251

Column 1 -> 1
Column 2 -> 0
Column 3 -> 4
Column 4 -> 2
Column 5 -> 5
Column 6 -> 1
```

The recognition pipeline examines the configured grid to decode the identifier.

### 6.2 Important calibration consideration

The candidate ID grid must match the physical layout of the printed sheet.

The origin, column spacing, row spacing, and bubble radius should be measured from the actual sheet design and represented in normalized coordinates.

Changing these values without recalibrating the template can cause incorrect candidate identification.

---

## 7. Sections and Questions

The `sections` array describes the assessment structure.

A section groups related questions and specifies how those questions are organized.

Example:

```json
"sections": [
  {
    "section_id": "main_assessment",
    "name": "Multiple Choice Assessment (30 Questions)",
    "columns": 3,
    "questions": []
  }
]
```

### 7.1 Section fields

| Field | Meaning |
|---|---|
| `section_id` | Section identifier |
| `name` | Human-readable section name |
| `columns` | Number of layout columns |
| `questions` | Questions belonging to the section |

The synthetic template uses one section with three columns and 30 questions.

The `columns` field describes the section's organization. The actual answer-option positions are explicitly represented through the coordinates of each option.

### 7.2 Question definition

A question is represented as:

```json
{
  "question_id": "Q01",
  "question_number": 1,
  "question_type": "single_choice",
  "options": [
    {
      "label": "A",
      "center": { "x": 0.10, "y": 0.320 },
      "radius": 0.008,
      "shape": "circle"
    },
    {
      "label": "B",
      "center": { "x": 0.14, "y": 0.320 },
      "radius": 0.008,
      "shape": "circle"
    },
    {
      "label": "C",
      "center": { "x": 0.18, "y": 0.320 },
      "radius": 0.008,
      "shape": "circle"
    },
    {
      "label": "D",
      "center": { "x": 0.22, "y": 0.320 },
      "radius": 0.008,
      "shape": "circle"
    }
  ]
}
```

### 7.3 Question fields

| Field | Meaning |
|---|---|
| `question_id` | Unique question identifier |
| `question_number` | Human-readable question number |
| `question_type` | Question response type |
| `options` | Available answer options |

The synthetic configuration uses `single_choice` questions.

### 7.4 Option fields

Each option describes one answer bubble.

| Field | Meaning |
|---|---|
| `label` | Option label, such as A, B, C, or D |
| `center` | Normalized center of the bubble |
| `radius` | Normalized bubble radius |
| `shape` | Bubble shape |

For the synthetic template, all answer options use circular bubbles.

### 7.5 Layout through coordinates

The option coordinates determine where the recognition pipeline examines the answer bubbles.

For example, Q01 has four options at the same vertical coordinate:

| Option | x | y |
|---|---:|---:|
| A | 0.10 | 0.320 |
| B | 0.14 | 0.320 |
| C | 0.18 | 0.320 |
| D | 0.22 | 0.320 |

The next question, Q02, has the same horizontal positions but a different vertical coordinate.

This makes it possible to describe the physical arrangement directly rather than relying only on question numbering or column assumptions.

---

## 8. Template Validation

A template should be validated before it is used to process answer sheets.

Run:

```powershell
cargo run --release -- inspect-template `
  configs/templates/synthetic-standard-30q-v1.json
```

A valid template produces a human-readable summary containing information such as:

- Template ID and name.
- Schema version.
- Page dimensions and aspect ratio.
- Registration strategy and marker count.
- Candidate ID grid configuration.
- Number of sections.
- Total number and types of questions.
- Validation status.

### 8.1 Geometry validation

Template geometry must be internally consistent.

Important checks include:

- Coordinates must be normalized and remain within the supported page bounds.
- Bubble and marker geometry must not extend outside the page.
- Question identifiers must be unique.
- Option labels within a question must be unique.
- A question must have a valid set of answer options.
- Overlapping option bubbles must be rejected.

These checks prevent malformed geometry from silently becoming part of the recognition pipeline.

The precise validation behavior is defined by the implementation and its template-validation tests.

### 8.2 Invalid templates

If validation fails, OMNISCAN reports an error and returns a non-zero exit status.

An invalid template should be corrected before attempting image processing.

Do not treat a successful JSON parse as proof that the template is geometrically valid. JSON syntax validation and template validation are separate concerns.

---

## 9. Creating a New Template

A practical way to create a new template is to start with the supplied synthetic configuration and modify it carefully.

Recommended workflow:

1. Obtain the blank answer-sheet design.
2. Establish its reference width and height.
3. Identify the registration fiducials.
4. Measure their centers and dimensions.
5. Measure the candidate ID grid, if present.
6. Identify each question and its available options.
7. Convert measured positions into normalized coordinates.
8. Update the section and question definitions.
9. Run `inspect-template`.
10. Process a representative sheet and inspect the rectified image and diagnostic outputs.

### 9.1 Converting measured coordinates

Suppose a bubble center is measured at pixel location:

\[
(X,Y)=(620,1122)
\]

For a reference page of:

\[
W=2480,\qquad H=3508
\]

Its normalized coordinates are:

\[
x=\frac{620}{2480}=0.25
\]

\[
y=\frac{1122}{3508}\approx0.3198
\]

The corresponding template entry is approximately:

```json
"center": {
  "x": 0.25,
  "y": 0.3198
}
```

Use consistent reference dimensions when measuring all regions.

### 9.2 Calibration must be evidence-based

Do not reuse the synthetic template's coordinates for a different physical answer sheet unless the layouts are genuinely identical.

A template is a geometric description of a particular sheet design, not a generic configuration that automatically works with every OMR layout.

---

## 10. Synthetic Reference Template

The supplied template is intended for deterministic development and demonstration.

| Property | Configuration |
|---|---|
| Template ID | `synthetic-standard-30q-v1` |
| Schema version | 1 |
| Reference dimensions | 2480 × 3508 |
| Orientation | Portrait |
| Registration strategy | `fiducial_markers` |
| Fiducial markers | 4 square markers |
| Candidate ID | 6 digit columns |
| Digits per column | 10 |
| Sections | 1 |
| Questions | 30 |
| Question type | `single_choice` |
| Options per question | 4 (A–D) |
| Section columns | 3 |

The template is paired with the synthetic sheet in:

```text
examples/synthetic-demo/
```

The synthetic image and template are designed to work together. They provide a reproducible example for testing the processing pipeline without requiring external datasets or real scanned answer sheets.

---

## 11. Limitations and Compatibility

The existence of a field in a JSON configuration does not automatically imply support for every possible OMR layout.

The current synthetic reference demonstrates:

- A portrait page.
- Four square registration fiducials.
- A six-digit candidate ID grid.
- Three columns of single-choice questions.
- Four circular options per question.

Other layouts should be calibrated and tested before being described as supported.

In particular:

- Do not assume that arbitrary marker shapes are supported merely because `shape` is represented as a string.
- Do not assume that arbitrary question types are operational merely because `question_type` is represented as a string.
- Do not assume that a template designed for one sheet can be applied to a different sheet without calibration.

The accepted values and validation rules are governed by the implementation.

---

## 12. Related Documentation

- [Getting Started](getting-started.md)
- [User Manual](user-manual.md)
- [CLI Reference](cli-reference.md)
- [Answer Key Format](answer-key-format.md)
- [System Architecture](system-architecture.md)
- [Algorithms and Methodology](algorithms-and-methodology.md)
- [Implementation Details](implementation-details.md)
- [Testing and Validation](testing-and-validation.md)
- [Academic Report](academic-report.md)