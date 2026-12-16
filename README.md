# ARA 865 · Sound Design

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="logo do ARA 865">

**Um laboratório de sons na sua máquina.** Whoosh de transição, clique de
botão, baque de porta de cofre, bip de confirmação e varredura de energia —
sintetizados por parâmetros, com semente determinística, sem baixar amostra
nenhuma e sem mandar nada para a nuvem. Feito para cena, jogo e produto.

<br clear="left">

![bancada com osciloscópio e cabos](assets/print.png)

## O que faz

- **Cinco geradores procedurais** (só biblioteca padrão do Rust, zero crates):
  - `whoosh` — ruído com filtro passa-baixas que abre e fecha, como ar passando;
  - `clique` — transiente seco de botão, trava ou gatilho;
  - `impacto` — baque grave cuja altura despenca, com poeira de ruído;
  - `bip` — tom de interface com harmônico, limpo e presente;
  - `varredura` — chirp que sobe de altura, sinal de energia ligando.
- **Parâmetros de bancada**: duração (20–5000 ms), frequência (20–8000 Hz),
  intensidade (0,05–1,0) e **semente** — mesma semente, exatamente o mesmo som,
  byte a byte. O pico é normalizado para a intensidade pedida, sem clipar.
- **Biblioteca de 6 receitas** prontas (Passagem de cena, Botão do menu,
  Porta de cofre, Confirmação, Energia ligando, Espada no ar), cada uma com
  uso sugerido.
- **Exportação WAV** PCM 16 bits mono a 22050 Hz, pronta para o seu editor.
- **Bancada web** em `127.0.0.1:8650`: osciloscópio de fósforo verde que
  desenha a onda enquanto toca (WebAudio), cabos patch pendurados, botões de
  duração/frequência/intensidade e as receitas na prateleira.
- **Estatísticas de cada som**: duração, pico, RMS em dB e cruzamentos de zero.

## Demo conferida

Saída real de `./bin/ara865 demo` (determinística, referência 2026-12-16):

```text
ARA 865 Sound Design — demo determinística (referência 2026-12-16)
Laboratório de sons: três receitas sintetizadas na hora, sem arquivos.
- Passagem de cena [whoosh] 650 ms · 900 Hz · pico 0.760 · RMS -14.0 dB · 14332 amostras · WAV 28708 bytes
- Botão do menu [clique] 90 ms · 2400 Hz · pico 0.665 · RMS -20.2 dB · 1984 amostras · WAV 4012 bytes
- Porta de cofre [impacto] 700 ms · 110 Hz · pico 0.950 · RMS -7.8 dB · 15435 amostras · WAV 30914 bytes
Mesma semente, mesmo som. Experimente: ara865 sintetizar --tipo impacto --saida baque.wav
```

![gráfico das ondas da demo](assets/grafico.svg)

## Como rodar

Requer Rust (cargo) — nenhuma crate externa é baixada.

```sh
./bin/ara865 demo                                   # demo determinística
./bin/ara865 receitas                               # biblioteca de receitas
./bin/ara865 sintetizar --tipo whoosh --duracao-ms 400 --frequencia 1800 --saida golpe.wav
./bin/ara865 sintetizar --json exemplo/receita-demo.json --saida baque.wav
./bin/ara865 grafico assets/grafico.svg             # regenera o gráfico
./bin/ara865 serve                                  # bancada em http://127.0.0.1:8650
./bin/ara865 --version
```

Ou pelos atalhos do `Makefile`: `make demo`, `make serve`, `make test`,
`make check` (testes + gráfico conferido byte a byte + WAV do exemplo).

## API local

| Rota | O que devolve |
| --- | --- |
| `GET /api/health` | `{"ok":true,"agente":"ara865","porta":8650,"versao":"1.0.0"}` |
| `GET /api/demo` | as três receitas da demo com estatísticas e pontos da onda |
| `GET /api/receitas` | a biblioteca completa de receitas |
| `POST /api/sintetizar` | parâmetros JSON → estatísticas, pontos da onda e amostras |

Exemplo de corpo do POST (o mesmo de `exemplo/receita-demo.json`):

```json
{"tipo": "impacto", "duracao_ms": 700, "frequencia": 110, "intensidade": 1.0, "semente": 7}
```

## Testes

```sh
cargo test        # ou: make test
```

11 testes de integração cobrem: as 6 receitas válidas, os 5 tipos no tamanho
certo, determinismo por semente, pico sem clipar, cabeçalho/tamanho do WAV,
validação de faixas, redução da onda, demo/gráfico determinísticos, JSON de
parâmetros e o servidor (health, demo, POST, página, 400 e 404).

## Privacidade

Local e privado por construção: o servidor escuta **só** em `127.0.0.1:8650`,
não há rede externa, CDN, telemetria nem dependências. Os sons nascem dos
parâmetros na sua máquina e o WAV vai para onde você mandar.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
