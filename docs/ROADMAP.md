# Roadmap: Tandem até o nível do Vivaldi

Base: [VIVALDI-GAP.md](VIVALDI-GAP.md). Os números (#1, #2…) apontam para as seções de lá: função, como implementar, arquivos, teste e risco.

## Regras de execução

- Cada parte só começa quando a anterior tem todos os itens marcados (exceto onde diz "paralelo").
- **Um subagente por frente**. Dentro de uma parte, frentes paralelas não podem tocar os mesmos arquivos.
- Arquivos compartilhados (`commands.rs`, `docs/IPC.md`, `main.rs`): só o dono da frente indicada mexe. As outras frentes pedem o comando novo ao dono ou entram depois, em série.
- Um item só fica marcado com: teste de aceite rodado (print ou log), `cargo test` verde e commit atômico (`Refs` ao número do item).
- Compilar e rodar o app sempre com janela oculta (`scripts/capture.ps1`, `Start-Process -WindowStyle Hidden`).
- Itens marcados **R4** (dados pessoais ou código de terceiros) exigem plano + revisão de segurança antes do merge.

## Princípios (pedido do usuário, 2026-12-09)
- Navegador para qualquer pessoa: nada técnico na tela (motor, memória, contadores) fora de "Mostrar detalhes técnicos".
- Grupos automáticos aceitos por padrão; mover a aba ensina o modelo local.
- Todo ícone com dica (nome + atalho); painel vazio com ilustração + uma frase.
- Referência visual: `docs/vivaldi-vault/` (prints do Vivaldi por feature).

## Feito fora das partes
- [x] Grupos silenciosos, abas limpas, logo + espaços no canto (`522e1c1`, `4d69915`)
- [x] Detalhes técnicos escondidos atrás de opção (`1171f96`)
- [x] Menus por cima da página, versão 1: a página some enquanto o menu está aberto (`221cc9a`)
- [x] Menus por cima da página, versão 2: página continua visível (falta confirmar clique fora no desktop real)
- [x] Modo de controle para testes: `TANDEM_DEVTOOLS_PORT` + `scripts/ui-drive.mjs` (`f80bbbe`)

---

## Parte 1: janela (fundação)

Uma frente só, porque tudo mexe em `main.rs`.

**Frente 1A (subagente: implementer)**: `main.rs`, `layout.js`, `tabs.js`, `tabs.css`, `icons.js`, `commands.rs`
- [x] #1 Escala correta (100/125/150 %), nada cortado
- [x] #2 Sem barra de título do Windows; arrastar pela faixa; duplo clique maximiza; bordas redimensionam
- [x] #3 Botões minimizar/maximizar/fechar na faixa das abas
- [ ] #2 extra: Snap Layouts do Windows 11 no botão maximizar

**Prova da parte:** capturas em 3 escalas, mostrando os botões da janela e a barra de status inteiros.

## Parte 2: barra de endereço (paralela à Parte 3)

**Frente 2A (implementer)**: `library.rs`, `addressbar.js`, `commands.rs` (dono nesta parte), `docs/IPC.md`
- [x] #4 Pontuação por frequência e idade (frecency) + `typed_count` no histórico
- [x] #4 Comando `omnibox.query` no núcleo (< 10 ms)
- [x] #4 Completar dentro do campo, com Backspace/Esc corretos

**Frente 2B (implementer, depois da 2A)**: novo `suggest.rs`, `settings.rs`
- [x] #5 Sugestões do Google/DDG pelo núcleo, com debounce e cancelamento
- [x] #5 Opção para desligar; desligado em janela privada
- [x] Sem dependência nova (WinHTTP do crate windows) HTTP (`ureq`) antes de adicionar

**Frente 2C (haiku-worker)**: `overlays.css`, `toolbar.css`
- [x] #6 Visual da lista (linha azul, selo "Favorito", URL azul)
- [x] #12 Fonte normal na barra, host realçado
- [x] #12 Campo da barra de endereço mais escuro que a barra, verificado no app real (2026-12-09)

## Parte 3: senhas e extensões (paralela à Parte 2, **R4**)

**Frente 3A (implementer)**: `webview2_ext.rs`, novo `extensions.rs`, `settings.js`
- [x] #7 fase A: ligar o salvar/preencher senhas nativo do WebView2
- [x] #8 Habilitar extensões no ambiente WebView2
- [x] #8 Instalar pelo ID ou link da Chrome Web Store (baixar o CRX, conferir a assinatura, descompactar)
- [x] #8 Tela de extensões: listar, ligar, remover; mostrar permissões antes de instalar
- [ ] #8 Ícones na barra + popup em WebView flutuante (`toolbar.js`, depois da Parte 2C)
- [ ] #8 Router manda a aba para o Chromium quando uma extensão precisa
- [x] Revisão de segurança (subagente reviewer) aprovada
- [x] Aviso no pedido de instalação: extensões também rodam nas abas do agente
- [x] Limite de tamanho durante a extração do pacote (zip bomb)

## Parte 4: visual

**Frente 4A (implementer)**: `tokens.css`, `tabs.css`, `tabs.js`, `grouping.rs` (só o aviso)
- [x] #19 Tema Vivaldi Dark como padrão; o atual vira opção
- [x] #10 Abas limpas: largura fixa, × no hover, sem etiquetas e tracejados
- [x] #10 Sugestão de grupo vira aviso discreto
- [x] #11 Pilha = uma aba com traço; dois andares opcional

**Frente 4B (haiku-worker, depois da 4A)**: `menus.js`, `addressbar.js`
- [x] #9 Botão de menu no canto + seletor de espaços ao lado das pilhas
- [x] #9b Menu principal com submenus (Arquivo, Editar, Exibir, Favoritos, Ferramentas, Janela, Ajuda), navegação por teclado e teste `mainmenu.html`
- [x] #18b Botão "Redefinir" do zoom na barra de status (só fora de 100%), com teste
- [x] #13 Ordem dos botões; Home vira opção; voltar/avançar desabilitados sem histórico (núcleo manda `can_go_back`)

## Parte 5: lateral, página inicial e status

Três frentes paralelas, em arquivos separados:
- **5A (haiku-worker)** `panels.js`, `panels.css`, `webpanels.rs`
  - [x] #15 Barra lateral compacta, sem logo
  - [x] #15 "+" cria painel web
- **5B (implementer)** `startpage.js`, `pages.css`
  - [x] #16 Página inicial no layout do Vivaldi
- **5C (haiku-worker)** `statusbar.js`, `statusbar.css`
  - [x] #18 Barra de status na ordem do Vivaldi

## Parte 6: extras

- [ ] #17 Widgets: clima (MET Norway) e relatório de privacidade (`blocker.rs`)
- [ ] #14 Perfis com avatar (**decisão de arquitetura antes**)
- [ ] #7 fase B: cofre de senhas próprio para o Servo (**R4**, só se necessário)
- [ ] #20 Sincronização (fora de escopo; no máximo exportar/importar cifrado)

---

## Parte 7: fase 3, configurar e melhorar a IA

Detalhes, arquivos, riscos e testes de cada item em [PROPOSALS.md](PROPOSALS.md). Lista em ordem de execução: primeiro o que mede, depois o que muda comportamento. Esforço S/M/L entre parênteses.

1. [x] P1 Achar a causa dos ~4,8 s antes do `main()` com rastro (WPR ou Process Monitor); exclusão do Defender só com autorização (S)
2. [ ] P2 Perfil de release: `strip`, `lto`, `codegen-units`, uma mudança por commit com exe e bench medidos; `panic=abort` só se não houver `catch_unwind` (S) (parcial: strip medido, sem ganho no MSVC; lto e codegen-units pendentes, ver PERFORMANCE.md)
3. [ ] M1 Fixture rotulada de abas + teste de precisão e recall do agrupamento, com portões (S)
4. [ ] M2 Hibernação por uso: proteções (som, formulário sujo, download) e teto de memória primeiro (S) (feito), depois probabilidade de volta por host e replay offline (M) (pendente: guarda o histórico de uso por site, decisão do dono)
5. [x] P4.1 Matriz de compatibilidade Servo x Chromium (`scripts/compat.ps1`, `docs/COMPAT-SERVO.md`) (M)
6. [x] P4.2 Queda automática do Servo para o Chromium por sinais de falha (M) (feito: página em branco, site que recusa o navegador, vídeo sem MediaSource; sem sinal de erro de console)
7. [ ] S2 Privacidade: limpar ao fechar, permissões por site, só HTTPS (L; **confirmar antes de apagar dados**) (só HTTPS feito. Limpar ao fechar e permissões por site feitos no branch p7/s2-privacidade, aguardando merge e teste manual com perfil isolado; ver docs/IPC.md)
8. [x] S1 Comportamento das abas: posição da aba nova, aba ativa ao fechar, Ctrl+Tab (M) (feito; falta abrir link em segundo plano e dica com miniatura)
9. [~] P3 (host do Servo sob demanda feito em 2026-12-10; falta o resto) Build leve sem Servo por feature do Cargo (M); DLL sob demanda só depois dos números de P1 e P2 (L)
10. [ ] P4 (cache) Motor do bloqueador serializado, carregado na partida (S)
11. [x] P5 Restaurar sessão só com a aba ativa viva (S) (já era assim: restore cria abas sem motor; só a ativa recebe motor)
12. [ ] M1b Melhorias do agrupamento julgadas pela fixture: peso de host, sinal de aceite, decaimento, co-abertura (M) (parcial: fixture de 306 linhas e varredura de MIN_PROBABILITY e USER_WEIGHT feitas, precisão treinada 0,881 -> 0,904; peso de host, sinal de aceite, decaimento e co-abertura pendentes)
13. [x] M3 Explicar e desfazer grupo sugerido ("Sugerido por: ...") (S)
14. [ ] S3 Páginas da web: zoom padrão, fonte mínima, imagens (M)
15. [ ] S5 Categoria "Desempenho" nas Configurações (S)
16. [ ] S4 Downloads: perguntar onde salvar, abrir ao terminar (S)
17. [ ] P6 `MemoryUsageTargetLevel=Low` em abas fora de vista (S)
18. [ ] P7 Teto de memória por aba Servo com troca para o Chromium (M)
19. [x] P8 Portão curto de regressão do bench (S)
20. [ ] S6 Rede: proxy e DoH (M; **aviso de privacidade**)
21. [x] S7 Gestos e atalhos configuráveis (M) (atalhos já eram remapeáveis com conflito; agora cada gesto do mouse tem ação própria em `gestureMap`)
22. [~] S8 Acabamentos: restaurar padrões, exportar e importar configurações, "Tornar padrão" (S) (feitos: restaurar por categoria, exportar/importar por allowlist, destaque na busca; falta "Tornar padrão": o Godri não se registra como navegador, decisão do dono)
23. [x] P4.3 Lista `CHROMIUM_HOSTS` justificada pela matriz; GitHub só leitura no Servo se der verde (S) (YouTube e WhatsApp citam a matriz; os outros 9 ficam "não medido"; GitHub continua no Servo, matriz amarela)

Fora da fase 3: S9 sincronização (#20) e Servo em processo separado (P3, caminho 3).

## Ordem e paralelismo

```
Parte 1 ──► Parte 2 (2A ► 2B, 2C) ─┐
        └─► Parte 3 (3A, R4) ──────┴─► Parte 4 (4A ► 4B) ─► Parte 5 (5A | 5B | 5C) ─► Parte 6
```

## Referências de código aberto

| Projeto | O que olhar | Para |
|---|---|---|
| MicrosoftEdge/WebView2Browser | navegador inteiro em WebView2 com UI própria | #2, #3, #13: mesma arquitetura que a nossa |
| MicrosoftEdge/WebView2Samples | `AddBrowserExtension`, perfis, autofill | #7A, #8, #14 |
| minbrowser/min | `js/searchbar/`, `js/places/`, `js/passwordManager/` | #4, #5, #6, #16: JS pequeno e legível |
| Firefox (mozilla-firefox) | `browser/components/urlbar/` (autofill, frecency), `toolkit/components/passwordmgr/` | #4 e #7B: a referência mais completa |
| tauri-apps/tao, wry | exemplos de janela sem moldura e arrastar | #2 |
