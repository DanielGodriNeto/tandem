# Tandem x Vivaldi x Obscura x IA: o que falta

Data: 2026-12-10. Destino: `docs/research/vivaldi-gap.md`.
Método: leitura de README, ROADMAP, OVERNIGHT, IPC, AI-MODE, GUIA, VIVALDI-GAP e feel/feature-gap do repo; busca na web. Onde só havia imprensa secundária, está marcado. "não verificado" = não achei fonte primária nem doc do repo.

Legenda. Tandem hoje: S = sim, P = parcial, N = não (com base nos docs; nenhum item foi testado por mim no app). Esforço: P (até 1 dia), M (1-3 dias), G (uma semana ou mais). Motor: W = WebView2 (Chromium), S = Servo, N = núcleo/UI, sem depender do motor.

Aviso de fontes dos docs: `docs/feel/feature-gap.md` ainda chama o app de Godri e está mais velho que o ROADMAP (ex.: diz que sugestões de busca e senhas faltam; o ROADMAP marca como feitos). Em conflito, valeu o ROADMAP/OVERNIGHT.

---

## Parte 1. Vivaldi hoje (2026)

Versões: 7.8 (29/01/2026: tiling com arrastar e soltar, abrir link direto em aba lado a lado, grades sem limite, recarga periódica de aba em tile), 7.9 (19/03: auto-ocultar a UI, Follower Tab, melhorias do Mail, salvar mensagens em arquivo), 8.0 (21/05: redesenho "Unified", 6 presets de layout, temas novos; a imprensa destaca "ainda sem IA"), 8.1 (09/07: sem destaque achado, não verificado), 8.2 (03/09: calculadora na barra de endereço, instalar PWA pelo ícone da barra; versão Enterprise anunciada), 8.3 (05/11: bloqueador reconstruído com 4 níveis por site e listas próprias por URL/arquivo, barra de abas vertical expande ao passar o mouse).
Base do restante (lista oficial de recursos): abas (pilhas de dois níveis, hibernação, tiling), painéis web, workspaces, sessões, Reader view, vídeo em janela flutuante, Dashboard com Mail/Calendário/Notas/Tarefas/Feed, perfis, UI editável (barras de ferramentas, temas compartilháveis), auto-ocultar UI, extensões Chrome, Razer Chroma, Mail unificado, Calendário, Feed Reader, Sync, Notas, Tradução, Histórico visual com estatísticas, Captura, zoom, speed dials, gestos de mouse, atalhos, navegação espacial, Quick Commands, Command Chains, Vivaldia, bloqueador, ocultar banner de cookies, janela privada, gerenciador de senhas, Proton VPN.

## Parte 2. Tabela de lacunas

| # | Feature | Vivaldi | Tandem hoje | Esforço | Motor | Risco segurança/privacidade |
|---|---|---|---|---|---|---|
| 1 | Pilhas de abas (dois níveis) | sim | S (flat, acordeão, dois níveis) | - | N | baixo |
| 2 | Tiling de abas | sim; 7.8 arrasta/solta, grade sem limite, recarga periódica | P (2 a 4 abas, só Chromium; Servo não) | M | W | baixo |
| 3 | Hibernação de abas | sim | S (TrySuspend + descarga, teto de memória, reuso por site) | - | W, S | baixo (histórico de reuso fica local, 500 sites) |
| 4 | Workspaces | sim | S | - | N | baixo |
| 5 | Sessões nomeadas | sim | S | - | N | baixo |
| 6 | Ctrl+Tab com miniatura, prévia ao passar | sim | S | - | W (S só ícone) | baixo (miniaturas só em memória) |
| 7 | Follower Tab (7.9) | sim | N | M | N/W | baixo |
| 8 | Barra de abas editável, vertical que expande ao passar (8.3), botão de abas | sim | P (4 posições; vertical sim; expandir ao passar não verificado) | P | N | baixo |
| 9 | Lixeira / reabrir aba | sim | S | - | N | baixo |
| 10 | Painéis (favoritos, histórico, downloads, notas, janela, leitura) | sim | S | - | N | baixo |
| 11 | Painéis web | sim; aceita extensões nos painéis | P (12 painéis, perfil compartilhado; sem extensões nos painéis) | M | W | médio (perfil logado compartilhado) |
| 12 | Quick Commands | sim | S (Ctrl+K / F2) | - | N | baixo |
| 13 | Command Chains | sim (7.6) | N | M | N | baixo |
| 14 | Calculadora na barra (8.2) | sim | N | P | N | baixo |
| 15 | Apelidos de busca e sugestões remotas | sim | S (sugestões pelo núcleo, desligável, sem envio em janela privada) | - | N | médio (digitação vai ao buscador; já tem opt-out) |
| 16 | Gestos de mouse | sim | P (só Chromium, sem Servo, sem gestos próprios) | M | W | baixo |
| 17 | Gestos de trackpad (7.6, Windows) | sim | N | M | N | baixo |
| 18 | Editor de atalhos | sim | P (sem acordes nem atalhos de mouse; S7 pendente) | M | N | baixo |
| 19 | Navegação espacial | sim (lista oficial) | N | M | W | baixo |
| 20 | Notas | sim; sincroniza | P (painel de texto; sem anexos, sem destaque na página, sem sync) | M | N | baixo |
| 21 | Mail | sim | N (fora de escopo nos docs) | G | N | alto (credenciais, anexos, HTML remoto) |
| 22 | Calendário | sim | N | G | N | médio |
| 23 | Feed Reader | sim | N | M | N | baixo (buscas de rede só do feed) |
| 24 | Tarefas / Dashboard | sim | N | M | N | baixo |
| 25 | Tradução de página | sim (serviço próprio, 108 idiomas, diz não coletar dados) | N (GUIA.md lista como pendente) | G | W, S | médio (texto da página sai do aparelho, salvo modelo local) |
| 26 | Captura | sim | P (página, área, página inteira, copiar; sem anotação; Servo só parte visível) | M | W, S | baixo |
| 27 | Histórico visual com estatísticas | sim | P (painel de histórico; estatísticas não verificadas) | M | N | baixo |
| 28 | Reader view | sim | S (só Chromium) | - | W | baixo |
| 29 | Vídeo em janela flutuante | sim | N (não verificado nos docs) | M | W | baixo |
| 30 | Imprimir / PDF | sim | P (só Chromium; opções de papel feitas) | - | W | baixo |
| 31 | Localizar na página | sim | S (Servo por varredura de texto) | - | W, S | baixo |
| 32 | Temas (editor, compartilhar, agendar) | sim | P (claro, escuro, Vivaldi Dark, destaque, agenda por nascer do sol; sem editor nem compartilhar) | M | N | médio ao importar tema de terceiros (CSS) |
| 33 | Presets de layout (8.0) | sim | N | M | N | baixo |
| 34 | Auto-ocultar a UI (7.9) | sim | N | M | N | baixo |
| 35 | Barras de ferramentas editáveis | sim | N (ordem fixa) | M | N | baixo |
| 36 | Perfis com avatar | sim | N (ROADMAP #14, decisão de arquitetura pendente) | G | W (user data folder), S | alto (isolamento de dados) |
| 37 | Página inicial, speed dials com pastas | sim | S | - | N | baixo |
| 38 | Widgets (clima, privacidade, relógio) | sim | P (clima e relatório pendentes no ROADMAP #17) | M | N | baixo (clima chama MET Norway) |
| 39 | Bloqueador de anúncios e rastreadores | sim; 8.3 com 4 níveis por site e listas próprias | P (3 modos, exceções por site, EasyList/uBlock, metade dos scriptlets; sem redirect, sem lista própria; sem filtro em abas de agente e painéis) | M | W, S | médio (listas baixadas da rede; cache sem verificação) |
| 40 | Ocultar banner de cookies | sim | N (não verificado) | M | W, S | baixo |
| 41 | Senhas | sim | P (nativo do WebView2 ligado; cofre próprio para Servo é o #7B, R4) | G (cofre Servo) | W (S não) | alto |
| 42 | Extensões Chrome | sim | P (instala pelo ID, mostra permissões; sem ícones/popup na barra; roteamento ao Chromium pendente) | M | W | alto (código de terceiros; roda também nas abas do agente) |
| 43 | VPN integrada (Proton) | sim | N | G | N | alto (confiança no provedor) |
| 44 | Janela privada | sim | N (só citada ao desligar sugestões; não verificado) | M | W, S | médio |
| 45 | Permissões por site, só HTTPS, limpar ao fechar | sim | P (só HTTPS feito; os outros dois no branch `p7/s2-privacidade`, sem merge) | P | W, S | médio (apaga dados; exige confirmação) |
| 46 | Sync | sim | N (fora de escopo) | G | N | alto (E2E, chaves) |
| 47 | Instalar PWA (8.2) | sim | N | M | W | médio |
| 48 | Downloads | sim | S | - | W, S | baixo |
| 49 | Ações por site (zoom, imagens, JS) | sim | P (sem permissões e cookies por site na tela) | M | W, S | baixo |
| 50 | Barra de status | sim | S | - | N | baixo |
| 51 | Razer Chroma | sim (Windows) | N | P | N | baixo (baixa prioridade) |
| 52 | Vivaldia (jogo) | sim | N | P | N | baixo (baixa prioridade) |

Contagem: 52 linhas; S = 14, P = 16, N = 22. Lacunas = 38 (16 parciais + 22 ausentes). Duas são curiosidades (51, 52). Vivaldi 8.1 sem destaque achado e ainda sem IA própria; é aí que o Tandem passa na frente.

Lacunas que vêm do motor (não da feature): Servo sem gestos, sem scripts por site, sem tiling, sem senhas, sem mute, sem print, sem PWA; YouTube e WhatsApp Web vermelhos no Servo (`docs/COMPAT-SERVO.md`). Paridade total com o Vivaldi só existe nas abas Chromium. Decisão do dono: quanto trabalho vale gastar para igualar no Servo.

Pendências de qualidade antes de somar feature: quase tudo foi validado só por teste unitário; vários itens "feitos" não foram vistos no app real (OVERNIGHT 2026-12-10). Toolchain e Avast já derrubaram o build uma vez.

## Parte 3. Obscura

**O que é (mais provável):** Obscura = `h4ckf0r0day/obscura`, navegador headless open-source em Rust para agentes de IA e scraping. Fatos da página do projeto (não validei no código):
- V8 embutido para JavaScript, motor próprio de layout/pintura (screenshots e PDF), sem Chromium.
- Servidor CDP (`obscura serve --port 9222`) para Puppeteer/Playwright; domínios: Target, Page, Runtime, DOM, Network, Fetch, IO, Storage, Input e LP (DOM para Markdown).
- `obscura mcp` (stdio ou HTTP) com ferramentas navigate, snapshot, screenshot, PDF, click, fill, evaluate.
- Licença Apache-2.0; binário Windows x86_64 (zip com DLLs ao lado; o Scoop não traz stealth).
- Modo `--stealth` (build com a feature): impressão digital aleatória, `navigator.webdriver=false`, bloqueio de 3.520 domínios.
- Limites declarados: CSS e Web APIs de cauda longa, mídia, fontes; WebGL só preview Linux; interceptação de fetch só do documento principal; corpo de resposta maior que 2 MiB não retido por padrão.
- IPs privados bloqueados por padrão (SSRF), consistente com o `blocked_host` do Modo IA do Tandem.
- Tração: 39,6 mil estrelas segundo a página do GitHub (blogs citam 14 mil ou 21 mil em datas diferentes; número muda). Plugin do Hermes agent e pedido de provedor aberto lá. Cloudflare dizer que o Kitesurf começou como port do Obscura: vem do README, não verificado de forma independente.
- Números de desempenho (51 ms contra 500 ms do Chrome etc.): alegação do projeto, sem método descrito; não verificado.

**Ambiguidade:** busca por "Obscura" + navegador/extensão/privacidade não achou outro navegador, extensão ou projeto de privacidade com esse nome (não exaustivo; "Obscura" também é nome comum de apps de foto/VPN, não pesquisei). Candidata única forte e que combina com "navegador em Rust com IA e agentes": o headless em Rust. Confirmar com o dono. Se ele pensava num produto de privacidade/anti-rastreio, o item vira outro (ver Parte 4, item 10 e bloqueador #39).

**Como integrar (recomendado: sidecar, opt-in, nunca no lugar do Servo/WebView2):**
1. Obscura não tem janela nem compositor; serve como motor sem tela para o workspace "Agentes". Pontos úteis: ler/pesquisar sem abrir WebView2 (barato em memória), página para Markdown (LP) como entrada barata para o assistente de IA, lotes paralelos, MCP pronto.
2. Forma: o núcleo sobe `obscura serve` filho, só em 127.0.0.1, porta aleatória, vida atrelada ao Tandem, com binário fixado por hash. Nova implementação do trait `Engine` (ou um modo "headless" do `agent`) que fala CDP; reaproveita o pipe local com token e todas as proteções do `docs/AI-MODE.md` (handoff, bloqueio de hosts privados, confirmação de eval, limite de taxa).
3. Sem logins do usuário por padrão. Hoje as abas de IA usam o perfil logado (decisão de 2026-12-08); o Obscura dá o caminho "sem cookies" para pesquisa. Quando a página exigir login, o agente pede handoff e abre a aba no Chromium.
4. Não ligar `--stealth` por padrão: contorna anti-bot e é política do dono pedir aprovação explícita para isso; também pode ferir termos de sites.
5. Riscos: CDP sem autenticação (outro processo local pode comandá-lo; a porta de DevTools do Tandem tem o mesmo cuidado: só com variável definida), cadeia de suprimento do binário, projeto jovem, fidelidade menor que a do Chromium (cair para WebView2 se a página vier vazia, igual à queda do Servo no P4.2), "mcp" expondo ferramentas a qualquer cliente local.
6. Esforço: M (sidecar + engine CDP mínima); G se quiser MCP próprio do Tandem expondo as abas reais.

## Parte 4. IA: top 10 priorizadas

Fontes: imprensa e blogs dos fabricantes (a maior parte é secundária e de 2025; preços e disponibilidade mudam). Dependência comum: provedor de modelo configurável (BYOM: Ollama local ou endpoint próprio), chave guardada no Credential Manager, nada no repo.

| # | Feature de IA | Referência | Esforço | Por que nessa ordem |
|---|---|---|---|---|
| 1 | Provedor de modelo (BYOM: local por Ollama ou API) + camada de contexto da aba | Brave Leo BYOM | M | base de tudo; local primeiro combina com o posicionamento de privacidade |
| 2 | Painel assistente: conversar com a página, a seleção e abas abertas | Leo, Gemini no Chrome, Copilot, Dia, Comet | M | maior valor por esforço; já existem painéis e modo leitura |
| 3 | Resumir página, vídeo, várias abas e comparar | Edge Copilot Mode (multi-aba), Comet (contexto entre abas) | M | usa o item 2; o Reader view dá a extração |
| 4 | Proteção contra injeção de prompt e perfil isolado do agente | Brave (agente em perfil isolado, sem páginas internas, sem não-HTTPS), pesquisas de segurança citadas | M | pré-requisito do item 5; diferencial. Tandem já tem handoff, bloqueio de hosts e confirmação de eval |
| 5 | Agente na UI (barra de tarefa, plano visível, parar, handoff) | Comet, Opera Neon "Do", Chrome Auto Browse, Brave | G | o pipe e as proteções existem; falta interface e laço do modelo |
| 6 | Tradução de página local/por IA | (o Vivaldi usa serviço próprio; Chrome/Edge/Brave têm) | G | lacuna #25 e diferencial se for local |
| 7 | Organizar abas e grupos por IA (nome do grupo, fechar duplicadas, limpar) | Brave (organização de abas prevista no roadmap do Leo), Dia | M | já há modelo naive Bayes; estende, sem rede |
| 8 | Omnibox com resposta de IA e comandos em linguagem natural | Ask Brave, Comet | M | usa Quick Commands |
| 9 | Cards/Tarefas: modelos de prompt reutilizáveis e espaços de pesquisa | Opera Neon (Cards, Tasks) | M | baixa complexidade, usa item 1 e 2 |
| 10 | Memória local de trabalho ("retomar") a partir do histórico | Edge Journeys (anunciado) | M | privacidade: só local, apagável com o histórico |

Opcional: página para Markdown e extração de tabelas via Obscura (Parte 3), "Make" (gerar páginas) do Neon: adiar.
Não verificado: nomes exatos e disponibilidade atual de "Dia Skills" e "Edge Actions" (as buscas não os confirmaram); status do ChatGPT Atlas (uma fonte diz encerrado em 09/08/2026, outras ainda listam; incerto).

## Parte 5. (resumo de segurança por onda, ver Parte 8)

Itens R4 (plano + revisão de segurança antes do merge): senhas Servo, extensões, perfis, sync, mail, VPN, qualquer agente com login, tradução na nuvem.

## Parte 8. Ondas (itens que tocam arquivos diferentes rodam em paralelo)

Regras do ROADMAP mantidas: um subagente por frente; commit atômico; `commands.rs`, `docs/IPC.md`, `main.rs` têm um único dono por onda; compilar sempre com janela oculta; APPDATA isolado. Nomes de arquivo abaixo vêm do OVERNIGHT e do ROADMAP; novos módulos são sugestão. Confirmar com o CodeGraph antes de cada frente.

**Onda 0 (série, curta):** fechar o que está aberto: merge de `p7/s2-privacidade` (limpar ao fechar, permissões por site), ícones e popup de extensões (#8), conferência no app real do que só passou em teste unitário, P2/P3/S3-S8 que prendem `settings.js` e `tabs.rs`. Motivo: são os arquivos quentes; resolver antes evita conflito nas ondas paralelas.

**Onda 1: IA e Obscura (4 frentes paralelas, módulos novos):**
- 1A Provedor de modelo + chaves: `ai_provider.rs` (novo), `settings.rs` (só campos de IA). Dona de `commands.rs` e `IPC.md` nesta onda.
- 1B Painel assistente: `ai-panel.js`, `ai-panel.css` (novos), uma linha em `panels.js`. Pede comandos à 1A.
- 1C Obscura sidecar: `obscura.rs` (novo) e o módulo do agente; sem `commands.rs`; doc `docs/OBSCURA.md`.
- 1D Segurança do agente: revisão contra injeção de prompt, perfil isolado, testes (`docs/SECURITY-REVIEW-AGENT.md`), sem código de UI.
Prova: modelo local responde sobre a aba ativa; Obscura lê uma página pública sem cookies; revisor de segurança aprova.

**Onda 2: paridade de UI de baixo risco (4 frentes, arquivos separados):**
- 2A Barra de endereço: calculadora, ícone de instalar PWA, apelidos (`addressbar.js`, `commands.rs` só se a 1A cedeu).
- 2B Layout: auto-ocultar a UI, presets de layout, barras editáveis, editor de tema (`layout.js`, `tokens.css`, `toolbar.css`, `settings.js` por último).
- 2C Teclado e gestos: Command Chains, acordes, gestos de trackpad, navegação espacial (`gesture.rs`, `shortcut_keys.rs`; é o S7).
- 2D Abas: Follower Tab, tiling com arrastar e soltar e grade livre, barra vertical que expande (`tabs.rs`, `tabs.js`, `tabs.css`; sozinha em `tabs.rs`).
Em série depois: janela privada e bloqueio por nível/site (tocam `webview2_ext.rs`).

**Onda 3: produtividade e IA avançada (frentes paralelas por módulo novo):**
- 3A Feed Reader + Dashboard/Tarefas (`feeds.rs`, `feeds.js`, `startpage.js`).
- 3B Resumo multi-aba, organização de abas por IA, Cards/Tarefas (`grouping.rs`, módulo de IA).
- 3C Tradução (modelo local primeiro).
- 3D Agente na UI (usa 1C e 1D).
- 3E Notas v2, histórico visual, captura com anotação (arquivos próprios de painel).

**Onda 4 (R4, exige decisão de arquitetura do dono):** perfis, sync cifrado, Mail e Calendário, VPN, cofre de senhas Servo.

**Onda 5 (pedido futuro do dono):** recursos de outros navegadores (Arc/Dia: espaços e Boosts; Opera: Flow; Edge: coleções, barra lateral; Firefox: contêineres de conta; Brave: Tor e shields) e customização profunda (CSS/JS do usuário, mods). Não pesquisei estes; abrir pesquisa própria depois da Onda 2.

## Fontes

Repo (locais, na raiz do repo): `README.md`, `docs/ROADMAP.md`, `docs/OVERNIGHT.md`, `docs/IPC.md`, `docs/AI-MODE.md`, `docs/GUIA.md`, `docs/VIVALDI-GAP.md`, `docs/feel/feature-gap.md`, `CLAUDE.md`.

Obscura
- https://github.com/h4ckf0r0day/obscura
- https://raw.githubusercontent.com/h4ckf0r0day/obscura/main/README.md
- https://formulae.brew.sh/formula/obscura
- https://dev.to/dibi8/obscura-rust-headless-browser-for-ai-agents-a-14000-stars-a-30mb-memory-85ms-load-a-setup-5a2h
- https://github.com/NousResearch/hermes-agent/issues/15445
- https://www.mindstudio.ai/blog/obscura-headless-browser-scraping

Vivaldi
- https://vivaldi.com/features/
- https://vivaldi.com/blog/desktop/releases
- https://vivaldi.com/blog/vivaldi-on-desktop-7-0/
- https://vivaldi.com/changelog-vivaldi-browser-7-6
- https://vivaldi.com/?p=858916
- https://vivaldi.com/?p=652062
- https://ppc.land/vivaldi-7-8-ships-advanced-tab-tiling-while-major-browsers-chase-ai/
- https://alternativeto.net/news/2026/3/vivaldi-7-9-introduces-customizable-full-screen-mode-follower-tabs-and-mail-improvements
- https://macrumors.com/2026/03/19/vivaldi-7-9-desktop-auto-hide-ui-browsing
- https://vivaldi.com/blog/vivaldi-8/
- https://alternativeto.net/news/2026/5/vivaldi-8-0-introduces-major-design-overhaul-and-new-layout-presets-still-no-ai-features/
- https://www.digitaltrends.com/computing/the-vivaldi-8-0-update-makes-it-harder-than-ever-to-go-back-to-chrome/
- https://vivaldi.com/press/vivaldi-8-2-building-the-browser-the-people-deserve/
- https://vivaldi.com/changelog-vivaldi-browser-8-2
- https://alternativeto.net/news/2026/9/vivaldi-8-2-brings-address-bar-calculator-and-easier-pwa-installation-to-its-web-browser/
- https://www.thurrott.com/cloud/web-browsers/343539/vivaldi-8-3-delivers-a-rebuilt-ad-and-tracker-blocker-more
- https://linuxiac.com/vivaldi-8-3-browser-introduces-more-powerful-ad-blocking/
- https://zeli.app/story/50378398

IA em navegadores
- https://brave.com/blog/ai-browsing/
- https://brave.com/blog/automatic-mode-leo/
- https://brave.com/blog/leo-roadmap-2025-update/
- https://techcrunch.com/2025/09/30/opera-launches-its-ai-centric-neon-browser/
- https://www.thurrott.com/a-i/328065/opera-neon-first-impressions
- https://decrypt.co/333230/this-your-browser-ai-any-questions
- https://www.techrepublic.com/article/news-best-ai-browsers-2026/
- https://dev.to/docdavkitty/the-agentic-browser-landscape-in-2026-comet-atlas-dia-and-the-war-for-the-ai-native-browser-flm
- https://aimultiple.com/ai-browser-security
