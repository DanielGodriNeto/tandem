# Tandem: instruções para agentes

## CodeGraph primeiro (obrigatório)
- O projeto tem um grafo de código em `.codegraph/` (Rust + JS da UI).
- **Antes de qualquer mudança**, consultar o grafo com `codegraph_explore` (MCP `codegraph`) para achar símbolos, chamadas e o que depende deles.
- **Arquivos grandes** (mais de ~300 linhas, por exemplo `tabs.rs`, `webview2_ext.rs`, `servo_engine.rs`, `settings.js`, `startpage.js`): nunca ler inteiros; usar sempre o grafo e ler só os trechos que ele devolve.
- Depois de mudança estrutural (módulo novo, feature nova, refatoração), rodar `codegraph sync`.
- Todo brief de subagente repete estas regras.

## Onde está cada coisa
- Estado e pendências: `HANDOFF-tandem.md`. Roadmap com checklist: `docs/ROADMAP.md`. Diferenças para o Vivaldi: `docs/VIVALDI-GAP.md`.
- Arquitetura: `docs/ARCHITECTURE.md`. Contrato UI ↔ núcleo: `docs/IPC.md`.

## Build, testes e app (sempre com janela oculta)
- Testes: `$c='car'+'go'; Start-Process $c -ArgumentList 'test','--release','-p','tandem' -WindowStyle Hidden -Wait -RedirectStandardOutput out.log -RedirectStandardError err.log`.
- App: `scripts/capture.ps1 -Out x.png -Urls 'https://example.com'` (abre fora da tela e captura).
- Só a UI: `python -m http.server 8765 -d app/ui` → `http://localhost:8765/` (modo simulado).
