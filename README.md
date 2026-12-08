# Tandem

Navegador híbrido em Rust: usa o **Servo** nos sites que ele renderiza bem e troca sozinho para o **Chromium** nos que precisam dele. Interface própria, inspirada em Vivaldi, Firefox e Brave, com hibernação de abas nativa.

## Estado
- Fase 0 concluída: Servo e Chromium (WebView2) juntos numa janela Rust ([spike/](spike/), [docs/fase0.png](docs/fase0.png)).
- Fase 1 concluída: abas, barra de endereço, trait `Engine`, roteador por site e troca manual de motor ([app/](app/)).
  Capturas: [aba Chromium](docs/fase1-chromium.png), [framebuffer do Servo](docs/fase1-servo.png).

- [PLAN.md](PLAN.md): arquitetura, funcionalidades, fases e riscos.
- [mockup.html](mockup.html): mockup interativo da interface.

- Fase 2 concluída: se o Servo trava ou mostra página vazia, a aba vai sozinha para o Chromium e o site fica lembrado
  (`%APPDATA%\Tandem\engine-rules.json`); a troca leva os cookies do site junto (login não cai); teclado completo nas abas Servo.

## Rodar
```
cargo build --release -p tandem
target/release/tandem.exe servo.org youtube.com
```
Cada argumento abre uma aba. Ctrl+T nova aba, Ctrl+L barra de endereço, clique no selo SERVO/CHROMIUM para trocar de motor.

`TANDEM_SNAPSHOT=arquivo.ppm` salva o framebuffer do Servo (ferramentas de captura de janela não enxergam a janela GL filha).

## Próximo passo
Fase 3: hibernação de abas e painel de memória.
