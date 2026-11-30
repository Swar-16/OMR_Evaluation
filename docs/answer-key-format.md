# OMNISCAN Answer Key Format

## 1. Overview

An answer key defines the expected answers for an assessment and the marking rules used to evaluate recognized responses.

OMNISCAN separates answer recognition from answer evaluation. This allows a previously generated recognition report to be evaluated independently, without processing the original image again.

The application supports two answer-key input formats:

- JSON
- CSV

Both formats represent question identifiers, correct options, and marking values.

The answer-key implementation is located in:

```text
src/evaluation/
```

The JSON and CSV ingestion modules are responsible for parsing and validating the respective formats before evaluation.

---

## 2. JSON Answer Key

JSON is the structured answer-key format.

### 2.1 Basic structure

A JSON answer key follows this structure:

```json
{
  "schema_version": 1,
  "key_id": "demo-key-v1",
  "questions": [
    {
      "question_id": "Q01",
      "correct_options": ["B"],
      "marks_correct": "4.000",
      "marks_incorrect": "-1.000"
    },
    {
      "question_id": "Q02",
      "correct_options": ["A", "C"],
      "marks_correct": "4.000",
      "marks_incorrect": "-1.000"
    }
  ]
}
```

### 2.2 Top-level fields

| Field | Description |
|---|---|
| `schema_version` | Integer identifying the answer-key schema version |
| `key_id` | Identifier for the answer key |
| `questions` | Array containing the keyed questions |

The current JSON ingestion implementation expects:

```json
"schema_version": 1
```

The version must be an integer, not a string.

For example, `"schema_version": "1"` is not equivalent to `"schema_version": 1`.

### 2.3 Question fields

Each question entry contains:

| Field | Description |
|---|---|
| `question_id` | Identifier corresponding to a question in the template |
| `correct_options` | Array of correct option labels |
| `marks_correct` | Marks awarded for a correct response |
| `marks_incorrect` | Marks awarded for an incorrect response |

Question identifiers must correspond to the intended assessment questions.

The correct-option labels must be valid for the corresponding question.

### 2.4 Single-choice questions

For a single-choice question with B as the correct answer:

```json
{
  "question_id": "Q01",
  "correct_options": ["B"],
  "marks_correct": "4.000",
  "marks_incorrect": "-1.000"
}
```

The `correct_options` array contains one option.

### 2.5 Multiple-select questions

For a question where both A and C are correct:

```json
{
  "question_id": "Q02",
  "correct_options": ["A", "C"],
  "marks_correct": "4.000",
  "marks_incorrect": "-1.000"
}
```

The correct answer is represented by multiple option labels.

The question's response type and the evaluation engine determine how a recognized combination of selected options is evaluated.

OMNISCAN implements partial-credit policies for multiple-select questions. The exact policy is part of the evaluation configuration and domain implementation; it should not be inferred solely from the presence of multiple entries in `correct_options`.

---

## 3. CSV Answer Key

CSV provides a tabular alternative to JSON.

It is useful when answer keys are prepared or maintained using spreadsheet software.

### 3.1 Required header

The CSV format uses the following columns:

```csv
question_id,correct_options,marks_correct,marks_incorrect
```

The header is required.

### 3.2 Example

```csv
question_id,correct_options,marks_correct,marks_incorrect
Q01,B,4.000,-1.000
Q02,"A;C",4.000,-1.000
Q03,D,4.000,-1.000
Q04,A,4.000,-1.000
```

### 3.3 Column descriptions

| Column | Description |
|---|---|
| `question_id` | Question identifier |
| `correct_options` | Correct option label or labels |
| `marks_correct` | Marks awarded for a correct response |
| `marks_incorrect` | Marks awarded for an incorrect response |

For multiple correct options, labels are separated using semicolons.

For example:

```csv
Q02,"A;C",4.000,-1.000
```

The quotation marks preserve the semicolon-separated value as one CSV field.

### 3.4 CSV parsing

OMNISCAN uses RFC 4180-compatible CSV parsing.

Malformed records and invalid field values are reported with line-number information to help locate the problem.

---

## 4. Score Representation

OMNISCAN uses fixed-point score arithmetic rather than relying on floating-point values for score calculations.

Score values in the answer-key formats are represented as decimal strings.

Examples:

```json
"marks_correct": "4.000"
```

```json
"marks_incorrect": "-1.000"
```

Other examples include:

```json
"marks_correct": "2.500"
```

```json
"marks_incorrect": "0.000"
```

### 4.1 Why decimal strings?

Floating-point arithmetic can introduce representation and rounding errors when performing repeated calculations.

For example, decimal fractions such as 0.1 cannot always be represented exactly using binary floating-point.

OMNISCAN uses fixed-point arithmetic with millimark precision.

Conceptually:

\[
1\text{ mark}=1000\text{ millimarks}
\]

Therefore:

| Decimal score | Internal millimark value |
|---:|---:|
| 4.000 | 4000 |
| 2.500 | 2500 |
| 0.000 | 0 |
| -1.000 | -1000 |

The internal representation uses integer arithmetic, while JSON serialization uses decimal strings.

This avoids ordinary floating-point accumulation errors in score calculations.

### 4.2 Important serialization rule

Do not replace decimal strings with JSON numbers.

Correct:

```json
{
  "marks_correct": "4.000",
  "marks_incorrect": "-1.000"
}
```

Incorrect for the current input contract:

```json
{
  "marks_correct": 4.0,
  "marks_incorrect": -1.0
}
```

The current answer-key ingestion contract expects the string representation.

---

## 5. Answer-Key Validation

An answer key should be validated before it is used for evaluation.

OMNISCAN performs answer-key ingestion and domain validation, with optional cross-validation against a sheet template.

### 5.1 Structural validation

The input must satisfy the required JSON or CSV structure.

Examples of problems include:

- Missing required fields.
- Incorrect schema version.
- Malformed question entries.
- Invalid option arrays.
- Invalid score representations.
- Malformed CSV records.

### 5.2 Question and template validation

When a template is supplied, OMNISCAN can validate the answer key against the template.

This checks the relationship between keyed questions and the configured assessment layout.

For example, a key referencing a question that does not exist in the selected template should not silently be treated as a valid match.

### 5.3 Fail-fast behavior

When an answer key is supplied to the `process` command, key validation occurs before image processing.

This prevents the system from spending time on recognition when the supplied evaluation configuration is already invalid.

The behavior is part of the implemented evaluation integration.

---

## 6. Partial Answer Keys

OMNISCAN supports an optional partial-key mode.

The CLI exposes this through:

```text
--allow-partial-key
```

It is available for both:

- `process`
- `evaluate`

### 6.1 What is a partial key?

A partial key contains entries for only some questions in an assessment.

For example, an assessment may contain 30 questions while the supplied key contains entries for only 25.

Without partial-key mode, an incomplete key is subject to the normal completeness validation.

With `--allow-partial-key`, the evaluator can process the available keyed questions while representing questions without corresponding key entries as unkeyed.

### 6.2 Example

Suppose a template contains:

```text
Q01
Q02
Q03
Q04
Q05
```

But the answer key contains:

```text
Q01
Q02
Q03
```

The remaining questions do not have supplied correct answers.

They should not be treated as incorrect simply because they are absent from the key.

The evaluation report distinguishes unkeyed questions from evaluated questions.

### 6.3 When to use it

Partial-key mode is useful when:

- Only part of an assessment is being evaluated.
- Some questions have been excluded from scoring.
- A key is being prepared incrementally.
- An assessment contains questions that should not yet be graded.

Use it deliberately. An incomplete key can produce an incomplete evaluation, so the resulting report should be reviewed.

---

## 7. Using an Answer Key with the `process` Command

The answer key can be supplied directly during image processing.

Example:

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json `
  -o examples/synthetic-demo/output `
  --overwrite
```

To permit a partial answer key:

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k path/to/partial-answer-key.json `
  --allow-partial-key `
  -o output `
  --overwrite
```

The processing pipeline performs recognition and then evaluates the recognized responses using the supplied key.

---

## 8. Independent Evaluation

An answer key can also be supplied to the standalone `evaluate` command.

This is useful when recognition has already been completed and its results have been saved.

Example:

```powershell
cargo run --release -- evaluate `
  examples/synthetic-demo/output/results.json `
  -k examples/synthetic-demo/answer_key.json `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -o examples/synthetic-demo/output/offline_evaluation.json `
  --overwrite
```

The template argument is optional. When supplied, it enables template-level key validation.

For a partial key:

```powershell
cargo run --release -- evaluate `
  path/to/results.json `
  -k path/to/partial-answer-key.json `
  --allow-partial-key `
  -o output/evaluation.json `
  --overwrite
```

Offline evaluation does not need the original scanned image or the image-recognition pipeline.

---

## 9. Evaluation Semantics

The evaluation engine interprets recognition results and the answer key together.

A response should not be reduced to a simple correct-or-incorrect comparison before its recognition state has been considered.

The implementation models seven evaluation-status variants and tracks outcomes such as:

- Correct responses.
- Partially correct responses.
- Incorrect responses.
- Unattempted responses.
- Multiple-mark responses.
- Ambiguous responses.
- Missing responses.
- Unkeyed questions.

The evaluation report also records whether the assessment is completed or requires review.

### 9.1 Correct response

A recognized response matches the expected answer according to the question's response type and marking policy.

### 9.2 Incorrect response

A recognized response is evaluated as incorrect under the configured key and marking rules.

### 9.3 Unattempted response

A question is unattempted when no answer has been recognized as selected.

Its score is determined by the evaluation rules.

### 9.4 Multiple-mark response

A multiple-mark response represents a question where multiple options were recognized as selected.

Its evaluation depends on the question type and applicable marking policy.

### 9.5 Ambiguous response

An ambiguous response indicates that recognition did not produce a sufficiently reliable answer.

It should not be silently treated as a confidently selected option.

### 9.6 Missing response

A missing response represents a question for which the recognition report does not provide the expected response entry.

This is distinct from a recognized blank response.

### 9.7 Unkeyed question

An unkeyed question has no corresponding answer-key entry.

It is not equivalent to an incorrect answer.

---

## 10. Partial Credit

OMNISCAN includes four partial-credit policies for multiple-select questions.

These policies are implemented in the evaluation subsystem.

Partial credit is relevant when a question has more than one correct option and the recognized response contains only part of the expected answer.

The applicable policy determines how the response is scored.

When preparing an answer key, ensure that:

1. The question is configured with the appropriate response type.
2. All correct option labels are included.
3. The marking values are supplied in the expected format.
4. The evaluation configuration uses the intended partial-credit policy.

The precise policy names and configuration fields should be taken from the current evaluation implementation rather than guessed from the answer-key JSON structure.

---

## 11. Synthetic Demonstration Answer Key

The repository includes a ready-to-use answer key:

```text
examples/synthetic-demo/answer_key.json
```

It is paired with:

```text
configs/templates/synthetic-standard-30q-v1.json
```

The demonstration uses:

- 30 questions.
- Four options per question.
- A correct-answer score of +4.
- An incorrect-answer score of -1.

The supplied synthetic demonstration produces the following expected evaluation:

| Category | Count |
|---|---:|
| Correct | 26 |
| Incorrect | 2 |
| Blank | 1 |
| Ambiguous | 1 |
| Total | 30 |

The score is:

\[
26(4)+2(-1)=102
\]

The maximum score is:

\[
30(4)=120
\]

Therefore:

\[
\text{Percentage}=
\frac{102}{120}\times100=85\%
\]

This is the expected result for the supplied synthetic fixture, not a real-world accuracy measurement.

---

## 12. Common Mistakes

| Mistake | Correct approach |
|---|---|
| Using `"schema_version": "1"` | Use integer `1` |
| Supplying scores as JSON numbers | Use decimal strings such as `"4.000"` |
| Using commas between multiple CSV options | Use semicolons |
| Omitting the CSV header | Include the required header |
| Using question IDs that do not match the template | Cross-check question identifiers |
| Treating unkeyed questions as incorrect | Use partial-key mode where appropriate |
| Treating ambiguous responses as confidently selected | Review the recognition output |
| Assuming partial credit from multiple correct options alone | Check the configured evaluation policy |

---

## 13. Related Documentation

- [Getting Started](getting-started.md)
- [User Manual](user-manual.md)
- [CLI Reference](cli-reference.md)
- [Template Format](template-format.md)
- [System Architecture](system-architecture.md)
- [Algorithms and Methodology](algorithms-and-methodology.md)
- [Implementation Details](implementation-details.md)
- [Testing and Validation](testing-and-validation.md)
- [Academic Report](academic-report.md)