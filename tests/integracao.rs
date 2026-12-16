use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara865::grafico::grafico_svg;
use ara865::nucleo::{
    demo_json, demo_texto, estatisticas, parametros_de_json, pontos_onda, receitas,
    receitas_json, resultado_json, sintetizar, wav_bytes, Parametros, Tipo, TAXA,
};
use ara865::web::atender;

fn params(tipo: Tipo) -> Parametros {
    Parametros { tipo, duracao_ms: 500, frequencia: 800.0, intensidade: 0.8, semente: 42 }
}

#[test]
fn biblioteca_tem_seis_receitas_validas() {
    let r = receitas();
    assert_eq!(r.len(), 6);
    for receita in &r {
        assert!(receita.params.validar().is_ok(), "{}", receita.nome);
        assert!(!receita.uso.is_empty());
    }
}

#[test]
fn todos_os_tipos_sintetizam_no_tamanho_certo() {
    for tipo in Tipo::todos() {
        let amostras = sintetizar(&params(tipo)).unwrap();
        assert_eq!(amostras.len(), (TAXA / 2) as usize, "{}", tipo.nome());
    }
}

#[test]
fn mesma_semente_mesmo_som_outra_semente_outro_ruido() {
    let a = sintetizar(&params(Tipo::Whoosh)).unwrap();
    let b = sintetizar(&params(Tipo::Whoosh)).unwrap();
    assert_eq!(a, b);
    let mut p = params(Tipo::Whoosh);
    p.semente = 43;
    assert_ne!(a, sintetizar(&p).unwrap());
}

#[test]
fn pico_respeita_intensidade_sem_clipar() {
    for tipo in Tipo::todos() {
        let e = estatisticas(&sintetizar(&params(tipo)).unwrap());
        assert!((e.pico - 0.8 * 0.95).abs() < 0.01, "{} pico {}", tipo.nome(), e.pico);
        assert!(e.rms_db < 0.0 && e.rms_db > -60.0);
    }
}

#[test]
fn clique_e_mais_curto_e_seco_que_whoosh() {
    let clique = receitas().into_iter().find(|r| r.nome == "Botão do menu").unwrap();
    let whoosh = receitas().into_iter().find(|r| r.nome == "Passagem de cena").unwrap();
    assert!(clique.params.duracao_ms < whoosh.params.duracao_ms);
    let e = estatisticas(&sintetizar(&clique.params).unwrap());
    assert!(e.duracao_s < 0.1);
}

#[test]
fn wav_tem_cabecalho_riff_e_tamanho_exato() {
    let amostras = sintetizar(&params(Tipo::Bip)).unwrap();
    let wav = wav_bytes(&amostras);
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(wav.len(), 44 + amostras.len() * 2);
    let taxa = u32::from_le_bytes(wav[24..28].try_into().unwrap());
    assert_eq!(taxa, TAXA);
}

#[test]
fn validacao_rejeita_fora_da_faixa() {
    let mut p = params(Tipo::Bip);
    p.duracao_ms = 10;
    assert!(sintetizar(&p).is_err());
    p = params(Tipo::Bip);
    p.frequencia = 20_000.0;
    assert!(sintetizar(&p).is_err());
    p = params(Tipo::Bip);
    p.intensidade = 2.0;
    assert!(sintetizar(&p).is_err());
    assert!(Tipo::de_texto("explosao").is_err());
    assert_eq!(Tipo::de_texto(" Impacto ").unwrap(), Tipo::Impacto);
}

#[test]
fn pontos_onda_reduz_e_preserva_pico() {
    let amostras = sintetizar(&params(Tipo::Impacto)).unwrap();
    let pontos = pontos_onda(&amostras, 100);
    assert_eq!(pontos.len(), 100);
    let pico = pontos.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    assert!((pico - 0.76).abs() < 0.01);
    assert_eq!(pontos_onda(&[], 5), vec![0.0; 5]);
}

#[test]
fn demo_e_grafico_sao_deterministicos() {
    assert_eq!(demo_texto(), demo_texto());
    assert_eq!(demo_json(), demo_json());
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(demo_texto().contains("Passagem de cena"));
    assert!(grafico_svg().contains("polyline"));
    assert!(receitas_json().contains("Porta de cofre"));
}

#[test]
fn json_de_parametros_e_resultado() {
    let p = parametros_de_json(
        r#"{"tipo":"impacto","duracao_ms":700,"frequencia":110,"intensidade":1.0,"semente":7}"#,
    )
    .unwrap();
    assert_eq!(p.tipo, Tipo::Impacto);
    assert_eq!(p.duracao_ms, 700);
    let json = resultado_json(&p, false).unwrap();
    assert!(json.contains("\"agente\":\"ara865\""));
    assert!(json.contains("\"pontos\":["));
    assert!(!json.contains("\"amostras\":["));
    assert!(parametros_de_json(r#"{"tipo":"nada"}"#).is_err());
}

fn requisitar(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_responde_health_demo_post_e_pagina() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || atender(listener));

    let health = requisitar(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains("\"agente\":\"ara865\""));
    assert!(health.contains("\"porta\":8650"));

    let demo = requisitar(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("Passagem de cena"));

    let corpo = r#"{"tipo":"clique","duracao_ms":90,"frequencia":2400,"intensidade":0.7,"semente":42}"#;
    let post = requisitar(
        porta,
        &format!(
            "POST /api/sintetizar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("\"amostras\":["));

    let pagina = requisitar(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("osciloscópio") || pagina.contains("SOUND DESIGN"));
    assert!(pagina.contains("cabos"));

    let erro = requisitar(
        porta,
        "POST /api/sintetizar HTTP/1.1\r\nHost: x\r\nContent-Length: 16\r\n\r\n{\"tipo\":\"nada\"} ",
    );
    assert!(erro.contains("400"), "{erro}");

    let nao = requisitar(porta, "GET /nada HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(nao.contains("404"));
}
