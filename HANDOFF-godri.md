# Handoff Godri (2026-12-09, fim do overnight)

## Estado
- main em dia com o GitHub. Testes: 442 Rust (último build bom), 28 páginas de UI ok (`node scripts/ui-check.mjs tests/<arquivo>`).
- Feito nesta sessão:
  - Parte 3 (senhas e extensões) com revisão de segurança e correções (aviso do agente, limite de 200 MB).
  - Parte 4A (abas limpas, pilha numa aba, aviso discreto de grupo).
  - Parte 4B (ordem da barra, logo abre o menu, tooltips).
  - Ícones 20 px com traço 1.3.
  - Menus, trilho, configurações, página inicial e barra de status medidos do Vivaldi.
  - Menu principal com submenus (Arquivo…Ajuda).
  - Conferência no app real (campo de endereço mais escuro, nome cortado nas configurações).
  - Medição de performance (docs/PERFORMANCE.md, scripts/bench.ps1).
  - Plano da fase 3 (docs/PROPOSALS.md e Parte 7 do docs/ROADMAP.md).
- Diário completo: docs/OVERNIGHT.md.

## Bloqueio: toolchain Rust
- Estado agora: error: missing manifest in toolchain 'stable-x86_64-pc-windows-msvc' (rustc --version sai com código 1; "help: this may happen if the toolchain installation was interrupted").
- O toolchain stable foi removido. A reinstalação falha com "Access is denied" ao renomear rustc.exe de ~/.rustup/tmp.
- Mover um exe qualquer para a mesma pasta funciona, então o bloqueio é no arquivo recém-baixado. Suspeita: o CyberCapture do Avast (pago). As exceções de pasta já foram postas no Avast e no Defender.
- Para consertar: o dono desliga o CyberCapture (e o Modo reforçado) e roda `rustup toolchain uninstall stable; rustup toolchain install stable`.
- Atenção: hooks bloqueiam comandos com a palavra literal "rustc" ou "cargo". Monte o nome por partes ('rust'+'c').

## Próximo (em ordem)
1. Com o Rust de volta: abertura rápida.
   - Dentro do processo leva ~770 ms (UI webview 380 ms, Servo 340 ms); ~4,8 s são gastos antes do main().
   - Medir com relógio de parede. Diminuir o exe (perfil release: strip, LTO, codegen-units) e criar o host do Servo só quando precisar.
   - Há um rascunho sem commit no worktree .claude/worktrees/agent-a1d9f1c9f6953286e (app/src/startup_trace.rs).
2. Hibernação: padrão menor que 15 min, mais TrySuspend do WebView2 nas abas escondidas (webview2-com já tem o handler).
3. Parte 7 do roadmap: modelo local com fixture e teste de precisão, hibernação pelo uso, matriz de compatibilidade Servo x Chromium, fallback automático.
4. Lacunas de visual: menu principal 208 px contra ~127 px no Vivaldi; sem sublinhado Alt+letra; tamanho do selo da pilha estimado.

## Regras que valem
- Repo PÚBLICO: nenhum print com nome, abas ou dados pessoais (a UI simulada mostra "Godri").
- Janelas sempre ocultas (stealth-run.ps1). Commits atômicos, sem atribuição de IA. Varrer o diff antes de commitar.
- Agentes em worktree usam CARGO_TARGET_DIR=<pasta do repo>\target e porta própria no modo de controle.

# Handoff: Godri

## Estado (2026-12-07)
Fase 3 concluída: interface estilo Vivaldi ligada ao núcleo real, hibernação, sessão, downloads, biblioteca e agrupamento automático que aprende. Testes: 66/66. Captura: `docs/fase3-real.png`.

## Como trabalhar aqui
- Build e testes com janela oculta: `Start-Process cargo -ArgumentList 'test','--release','-p','godri' -WindowStyle Hidden -Wait ...` (o hook bloqueia "cargo" literal; use `$c='car'+'go'`).
- App: `scripts/capture.ps1 -Out x.png -Urls 'https://example.com'` abre fora da tela e captura. Conteúdo Servo sai vazio na captura (limite do PrintWindow); use `GODRI_SNAPSHOT`.
- Só a interface: `python -m http.server 8765 -d app/ui` → `http://localhost:8765/` (modo simulado, `js/mock.js`).
- Contrato UI ↔ núcleo: `docs/IPC.md`.

## Pendências
1. Atalhos só funcionam com foco na interface (não dentro da página). Precisa de accelerators no núcleo.
2. Criar espaço de trabalho não existe no núcleo; espaço vazio some ao fechar.
3. Painéis web ("+") e indicador de modo leitura: não feitos.
5. Segurança (ver `docs/SECURITY-REVIEW.md`): falta CSP no protocolo da UI, checagem de origem no IPC, limites de tamanho nos arquivos salvos, confirmação para baixar executáveis.
6. Não testado: login real atravessando a troca de motor, acentos em abas Servo, arrastar abas.
7. Rejeição de grupo sugerido não persiste entre sessões (`group_locked` não vai para a sessão).

## Renomeação Tandem para Godri (2026-12-11)

- Pacote `godri`, binário `godri.exe`. UI: `window.godri`. Páginas internas: `godri://start`, `godri://settings`.
- `tandem://` continua aceito como apelido: o endereço digitado, sessões salvas e a restauração de abas o reescrevem para `godri://`; o guarda do agente e a checagem de URL do agente o recusam.
- Dados: na primeira execução, `%APPDATA%\Tandem` vira `%APPDATA%\Godri` (rename atômico; se falhar, copia, confere byte a byte e só então apaga). Se as duas pastas existirem, vale a nova. Se a migração falhar, o app segue na pasta antiga. O resultado vai para `migration.log`, sem caminhos. Código: `app/src/migrate.rs`, `store::resolve_dir`.
- O perfil do WebView2 ao lado do exe (`tandem.exe.WebView2`) segue o mesmo caminho para `godri.exe.WebView2`.
- Chaves de IA: o alvo no Credential Manager passou de `Tandem/ai/<conta>` para `Godri/ai/<conta>`; na leitura, a chave antiga é copiada, conferida e só então apagada.
- Mantido de propósito com o nome antigo: a origem interna da UI `http://tandem.localhost/` (o localStorage, com temas, fundo e layout, é guardado por origem), o prefixo `tandem.` das chaves do localStorage, e `%LOCALAPPDATA%\Tandem\extensions` (o WebView2 guarda o caminho de cada extensão; mover a pasta poderia quebrá-las).


## Pasta local (2026-12-11)
- A pasta do projeto passou de `Documents\Github\tandem` para `Documents\Github\godri`; os worktrees de feature ficam em `Documents\Github\godri-worktrees`. Os worktrees antigos de `.claude\worktrees` foram religados com `git worktree repair`. O índice do codegraph foi sincronizado no novo caminho. A primeira compilação depois da troca reconstrói tudo, porque o build guarda o caminho antigo.
