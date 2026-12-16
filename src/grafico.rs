//! grafico.svg determinístico: as três ondas da demo em telas de osciloscópio.

use crate::nucleo::{demo_receitas, estatisticas, pontos_onda, sintetizar};

pub fn grafico_svg() -> String {
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"920\" height=\"560\" viewBox=\"0 0 920 560\">\n\
         <rect width=\"920\" height=\"560\" fill=\"#14181c\"/>\n\
         <text x=\"40\" y=\"48\" font-family=\"monospace\" font-size=\"24\" fill=\"#9fe8b1\">ARA 865 · Sound Design</text>\n\
         <text x=\"40\" y=\"74\" font-family=\"monospace\" font-size=\"14\" fill=\"#7d8a94\">ondas reais da demo determinística (2026-12-16) · 22050 Hz mono</text>\n",
    );
    for (i, r) in demo_receitas().iter().enumerate() {
        let amostras = sintetizar(&r.params).expect("receita válida");
        let e = estatisticas(&amostras);
        let y0 = 100 + i * 148;
        let (x0, larg, alt) = (40.0f64, 840.0f64, 92.0f64);
        let meio = y0 as f64 + 34.0 + alt / 2.0;
        s.push_str(&format!(
            "<rect x=\"{x0}\" y=\"{y0}\" width=\"{larg}\" height=\"132\" rx=\"10\" fill=\"#0b2e1a\" stroke=\"#2c5f3f\"/>\n"
        ));
        for g in 1..10 {
            let gx = x0 + larg * g as f64 / 10.0;
            s.push_str(&format!(
                "<line x1=\"{gx:.1}\" y1=\"{}\" x2=\"{gx:.1}\" y2=\"{}\" stroke=\"#17452a\"/>\n",
                y0 + 30, y0 + 126
            ));
        }
        s.push_str(&format!(
            "<line x1=\"{x0}\" y1=\"{meio:.1}\" x2=\"{}\" y2=\"{meio:.1}\" stroke=\"#2c7a4b\" stroke-dasharray=\"4 4\"/>\n",
            x0 + larg
        ));
        let pontos: Vec<String> = pontos_onda(&amostras, 240)
            .iter()
            .enumerate()
            .map(|(j, v)| {
                let x = x0 + 8.0 + (larg - 16.0) * j as f64 / 239.0;
                let y = meio - v * (alt / 2.0 - 4.0);
                format!("{x:.1},{y:.1}")
            })
            .collect();
        s.push_str(&format!(
            "<polyline fill=\"none\" stroke=\"#7dff9a\" stroke-width=\"2\" points=\"{}\"/>\n",
            pontos.join(" ")
        ));
        s.push_str(&format!(
            "<text x=\"56\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#c9f5d4\">{} · {} · {} ms · {:.0} Hz</text>\n\
             <text x=\"864\" y=\"{}\" text-anchor=\"end\" font-family=\"monospace\" font-size=\"13\" fill=\"#7d8a94\">pico {:.3} · RMS {:.1} dB</text>\n",
            y0 + 22, r.nome, r.params.tipo.nome(), r.params.duracao_ms, r.params.frequencia,
            y0 + 22, e.pico, e.rms_db
        ));
    }
    s.push_str("</svg>\n");
    s
}
