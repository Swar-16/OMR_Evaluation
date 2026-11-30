# OMNISCAN

**OMNISCAN** is a local-first Optical Mark Recognition (OMR) command-line application implemented in Rust. It processes supported answer-sheet images using a configured template, detects registration fiducials, rectifies sheet geometry, recognizes marked responses, decodes candidate identifiers, and evaluates responses against an answer key.

The project emphasizes deterministic processing, explicit handling of uncertain responses, inspectable diagnostic artifacts, and reproducible testing.

## Project status

The current academic deliverable is a single-sheet OMR workflow with a self-contained synthetic demonstration.

Implemented capabilities include:

- Image validation for supported raster inputs.
- Grayscale conversion and Otsu/adaptive Gaussian thresholding.
- Fiducial candidate detection, sheet alignment, and perspective rectification.
- Template-driven bubble sampling and response classification.
- Explicit representation of blank and ambiguous responses.
- Candidate identifier decoding and optional CSV roster mapping.
- JSON/CSV answer-key ingestion and standalone evaluation.
- Diagnostic images and structured JSON outputs.

**Current limitations:** directory-level `batch` processing and dataset-level `benchmark` are exposed as CLI subcommands, but their full workflows are not implemented. The preprocessing command's own `--benchmark` mode is separate and should not be confused with the dataset-level benchmark command. The included synthetic fixture demonstrates reproducible behavior; it does not establish recognition accuracy on real-world scans.

## Repository layout

```text
OMR_Evaluation/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── README.md
├── LICENSE
├── configs/
│   └── templates/
│       └── synthetic-standard-30q-v1.json
├── examples/
│   └── synthetic-demo/
│       ├── synthetic_sheet.png
│       ├── answer_key.json
│       ├── candidate_roster.csv
│       └── ground_truth.json
├── src/
├── tests/
└── docs/
```

The repository also contains the Rust source modules, automated tests, configuration, and project documentation.

## Requirements

The project uses Rust and native OpenCV. Building from source requires:

- A supported Rust stable toolchain installed through [rustup](https://rustup.rs/).
- A compatible native C/C++ build toolchain and linker for the selected Rust target.
- OpenCV 4.x development files and runtime libraries.
- LLVM/Clang components required by the Rust OpenCV bindings.

The checked-in `rust-toolchain.toml` selects the stable `x86_64-pc-windows-msvc` target. The Windows setup guide documents the expected environment configuration. Other platforms may require platform-specific setup and have not been established as part of this submission's verified build environment.

See [`docs/getting-started.md`](docs/getting-started.md) before building.

## Build

Run these commands from the repository root in a configured Rust/OpenCV environment:

```powershell
cargo build
cargo build --release
```

Run the CLI help:

```powershell
cargo run --release -- --help
```

## Quick start: synthetic demonstration

The repository includes a synthetic 30-question answer sheet, matching template, answer key, candidate roster, and ground-truth file. The fixture is intended to make the processing workflow reproducible without downloading an external dataset.

### 1. Validate the input image

```powershell
cargo run --release -- validate-image examples/synthetic-demo/synthetic_sheet.png
```

### 2. Inspect the template

```powershell
cargo run --release -- inspect-template configs/templates/synthetic-standard-30q-v1.json
```

### 3. Process the sheet

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json `
  -m examples/synthetic-demo/candidate_roster.csv `
  -o examples/synthetic-demo/output `
  --overwrite
```

### 4. Run standalone evaluation

```powershell
cargo run --release -- evaluate `
  examples/synthetic-demo/output/results.json `
  -k examples/synthetic-demo/answer_key.json `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -o examples/synthetic-demo/output/offline_evaluation.json `
  --overwrite
```

The processing workflow writes recognition results and diagnostic artifacts to the selected output directory. The standalone evaluation command re-evaluates the saved recognition results without reprocessing the image.

The committed synthetic fixture produces a score of **102/120 (85%)** under its demonstration answer key and marking scheme. This is the result for the synthetic example only, not a real-world accuracy metric.

## CLI commands

| Command | Purpose | Implementation status |
|---|---|---|
| `validate-image` | Validate image format, dimensions, and readability | Implemented |
| `preprocess` | Convert to grayscale, threshold, and export diagnostics | Implemented |
| `inspect-template` | Load a template and inspect its geometry | Implemented |
| `process` | Process one sheet through alignment, rectification, and recognition | Implemented |
| `evaluate` | Evaluate saved recognition results against an answer key | Implemented |
| `batch` | Process images from a directory | CLI registered; full workflow incomplete |
| `benchmark` | Run dataset-level evaluation from a manifest | CLI registered; full workflow incomplete |

For exact arguments and options, see [`docs/cli-reference.md`](docs/cli-reference.md).

## Outputs

Depending on the command and options used, the application can produce:

- A rectified sheet image.
- An annotated diagnostic overlay.
- A diagnostics JSON file.
- A recognition results JSON file.
- An evaluation JSON report when an answer key is supplied.

The `process` command supports explicit output-path options. Consult the CLI reference for the exact flags.

## Testing

Run the automated test suite:

```powershell
cargo test --all
```

Useful additional quality checks:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
```

The synthetic demonstration also has end-to-end tests that check the fixture workflow against its expected outputs.

## Documentation

Start with the following documents:

- [`docs/getting-started.md`](docs/getting-started.md) — environment setup and build instructions.
- [`docs/cli-reference.md`](docs/cli-reference.md) — command-line usage and options.
- [`docs/user-manual.md`](docs/user-manual.md) — operating workflow.
- [`docs/system-architecture.md`](docs/system-architecture.md) — module boundaries and processing architecture.
- [`docs/algorithms-and-methodology.md`](docs/algorithms-and-methodology.md) — image-processing and recognition methodology.
- [`docs/template-format.md`](docs/template-format.md) — template configuration guide.
- [`docs/answer-key-format.md`](docs/answer-key-format.md) — answer-key input guide.

Check that each linked document is present in the submitted repository before packaging.

## Scope and limitations

OMNISCAN is template-driven. The current workflow expects a supported sheet layout and its configured registration markers; it is not a universal form-discovery system. The synthetic demonstration validates the committed fixture and expected processing path, but broader performance and recognition accuracy require evaluation on representative real-world scans with ground-truth annotations.

The current submission does not include a graphical interface, database-backed persistence, cloud execution, or a machine-learning recognition subsystem. Full directory batch processing and dataset-level benchmarking remain future implementation work.

## License

See [`LICENSE`](LICENSE).
