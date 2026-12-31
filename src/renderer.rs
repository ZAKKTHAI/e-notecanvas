use std::process::Command;

pub struct RenderedEquation {
    pub svg: String,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Compile LaTeX locally using the system `latex` and `dvisvgm` commands.
pub fn render_latex(source: &str) -> Result<RenderedEquation, String> {
    let dir = tempfile::tempdir().map_err(|e| format!("一時ディレクトリを作成できません: {e}"))?;
    let tex_path = dir.path().join("equation.tex");
    let dvi_path = dir.path().join("equation.dvi");
    let svg_path = dir.path().join("equation.svg");

    let document = format!(
        r#"\documentclass{{article}}
\usepackage{{amsmath,amssymb}}
\pagestyle{{empty}}
\setlength{{\parindent}}{{0pt}}
\begin{{document}}
\[
\displaystyle
{}
\]
\end{{document}}
"#,
        source
    );

    std::fs::write(&tex_path, document)
        .map_err(|e| format!("LaTeXファイルを書き込めません: {e}"))?;

    let latex = Command::new("latex")
        .arg("-interaction=nonstopmode")
        .arg("-halt-on-error")
        .arg("-file-line-error")
        .arg("equation.tex")
        .current_dir(dir.path())
        .output()
        .map_err(|e| {
            format!("`latex` を実行できません。TeX Liveをインストールしてください: {e}")
        })?;

    if !latex.status.success() {
        let log = String::from_utf8_lossy(&latex.stdout);
        return Err(extract_latex_error(&log));
    }

    let dvisvgm = Command::new("dvisvgm")
        .arg("--exact")
        .arg("--bbox=min")
        .arg("--no-fonts")
        .arg("--output=equation.svg")
        .arg("equation.dvi")
        .current_dir(dir.path())
        .output()
        .map_err(|e| {
            format!("`dvisvgm` を実行できません。dvisvgmをインストールしてください: {e}")
        })?;

    if !dvisvgm.status.success() {
        let log = String::from_utf8_lossy(&dvisvgm.stderr);
        return Err(format!("dvisvgmでSVGを生成できませんでした:\n{log}"));
    }

    let svg = std::fs::read_to_string(&svg_path)
        .map_err(|e| format!("生成したSVGを読み込めません: {e}"))?;

    rasterize_svg(&svg)
}

fn extract_latex_error(log: &str) -> String {
    let mut lines = Vec::new();
    let mut capture = false;

    for line in log.lines() {
        if line.starts_with('!') {
            capture = true;
        }
        if capture {
            lines.push(line);
            if lines.len() >= 8 {
                break;
            }
        }
    }

    if lines.is_empty() {
        log.lines()
            .rev()
            .take(8)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        lines.join("\n")
    }
}

pub fn rasterize_svg(svg: &str) -> Result<RenderedEquation, String> {
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(svg.as_bytes(), &options)
        .map_err(|e| format!("SVGを解析できません: {e}"))?;

    let size = tree.size().to_int_size();
    let width = size.width().max(1);
    let height = size.height().max(1);

    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| "画像メモリを確保できません".to_owned())?;

    // Export is deliberately white-backed, not transparent.
    pixmap.fill(tiny_skia::Color::WHITE);
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());

    Ok(RenderedEquation {
        svg: svg.to_owned(),
        width,
        height,
        rgba: pixmap.data().to_vec(),
    })
}
