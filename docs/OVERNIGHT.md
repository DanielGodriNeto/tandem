# Overnight: plano e diário

Ordem combinada com o dono (2026-12-09). Cada fase só começa quando a anterior não tem mais o que melhorar.

1. **Aparência igual ao Vivaldi.** Ícones próprios em SVG (desenho nosso, no estilo do Vivaldi; nunca copiar os arquivos dele), menus, abas (Parte 4A), restos da Parte 3 (segurança).
2. **Performance.** Medir memória, CPU e tempo de abertura contra Vivaldi, Chrome, Edge e Firefox. Mandar para o Servo os sites que ele aguenta.
3. **Configurável + IA.** Propor melhorias, mais opções, modelo local: agrupar abas e hibernar.
4. **Compatibilidade do Servo** com sites famosos (YouTube, WhatsApp, GitHub).
   Aviso: hoje o Servo não roda YouTube nem WhatsApp Web direito. A meta realista é medir, corrigir o que der e manter o Chromium como reserva automática.

## Diário
- 2026-12-09: Partes 3 e 4B no main (439 testes). Começou a fase 1: agentes A (segurança da Parte 3), B (ícones SVG) e C (medição de performance, só leitura).
- 2026-12-09: Ícones (setas, imprimir, tamanho de texto) e segurança da Parte 3 (aviso do agente, limite de 200 MB ao extrair) no main. 442 testes. Rodando: Parte 4A (abas) e medição de performance.
- 2026-12-09: Parte 4A no main (abas limpas, pilha numa aba, aviso discreto de grupo, ícones 20px traço 1.3). Próximo: menus, painel lateral e configurações iguais ao Vivaldi.
- 2026-12-09: Medição no main (docs/PERFORMANCE.md). 5 abas: Tandem 424-553 MB, Chrome 400, Vivaldi 604. Abertura do Tandem ~5 s contra 0,6 s: prioridade 1. Servo gasta mais que o Chromium em site de notícia.
- 2026-12-09: Menus, trilho, configurações, página inicial e barra de status medidos do Vivaldi e no main (27 testes de UI ok). Falta conferir no app real.
- 2026-12-09: BLOQUEIO. O toolchain Rust sumiu e a reinstalação falha com 'Access is denied' ao gravar rustc.exe. Provável causa: Avast (também apagou cópias do tandem.exe). O dono precisa pôr exceção no Avast para ~/.rustup, ~/.cargo e a pasta do projeto, e rodar 'rustup toolchain install stable'. Enquanto isso: só trabalho de UI (JS/CSS). Medida de abertura: ~770 ms dentro do processo; ~4,8 s antes do main(), provavelmente o antivírus examinando o exe de 116 MB.
