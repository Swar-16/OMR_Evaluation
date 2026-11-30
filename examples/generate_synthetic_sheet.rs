//! Deterministic generator for the OMNISCAN synthetic demonstration sheet.
//!
//! Generates a canonical 2480 x 3508 (A4 at 300 DPI) grayscale answer sheet matching
//! `configs/templates/synthetic-standard-30q-v1.json`.
//!
//! The generated sheet includes:
//! - 4 square perimeter fiducial markers for geometric homography alignment.
//! - A 6-digit candidate ID bubble grid encoding "104251".
//! - 30 multiple-choice questions (4 options each, Q01 to Q30) with known bubble fills:
//!   - 26 single correct responses.
//!   - 2 single incorrect responses (Q27 marked A when key is B, Q28 marked C when key is D).
//!   - 1 unattempted/blank question (Q15).
//!   - 1 multiple-mark conflict question (Q20 marked A and C).
//!
//! Output is 100% deterministic: running this generator repeatedly produces bit-for-bit
//! identical PNG files.

use std::fs;
use std::path::Path;

use omniscan::imaging::buffer::{ImageBuffer, PixelFormat};
use omniscan::imaging::save_image;
use omniscan::layout::Template;

/// Draws a solid square onto a grayscale canvas (0 = dark ink, 255 = paper background).
fn draw_square(canvas: &mut [u8], width: u32, height: u32, cx: f64, cy: f64, size: f64) {
    let half_size = size / 2.0;
    let min_x = (cx - half_size).round().max(0.0) as u32;
    let max_x = (cx + half_size).round().min((width - 1) as f64) as u32;
    let min_y = (cy - half_size).round().max(0.0) as u32;
    let max_y = (cy + half_size).round().min((height - 1) as f64) as u32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            canvas[(y * width + x) as usize] = 0;
        }
    }
}

/// Draws a circular bubble border (thin dark ring) onto canvas.
fn draw_bubble_border(canvas: &mut [u8], width: u32, height: u32, cx: f64, cy: f64, radius: f64) {
    let r_inner = radius - 1.5;
    let r_outer = radius + 1.5;
    let min_x = (cx - r_outer).floor().max(0.0) as u32;
    let max_x = (cx + r_outer).ceil().min((width - 1) as f64) as u32;
    let min_y = (cy - r_outer).floor().max(0.0) as u32;
    let max_y = (cy + r_outer).ceil().min((height - 1) as f64) as u32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = (x as f64) - cx;
            let dy = (y as f64) - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if d >= r_inner && d <= r_outer {
                canvas[(y * width + x) as usize] = 30; // dark printed border
            }
        }
    }
}

/// Fills a bubble interior with solid dark ink (0).
fn fill_bubble_disk(
    canvas: &mut [u8],
    width: u32,
    height: u32,
    cx: f64,
    cy: f64,
    fill_radius: f64,
) {
    let min_x = (cx - fill_radius).floor().max(0.0) as u32;
    let max_x = (cx + fill_radius).ceil().min((width - 1) as f64) as u32;
    let min_y = (cy - fill_radius).floor().max(0.0) as u32;
    let max_y = (cy + fill_radius).ceil().min((height - 1) as f64) as u32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = (x as f64) - cx;
            let dy = (y as f64) - cy;
            if dx * dx + dy * dy <= fill_radius * fill_radius {
                canvas[(y * width + x) as usize] = 0; // solid filled mark
            }
        }
    }
}

fn main() {
    let template_path = Path::new("configs/templates/synthetic-standard-30q-v1.json");
    if !template_path.exists() {
        eprintln!(
            "Error: Template file '{}' not found. Run from the repository root.",
            template_path.display()
        );
        std::process::exit(1);
    }

    let template = Template::from_file(template_path).expect("Failed to parse synthetic template");
    let width = template.page.reference_width;
    let height = template.page.reference_height;

    println!(
        "Generating synthetic OMR sheet ({} x {} px) matching template '{}'...",
        width, height, template.template_id
    );

    let mut canvas = vec![255u8; (width * height) as usize];

    // 1. Render 4 Registration Fiducial Markers
    for marker in &template.registration.markers {
        let cx = marker.center.x * (width as f64);
        let cy = marker.center.y * (height as f64);
        // Isotropic square marker size based on width
        let sz = marker.size.width * (width as f64);
        draw_square(&mut canvas, width, height, cx, cy, sz);
    }

    // 2. Render Candidate ID Grid
    // Template defines origin (0.58, 0.12), column_spacing 0.045, row_spacing 0.012, bubble_radius 0.005.
    let candidate_id_str = "104251";
    let candidate_digits: Vec<u8> = candidate_id_str
        .chars()
        .map(|c| c.to_digit(10).unwrap() as u8)
        .collect();

    let id_layout = template
        .candidate_id
        .as_ref()
        .expect("Template must contain candidate_id layout");
    let id_r_px = id_layout.bubble_radius * (width as f64);
    let id_fill_r_px = id_r_px * 0.85;

    for (col, &target_digit) in candidate_digits.iter().enumerate().take(id_layout.digit_columns) {
        for digit in 0..id_layout.digits_per_column as u8 {
            let cx =
                (id_layout.origin.x + (col as f64) * id_layout.column_spacing) * (width as f64);
            let cy =
                (id_layout.origin.y + (digit as f64) * id_layout.row_spacing) * (height as f64);

            draw_bubble_border(&mut canvas, width, height, cx, cy, id_r_px);
            if digit == target_digit {
                fill_bubble_disk(&mut canvas, width, height, cx, cy, id_fill_r_px);
            }
        }
    }

    // 3. Render Questions Q01..Q30
    // Ground truth marked responses for each question:
    // Q01: B, Q02: C, Q03: A, Q04: D, Q05: B,
    // Q06: A, Q07: C, Q08: D, Q09: B, Q10: A,
    // Q11: C, Q12: D, Q13: A, Q14: B, Q15: None (blank),
    // Q16: D, Q17: A, Q18: B, Q19: C, Q20: A & C (multiple),
    // Q21: B, Q22: D, Q23: A, Q24: C, Q25: B,
    // Q26: D, Q27: A (incorrect, key is B), Q28: C (incorrect, key is D), Q29: A, Q30: B
    let marked_options: std::collections::HashMap<&str, Vec<&str>> = [
        ("Q01", vec!["B"]),
        ("Q02", vec!["C"]),
        ("Q03", vec!["A"]),
        ("Q04", vec!["D"]),
        ("Q05", vec!["B"]),
        ("Q06", vec!["A"]),
        ("Q07", vec!["C"]),
        ("Q08", vec!["D"]),
        ("Q09", vec!["B"]),
        ("Q10", vec!["A"]),
        ("Q11", vec!["C"]),
        ("Q12", vec!["D"]),
        ("Q13", vec!["A"]),
        ("Q14", vec!["B"]),
        ("Q15", vec![]), // Blank
        ("Q16", vec!["D"]),
        ("Q17", vec!["A"]),
        ("Q18", vec!["B"]),
        ("Q19", vec!["C"]),
        ("Q20", vec!["A", "C"]), // Multiple
        ("Q21", vec!["B"]),
        ("Q22", vec!["D"]),
        ("Q23", vec!["A"]),
        ("Q24", vec!["C"]),
        ("Q25", vec!["B"]),
        ("Q26", vec!["D"]),
        ("Q27", vec!["A"]), // Wrong (key is B)
        ("Q28", vec!["C"]), // Wrong (key is D)
        ("Q29", vec!["A"]),
        ("Q30", vec!["B"]),
    ]
    .iter()
    .cloned()
    .collect();

    for section in &template.sections {
        for q in &section.questions {
            let filled_labels = marked_options
                .get(q.question_id.as_str())
                .cloned()
                .unwrap_or_default();

            for opt in &q.options {
                let cx = opt.center.x * (width as f64);
                let cy = opt.center.y * (height as f64);
                let r_px = opt.radius * (width as f64);
                let fill_r_px = r_px * 0.85;

                draw_bubble_border(&mut canvas, width, height, cx, cy, r_px);

                if filled_labels.contains(&opt.label.as_str()) {
                    fill_bubble_disk(&mut canvas, width, height, cx, cy, fill_r_px);
                }
            }
        }
    }

    // 4. Save PNG to examples/synthetic-demo/synthetic_sheet.png
    let out_dir = Path::new("examples/synthetic-demo");
    fs::create_dir_all(out_dir).expect("Failed to create examples/synthetic-demo directory");

    let out_path = out_dir.join("synthetic_sheet.png");
    let buffer = ImageBuffer::new(width, height, PixelFormat::Gray8, canvas)
        .expect("Failed to create ImageBuffer");

    save_image(&out_path, &buffer).expect("Failed to save synthetic sheet PNG");
    println!("Successfully generated '{}'.", out_path.display());
}
