# Mapa do Godri

Índice de código: `codegraph init` (pasta `.codegraph/`, local, fora do git). Depois de mudança estrutural: `codegraph sync`.

## Camadas
```mermaid
flowchart TB
  subgraph Janela["Janela Windows (winit)"]
    UI["Interface (WebView2)\napp/ui: abas, painéis, start, settings"]
    Servo["Aba Servo\nservo_engine.rs"]
    Chromium["Aba Chromium\nchromium_engine.rs (wry)"]
  end
  UI -- "IPC JSON (docs/IPC.md)" --> Commands["commands.rs\n(despacha UiCommand)"]
  Commands --> Model["model.rs\nestado completo"]
  Model --> Tabs["tabs.rs\nabas, grupos, workspaces"]
  Model --> Library["library.rs\nfavoritos, histórico, notas, leitura"]
  Model --> Settings["settings.rs"]
  Model --> Downloads["downloads.rs"]
  Tabs --> Factory["factory.rs"] --> Servo & Chromium
  Tabs --> Router["router.rs + rules.rs\nescolhe o motor"]
  Tabs --> Grouping["grouping.rs\nnaive Bayes que aprende"]
  Tabs --> Hibernate["hibernate.rs"]
  Tabs --> Tile["tile.rs
layout lado a lado (2 a 4), divisórias arrastáveis (frações)"]
  Model --> TileLayouts["tile_layouts.rs
layouts salvos por workspace"]
  Model --> WebPanels["webpanels.rs
sites fixados no painel"]
  Tabs --> Panel["views Chromium dos painéis web
ficam vivas em segundo plano (selo de não lidas, zoom, UA de celular)"]
  Chromium --> Keys["shortcut_keys.rs
atalhos do Godri com a página em foco"]
  Chromium --> Gesture["gesture.rs
gestos do mouse (script injetado)"]
  Tabs --> Capture["capture.rs
capturas em Imagens\Godri; página inteira via DevTools (webview2_ext.rs)"]
  Model -- "state JSON" --> UI
  Store["store.rs\n%APPDATA%\\Tandem\\*.json"] --- Library & Settings & Session["session.rs"]
  Protocol["protocol.rs\nhttp://tandem.localhost/ (UI embutida)"] --> UI
```

## Detalhes do lado a lado e dos painéis

- Divisórias: a UI desenha os quadros e as divisórias nas frestas de 6 px; o arraste manda `tile_resize` (silencioso) e o core recalcula as views nativas.
- Foco: o WebView2 avisa `GotFocus`; o core vira `UserEvent::TileFocus` e a aba clicada passa a ser a ativa (a barra de endereço a segue).
- Layouts salvos: URLs e frações em `tilelayouts.json`; abrir um layout cria as abas no workspace ativo.
- Painéis web: cada painel aberto mantém sua view (escondida quando fechada). O selo vem do número no início do `document.title`, como "(3) Chat".
- Captura da página inteira: `Page.getLayoutMetrics` e `Page.captureScreenshot` (`captureBeyondViewport`) por `CallDevToolsProtocolMethod`; a resposta e a área têm teto de tamanho.

## Modo IA
```mermaid
flowchart LR
  IA["IA / script"] --> CLI["Godri.exe agent ..."]
  CLI -- "named pipe + token" --> Pipe["agent/pipe.rs\n(winsec.rs: ACL do usuário)"]
  Pipe --> Proto["agent/proto.rs\nJSON por linha, limites"]
  Proto --> Gate["agent/mod.rs\nopt-in, sites aprovados, bloqueio de rede local"]
  Gate --> Exec["agent/exec.rs\nopen, read, click, type, eval, wait"]
  Exec --> AgentTabs["tabs/agent.rs\nsó o workspace Agentes"]
  Exec --> Rules["agent/rules.rs\nhandoff: senha, cartão, captcha, pagamento"]
  Rules -- "waiting_human" --> UIBar["UI: faixa + Devolver para a IA"]
  Exec --> Log["agent/log.rs\nhora, comando, aba, host"]
```

## Fluxo de uma navegação
```mermaid
sequenceDiagram
  participant U as Usuário
  participant UI as Interface
  participant C as commands.rs
  participant T as tabs.rs
  participant R as router.rs
  participant E as Motor
  U->>UI: digita endereço
  UI->>C: {cmd:"navigate"}
  C->>T: navigate(id, url)
  T->>R: pick_engine(url, regras, política)
  R-->>T: Servo ou Chromium
  T->>E: load(url)
  E-->>T: PageChanged / falha
  Note over T,E: Servo falhou ou página vazia → troca para Chromium, leva cookies, lembra o site
  T-->>UI: onState(state)
```
