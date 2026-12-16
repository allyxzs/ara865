//! Núcleo de síntese: receitas, osciladores, ruído com semente, WAV e JSON.

use std::f64::consts::PI;

pub const TAXA: u32 = 22_050;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Whoosh,
    Clique,
    Impacto,
    Bip,
    Varredura,
}

impl Tipo {
    pub fn de_texto(s: &str) -> Result<Tipo, String> {
        match s.trim().to_lowercase().as_str() {
            "whoosh" => Ok(Tipo::Whoosh),
            "clique" => Ok(Tipo::Clique),
            "impacto" => Ok(Tipo::Impacto),
            "bip" => Ok(Tipo::Bip),
            "varredura" => Ok(Tipo::Varredura),
            outro => Err(format!(
                "tipo desconhecido: '{outro}' (use whoosh, clique, impacto, bip ou varredura)"
            )),
        }
    }
    pub fn nome(&self) -> &'static str {
        match self {
            Tipo::Whoosh => "whoosh",
            Tipo::Clique => "clique",
            Tipo::Impacto => "impacto",
            Tipo::Bip => "bip",
            Tipo::Varredura => "varredura",
        }
    }
    pub fn descricao(&self) -> &'static str {
        match self {
            Tipo::Whoosh => "ruído filtrado que abre e fecha, como ar passando",
            Tipo::Clique => "transiente curto e seco de botão, trava ou gatilho",
            Tipo::Impacto => "baque grave com queda de altura e poeira de ruído",
            Tipo::Bip => "tom de interface com harmônico, limpo e presente",
            Tipo::Varredura => "chirp que sobe de altura, sinal de energia ligando",
        }
    }
    pub fn todos() -> [Tipo; 5] {
        [Tipo::Whoosh, Tipo::Clique, Tipo::Impacto, Tipo::Bip, Tipo::Varredura]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Parametros {
    pub tipo: Tipo,
    pub duracao_ms: u32,
    pub frequencia: f64,
    pub intensidade: f64,
    pub semente: u64,
}

impl Parametros {
    pub fn validar(&self) -> Result<(), String> {
        if !(20..=5000).contains(&self.duracao_ms) {
            return Err("duracao_ms deve ficar entre 20 e 5000".into());
        }
        if !(20.0..=8000.0).contains(&self.frequencia) {
            return Err("frequencia deve ficar entre 20 e 8000 Hz".into());
        }
        if !(0.05..=1.0).contains(&self.intensidade) {
            return Err("intensidade deve ficar entre 0.05 e 1.0".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Receita {
    pub nome: &'static str,
    pub uso: &'static str,
    pub params: Parametros,
}

/// Biblioteca de receitas prontas para cena, jogo e produto.
pub fn receitas() -> Vec<Receita> {
    let r = |nome, uso, tipo, duracao_ms, frequencia, intensidade, semente| Receita {
        nome,
        uso,
        params: Parametros { tipo, duracao_ms, frequencia, intensidade, semente },
    };
    vec![
        r("Passagem de cena", "transição de tela ou câmera", Tipo::Whoosh, 650, 900.0, 0.8, 865),
        r("Botão do menu", "clique de interface de jogo", Tipo::Clique, 90, 2400.0, 0.7, 42),
        r("Porta de cofre", "impacto grave de objeto pesado", Tipo::Impacto, 700, 110.0, 1.0, 7),
        r("Confirmação", "bip de produto confirmando ação", Tipo::Bip, 220, 1320.0, 0.6, 13),
        r("Energia ligando", "varredura de aparelho ou portal", Tipo::Varredura, 800, 320.0, 0.75, 99),
        r("Espada no ar", "whoosh curto e agudo de golpe", Tipo::Whoosh, 280, 2600.0, 0.85, 2026),
    ]
}

/// Gerador pseudoaleatório determinístico (xorshift64*).
struct Ruido(u64);
impl Ruido {
    fn proximo(&mut self) -> f64 {
        let mut x = if self.0 == 0 { 0x9E37_79B9_7F4A_7C15 } else { self.0 };
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (v >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

fn envelope(t: f64, ataque: f64, queda: f64) -> f64 {
    // t em 0..1; ataque e queda são frações da duração.
    let a = if ataque > 0.0 { (t / ataque).min(1.0) } else { 1.0 };
    let d = if t > 1.0 - queda { ((1.0 - t) / queda).max(0.0) } else { 1.0 };
    // suaviza as pontas (curva senoidal) para não estalar
    let suave = |x: f64| (x * PI / 2.0).sin();
    suave(a) * suave(d)
}

/// Sintetiza as amostras mono em -1..1. Mesma semente, mesmo som.
pub fn sintetizar(p: &Parametros) -> Result<Vec<f32>, String> {
    p.validar()?;
    let n = (TAXA as u64 * p.duracao_ms as u64 / 1000) as usize;
    let mut ruido = Ruido(p.semente ^ 0x8650_8650_8650_8650);
    let mut amostras = Vec::with_capacity(n);
    let mut fase = 0.0f64;
    let mut filtrado = 0.0f64;
    for i in 0..n {
        let t = i as f64 / n.max(1) as f64;
        let seg = i as f64 / TAXA as f64;
        let valor = match p.tipo {
            Tipo::Whoosh => {
                // passa-baixas de um polo cuja abertura segue um sino:
                // o "ar" abre no meio e fecha nas pontas.
                let abertura = (t * PI).sin().powi(2);
                let corte = 120.0 + abertura * p.frequencia * 2.2;
                let alfa = 1.0 - (-2.0 * PI * corte / TAXA as f64).exp();
                filtrado += alfa * (ruido.proximo() - filtrado);
                filtrado * 2.4 * envelope(t, 0.25, 0.35)
            }
            Tipo::Clique => {
                let decai = (-seg * 90.0).exp();
                fase += 2.0 * PI * p.frequencia / TAXA as f64;
                (ruido.proximo() * 0.7 + fase.sin() * 0.6) * decai * envelope(t, 0.01, 0.2)
            }
            Tipo::Impacto => {
                // altura despenca de frequencia para frequencia/4
                let f = p.frequencia * (0.25 + 0.75 * (-seg * 14.0).exp());
                fase += 2.0 * PI * f / TAXA as f64;
                let corpo = fase.sin() + 0.35 * (2.0 * fase).sin();
                let poeira = ruido.proximo() * 0.35 * (-seg * 30.0).exp();
                (corpo * 0.8 + poeira) * envelope(t, 0.005, 0.55)
            }
            Tipo::Bip => {
                fase += 2.0 * PI * p.frequencia / TAXA as f64;
                (fase.sin() + 0.25 * (2.0 * fase).sin()) * 0.8 * envelope(t, 0.04, 0.25)
            }
            Tipo::Varredura => {
                let f = (p.frequencia * (1.0 + 3.0 * t * t)).min(12_000.0);
                fase += 2.0 * PI * f / TAXA as f64;
                (fase.sin() + 0.2 * (3.0 * fase).sin()) * 0.8 * envelope(t, 0.08, 0.2)
            }
        };
        amostras.push(valor);
    }
    // normaliza o pico para a intensidade pedida (teto 0.95, sem clipar)
    let pico = amostras.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-9);
    let ganho = p.intensidade * 0.95 / pico;
    Ok(amostras.iter().map(|v| (v * ganho) as f32).collect())
}

#[derive(Debug, Clone)]
pub struct Estatisticas {
    pub amostras: usize,
    pub duracao_s: f64,
    pub pico: f64,
    pub rms_db: f64,
    pub cruzamentos_zero: usize,
}

pub fn estatisticas(amostras: &[f32]) -> Estatisticas {
    let pico = amostras.iter().fold(0.0f64, |m, v| m.max((*v as f64).abs()));
    let energia: f64 = amostras.iter().map(|v| (*v as f64).powi(2)).sum();
    let rms = if amostras.is_empty() { 0.0 } else { (energia / amostras.len() as f64).sqrt() };
    let cruzamentos = amostras
        .windows(2)
        .filter(|w| (w[0] >= 0.0) != (w[1] >= 0.0))
        .count();
    Estatisticas {
        amostras: amostras.len(),
        duracao_s: amostras.len() as f64 / TAXA as f64,
        pico,
        rms_db: if rms > 0.0 { 20.0 * rms.log10() } else { -120.0 },
        cruzamentos_zero: cruzamentos,
    }
}

/// WAV PCM 16 bits mono, cabeçalho RIFF clássico de 44 bytes.
pub fn wav_bytes(amostras: &[f32]) -> Vec<u8> {
    let dados = (amostras.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + dados as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + dados).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&TAXA.to_le_bytes());
    b.extend_from_slice(&(TAXA * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&dados.to_le_bytes());
    for v in amostras {
        let s = (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        b.extend_from_slice(&s.to_le_bytes());
    }
    b
}

/// Reduz a onda a `n` pontos (pico com sinal de cada bloco) p/ desenho.
pub fn pontos_onda(amostras: &[f32], n: usize) -> Vec<f64> {
    if amostras.is_empty() || n == 0 {
        return vec![0.0; n];
    }
    (0..n)
        .map(|i| {
            let ini = i * amostras.len() / n;
            let fim = ((i + 1) * amostras.len() / n).max(ini + 1).min(amostras.len());
            amostras[ini..fim]
                .iter()
                .fold(0.0f64, |m, v| if (*v as f64).abs() > m.abs() { *v as f64 } else { m })
        })
        .collect()
}

pub fn escapar_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn params_json(p: &Parametros) -> String {
    format!(
        "{{\"tipo\":\"{}\",\"duracao_ms\":{},\"frequencia\":{:.1},\"intensidade\":{:.2},\"semente\":{}}}",
        p.tipo.nome(), p.duracao_ms, p.frequencia, p.intensidade, p.semente
    )
}

pub fn resultado_json(p: &Parametros, com_amostras: bool) -> Result<String, String> {
    let amostras = sintetizar(p)?;
    let e = estatisticas(&amostras);
    let pontos: Vec<String> = pontos_onda(&amostras, 160).iter().map(|v| format!("{v:.4}")).collect();
    let mut json = format!(
        "{{\"ok\":true,\"agente\":\"ara865\",\"taxa\":{TAXA},\"parametros\":{},\
         \"estatisticas\":{{\"amostras\":{},\"duracao_s\":{:.3},\"pico\":{:.4},\"rms_db\":{:.2},\"cruzamentos_zero\":{}}},\
         \"pontos\":[{}]",
        params_json(p), e.amostras, e.duracao_s, e.pico, e.rms_db, e.cruzamentos_zero,
        pontos.join(",")
    );
    if com_amostras {
        let vals: Vec<String> = amostras.iter().map(|v| format!("{v:.4}")).collect();
        json.push_str(&format!(",\"amostras\":[{}]", vals.join(",")));
    }
    json.push('}');
    Ok(json)
}

pub fn receitas_json() -> String {
    let itens: Vec<String> = receitas()
        .iter()
        .map(|r| {
            format!(
                "{{\"nome\":\"{}\",\"uso\":\"{}\",\"descricao\":\"{}\",\"parametros\":{}}}",
                escapar_json(r.nome), escapar_json(r.uso),
                escapar_json(r.params.tipo.descricao()), params_json(&r.params)
            )
        })
        .collect();
    format!("{{\"ok\":true,\"agente\":\"ara865\",\"receitas\":[{}]}}", itens.join(","))
}

/// Demo fixa (data de referência 2026-12-16): três receitas medidas.
pub fn demo_receitas() -> Vec<Receita> {
    receitas().into_iter().take(3).collect()
}

pub fn demo_texto() -> String {
    let mut s = String::from(
        "ARA 865 Sound Design — demo determinística (referência 2026-12-16)\n\
         Laboratório de sons: três receitas sintetizadas na hora, sem arquivos.\n",
    );
    for r in demo_receitas() {
        let amostras = sintetizar(&r.params).expect("receita válida");
        let e = estatisticas(&amostras);
        s.push_str(&format!(
            "- {} [{}] {} ms · {:.0} Hz · pico {:.3} · RMS {:.1} dB · {} amostras · WAV {} bytes\n",
            r.nome, r.params.tipo.nome(), r.params.duracao_ms, r.params.frequencia,
            e.pico, e.rms_db, e.amostras, wav_bytes(&amostras).len()
        ));
    }
    s.push_str("Mesma semente, mesmo som. Experimente: ara865 sintetizar --tipo impacto --saida baque.wav\n");
    s
}

pub fn demo_json() -> String {
    let itens: Vec<String> = demo_receitas()
        .iter()
        .map(|r| {
            let amostras = sintetizar(&r.params).expect("receita válida");
            let e = estatisticas(&amostras);
            let pontos: Vec<String> =
                pontos_onda(&amostras, 120).iter().map(|v| format!("{v:.4}")).collect();
            format!(
                "{{\"nome\":\"{}\",\"uso\":\"{}\",\"parametros\":{},\"pico\":{:.4},\"rms_db\":{:.2},\"pontos\":[{}]}}",
                escapar_json(r.nome), escapar_json(r.uso), params_json(&r.params),
                e.pico, e.rms_db, pontos.join(",")
            )
        })
        .collect();
    format!(
        "{{\"ok\":true,\"agente\":\"ara865\",\"referencia\":\"2026-12-16\",\"taxa\":{TAXA},\"receitas\":[{}]}}",
        itens.join(",")
    )
}

/// Lê um campo numérico simples de um JSON plano (sem crate de JSON).
pub fn campo_numero(json: &str, campo: &str) -> Option<f64> {
    let chave = format!("\"{campo}\"");
    let pos = json.find(&chave)? + chave.len();
    let resto = json[pos..].trim_start_matches([':', ' ', '\t', '\n', '\r']);
    let fim = resto.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '.' | 'e' | 'E' | '+')))?;
    resto[..fim].parse().ok()
}

pub fn campo_texto(json: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{campo}\"");
    let pos = json.find(&chave)? + chave.len();
    let resto = json[pos..].trim_start_matches([':', ' ', '\t', '\n', '\r']);
    let resto = resto.strip_prefix('"')?;
    let fim = resto.find('"')?;
    Some(resto[..fim].to_string())
}

/// Parâmetros a partir do JSON do POST (campos ausentes usam o padrão).
pub fn parametros_de_json(json: &str) -> Result<Parametros, String> {
    let tipo = match campo_texto(json, "tipo") {
        Some(t) => Tipo::de_texto(&t)?,
        None => Tipo::Whoosh,
    };
    let p = Parametros {
        tipo,
        duracao_ms: campo_numero(json, "duracao_ms").unwrap_or(650.0) as u32,
        frequencia: campo_numero(json, "frequencia").unwrap_or(900.0),
        intensidade: campo_numero(json, "intensidade").unwrap_or(0.8),
        semente: campo_numero(json, "semente").unwrap_or(865.0) as u64,
    };
    p.validar()?;
    Ok(p)
}
