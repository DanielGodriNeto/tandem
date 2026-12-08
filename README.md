# Tandem

Navegador híbrido em Rust: usa o **Servo** nos sites que ele renderiza bem e troca sozinho para o **Chromium** nos que precisam dele. Interface própria, inspirada em Vivaldi, Firefox e Brave, com hibernação de abas nativa.

## Estado
Planejamento. Nenhum código ainda.

- [PLAN.md](PLAN.md): arquitetura, funcionalidades, fases e riscos.
- [mockup.html](mockup.html): mockup interativo da interface (abra no navegador).

## Próximo passo
Fase 0: spike com Servo e Chromium (CEF ou WebView2) na mesma janela Rust.
