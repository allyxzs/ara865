//! Servidor local em 127.0.0.1:8650 — bancada com osciloscópio e cabos.
//! Só std: TcpListener, uma requisição por conexão, sem log de acesso.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::nucleo::{demo_json, escapar_json, parametros_de_json, receitas_json, resultado_json};
use crate::{PORTA, VERSAO};

pub fn servir() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 865 Sound Design em http://127.0.0.1:{PORTA} (Ctrl+C para parar)");
    atender(listener);
    Ok(())
}

pub fn atender(listener: TcpListener) {
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo {
            let _ = tratar(&mut s);
        }
    }
}

fn responder(s: &mut TcpStream, status: &str, tipo: &str, corpo: &str) -> std::io::Result<()> {
    write!(
        s,
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

fn tratar(s: &mut TcpStream) -> std::io::Result<()> {
    let mut buf = [0u8; 8192];
    let mut lido = Vec::new();
    loop {
        let n = s.read(&mut buf)?;
        if n == 0 {
            break;
        }
        lido.extend_from_slice(&buf[..n]);
        let texto = String::from_utf8_lossy(&lido);
        if let Some(pos) = texto.find("\r\n\r\n") {
            let cab = texto[..pos].to_lowercase();
            let tamanho: usize = cab
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
            if lido.len() >= pos + 4 + tamanho {
                break;
            }
        }
        if lido.len() > 512 * 1024 {
            break;
        }
    }
    let texto = String::from_utf8_lossy(&lido).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let linha = cabecalho.lines().next().unwrap_or("");
    let mut it = linha.split_whitespace();
    let metodo = it.next().unwrap_or("");
    let rota = it.next().unwrap_or("/").split('?').next().unwrap_or("/");

    match (metodo, rota) {
        ("GET", "/") => responder(s, "200 OK", "text/html", PAGINA),
        ("GET", "/api/health") => responder(
            s, "200 OK", "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara865\",\"porta\":{PORTA},\"versao\":\"{VERSAO}\"}}"),
        ),
        ("GET", "/api/demo") => responder(s, "200 OK", "application/json", &demo_json()),
        ("GET", "/api/receitas") => responder(s, "200 OK", "application/json", &receitas_json()),
        ("POST", "/api/sintetizar") => match parametros_de_json(corpo)
            .and_then(|p| resultado_json(&p, true))
        {
            Ok(json) => responder(s, "200 OK", "application/json", &json),
            Err(e) => responder(
                s, "400 Bad Request", "application/json",
                &format!("{{\"ok\":false,\"erro\":\"{}\"}}", escapar_json(&e)),
            ),
        },
        _ => responder(
            s, "404 Not Found", "application/json",
            "{\"ok\":false,\"erro\":\"rota não encontrada\"}",
        ),
    }
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 865 · Sound Design — laboratório de sons</title>
<style>
  *{box-sizing:border-box} body{margin:0;background:#101316;color:#d8dee2;
    font-family:ui-monospace,Menlo,Consolas,monospace;padding:22px}
  .bancada{max-width:1020px;margin:0 auto;background:#1b2127;border:3px solid #0a0c0e;
    border-radius:14px;padding:20px 24px 26px;box-shadow:inset 0 1px 0 #39434d}
  header{display:flex;justify-content:space-between;align-items:baseline;gap:12px;flex-wrap:wrap}
  h1{font-size:24px;margin:0;letter-spacing:1px} h1 b{color:#7dff9a}
  .placa{font-size:12px;color:#8fa0ac;border:1px solid #39434d;border-radius:4px;padding:3px 8px}
  p.sub{color:#9fb0bc;margin:6px 0 16px;font-size:14px}
  .scope{background:#07150d;border:6px solid #2a3138;border-radius:46px/26px;
    padding:14px 22px;box-shadow:inset 0 0 42px #0d3d20}
  canvas{width:100%;height:230px;display:block}
  .leitura{display:flex;gap:18px;flex-wrap:wrap;font-size:13px;color:#9fe8b1;margin:10px 2px 0}
  .cabos{display:block;width:100%;height:64px;margin:2px 0 0}
  .modulos{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:14px}
  .modulo{background:#232b33;border:1px solid #39434d;border-radius:8px;padding:14px}
  .modulo h2{font-size:12px;letter-spacing:2px;color:#8fa0ac;margin:0 0 12px;text-transform:uppercase}
  label{display:block;font-size:12px;color:#9fb0bc;margin:10px 0 4px}
  select,input[type=number]{width:100%;background:#10151a;color:#d8dee2;border:1px solid #39434d;
    border-radius:5px;padding:8px;font:inherit}
  input[type=range]{width:100%;accent-color:#ffb454}
  .valor{color:#ffb454}
  .receitas{display:flex;flex-wrap:wrap;gap:8px}
  button{font:inherit;cursor:pointer;border-radius:6px;border:1px solid #39434d;
    background:#2c353f;color:#d8dee2;padding:8px 12px}
  button:hover{border-color:#7dff9a}
  .disparar{background:#14532d;border-color:#2c7a4b;color:#d9ffe2;font-size:16px;
    padding:13px 18px;width:100%;margin-top:14px}
  .disparar:active{transform:translateY(1px)}
  .erro{color:#ff9a8a;min-height:18px;font-size:13px}
  footer{color:#71828f;font-size:12px;margin-top:16px}
</style></head><body>
<div class="bancada">
  <header><h1>ARA 865 · <b>SOUND DESIGN</b></h1>
    <span class="placa">LABORATÓRIO DE SONS · 127.0.0.1:8650 · sem nuvem</span></header>
  <p class="sub">Sons de cena, jogo e produto sintetizados na bancada: whoosh, clique,
  impacto, bip e varredura — ajuste os botões, dispare e ouça no osciloscópio.</p>

  <div class="scope"><canvas id="tela" width="920" height="230"></canvas></div>
  <div class="leitura" id="leitura"><span>aguardando disparo…</span></div>

  <svg class="cabos" viewBox="0 0 960 64" preserveAspectRatio="none" aria-hidden="true">
    <path d="M120 2 C 120 58, 330 6, 330 62" fill="none" stroke="#e04f3f" stroke-width="5"/>
    <path d="M470 2 C 470 58, 640 6, 640 62" fill="none" stroke="#ffb454" stroke-width="5"/>
    <path d="M800 2 C 800 58, 900 6, 900 62" fill="none" stroke="#3f8fe0" stroke-width="5"/>
    <circle cx="120" cy="4" r="7" fill="#0a0c0e"/><circle cx="470" cy="4" r="7" fill="#0a0c0e"/>
    <circle cx="800" cy="4" r="7" fill="#0a0c0e"/>
  </svg>

  <div class="modulos">
    <section class="modulo"><h2>Gerador</h2>
      <label for="tipo">Tipo de efeito</label>
      <select id="tipo">
        <option value="whoosh">whoosh — ar passando</option>
        <option value="clique">clique — botão seco</option>
        <option value="impacto">impacto — baque grave</option>
        <option value="bip">bip — confirmação</option>
        <option value="varredura">varredura — energia ligando</option>
      </select>
      <label for="semente">Semente (mesma semente, mesmo som)</label>
      <input type="number" id="semente" value="865" min="0">
    </section>
    <section class="modulo"><h2>Botões</h2>
      <label>Duração <span class="valor" id="v-dur">650 ms</span></label>
      <input type="range" id="duracao" min="20" max="3000" step="10" value="650">
      <label>Frequência <span class="valor" id="v-freq">900 Hz</span></label>
      <input type="range" id="frequencia" min="40" max="6000" step="10" value="900">
      <label>Intensidade <span class="valor" id="v-int">0.80</span></label>
      <input type="range" id="intensidade" min="0.05" max="1" step="0.01" value="0.8">
    </section>
    <section class="modulo"><h2>Receitas da prateleira</h2>
      <div class="receitas" id="receitas"></div>
      <button class="disparar" id="disparar">▶ sintetizar e ouvir</button>
      <p class="erro" id="erro"></p>
    </section>
  </div>
  <footer>Exporte WAV pela CLI: <code>ara865 sintetizar --tipo impacto --saida baque.wav</code> ·
  API: GET /api/health · GET /api/demo · GET /api/receitas · POST /api/sintetizar</footer>
</div>
<script>
const $ = id => document.getElementById(id);
const tela = $("tela"), ctx = tela.getContext("2d");
function grade(){
  ctx.fillStyle = "#07150d"; ctx.fillRect(0,0,920,230);
  ctx.strokeStyle = "#14402a"; ctx.lineWidth = 1;
  for(let x=0;x<=920;x+=46){ctx.beginPath();ctx.moveTo(x,0);ctx.lineTo(x,230);ctx.stroke();}
  for(let y=0;y<=230;y+=46){ctx.beginPath();ctx.moveTo(0,y);ctx.lineTo(920,y);ctx.stroke();}
  ctx.strokeStyle = "#2c7a4b"; ctx.setLineDash([5,5]);
  ctx.beginPath();ctx.moveTo(0,115);ctx.lineTo(920,115);ctx.stroke();ctx.setLineDash([]);
}
function desenhar(pontos, progresso){
  grade();
  ctx.strokeStyle = "#7dff9a"; ctx.lineWidth = 2.4;
  ctx.shadowColor = "#39d353"; ctx.shadowBlur = 7;
  ctx.beginPath();
  const ate = Math.max(2, Math.floor(pontos.length * progresso));
  for(let i=0;i<ate;i++){
    const x = i/(pontos.length-1)*920, y = 115 - pontos[i]*104;
    i ? ctx.lineTo(x,y) : ctx.moveTo(x,y);
  }
  ctx.stroke(); ctx.shadowBlur = 0;
}
grade();
const rotulos = [["duracao","v-dur",v=>v+" ms"],["frequencia","v-freq",v=>v+" Hz"],
                 ["intensidade","v-int",v=>(+v).toFixed(2)]];
for(const [id,vid,f] of rotulos)
  $(id).addEventListener("input", e => $(vid).textContent = f(e.target.value));
let audio = null;
async function disparar(){
  $("erro").textContent = "";
  const corpo = {tipo:$("tipo").value, duracao_ms:+$("duracao").value,
    frequencia:+$("frequencia").value, intensidade:+$("intensidade").value,
    semente:+$("semente").value};
  const r = await fetch("/api/sintetizar", {method:"POST",
    headers:{"content-type":"application/json"}, body:JSON.stringify(corpo)});
  const d = await r.json();
  if(!d.ok){ $("erro").textContent = d.erro; return; }
  const e = d.estatisticas;
  $("leitura").innerHTML =
    `<span>tipo <b>${d.parametros.tipo}</b></span><span>${e.duracao_s.toFixed(2)} s</span>` +
    `<span>pico ${e.pico.toFixed(3)}</span><span>RMS ${e.rms_db.toFixed(1)} dB</span>` +
    `<span>${e.amostras} amostras @ ${d.taxa} Hz</span>`;
  audio = audio || new (window.AudioContext || window.webkitAudioContext)();
  const buf = audio.createBuffer(1, d.amostras.length, d.taxa);
  buf.copyToChannel(Float32Array.from(d.amostras), 0);
  const fonte = audio.createBufferSource(); fonte.buffer = buf;
  fonte.connect(audio.destination); fonte.start();
  const inicio = performance.now(), dur = e.duracao_s * 1000;
  (function passo(agora){
    const p = Math.min(1, (agora-inicio)/dur);
    desenhar(d.pontos, p);
    if(p < 1) requestAnimationFrame(passo);
  })(inicio);
}
$("disparar").addEventListener("click", disparar);
fetch("/api/receitas").then(r=>r.json()).then(d=>{
  for(const rec of d.receitas){
    const b = document.createElement("button");
    b.textContent = rec.nome; b.title = rec.uso;
    b.addEventListener("click", ()=>{
      const p = rec.parametros;
      $("tipo").value = p.tipo; $("duracao").value = p.duracao_ms;
      $("frequencia").value = p.frequencia; $("intensidade").value = p.intensidade;
      $("semente").value = p.semente;
      for(const [id] of rotulos) $(id).dispatchEvent(new Event("input"));
      disparar();
    });
    $("receitas").appendChild(b);
  }
});
fetch("/api/demo").then(r=>r.json()).then(d=>desenhar(d.receitas[0].pontos, 1));
</script></body></html>
"##;
