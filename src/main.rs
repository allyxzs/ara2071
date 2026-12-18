
use ara2071::grafico::grafico_svg;
use ara2071::json::{get_f64, get_string};
use ara2071::nucleo::{demo, explain, Entrada, Resultado};
use std::process::ExitCode;

fn print_result(r: &Resultado) {
    println!("{}", r.headline);
    for l in &r.lines { println!("- {}", l); }
    for l in &r.limits { println!("! {}", l); }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].clone()).unwrap_or_else(|| "en".to_string());
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => { println!("ara2071 1.0.0"); ExitCode::SUCCESS }
        "demo" => {
            println!("ARA 2071 — Brain Computer Interface Explainer (demo, 2026-12-18)");
            print_result(&demo(&lang));
            ExitCode::SUCCESS
        }
        "explain" => {
            let path = match args.get(1) { Some(p) => p, None => { eprintln!("uso: ara2071 explain exemplo/bci.json"); return ExitCode::FAILURE; } };
            let body = match std::fs::read_to_string(path) { Ok(b) => b, Err(e) => { eprintln!("{}", e); return ExitCode::FAILURE; } };
            let e = Entrada {
                modality: get_string(&body, "modality").unwrap_or_else(|| "eeg".into()),
                channels: get_f64(&body, "channels").unwrap_or(32.0),
                sampling_hz: get_f64(&body, "sampling_hz").unwrap_or(256.0),
                latency_ms: get_f64(&body, "latency_ms").unwrap_or(120.0),
                lang: get_string(&body, "lang").unwrap_or(lang),
            };
            let r = explain(&e);
            println!("score {:.1}", r.score);
            print_result(&r);
            ExitCode::SUCCESS
        }
        "grafico" => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(path, grafico_svg()) {
                Ok(()) => { println!("grafico em {}", path); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
            }
        }
        "serve" => match ara2071::web::serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("comandos: demo | explain <json> | grafico [path] | serve | --version"); ExitCode::FAILURE }
    }
}
