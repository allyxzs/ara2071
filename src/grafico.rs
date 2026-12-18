
//! Deterministic SVG chart: signal-quality score per modality (demo data).

use crate::nucleo::{demo_entradas, score};

pub fn grafico_svg() -> String {
    let entradas = demo_entradas("en");
    let mut bars = String::new();
    for (i, e) in entradas.iter().enumerate() {
        let sc = score(e);
        let w = sc * 5.2;
        let y = 70 + i * 62;
        bars.push_str(&format!(
            "<text x=\"24\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#eef1f6\">{}</text>\
             <rect x=\"190\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"9\" fill=\"#f87171\" fill-opacity=\"{}\"/>\
             <text x=\"{:.1}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#f87171\">{:.1}</text>",
            y + 21, e.modality, y, w, 0.45 + i as f64 * 0.18, 198.0 + w, y + 21, sc));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 820 340\">\
<rect width=\"820\" height=\"340\" rx=\"22\" fill=\"#0a0c12\"/>\
<text x=\"24\" y=\"42\" font-family=\"sans-serif\" font-size=\"22\" font-weight=\"bold\" fill=\"#eef1f6\">ARA 2071 — signal-quality score by modality (demo)</text>{}</svg>\n", bars)
}
