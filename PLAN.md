# Tandem — plano de arquitetura

Navegador híbrido: interface própria em Rust, dois motores por baixo.
Servo (Rust) para sites que ele renderiza bem; Chromium para o resto, trocando sozinho.

## Objetivo
- Usar no dia a dia, gastando bem menos memória que o Vivaldi.
- Ser projeto de portfólio em Rust de sistemas.
- Juntar o melhor de Vivaldi, Firefox e Brave numa interface só.

## Arquitetura

```
┌──────────────────── Tandem (processo principal, Rust) ───────────────────┐
│  UI (Slint ou wgpu+egui) : abas, barra, painéis, comandos, temas         │
│  ─────────────────────────────────────────────────────────────────────── │
│  Tab Manager ── Engine Router ── Hibernation ── Session Store            │
│        │              │                                                  │
│        │      ┌───────┴────────┐                                         │
│        ▼      ▼                ▼                                         │
│   Shared State   ServoEngine (libservo)   ChromiumEngine (CEF / WebView2) │
│   cookies, logins,   leve, Rust            compatível, extensões          │
│   histórico, downloads                                                   │
└──────────────────────────────────────────────────────────────────────────┘
```

### Peças
1. **Trait `Engine`**: interface única (navegar, voltar, zoom, eventos, snapshot, suspender).
   Cada aba guarda um `Box<dyn Engine>`. Trocar motor = criar outro e repassar URL + estado.
2. **ServoEngine**: crate `libservo` embutida, renderiza num surface do nosso compositor.
3. **ChromiumEngine**: CEF via `cef-rs` (controle total, suporta extensões MV3 parcialmente)
   ou WebView2 no Windows (mais leve de integrar, extensões limitadas). Decisão na fase 0.
4. **Engine Router** decide o motor por site:
   - lista de compatibilidade (domínios que exigem Chromium: Google Docs, WhatsApp, Netflix...);
   - regras do usuário ("sempre Chromium aqui");
   - detecção em tempo real: erro de JS, página em branco, DRM/WebRTC pedido → troca e lembra;
   - botão manual na barra (selo Servo/Chromium).
   - Toda troca vira dado: a lista se ajusta sozinha com o uso.
5. **Shared State**: um só cookie jar, histórico, senhas e downloads.
   Cookies sincronizados entre motores para o login sobreviver à troca.
6. **Hibernação nativa**: aba parada X minutos → snapshot (imagem + URL + scroll) e o motor é destruído.
   Meta: 40 abas abertas abaixo de 2 GB.
7. **Extensões**: rodam no Chromium. Bloqueador de anúncios nativo em Rust
   (crate `adblock` do Brave) vale para os dois motores.

## Funcionalidades (o melhor de cada um)
- **Vivaldi**: abas verticais, pilhas de abas, tiling (2-4 sites lado a lado), painéis laterais
  (web panels), comandos rápidos (Ctrl+K), notas, temas.
- **Firefox**: containers (identidades separadas), modo leitura, picture-in-picture.
- **Brave**: bloqueio de anúncios e rastreadores nativo, proteção de fingerprint.
- **Próprio**: painel de memória por aba e por motor, selo do motor, regras por site.
- Básico obrigatório: downloads, histórico, favoritos, senhas, perfis, importar do Vivaldi.

## Fases
| Fase | Entrega | Prova |
|---|---|---|
| 0 | Spike: Servo e CEF numa janela Rust, decidir CEF x WebView2 | 2 sites abertos, 1 de cada motor |
| 1 | Janela, abas, barra, trait Engine, troca manual | navegar e trocar motor sem perder URL |
| 2 | Router automático + cookies compartilhados | login no Gmail sobrevive à troca |
| 3 | Hibernação + painel de memória | 40 abas < 2 GB |
| 4 | Downloads, histórico, favoritos, sessão, importar do Vivaldi | uso diário 1 semana |
| 5 | Adblock nativo, extensões no Chromium | uBlock/Tampermonkey rodando |
| 6 | Tiling, painéis, containers, temas, Ctrl+K | paridade com o Vivaldi |

## Riscos e respostas
- Servo ainda quebra em sites pesados → o router existe justamente para isso.
- Dois motores = dois binários grandes → Chromium só sobe quando a primeira aba precisa.
- Extensões só nas abas Chromium → avisar na UI; adblock nativo cobre o principal.
- Segurança: sandbox de processo dos dois motores, atualização automática do CEF
  (falha de segurança do Chromium sai toda semana). Senhas cifradas com DPAPI.

## Mockup
`mockup.html` nesta pasta.
