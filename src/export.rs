use crate::renderer::rasterize_svg;
use std::path::Path;

pub fn save_svg(path: &Path, svg: &str) -> Result<(), String> {
    let svg = add_white_background(svg);
    std::fs::write(path, svg).map_err(|e| format!("SVGを保存できません: {e}"))
}

pub fn save_png(path: &Path, svg: &str) -> Result<(), String> {
    let rendered = rasterize_svg(svg)?;
    let mut pixmap = tiny_skia::Pixmap::new(rendered.width, rendered.height)
        .ok_or_else(|| "PNG画像メモリを確保できません".to_owned())?;
    pixmap.data_mut().copy_from_slice(&rendered.rgba);
    let png = pixmap
        .encode_png()
        .map_err(|e| format!("PNGを生成できません: {e}"))?;
    std::fs::write(path, png).map_err(|e| format!("PNGを保存できません: {e}"))
}

fn add_white_background(svg: &str) -> String {
    if let Some(start) = svg.find("<svg") {
        if let Some(relative_end) = svg[start..].find('>') {
            let end = start + relative_end + 1;
            let mut output = String::with_capacity(svg.len() + 64);
            output.push_str(&svg[..end]);
            output.push_str(r##"<rect x="0" y="0" width="100%" height="100%" fill="#ffffff"/>"##);
            output.push_str(&svg[end..]);
            return output;
        }
    }
    svg.to_owned()
}
