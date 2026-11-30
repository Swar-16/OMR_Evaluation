//! End-to-end integration tests for Milestone M8C:
//! Reproducible Synthetic End-to-End Demonstration.
//!
//! Validates:
//! 1. Template validation and inspection for `synthetic-standard-30q-v1`.
//! 2. Image pre-flight validation on `synthetic_sheet.png`.
//! 3. Full end-to-end processing pipeline (`process` command) with template, candidate roster,
//!    and answer key producing rectified image, diagnostic overlay, results JSON, and evaluation JSON.
//! 4. Exact correspondence between recognition report, evaluation report, and ground truth.
//! 5. Offline standalone evaluation (`evaluate` command) producing bit-identical output.
//! 6. Deterministic scoring, candidate resolution, and review-flagging under production algorithms.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde::Deserialize;

use omniscan::candidate::{CandidateIdentityResult, CandidateIdentityStatus};
use omniscan::evaluation::results::{AssessmentEvaluation, AssessmentOutcome, EvaluationStatus};
use omniscan::recognition::diagnostics::SheetRecognitionReport;

static TEST_COUNTER: AtomicUsize = AtomicUsize::new(1);

struct TempWorkspace {
    dir: PathBuf,
}

impl TempWorkspace {
    fn new(name: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "omniscan_m8c_e2e_{}_{}_{}",
            name,
            std::process::id(),
            count
        ));
        let _ = fs::create_dir_all(&dir);
        Self { dir }
    }

    fn file_path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[derive(Debug, Deserialize)]
struct GroundTruth {
    template_id: String,
    candidate: GroundTruthCandidate,
    recognition_summary: GroundTruthRecognitionSummary,
    evaluation_summary: GroundTruthEvaluationSummary,
    questions: Vec<GroundTruthQuestion>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct GroundTruthCandidate {
    candidate_id: String,
    expected_status: String,
    roll_number: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct GroundTruthRecognitionSummary {
    total_questions: usize,
    selected_count: usize,
    blank_count: usize,
    multiple_count: usize,
    ambiguous_count: usize,
    review_required_count: usize,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct GroundTruthEvaluationSummary {
    key_id: String,
    total_questions: usize,
    evaluated_questions: usize,
    correct_count: usize,
    partially_correct_count: usize,
    incorrect_count: usize,
    unattempted_count: usize,
    multiple_marks_count: usize,
    ambiguous_count: usize,
    missing_response_count: usize,
    unkeyed_count: usize,
    review_required_count: usize,
    total_awarded_marks: String,
    total_max_marks: String,
    percentage: f64,
    outcome: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct GroundTruthQuestion {
    question_id: String,
    marked_options: Vec<String>,
    expected_recognition: String,
    expected_evaluation: String,
    awarded_marks: String,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn bin_path() -> PathBuf {
    let mut path = repo_root();
    path.push("target");
    if cfg!(debug_assertions) {
        path.push("debug");
    } else {
        path.push("release");
    }
    path.push(if cfg!(windows) {
        "omniscan.exe"
    } else {
        "omniscan"
    });
    if !path.exists() {
        let status = Command::new("cargo")
            .current_dir(repo_root())
            .args(["build", "--bin", "omniscan"])
            .status()
            .expect("Failed to build omniscan binary for testing");
        assert!(status.success(), "Building omniscan binary failed");
    }
    path
}

#[test]
fn test_m8c_synthetic_demo_validate_image() {
    let root = repo_root();
    let img_path = root.join("examples/synthetic-demo/synthetic_sheet.png");
    assert!(img_path.exists(), "synthetic_sheet.png must exist");

    let output = Command::new(bin_path())
        .current_dir(&root)
        .args(["validate-image", img_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute validate-image");

    assert!(
        output.status.success(),
        "validate-image failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("PASSED"));
    assert!(stdout.contains("2480 x 3508"));
}

#[test]
fn test_m8c_synthetic_demo_inspect_template() {
    let root = repo_root();
    let tpl_path = root.join("configs/templates/synthetic-standard-30q-v1.json");
    assert!(tpl_path.exists(), "synthetic template must exist");

    let output = Command::new(bin_path())
        .current_dir(&root)
        .args(["inspect-template", tpl_path.to_str().unwrap()])
        .output()
        .expect("Failed to execute inspect-template");

    assert!(
        output.status.success(),
        "inspect-template failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("synthetic-standard-30q-v1"));
    assert!(stdout.contains("Questions Total:   30 questions"));
}

#[test]
fn test_m8c_synthetic_demo_full_pipeline_and_ground_truth_conformance() {
    let root = repo_root();
    let img_path = root.join("examples/synthetic-demo/synthetic_sheet.png");
    let tpl_path = root.join("configs/templates/synthetic-standard-30q-v1.json");
    let key_path = root.join("examples/synthetic-demo/answer_key.json");
    let roster_path = root.join("examples/synthetic-demo/candidate_roster.csv");
    let gt_path = root.join("examples/synthetic-demo/ground_truth.json");

    assert!(img_path.exists());
    assert!(tpl_path.exists());
    assert!(key_path.exists());
    assert!(roster_path.exists());
    assert!(gt_path.exists());

    // Load ground truth
    let gt_raw = fs::read_to_string(&gt_path).expect("Failed to read ground_truth.json");
    let gt: GroundTruth = serde_json::from_str(&gt_raw).expect("Failed to parse ground_truth.json");

    let ws = TempWorkspace::new("full_pipeline");
    let out_dir = ws.file_path("out");
    let results_path = out_dir.join("results.json");
    let eval_path = out_dir.join("evaluation.json");
    let rect_path = out_dir.join("rectified.png");
    let overlay_path = out_dir.join("overlay.png");

    // 1. Run full process command with embedded evaluation
    let output = Command::new(bin_path())
        .current_dir(&root)
        .args([
            "process",
            img_path.to_str().unwrap(),
            "-t",
            tpl_path.to_str().unwrap(),
            "-k",
            key_path.to_str().unwrap(),
            "-m",
            roster_path.to_str().unwrap(),
            "-o",
            out_dir.to_str().unwrap(),
            "--overwrite",
        ])
        .output()
        .expect("Failed to execute process command");

    assert!(
        output.status.success(),
        "process command failed: {}\nstdout: {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );

    // Verify all artifact outputs exist
    assert!(rect_path.exists(), "rectified.png must be generated");
    assert!(overlay_path.exists(), "overlay.png must be generated");
    assert!(results_path.exists(), "results.json must be generated");
    assert!(eval_path.exists(), "evaluation.json must be generated");

    // 2. Validate Recognition Results
    let res_raw = fs::read_to_string(&results_path).expect("Failed to read results.json");
    let report: SheetRecognitionReport =
        serde_json::from_str(&res_raw).expect("Failed to parse SheetRecognitionReport");

    assert_eq!(report.template_id, gt.template_id);
    assert_eq!(
        report.summary.total_questions,
        gt.recognition_summary.total_questions
    );
    assert_eq!(
        report.summary.selected_count,
        gt.recognition_summary.selected_count
    );
    assert_eq!(
        report.summary.blank_count,
        gt.recognition_summary.blank_count
    );
    assert_eq!(
        report.summary.multiple_count,
        gt.recognition_summary.multiple_count
    );
    assert_eq!(
        report.summary.ambiguous_count,
        gt.recognition_summary.ambiguous_count
    );
    assert_eq!(
        report.summary.review_required_count,
        gt.recognition_summary.review_required_count
    );

    // Verify Candidate Resolution
    let cand: CandidateIdentityResult = report
        .candidate_identity
        .expect("Candidate identity should be present");
    assert_eq!(
        cand.candidate_id(),
        Some(gt.candidate.candidate_id.as_str())
    );
    assert_eq!(cand.status(), CandidateIdentityStatus::Resolved);
    assert_eq!(
        cand.roll_number(),
        Some(gt.candidate.roll_number.as_str())
    );
    assert_eq!(cand.name(), Some(gt.candidate.name.as_str()));

    // 3. Validate Assessment Evaluation Results
    let eval_raw = fs::read_to_string(&eval_path).expect("Failed to read evaluation.json");
    let eval: AssessmentEvaluation =
        serde_json::from_str(&eval_raw).expect("Failed to parse AssessmentEvaluation");

    assert_eq!(eval.key_id, gt.evaluation_summary.key_id);
    assert_eq!(eval.template_id, gt.template_id);
    assert_eq!(eval.total_questions, gt.evaluation_summary.total_questions);
    assert_eq!(
        eval.evaluated_questions,
        gt.evaluation_summary.evaluated_questions
    );
    assert_eq!(eval.correct_count, gt.evaluation_summary.correct_count);
    assert_eq!(
        eval.partially_correct_count,
        gt.evaluation_summary.partially_correct_count
    );
    assert_eq!(eval.incorrect_count, gt.evaluation_summary.incorrect_count);
    assert_eq!(
        eval.unattempted_count,
        gt.evaluation_summary.unattempted_count
    );
    assert_eq!(
        eval.multiple_marks_count,
        gt.evaluation_summary.multiple_marks_count
    );
    assert_eq!(eval.ambiguous_count, gt.evaluation_summary.ambiguous_count);
    assert_eq!(
        eval.missing_response_count,
        gt.evaluation_summary.missing_response_count
    );
    assert_eq!(eval.unkeyed_count, gt.evaluation_summary.unkeyed_count);
    assert_eq!(
        eval.review_required_count,
        gt.evaluation_summary.review_required_count
    );
    assert_eq!(
        eval.total_awarded_marks.to_string(),
        gt.evaluation_summary.total_awarded_marks
    );
    assert_eq!(
        eval.total_max_marks.to_string(),
        gt.evaluation_summary.total_max_marks
    );
    assert_eq!(eval.percentage, gt.evaluation_summary.percentage);
    assert_eq!(eval.outcome, AssessmentOutcome::ReviewRequired);

    // Verify question-by-question match against ground truth
    assert_eq!(eval.questions.len(), gt.questions.len());
    for (eq, gq) in eval.questions.iter().zip(gt.questions.iter()) {
        assert_eq!(&eq.question_id, &gq.question_id);
        let expected_eval_status = match gq.expected_evaluation.as_str() {
            "correct" => EvaluationStatus::Correct,
            "incorrect" => EvaluationStatus::Incorrect,
            "unattempted" => EvaluationStatus::Unattempted,
            "multiple_marks" => EvaluationStatus::MultipleMarks,
            "ambiguous" => EvaluationStatus::Ambiguous,
            other => panic!("Unknown expected evaluation status in test: {}", other),
        };
        assert_eq!(
            eq.evaluation_status, expected_eval_status,
            "Mismatch on question {}",
            eq.question_id
        );
        assert_eq!(
            eq.awarded_marks.to_string(),
            gq.awarded_marks,
            "Awarded marks mismatch on question {}",
            eq.question_id
        );
    }

    // 4. Standalone Offline Evaluation Workflow
    let offline_eval_path = ws.file_path("offline_evaluation.json");
    let offline_output = Command::new(bin_path())
        .current_dir(&root)
        .args([
            "evaluate",
            results_path.to_str().unwrap(),
            "-k",
            key_path.to_str().unwrap(),
            "-t",
            tpl_path.to_str().unwrap(),
            "-o",
            offline_eval_path.to_str().unwrap(),
            "--overwrite",
        ])
        .output()
        .expect("Failed to execute evaluate command");

    assert!(
        offline_output.status.success(),
        "evaluate command failed: {}\nstdout: {}",
        String::from_utf8_lossy(&offline_output.stderr),
        String::from_utf8_lossy(&offline_output.stdout)
    );

    let offline_eval_raw =
        fs::read_to_string(&offline_eval_path).expect("Failed to read offline_evaluation.json");
    assert_eq!(
        eval_raw, offline_eval_raw,
        "Embedded evaluation and offline evaluation must produce identical JSON output"
    );
}
