//! CLI do ARA 865 Sound Design.

use std::process::ExitCode;

use ara865::grafico::grafico_svg;
use ara865::nucleo::{
    demo_json, demo_texto, estatisticas, parametros_de_json, receitas, resultado_json,
    sintetizar, wav_bytes, Parametros, Tipo,
};
use ara865::{web, NOME, PORTA, VERSAO};

fn ajuda() {
    println!(
        "ARA 865 {NOME} {VERSAO} — laboratório local de efeitos sonoros\n\n\
         Uso:\n  ara865 demo [--json]                  demo determinística das receitas\n  \
         ara865 receitas                       biblioteca de receitas prontas\n  \
         ara865 sintetizar [opções] --saida som.wav\n  \
         ara865 grafico [caminho.svg]          gráfico das ondas da demo\n  \
         ara865 serve                          bancada em http://127.0.0.1:{PORTA}\n  \
         ara865 --version\n\n\
         Opções de sintetizar:\n  --tipo whoosh|clique|impacto|bip|varredura (padrão whoosh)\n  \
         --duracao-ms N   20..5000 (padrão 650)\n  --frequencia HZ  20..8000 (padrão 900)\n  \
         --intensidade X  0.05..1.0 (padrão 0.8)\n  --semente N      mesma semente, mesmo som (padrão 865)\n  \
         --json receita.json   lê os parâmetros de um arquivo JSON"
    );
}

fn valor<'a>(args: &'a [String], nome: &str) -> Option<&'a str> {
    args.windows(2).find(|w| w[0] == nome).map(|w| w[1].as_str())
}

fn sintetizar_cli(args: &[String]) -> Result<(), String> {
    let mut p = Parametros {
        tipo: Tipo::Whoosh,
        duracao_ms: 650,
        frequencia: 900.0,
        intensidade: 0.8,
        semente: 865,
    };
    if let Some(caminho) = valor(args, "--json") {
        let texto = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não li {caminho}: {e}"))?;
        p = parametros_de_json(&texto)?;
    }
    if let Some(t) = valor(args, "--tipo") {
        p.tipo = Tipo::de_texto(t)?;
    }
    if let Some(v) = valor(args, "--duracao-ms") {
        p.duracao_ms = v.parse().map_err(|_| format!("--duracao-ms inválido: {v}"))?;
    }
    if let Some(v) = valor(args, "--frequencia") {
        p.frequencia = v.parse().map_err(|_| format!("--frequencia inválida: {v}"))?;
    }
    if let Some(v) = valor(args, "--intensidade") {
        p.intensidade = v.parse().map_err(|_| format!("--intensidade inválida: {v}"))?;
    }
    if let Some(v) = valor(args, "--semente") {
        p.semente = v.parse().map_err(|_| format!("--semente inválida: {v}"))?;
    }
    let saida = valor(args, "--saida").ok_or("informe --saida arquivo.wav")?;
    let amostras = sintetizar(&p)?;
    let bytes = wav_bytes(&amostras);
    std::fs::write(saida, &bytes).map_err(|e| format!("não gravei {saida}: {e}"))?;
    let e = estatisticas(&amostras);
    println!(
        "{} · {} ms · {:.0} Hz · semente {} → {saida} ({} bytes WAV, pico {:.3}, RMS {:.1} dB)",
        p.tipo.nome(), p.duracao_ms, p.frequencia, p.semente, bytes.len(), e.pico, e.rms_db
    );
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let resultado: Result<(), String> = match comando {
        "demo" => {
            if args.iter().any(|a| a == "--json") {
                println!("{}", demo_json());
            } else {
                print!("{}", demo_texto());
            }
            Ok(())
        }
        "receitas" => {
            for r in receitas() {
                println!(
                    "- {} [{}] {} — {} ms · {:.0} Hz · semente {}",
                    r.nome, r.params.tipo.nome(), r.uso,
                    r.params.duracao_ms, r.params.frequencia, r.params.semente
                );
            }
            Ok(())
        }
        "sintetizar" => sintetizar_cli(&args[1..]),
        "resultado" => {
            // saída JSON de uma síntese (útil para scripts)
            let p = Parametros { tipo: Tipo::Whoosh, duracao_ms: 650, frequencia: 900.0, intensidade: 0.8, semente: 865 };
            match resultado_json(&p, false) {
                Ok(j) => { println!("{j}"); Ok(()) }
                Err(e) => Err(e),
            }
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(caminho, grafico_svg())
                .map_err(|e| format!("não gravei {caminho}: {e}"))
                .map(|_| println!("gráfico gravado em {caminho}"))
        }
        "serve" => web::servir().map_err(|e| format!("servidor: {e}")),
        "--version" | "-V" | "versao" => {
            println!("ara865 {VERSAO}");
            Ok(())
        }
        "--help" | "-h" | "ajuda" => { ajuda(); Ok(()) }
        outro => Err(format!("comando desconhecido: '{outro}' (tente --help)")),
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
