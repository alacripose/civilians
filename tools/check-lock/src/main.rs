//! Static wiring check for the first-person pointer lock, on `main`.
//!
//! Reads `index.html`, `web/site.css` and `src/main.ts` and fails when a click can
//! be swallowed before it reaches the canvas. It proves the wiring, not the browser.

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
    let css = match fs::read_to_string(root.join("web/site.css")) {
        Ok(text) => text,
        Err(e) => return fail(format!("web/site.css not readable: {e}")),
    };
    let script = match fs::read_to_string(root.join("src/main.ts")) {
        Ok(text) => text,
        Err(e) => return fail(format!("src/main.ts not readable: {e}")),
    };
    let mut problems: Vec<String> = Vec::new();

    // 1. The canvas must exist: in the markup, or created by mountDom with id view.
    let canvas_in_html = html.contains("<canvas id=\"view\"") || html.contains("<canvas id='view'");
    let canvas_in_script = script.contains("canvas.id = 'view'")
        || script.contains("canvas.id = \"view\"")
        || script.contains("setAttribute('id', 'view')");
    if !canvas_in_html && !canvas_in_script {
        problems.push(
            "index.html has no <canvas id=\"view\"> and src/main.ts does not create one: the click target is missing"
                .into(),
        );
    }

    // 2. Every fixed, full-viewport rule in the page's styles that is not the canvas
    //    must have pointer-events: none. The failure message names the reason.
    scan_rules("index.html", &style_blocks(&html), &mut problems);
    scan_rules("web/site.css", &css, &mut problems);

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
            "PASS lock wiring on main: #lock lets pointer events through; canvas#view receives the click and requests pointer lock; pointerlockchange sets looking = true."
        );
        ExitCode::SUCCESS
    } else {
        for p in problems {
            eprintln!("FAIL {p}");
        }
        ExitCode::from(1)
    }
}

fn style_blocks(html: &str) -> String {
    let mut out = String::new();
    let mut in_style = false;
    for raw in html.lines() {
        let line = raw.trim();
        if line.contains("<style") {
            in_style = true;
            continue;
        }
        if line.contains("</style") {
            in_style = false;
            continue;
        }
        if in_style {
            out.push_str(raw);
            out.push('\n');
        }
    }
    out
}

fn scan_rules(file: &str, css: &str, problems: &mut Vec<String>) {
    // Strip block comments, then read each `selector { declarations }` pair.
    let mut text = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        text.push_str(&rest[..start]);
        match rest[start + 2..].find("*/") {
            Some(end) => rest = &rest[start + 2 + end + 2..],
            None => {
                rest = "";
                break;
            }
        }
    }
    text.push_str(rest);
    let mut line_no = 1usize;
    let mut cursor = 0usize;
    while let Some(open_rel) = text[cursor..].find('{') {
        let open = cursor + open_rel;
        line_no += text[cursor..open].matches('\n').count();
        let selector = text[cursor..open].trim();
        let close_rel = match text[open..].find('}') {
            Some(v) => v,
            None => break,
        };
        let close = open + close_rel;
        let decls = &text[open + 1..close];
        let sel_line = line_no - selector.matches('\n').count();
        check_selector(file, selector, decls, sel_line, problems);
        line_no += text[open..=close].matches('\n').count();
        cursor = close + 1;
    }
}

fn check_selector(file: &str, selector: &str, body: &str, line_no: usize, problems: &mut Vec<String>) {
    let sel = selector.trim();
    if sel.is_empty() || sel.contains("canvas") {
        return;
    }
    let compact: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let fixed = compact.contains("position:fixed");
    let full = compact.contains("inset:0")
        || compact.contains("inset:0px")
        || (compact.contains("top:0")
            && compact.contains("left:0")
            && (compact.contains("width:100%") || compact.contains("height:100%")));
    if fixed && full && !compact.contains("pointer-events:none") {
        problems.push(format!(
            "{file}:{line_no} rule `{sel}` covers the viewport (position: fixed; inset: 0) without pointer-events: none: the click lands on `{sel}`, not the canvas, so requestPointerLock() is never called and looking stays false"
        ));
    }
}
