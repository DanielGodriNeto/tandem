# Propostas da fase 3: configurar o navegador e melhorar o lado de IA

Escrito em 2026-12-09, só leitura de código e docs. **O toolchain Rust estava quebrado**, então nada abaixo foi compilado nem medido agora; números vêm de `docs/PERFORMANCE.md`. Onde falo de Servo, é conhecimento geral do projeto e precisa de confirmação na matriz da seção 4.

Legenda: esforço S (até 1 dia), M (2 a 4 dias), L (mais de uma semana). Risco: B baixo, M médio, A alto. O checklist ordenado está em `docs/ROADMAP.md`, Parte 7.

---

## 1. Configurações que o Vivaldi tem e nós não

Estado atual (`app/ui/js/settings.js`, `CATS`): Geral, Aparência, Abas, Painéis, Página inicial, Busca, Motores, Privacidade, IA, Extensões, Atalhos, Sobre. A lista do Vivaldi (vault `Configurações.md`): General, Sync, Appearance, Themes, Start Page, Tabs, Panel, Address Bar, Bookmarks, Search, Quick Commands, Keyboard, Mouse, Privacy and Security, Performance, Downloads, Webpages, Network, Mail, Calendar, Feeds.

Faltam, em ordem de valor: Downloads, Webpages, Privacidade ampliada, Desempenho, Comportamento das abas, Rede, Mouse, Sync. Mail, Calendar e Feeds ficam fora (escopo de outro produto).

Arquivos comuns a todas: `app/ui/js/settings.js` (linhas novas com `R({...})`), `app/src/settings.rs` (leitor tipado com padrão seguro, igual a `hibernate_minutes`), `docs/IPC.md` se surgir comando novo. Teste comum: teste unitário do leitor em `settings.rs` (valor ausente, tipo errado, negativo) e `scripts/ui-drive.mjs` abrindo a categoria e conferindo busca e dica.

### S1. Comportamento das abas (nova seção em "Abas")
- **O quê:** onde abre a aba nova (ao lado, no fim), qual aba ativa ao fechar (a vizinha ou a última usada), abrir link em segundo plano, Ctrl+Tab por ordem de uso ou de posição, dica com miniatura ao passar o mouse.
- **Por que importa:** é a coisa que a pessoa sente a cada minuto; hoje ela não escolhe nada.
- **Arquivos:** `tabs.rs` (`open_next_to`, `close_tab`; grande, usar codegraph), `settings.rs`, `settings.js`, `tabs.js`.
- **Esforço:** M. **Risco:** B (lógica pura e testável em `tabs.rs`).
- **Teste:** testes unitários de `close_tab` com cada política; ui-drive fecha a aba do meio e confere a ativa.

### S2. Privacidade ampliada
- **O quê:** limpar histórico, cookies e cache ao fechar; política de cookies de terceiros; gerenciador de permissões por site (câmera, microfone, localização, notificações); Global Privacy Control; "só HTTPS" com aviso antes de abrir página insegura.
- **Por que importa:** é o que as pessoas procuram ao desconfiar de um navegador novo. Hoje só há bloqueador, histórico e ícones.
- **Arquivos:** `webview2_ext.rs` (`PermissionRequested`, cookies e cache via `ClearBrowsingData`), `site_prefs.rs` (já guarda zoom e scripts por site), `servo_engine.rs` (cookies do Servo: só limpar a pasta), `settings.js`.
- **Esforço:** L (dividir em 3 commits: limpar ao fechar, permissões, só HTTPS). **Risco:** M (apaga dados do usuário: pedir confirmação na primeira vez; nunca apagar senhas sem aviso).
- **Teste:** com perfil temporário, abrir página, ligar "limpar ao fechar", fechar e reabrir, conferir pastas; permissões: página de teste local pedindo `getUserMedia`.

### S3. Páginas da web (padrões globais)
- **O quê:** zoom padrão, tamanho mínimo de fonte, fonte padrão, imagens ligadas ou desligadas por padrão, rolagem suave, verificação ortográfica.
- **Por que importa:** acessibilidade (letra maior para todo site) sem ajustar site por site.
- **Arquivos:** `site_prefs.rs` (hoje só por site; criar o nível "padrão"), `webview2_ext.rs`, `servo_engine.rs` (zoom e imagens já existem por aba), `settings.js`.
- **Esforço:** M. **Risco:** B.
- **Teste:** unitário da resolução "padrão do site, senão padrão global"; captura de uma página com fonte mínima 20.

### S4. Downloads
- **O quê:** perguntar onde salvar a cada arquivo, abrir a pasta ao terminar, mostrar o painel ao começar. A pasta já existe (`download_dir.rs`).
- **Por que importa:** muita gente quer escolher o destino por arquivo.
- **Arquivos:** `downloads.rs`, `folder_picker.rs`, `settings.rs`, `settings.js`.
- **Esforço:** S. **Risco:** B. **Teste:** unitário do caminho final; baixar um arquivo pequeno de servidor local.

### S5. Desempenho (categoria nova, junta o que está espalhado)
- **O quê:** categoria "Desempenho" com hibernação (hoje em Abas), teto de memória, hibernação inteligente (seção 2.4), "não hibernar abas com som" e botão "liberar memória agora". Detalhes técnicos continuam atrás de "Mostrar detalhes técnicos".
- **Por que importa:** é onde a pessoa espera achar o controle de memória; o Vivaldi tem a categoria.
- **Arquivos:** `settings.js`, `settings.rs`, `hibernate.rs`, `memory.rs`.
- **Esforço:** S (só interface) a M (com as políticas novas). **Risco:** B.
- **Teste:** ui-drive; testes de `hibernate::due` já existentes mais os novos.

### S6. Rede
- **O quê:** proxy (do sistema ou manual) e DNS seguro (DoH).
- **Por que importa:** empresas e escolas; sem proxy o navegador não abre nessas redes.
- **Arquivos:** `webview2_ext.rs` (argumento `--proxy-server` no ambiente, vale para todas as abas Chromium), `servo_engine.rs` (preferência de proxy do Servo), `winhttp.rs` (sugestões e listas também precisam do proxy), `settings.js`.
- **Esforço:** M. **Risco:** M (tráfego da pessoa passa por um proxy: texto de aviso e nada de senha de proxy em texto puro no `settings.json`).
- **Teste:** proxy local simples (script) e conferir que a requisição passou por ele nos dois motores.

### S7. Mouse e teclado
- **O quê:** escolher o que cada gesto faz e remapear atalhos (hoje a tela de atalhos só lista).
- **Arquivos:** `gesture.rs`, `shortcut_keys.rs`, `settings.js`, `app/ui/js` do roteador de atalhos.
- **Esforço:** M. **Risco:** B (conflito entre atalhos: validar e mostrar qual conflita).
- **Teste:** unitário de conflitos; `app/ui/tests/chords.html` já cobre acordes.

### S8. Pequenos de acabamento (um commit cada)
- Restaurar padrões por categoria (S); exportar e importar `settings.json` (S, sem senhas nem tokens); botão "Tornar padrão" que abre `ms-settings:defaultapps` (S); busca de configurações destacando a linha achada (S, a busca já existe).
- **Risco:** B. **Teste:** ui-drive.

### S9. Sincronização
- Fora de escopo (ROADMAP #20). No máximo exportar e importar pacote cifrado (**R4**). Não entra na fase 3.

---

## 2. O modelo local de decisão

### 2.1 Como detecta grupos hoje (`app/src/grouping.rs`, 415 linhas)
- **Algoritmo:** naive Bayes multinomial, uma classe por grupo. Pontuação em log com suavização de Laplace (`log_likelihood`), softmax no final (`best_posterior`).
- **Atributos** (`tokens`): host inteiro (`host:github.com`), rótulos do host sem o TLD, palavras do caminho e palavras do título. Minúsculas, sem acento, sem stopwords, mínimo de 3 letras, sem números puros.
- **Partida:** `SEEDS` com 20 palavras por grupo (Dev, Faculdade, Trabalho, Lazer, Compras, Notícias), peso 20 cada.
- **Decisão** (`predict`): só considera tokens que o modelo conhece; exige que o grupo vencedor tenha visto ao menos um deles e probabilidade >= 0,6 (`MIN_PROBABILITY`). Senão, não sugere.
- **Onde roda:** `Tabs::suggest_groups` (`tabs.rs:979`) em abas sem grupo, sem trava (`group_locked`) e não internas. O grupo sai marcado `group_suggested`, e a interface mostra um aviso discreto.
- **Persistência:** `%APPDATA%\Tandem\groups.json` (`load`/`save`).

### 2.2 De que aprende
- **Só do arrastar e do soltar:** `set_group` (`tabs.rs:~968`) chama `relocate(url, título, de, para)`. Se o grupo anterior era sugerido, desaprende esse grupo (`unlearn`) e aprende o novo com peso 60 (`USER_WEIGHT`, três vezes a semente).
- **Não aprende** de: aceitar a sugestão sem mexer (sinal positivo fraco e frequente), fechar a aba logo depois de sugerida, ordem de abertura (abas abertas a partir da mesma página tendem a ser do mesmo assunto), horário, nem do conteúdo da página (só título e URL).
- **Limites conhecidos:** pesos fixos (3x), sem esquecimento (um erro antigo pesa para sempre), vocabulário cresce sem teto no JSON, sem teste de qualidade: os 8 testes atuais provam comportamento, não acerto.

### 2.3 Como treinar e avaliar offline (proposta M1)
Hoje não dá para saber se uma mudança melhora ou piora. Proposta:

1. **Fixture rotulada:** `app/src/grouping/fixtures/tabs.tsv` com colunas `url<TAB>título<TAB>rótulo`. Rótulo é um dos grupos ou `-` (não agrupar). Meta: 300 linhas, 40 a 60 por grupo, mais 60 de `-`, em português e inglês, com casos difíceis (GitHub de uma vaga, YouTube de aula, Amazon Web Services = Dev e não Compras, g1 vs globo.com/receitas). Só dados públicos e inventados, nunca histórico real de ninguém.
2. **Teste de qualidade** (`#[cfg(test)]` dentro de `grouping.rs`, porque o crate é binário e testes em `tests/` não importam os módulos; ler a fixture com `include_str!`):
   - **Sem treino:** modelo só com sementes contra a fixture inteira. Registra precisão, recall e cobertura por grupo (cobertura = fração em que o modelo decide algo).
   - **Com treino simulado:** validação cruzada em 5 partes: treina com `learn` em 4/5 da fixture (peso de usuário) e testa em 1/5. Mostra quanto o aprendizado melhora.
   - **Definições:** precisão do grupo G = acertos de G / vezes que previu G. Recall = acertos de G / linhas de G. Uma previsão "sem grupo" para linha rotulada conta como recall perdido, não como erro de precisão.
   - **Portões** (começar pelos números medidos hoje, depois só subir): precisão média >= 0,90 (errar o grupo irrita mais que não sugerir), recall >= 0,50 só com sementes, >= 0,75 após o treino. O teste falha se cair abaixo.
3. **Ajuste dirigido pelos números:** varrer `MIN_PROBABILITY` (0,5 a 0,9) e `USER_WEIGHT/SEED_WEIGHT` na fixture, escolher o ponto onde a precisão passa de 0,90 com maior recall. Registrar a tabela no comentário do teste.
4. **Ferramenta de treino:** `cargo test -p tandem grouping_eval -- --nocapture` imprime a matriz de confusão; um alvo opcional lê um `groups.json` do usuário (exportado por ele, local) e roda a mesma avaliação sobre as abas dele. Nada sai da máquina.
5. **Melhorias que a avaliação vai julgar** (cada uma um commit, aceita só se os portões subirem): ponderar tokens de host mais que de título; sinal "aceitou a sugestão" com peso baixo (5); esquecimento por decaimento (multiplicar contagens por 0,98 a cada N aprendizados); co-abertura (abas abertas a partir da mesma aba herdam o grupo como prior); teto de vocabulário.

- **Por que importa:** o usuário vê grupos certos sem organizar nada; um grupo errado é pior que nenhum.
- **Arquivos:** `grouping.rs`, nova pasta `app/src/grouping/fixtures/`, possivelmente `tabs.rs` (sinal de aceite).
- **Esforço:** S para fixture e teste; M para as melhorias. **Risco:** B (modelo só sugere; nada é apagado).
- **Teste:** o próprio teste de qualidade; mais o teste de ida e volta do JSON que já existe.

### 2.4 Hibernação por padrão de uso, não só por relógio (proposta M2)
Hoje (`hibernate.rs`): descarrega aba parada há mais de `hibernateMinutes` (15), exceto ativa, fixada e em tile; tick de 30 s. Não considera som, formulário aberto, tipo de site nem memória.

**Política nova, em camadas (cada camada é pura e testável, no estilo de `due`):**
1. **Proteções** (nunca hibernar): aba tocando som, download em andamento, formulário com texto digitado (script de página avisa "sujo"), chamada de vídeo, aba de IA em uso, painel web, aba em tile. Pede um sinal `audible` e `dirty` ao motor; sem o sinal, vale o comportamento atual.
2. **Probabilidade de volta por host:** guardar localmente, por host, as últimas 20 "folgas" (tempo parado antes de a pessoa voltar à aba). Hiberna quando o tempo parado passa do percentil 80 das folgas daquele host (mínimo 3 min, máximo o `hibernateMinutes`). E-mail e chat voltam rápido: ficam. Documentação de referência e notícias quase nunca voltam: saem cedo. Sem histórico do host: usa o relógio atual.
3. **Pressão de memória:** acima de um teto (padrão 70 % da RAM livre ou 2 GB do Tandem), hiberna a aba de maior custo e menor probabilidade de volta primeiro, uma por tick, até baixar. `memory.rs` já mede.
4. **Arrependimento como sinal:** se a aba hibernada foi reaberta em menos de 2 min, o host ganha "proteção" por um tempo (dobra a folga). Isso corrige a política sozinha.

**Avaliação offline (replay):** gravar, só localmente e só se a pessoa ligar, um log de eventos `(ts, aba, host, ativou/saiu/som)`. Um teste reproduz o log contra a política e mede dois números: **MB·minuto economizados** e **arrependimentos** (voltou em menos de 2 min). Fixture sintética em `hibernate.rs` com 3 perfis (trabalhador de e-mail, estudante, pesquisador com 40 abas). Portão: arrependimentos <= 5 % das hibernações e economia >= a do timer fixo de 15 min.

- **Por que importa:** cada aba hibernada economiza ~46 MB (Chromium) ou ~70 MB (Servo) e o usuário não percebe nada; hibernar errado faz perder o lugar na página e irrita.
- **Arquivos:** `hibernate.rs`, `tabs.rs` (`hibernate_idle`, `unload`, `Candidate`), `memory.rs`, `settings.rs`, `webview2_ext.rs` (sinal de som e formulário sujo), `settings.js`.
- **Esforço:** M (camadas 1 e 3 são S; camada 2 e o replay são o resto). **Risco:** M (perder dados digitados se a proteção falhar: por isso o sinal "sujo" vem antes e a política nova fica atrás de opção até o replay passar).
- **Teste:** testes unitários puros por camada; teste de replay com as 3 fixtures; manual no app real: digitar em formulário, esperar, conferir que a aba não hibernou.

### 2.5 Explicar e desfazer (S, interface)
Dica da aba sugerida: "Sugerido por: github, rust. Desfazer". Um clique desfaz e chama `unlearn`. **Por que:** confiança do usuário; sem explicação o grupo automático parece mágica. **Arquivos:** `tabs.js`, `state.rs` (campo `why`), `grouping.rs` (`predict` devolve os tokens decisivos). **Esforço:** S. **Risco:** B. **Teste:** unitário dos tokens devolvidos; ui-drive.

---

## 3. Desempenho: o que `docs/PERFORMANCE.md` ainda não cobre

As 5 otimizações do doc de baseline (início, hibernação por memória, roteador leve/pesado, custo da UI, `TrySuspend`) continuam valendo e entram no checklist como estão; aqui só o que falta.

### P1. Achar onde estão os 4,8 s antes do `main()` (primeiro de tudo)
- **Achado:** cerca de 770 ms dentro do processo e cerca de 4,8 s antes do `main()`. Hipótese: o antivírus examinando o exe de 116 MB na criação do processo.
- **Como confirmar sem mexer na proteção da pessoa:** (a) gravar um rastro com `wpr -start CPU -start FileIO` ou Process Monitor do clique até a primeira janela e olhar onde o processo espera (imagem carregando, `MsMpEng.exe` lendo o exe); (b) comparar o tempo de um exe de 5 MB qualquer na mesma máquina; (c) comparar o `tandem.exe` depois de reduzido (P2); (d) em máquina de teste, não na do usuário, rodar com a exclusão do Defender para a pasta e comparar. **Pedir autorização do usuário antes de (d).**
- **Se for o antivírus:** o tamanho é o fator controlável, então P2 e P3. Assinatura Authenticode ajuda na reputação do SmartScreen, mas custa dinheiro: decisão do usuário.
- **Se não for:** suspeitos de carga do processo: tabelas de relocação de um exe gigante, DLLs carregadas na partida (WebView2Loader, GL), inicializadores estáticos do Servo. O rastro mostra qual.
- **Esforço:** S. **Risco:** B. **Teste:** `scripts/bench.ps1` (coluna Início) antes e depois, mediana de 6 execuções.

### P2. Encolher o exe (perfil de release)
Hoje `Cargo.toml` só tem `[profile.release] debug = false`. Ou seja: otimização 3, sem LTO, 16 unidades de compilação, desenrolar de pânico, símbolos mantidos. Propostas, uma por commit, **medindo exe e desempenho a cada uma** (`bench.ps1` e tamanho do arquivo):

| Mudança | Efeito esperado | Risco |
|---|---|---|
| `strip = "symbols"` | tira tabelas de símbolos; reduz o arquivo sem custo de execução | B (stack traces de pânico ficam sem nomes; guardar o `.pdb` à parte) |
| `lto = "thin"` depois `"fat"` | remove código morto entre crates; reduz bastante, tira ganho de velocidade | B, mas a compilação fica 2x a 3x mais lenta |
| `codegen-units = 1` | mais otimização e menos código duplicado | B, compilação mais lenta |
| `panic = "abort"` | tira o código de desenrolar | **M**: se Servo, wry ou o nosso código usam `catch_unwind` para sobreviver a pânico numa aba, uma aba quebrada derruba o navegador. Procurar `catch_unwind` e ler o tratamento de pânico antes; se houver, não usar |
| `opt-level = "s"` ou `"z"` | arquivo menor, mas o Servo (layout e script) fica mais lento | **M**: só aceitar se o benchmark de páginas não piorar mais que ~5 % |
| `opt-level` por pacote (`[profile.release.package.servo]`, etc.) | tamanho no que pesa, velocidade no que importa | M |
| `cargo bloat --release --crates` (só medir) | mostra quais crates ocupam os 116 MB | B |

Meta: abaixo de 70 MB só com perfil; abaixo de 30 MB com P3. **Arquivos:** `Cargo.toml` (raiz e/ou `app/Cargo.toml`). Os `Cargo.lock` e a CI não mudam. **Esforço:** S. **Teste:** tamanho do arquivo, `cargo test --release`, bench de 4 páginas, abrir o app real e navegar 2 min. (Compilação só com janela oculta e depois que o toolchain for consertado.)

### P3. Tirar o Servo do exe principal
O Servo é o grosso do arquivo. Três caminhos, do mais barato ao mais caro:

1. **Build "leve" por feature (M, recomendado):** recurso Cargo `servo` ligado por padrão; sem ele, `servo_engine.rs`, `ServoHost` e o roteador compilam como stubs e todas as abas vão para o Chromium. Gera um `tandem-lite.exe` (dezenas de MB), útil para medir quanto do atraso é tamanho (P1) e como opção de instalador para quem não quer o Servo. **Risco:** B a M: muitos `#[cfg]` em `tabs.rs` (grande) e `factory.rs`.
2. **Servo em DLL carregada sob demanda (L):** `tandem_servo.dll` com interface C estável (`create_view`, `navigate`, `paint`, `event`...), carregada com `LoadLibrary` na primeira aba Servo. O exe fica pequeno e o antivírus examina a DLL só quando precisa. **Risco:** M a A: ABI do Rust não é estável (só C), o contexto GL e o laço de eventos (winit) precisam atravessar a fronteira, versões do exe e da DLL têm de andar juntas.
3. **Servo em processo separado (L, fora da fase 3):** isola falhas e memória, mas exige compartilhar a superfície de renderização entre processos (textura compartilhada do D3D/GL) e IPC de eventos. Só vale se o isolamento de falha virar prioridade.

**Recomendação:** fazer o caminho 1 na fase 3 e decidir o 2 só depois dos números de P1 e P2.

### P4. Cache do motor do bloqueador (S a M)
`blocker.rs` e `filter_lists.rs` parseiam EasyList e EasyPrivacy ao ligar e ao iniciar. A crate `adblock` serializa o motor já compilado. Gravar o binário ao lado das listas e carregá-lo na partida corta o tempo e o pico de memória; reconstruir só quando a lista mudar. **Risco:** B (se o arquivo estiver corrompido, cair para o parse). **Teste:** medir `Browser::new` com e sem cache; teste unitário de ida e volta; lista alterada invalida o cache.

### P5. Restaurar sessão sem pagar tudo na partida (S)
Ao restaurar 30 abas, criar motor só para a ativa; as outras entram já como hibernadas e carregam no primeiro clique (a infraestrutura `hibernated` existe). **Risco:** B. **Teste:** sessão de 20 abas: contar processos e memória 20 s depois da primeira janela.

### P6. Memória do WebView2 além do `TrySuspend` (S)
`TrySuspend` já está nas 5 do doc base. Acrescentar `MemoryUsageTargetLevel = Low` em abas fora de vista (API separada do WebView2, reduz o working set sem suspender). **Risco:** B. **Teste:** bench de 5 abas, memória privada total.

### P7. Teto de memória por aba Servo (M)
Servo roda dentro do `tandem.exe` sem isolamento: uma página pesada (news = 494 MB) pesa no processo todo. Medir a memória por aba Servo (já há `memory.rs`) e, passando de um teto, oferecer "esta página pesa muito, abrir no Chromium?" (ou trocar sozinho, com a regra aprendida). Une com a política "leve para Servo, pesado para Chromium" do doc base. **Risco:** M (trocar a aba perde o estado da página). **Teste:** abrir uma página pesada de teste e conferir a troca e a regra.

### P8. Portão de regressão no bench (S)
`scripts/bench.ps1` leva ~25 min, então não entra no `cargo test`. Criar uma versão curta (2 páginas, 3 execuções) que falha se tamanho do exe, início ou memória piorarem mais de 10 % contra um arquivo `bench-baseline.json`. **Risco:** B. **Teste:** rodar nele mesmo.

---

## 4. Plano de compatibilidade do Servo: YouTube, WhatsApp Web, GitHub

**Aviso de honestidade:** não rodei nada agora. As avaliações abaixo são hipóteses de engenharia baseadas no que o Servo costuma suportar e no que cada site exige; a matriz de P4.1 é que decide. O `CHROMIUM_HOSTS` de `router.rs` já manda YouTube e WhatsApp Web ao Chromium, e o bench carregou github.com no Servo (298 MB, mas não confirmamos que carregou por completo).

| Site | O que o site exige | Realista hoje no Servo | Decisão |
|---|---|---|---|
| **YouTube** | MediaSource (MSE) para o player, vídeo VP9/AV1/H.264 e áudio Opus/AAC, grandes frameworks web components, muito JS | Páginas de busca e de canal podem desenhar; o **player provavelmente não toca** (MSE e codecs são o ponto fraco). Quem entra só para ver vídeo ficaria sem vídeo | **Manter no Chromium sempre.** Não vale experimento |
| **WhatsApp Web** | Service worker, IndexedDB grande, WebCrypto, WebAssembly, WebSocket, Notifications, e checagem de navegador suportado | Muito provável falhar já no login (checagem de navegador e service worker) e, se passasse, o armazenamento criptográfico é frágil | **Manter no Chromium sempre.** Também é aba que precisa ficar viva (notificações) |
| **GitHub** | Páginas servidas por HTML, melhorias com Turbo e web components (`custom elements`), editor de código e diffs em React nas telas de edição | **Leitura** (repositório, arquivo, issue, README) é o caso mais promissor e hoje já cai no Servo | **Servo para leitura; Chromium para login, edição, revisão de PR e Actions**. Aceitar experimento controlado |

### P4.1 Matriz de compatibilidade (M)
- **O quê:** um script (`scripts/compat.ps1`, modelo em `capture.ps1`) que abre uma lista de URLs de teste em cada motor, com janela oculta, e grava para cada uma: captura de tela dos dois motores lado a lado, erros do console, tempo até o primeiro desenho, e um conjunto de verificações simples (a página tem texto? passou de N elementos? tem imagem?). Lista de URLs de cada site: YouTube (início, busca, `/watch`), WhatsApp Web (tela de QR), GitHub (início, repositório, arquivo, issue, PR, login). Resultado vira `docs/COMPAT-SERVO.md` com verde, amarelo ou vermelho por página.
- **Por que importa:** troca opinião por evidência e dá ao roteador uma lista que vem de medição, não de palpite.
- **Arquivos:** `scripts/compat.ps1` (novo), `scripts/ui-drive.mjs` (reaproveitar), `docs/COMPAT-SERVO.md`.
- **Esforço:** M. **Risco:** B (só lê). **Teste:** rodar contra example.com e uma página sabidamente quebrada no Servo (deve sair vermelha).

### P4.2 Queda automática para o Chromium (M)
- **O quê:** o roteador hoje decide só pelo endereço. Acrescentar sinais de falha da aba Servo: nenhum desenho em N segundos, pânico ou queda do motor, API ausente avisada por um script de sondagem (`typeof MediaSource`, `navigator.serviceWorker`, `indexedDB`), erro de console em excesso. Ao disparar, `swap_engine` na mesma aba e `rules.remember(url, Chromium)` para o site. O usuário vê só a página funcionando, sem aviso técnico (ver Princípios no ROADMAP).
- **Arquivos:** `router.rs`, `rules.rs`, `tabs.rs` (`swap_engine`), `servo_engine.rs` (eventos de erro), `commands.rs` se houver comando novo (docs/IPC.md).
- **Esforço:** M. **Risco:** M (laço de trocas: limitar a uma por aba e por site; e perder estado da página, portanto trocar cedo).
- **Teste:** unitários puros do decisor (sinais entram, motor sai); página local de teste sem `MediaSource` deve cair para o Chromium sozinha.

### P4.3 Lista fixa vem da matriz (S)
Depois de P4.1, `CHROMIUM_HOSTS` passa a ter um comentário por entrada apontando para a linha da matriz; entrada que passar a dar verde é candidata a sair. GitHub entra como "Servo só em leitura" via regra de caminho (`/login`, `/settings`, `/pull/*/files`, `/actions` vão ao Chromium) **só se** a matriz mostrar verde. **Risco:** B.

---

## 5. Ordem recomendada

Primeiro o que mede (P1, fixtures), depois o que muda comportamento. A lista com caixas está na Parte 7 do `docs/ROADMAP.md`.
