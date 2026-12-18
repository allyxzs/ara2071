
//! Core model: honest arithmetic for BCI modalities. Educational only.

#[derive(Clone, Debug)]
pub struct Entrada {
    pub modality: String,
    pub channels: f64,
    pub sampling_hz: f64,
    pub latency_ms: f64,
    pub lang: String,
}

#[derive(Clone, Debug)]
pub struct Resultado {
    pub score: f64,
    pub headline: String,
    pub lines: Vec<String>,
    pub limits: Vec<String>,
}

/// (bits per sample, base quality 0..100, typical invasiveness 0..3)
pub fn modality_params(modality: &str) -> Option<(f64, f64, u8)> {
    match modality {
        "eeg" => Some((16.0, 58.0, 0)),
        "fnirs" => Some((16.0, 44.0, 0)),
        "ecog" => Some((16.0, 76.0, 2)),
        "intracortical" => Some((12.0, 88.0, 3)),
        _ => None,
    }
}

pub fn data_rate_kbps(e: &Entrada) -> f64 {
    let (bits, _, _) = modality_params(&e.modality).unwrap_or((16.0, 50.0, 0));
    e.channels.max(0.0) * e.sampling_hz.max(0.0) * bits / 1000.0
}

pub fn nyquist_hz(e: &Entrada) -> f64 {
    (e.sampling_hz.max(0.0)) / 2.0
}

/// Transparent teaching score: base quality + channel bonus (log scale)
/// - latency penalty. Clamped to 0..=100, one decimal.
pub fn score(e: &Entrada) -> f64 {
    let (_, base, _) = modality_params(&e.modality).unwrap_or((16.0, 50.0, 0));
    let bonus = (e.channels.max(1.0)).log2() * 1.6;
    let penalty = (e.latency_ms.max(0.0) / 25.0).min(28.0);
    let s = base + bonus - penalty;
    (s.clamp(0.0, 100.0) * 10.0).round() / 10.0
}

fn t<'a>(lang: &str, en: &'a str, pt: &'a str, es: &'a str) -> &'a str {
    match lang { "pt" => pt, "es" => es, _ => en }
}

pub fn explain(e: &Entrada) -> Resultado {
    let lang = e.lang.as_str();
    let (_, _, invas) = modality_params(&e.modality).unwrap_or((16.0, 50.0, 0));
    let sc = score(e);
    let level = if sc >= 80.0 { t(lang, "research-grade signal", "sinal de nível de pesquisa", "señal de nivel de investigación") }
        else if sc >= 60.0 { t(lang, "usable control signal", "sinal de controle utilizável", "señal de control utilizable") }
        else if sc >= 40.0 { t(lang, "coarse state signal", "sinal grosseiro de estado", "señal gruesa de estado") }
        else { t(lang, "very limited signal", "sinal muito limitado", "señal muy limitada") };
    let invas_txt = match invas {
        0 => t(lang, "non-invasive (outside the skull)", "não invasivo (fora do crânio)", "no invasivo (fuera del cráneo)"),
        2 => t(lang, "implanted on the cortical surface (surgery)", "implantado na superfície cortical (cirurgia)", "implantado en la superficie cortical (cirugía)"),
        _ => t(lang, "implanted inside cortex (surgery, highest risk)", "implantado dentro do córtex (cirurgia, maior risco)", "implantado dentro de la corteza (cirugía, mayor riesgo)"),
    };
    let lines = vec![
        format!("{}: {} · {:.0} {} · {:.0} Hz", t(lang, "Setup", "Configuração", "Configuración"), e.modality, e.channels, t(lang, "channels", "canais", "canales"), e.sampling_hz),
        format!("{}: {:.1} kbit/s", t(lang, "Raw data rate", "Taxa bruta de dados", "Tasa bruta de datos"), data_rate_kbps(e)),
        format!("{}: {:.0} Hz (Nyquist)", t(lang, "Usable bandwidth ceiling", "Teto de banda útil", "Techo de ancho de banda útil"), nyquist_hz(e)),
        format!("{}: {:.0} ms", t(lang, "Latency budget", "Orçamento de latência", "Presupuesto de latencia"), e.latency_ms),
        format!("{}: {}", t(lang, "Invasiveness", "Invasividade", "Invasividad"), invas_txt),
        format!("{}: {}", t(lang, "What it is good for", "Para que serve", "Para qué sirve"),
            match e.modality.as_str() {
                "eeg" => t(lang, "sleep staging, attention/relaxation feedback, simple switches", "estágios do sono, feedback de atenção/relaxamento, interruptores simples", "etapas del sueño, retroalimentación de atención/relajación, interruptores simples"),
                "fnirs" => t(lang, "slow blood-oxygen trends, workload studies", "tendências lentas de oxigenação, estudos de carga mental", "tendencias lentas de oxigenación, estudios de carga mental"),
                "ecog" => t(lang, "speech and movement decoding in clinical research", "decodificação de fala e movimento em pesquisa clínica", "decodificación del habla y el movimiento en investigación clínica"),
                _ => t(lang, "high-dimensional cursor/robotic-arm control in trials", "controle de cursor/braço robótico de alta dimensão em estudos", "control de cursor/brazo robótico de alta dimensión en estudios"),
            }),
    ];
    let limits = vec![
        t(lang, "It does not read thoughts or words directly; it decodes narrow, trained patterns.", "Não lê pensamentos nem palavras diretamente; decodifica padrões estreitos e treinados.", "No lee pensamientos ni palabras directamente; decodifica patrones estrechos y entrenados.").to_string(),
        t(lang, "Signal drifts over days; recalibration and supervised sessions are normal.", "O sinal deriva ao longo dos dias; recalibração e sessões supervisionadas são normais.", "La señal deriva con los días; la recalibración y las sesiones supervisadas son normales.").to_string(),
        t(lang, "Educational model only — not a medical device, not medical advice.", "Modelo apenas educacional — não é dispositivo médico nem orientação médica.", "Modelo solo educativo — no es un dispositivo médico ni consejo médico.").to_string(),
    ];
    Resultado { score: sc, headline: format!("{} — {}", e.modality.to_uppercase(), level), lines, limits }
}

pub fn demo_entradas(lang: &str) -> Vec<Entrada> {
    vec![
        Entrada { modality: "eeg".into(), channels: 32.0, sampling_hz: 256.0, latency_ms: 120.0, lang: lang.into() },
        Entrada { modality: "fnirs".into(), channels: 24.0, sampling_hz: 10.0, latency_ms: 2000.0, lang: lang.into() },
        Entrada { modality: "ecog".into(), channels: 64.0, sampling_hz: 1000.0, latency_ms: 40.0, lang: lang.into() },
        Entrada { modality: "intracortical".into(), channels: 96.0, sampling_hz: 30000.0, latency_ms: 25.0, lang: lang.into() },
    ]
}

pub fn demo(lang: &str) -> Resultado {
    let entradas = demo_entradas(lang);
    let lines: Vec<String> = entradas.iter().map(|e| {
        format!("{:<14} score {:>5.1} · {:>9.1} kbit/s · {:.0} ms",
            e.modality, score(e), data_rate_kbps(e), e.latency_ms)
    }).collect();
    let best = entradas.iter().map(|e| score(e)).fold(0.0f64, f64::max);
    Resultado {
        score: best,
        headline: t(lang, "Four modalities, same arithmetic (demo 2026-12-18)",
            "Quatro modalidades, mesma aritmética (demo 2026-12-18)",
            "Cuatro modalidades, misma aritmética (demo 2026-12-18)").to_string(),
        lines,
        limits: explain(&entradas[0]).limits,
    }
}

pub fn resultado_json(r: &Resultado) -> String {
    let esc = crate::json::escape;
    let lines: Vec<String> = r.lines.iter().map(|l| format!("\"{}\"", esc(l))).collect();
    let limits: Vec<String> = r.limits.iter().map(|l| format!("\"{}\"", esc(l))).collect();
    format!("{{\"score\":{:.1},\"headline\":\"{}\",\"lines\":[{}],\"limits\":[{}]}}",
        r.score, esc(&r.headline), lines.join(","), limits.join(","))
}
