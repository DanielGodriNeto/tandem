# Tandem

Navegador híbrido em Rust: usa o **Servo** nos sites que ele renderiza bem e troca sozinho para o **Chromium** nos que precisam dele. Interface própria, inspirada em Vivaldi, Firefox e Brave, com hibernação de abas nativa.

## Estado
Fase 0 concluída: Servo e Chromium (WebView2) renderizam juntos numa janela Rust ([spike/](spike/), captura em [docs/fase0.png](docs/fase0.png)).

- [PLAN.md](PLAN.md): arquitetura, funcionalidades, fases e riscos.
- [mockup.html](mockup.html): mockup interativo da interface.

## Próximo passo
Fase 1: janela, abas, barra, trait `Engine` e troca manual de motor.
