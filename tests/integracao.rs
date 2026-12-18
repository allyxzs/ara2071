
use ara2071::grafico::grafico_svg;
use ara2071::nucleo::{data_rate_kbps, demo, explain, nyquist_hz, score, Entrada};
use ara2071::pagina::PAGINA;
use ara2071::web::handle;

fn entrada(modality: &str, ch: f64, hz: f64, lat: f64) -> Entrada {
    Entrada { modality: modality.into(), channels: ch, sampling_hz: hz, latency_ms: lat, lang: "en".into() }
}

#[test]
fn data_rate_math() {
    // 64 ch * 1000 Hz * 16 bit = 1024 kbit/s
    assert!((data_rate_kbps(&entrada("ecog", 64.0, 1000.0, 40.0)) - 1024.0).abs() < 0.01);
    assert_eq!(nyquist_hz(&entrada("eeg", 32.0, 256.0, 120.0)), 128.0);
}

#[test]
fn score_order_and_bounds() {
    let intra = score(&entrada("intracortical", 96.0, 30000.0, 25.0));
    let fnirs = score(&entrada("fnirs", 24.0, 10.0, 2000.0));
    assert!(intra > fnirs);
    assert!((0.0..=100.0).contains(&intra) && (0.0..=100.0).contains(&fnirs));
}

#[test]
fn latency_penalizes() {
    let fast = score(&entrada("eeg", 32.0, 256.0, 20.0));
    let slow = score(&entrada("eeg", 32.0, 256.0, 600.0));
    assert!(fast > slow);
}

#[test]
fn localized_limits() {
    let mut e = entrada("eeg", 32.0, 256.0, 120.0);
    let en = explain(&e).limits.join(" ");
    e.lang = "pt".into();
    let pt = explain(&e).limits.join(" ");
    e.lang = "es".into();
    let es = explain(&e).limits.join(" ");
    assert!(en.contains("not a medical device"));
    assert!(pt.contains("não é dispositivo médico"));
    assert!(es.contains("no es un dispositivo médico"));
}

#[test]
fn demo_deterministic() {
    assert_eq!(demo("en").lines, demo("en").lines);
    assert_eq!(demo("en").lines.len(), 4);
}

#[test]
fn grafico_deterministic_and_palette() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#f87171"));
}

#[test]
fn health_and_demo_api() {
    let (status, _, body) = handle("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"agente\":\"ara2071\"") && body.contains("20710"));
    let (status, _, body) = handle("POST", "/api/explain",
        "{\"modality\":\"ecog\",\"channels\":64,\"sampling_hz\":1000,\"latency_ms\":40,\"lang\":\"pt\"}");
    assert_eq!(status, 200);
    assert!(body.contains("1024.0 kbit/s"));
}

fn keys_of(segment: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut key = String::new();
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == '_') {
                key.push(bytes[j]); j += 1;
            }
            if j + 1 < bytes.len() && bytes[j] == '"' && bytes[j + 1] == ':' && !key.is_empty() {
                keys.push(key);
            }
            i = j + 1;
        } else { i += 1; }
    }
    keys.sort();
    keys
}

#[test]
fn trilingual_page_same_keys() {
    assert!(PAGINA.contains("localStorage") && PAGINA.contains("ara2071-lang"));
    let en = PAGINA.split("\"en\":{").nth(1).unwrap().split("\"pt\":{").next().unwrap();
    let rest = PAGINA.split("\"pt\":{").nth(1).unwrap();
    let pt = rest.split("\"es\":{").next().unwrap();
    let es = rest.split("\"es\":{").nth(1).unwrap();
    let (ken, kpt, kes) = (keys_of(en), keys_of(pt), keys_of(es));
    assert!(ken.len() >= 10, "en keys: {:?}", ken);
    assert_eq!(ken, kpt);
    assert_eq!(ken, kes);
}

#[test]
fn readmes_exist_and_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{}", f);
        assert!(txt.contains("assets/demo.gif"), "{}", f);
    }
}
