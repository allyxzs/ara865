//! ARA 865 Sound Design — laboratório local de efeitos sonoros.
//!
//! Síntese procedural (whoosh, clique, impacto, bip e varredura) só com a
//! biblioteca padrão: ruído determinístico por semente, envelopes, filtro
//! de um polo e escrita de WAV PCM 16 bits. Nada sai da máquina.

pub mod grafico;
pub mod nucleo;
pub mod web;

pub const NOME: &str = "Sound Design";
pub const PORTA: u16 = 8650;
pub const VERSAO: &str = "1.0.0";
