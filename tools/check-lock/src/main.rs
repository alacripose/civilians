//! Static wiring check for the first-person pointer lock.
//!
//! It reads `index.html` and `src/main.ts` and fails when a click can be swallowed
//! before it reaches the canvas. It proves the wiring, not the browser.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(message: String) -> ExitCode {
    eprintln!("FAIL {message}");
    ExitCode::from(1)
}

fn main() -> ExitCode {
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let html = match fs::read_to_string(root.join("index.html")) {
        Ok(text) => text,
        Err(e) => return fail(format!("index.html not readable: {e}")),
    };
    let script = match fs::read_to_string(root.join("src/main.ts")) {
        Ok(text) => text,
        Err(e) => return fail(format!("src/main.ts not readable: {e}")),
    };
    let mut problems: Vec<String> = Vec::new();

    // 1. The markup must have the canvas with the id the script looks up.
    if !html.contains("<canvas id=\"view\"") && !html.contains("<canvas id='view'") {
        problems.push(
            "index.html has no <canvas id=\"view\">: the script's click target is missing".into(),
        );
    }

    // 2. Every fixed, full-viewport overlay rule in index.html must let pointer events
    //    through, except the canvas itself. A rule that does not has no listed
    //    reason; the failure message below names the reason for the reader.
    let style_lines: Vec<&str> = html.lines().collect();
    let mut in_style = false;
    let mut rule_start = 0usize;
    let mut selector = String::new();
    let mut body = String::new();
    let mut in_rule = false;
    for (index, raw) in style_lines.iter().enumerate() {
        let line_no = index + 1;
        let line = raw.trim();
        if line.contains("<style") {
            in_style = true;
            continue;
        }
        if line.contains("</style") {
            in_style = false;
            continue;
        }
        if !in_style {
            continue;
        }
        if !in_rule {
            if line.contains('{') {
                let before = line.split('{').next().unwrap_or("").trim();
                selector = before.to_string();
                body.clear();
                in_rule = true;
                rule_start = line_no;
                let after = line.splitn(2, '{').nth(1).unwrap_or("");
                if let Some(decl) = after.split('}').next() {
                    body.push_str(decl);
                }
                if line.contains('}') {
                    check_rule(&selector, &body, rule_start, &mut problems);
                    in_rule = false;
                }
            }
        } else if line.contains('}') {
            let decl = line.split('}').next().unwrap_or("");
            body.push(' ');
            body.push_str(decl);
            check_rule(&selector, &body, rule_start, &mut problems);
            in_rule = false;
        } else {
            body.push(' ');
            body.push_str(line);
        }
    }

    // 3. The script must look up the canvas and request pointer lock from its click.
    if !script.contains("#view") {
        problems.push(
            "src/main.ts does not look up the canvas by #view: the click target cannot match the page"
                .into(),
        );
    }
    let click_at = script.find("canvas.addEventListener('click'");
    match click_at {
        None => problems.push(
            "src/main.ts attaches no click listener to canvas: requestPointerLock() is never called, so looking stays false"
                .into(),
        ),
        Some(offset) => {
            let window = &script[offset..script.len().min(offset + 260)];
            if !window.contains("requestPointerLock") {
                problems.push(
                    "src/main.ts canvas click listener does not call requestPointerLock(): the click reaches the canvas but the lock is never requested"
                        .into(),
                );
            }
        }
    }
    if !script.contains("pointerlockchange") {
        problems.push(
            "src/main.ts has no pointerlockchange listener: looking can never become true when the lock is granted"
                .into(),
        );
    }
    if !script.contains("let looking = false") || !script.contains("looking = on") {
        problems.push(
            "src/main.ts has no looking flag set from pointer lock: mousemove cannot turn the camera"
                .into(),
        );
    }

    if problems.is_empty() {
        println!(
            "PASS lock wiring: #lock lets pointer events through; canvas#view receives the click and requests pointer lock; pointerlockchange sets looking = true."
        );
        ExitCode::SUCCESS
    } else {
        for p in problems {
            eprintln!("FAIL {p}");
        }
        ExitCode::from(1)
    }
}

fn check_rule(selector: &str, body: &str, line_no: usize, problems: &mut Vec<String>) {
    let sel = selector.trim();
    if sel.is_empty() || sel.contains("canvas") {
        return;
    }
    let compact: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let fixed = compact.contains("position:fixed");
    let full = compact.contains("inset:0")
        || (compact.contains("top:0")
            && compact.contains("left:0")
            && (compact.contains("width:100%") || compact.contains("height:100%")));
    if fixed && full && !compact.contains("pointer-events:none") {
        problems.push(format!(
            "index.html:{line_no} rule `{sel}` covers the viewport (position: fixed; inset: 0) without pointer-events: none: the click lands on `{sel}`, not the canvas, so requestPointerLock() is never called and looking stays false"
        ));
    }
}
