# Getting Started with OMNISCAN

This guide explains how to configure, build, test, and run OMNISCAN on Windows 10/11 (x86_64).

The instructions are based on the project's current Rust and OpenCV configuration. Linux and macOS build instructions have not yet been independently validated.

## 1. Prerequisites

### 1.1 Rust

OMNISCAN uses the stable Rust toolchain.

The repository includes `rust-toolchain.toml`, which specifies:

- Channel: `stable`
- Target: `x86_64-pc-windows-msvc`
- Components: `rustfmt`, `clippy`

Install Rust using [rustup](https://rustup.rs/).

Verify the installation:

```powershell
rustc --version
cargo --version
rustup show active-toolchain
```

### 1.2 Microsoft C++ Build Tools

Install Visual Studio 2022 Build Tools or Visual Studio with the **Desktop development with C++** workload.

The native Windows build environment must provide a compatible MSVC compiler, linker, and Windows SDK.

For a configured developer environment, verify:

```powershell
where.exe cl
where.exe link
```

Both commands should resolve to Microsoft's Visual Studio toolchain, not unrelated executables found elsewhere on `PATH`.

### 1.3 LLVM / Clang

The OpenCV Rust bindings use native binding-generation tooling. Install LLVM/Clang and make `libclang` discoverable.

For example, if LLVM is installed at:

```text
C:\Program Files\LLVM
```

Configure the user environment variable:

```powershell
[System.Environment]::SetEnvironmentVariable(
    "LIBCLANG_PATH",
    "C:\Program Files\LLVM\bin",
    [System.EnvironmentVariableTarget]::User
)
```

Restart the terminal after changing environment variables.

Verify:

```powershell
where.exe clang
where.exe clang-cl
```

### 1.4 OpenCV

OMNISCAN uses the Rust `opencv` crate with the following features:

- `imgcodecs`
- `imgproc`

Install a compatible OpenCV 4.x native SDK. The maintainer's verified Windows configuration uses OpenCV 4.10.0 with the pre-built `opencv_world4100` library.

The example below assumes OpenCV is extracted to:

```text
C:\opencv
```

The expected directory structure includes:

```text
C:\opencv\build\
├── include\
├── OpenCVConfig.cmake
└── x64\
    └── vc16\
        ├── bin\
        └── lib\
```

Configure the environment variables used by the maintainer's build:

```powershell
[System.Environment]::SetEnvironmentVariable(
    "OPENCV_INCLUDE_PATHS",
    "C:\opencv\build\include",
    [System.EnvironmentVariableTarget]::User
)

[System.Environment]::SetEnvironmentVariable(
    "OPENCV_LINK_PATHS",
    "C:\opencv\build\x64\vc16\lib",
    [System.EnvironmentVariableTarget]::User
)

[System.Environment]::SetEnvironmentVariable(
    "OPENCV_LINK_LIBS",
    "opencv_world4100",
    [System.EnvironmentVariableTarget]::User
)
```

Add the OpenCV runtime DLL directory to the user `PATH`:

```powershell
$opencvBin = "C:\opencv\build\x64\vc16\bin"

$currentPath = [System.Environment]::GetEnvironmentVariable(
    "Path",
    [System.EnvironmentVariableTarget]::User
)

if ($currentPath -notlike "*$opencvBin*") {
    [System.Environment]::SetEnvironmentVariable(
        "Path",
        "$opencvBin;$currentPath",
        [System.EnvironmentVariableTarget]::User
    )
}
```

Restart the terminal and verify:

```powershell
Test-Path "$env:OPENCV_INCLUDE_PATHS"
Test-Path "$env:OPENCV_LINK_PATHS"
Test-Path "$env:OPENCV_LINK_PATHS\opencv_world4100.lib"
Test-Path "$opencvBin\opencv_world4100.dll"
```

The `opencv_world4100` library name is specific to the maintainer's OpenCV 4.10.0 installation. If using a different OpenCV version or installation layout, adjust the paths and library name accordingly.

## 2. Obtain the source code

Clone the repository:

```powershell
git clone https://github.com/Swar-16/OMR_Evaluation.git
cd OMR_Evaluation
```

## 3. Build the project

Build the optimized release executable:

```powershell
cargo build --release
```

The executable is generated at:

```text
target\release\omniscan.exe
```

To verify that the CLI is available:

```powershell
cargo run --release -- --help
```

## 4. Run quality checks

Run the project's formatting, linting, and test checks:

```powershell
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

All checks should complete successfully before treating a local build as validated.

## 5. Run the synthetic demonstration

OMNISCAN includes a self-contained synthetic OMR example. It does not require an external dataset, scanner, or network connection.

The demonstration uses:

- A synthetic 2480 × 3508 answer sheet.
- A 30-question, four-option template.
- Four registration fiducials.
- A six-digit candidate identifier.
- An answer key with configurable marking rules.
- A candidate roster for identity mapping.

### Step 1: Validate the image

```powershell
cargo run --release -- validate-image examples/synthetic-demo/synthetic_sheet.png
```

### Step 2: Inspect the template

```powershell
cargo run --release -- inspect-template configs/templates/synthetic-standard-30q-v1.json
```

### Step 3: Process the sheet

```powershell
cargo run --release -- process `
  examples/synthetic-demo/synthetic_sheet.png `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -k examples/synthetic-demo/answer_key.json `
  -m examples/synthetic-demo/candidate_roster.csv `
  -o examples/synthetic-demo/output `
  --overwrite
```

### Step 4: Inspect the generated outputs

The processing command generates artifacts such as:

| Output | Purpose |
|---|---|
| `rectified.png` | Canonically aligned answer sheet |
| `overlay.png` | Visual recognition and diagnostic overlay |
| `diagnostics.json` | Processing diagnostics |
| `results.json` | Recognized responses |
| `evaluation.json` | Evaluation report when an answer key is supplied |

The files are written under `examples/synthetic-demo/output/`.

### Step 5: Evaluate recognition results independently

Evaluation can also be performed separately, using the recognition results JSON:

```powershell
cargo run --release -- evaluate `
  examples/synthetic-demo/output/results.json `
  -k examples/synthetic-demo/answer_key.json `
  -t configs/templates/synthetic-standard-30q-v1.json `
  -o examples/synthetic-demo/output/offline_evaluation.json `
  --overwrite
```

This demonstrates the separation between image recognition and answer-key evaluation.

## 6. Troubleshooting

### OpenCV cannot be located

Check that the OpenCV include and library directories exist and that the relevant `OPENCV_*` variables are configured.

### `libclang` cannot be loaded

Check `LIBCLANG_PATH` and verify that the directory contains `libclang.dll`.

### OpenCV DLL missing at runtime

Ensure the directory containing `opencv_world4100.dll` is available on `PATH`. Restart the terminal after changing environment variables.

### MSVC compiler or linker cannot be found

Verify that the Visual Studio C++ workload and Windows SDK are installed. Run the build from a Visual Studio Developer PowerShell or a properly initialized MSVC environment.

### Build succeeds locally but fails on another machine

Compare Rust toolchain versions, OpenCV SDK version, native library paths, LLVM installation, and MSVC environment configuration.

## 7. Further documentation

- [User Manual](user-manual.md)
- [CLI Reference](cli-reference.md)
- [Template Format](template-format.md)
- [Answer Key Format](answer-key-format.md)
- [System Architecture](system-architecture.md)
- [Algorithms and Methodology](algorithms-and-methodology.md)
- [Implementation Details](implementation-details.md)
- [Testing and Validation](testing-and-validation.md)
- [Academic Report](academic-report.md)
