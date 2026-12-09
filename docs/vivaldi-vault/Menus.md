# Menus (V, aba, página, link)

Capturados em 2026-12-09 de um Vivaldi 8 isolado (perfil novo, janela minimizada), pela janela nativa do menu (`PrintWindow`). Medidas em px CSS (captura a 1,5x).

![[31-menu-v.png]] ![[32-menu-pagina.png]] ![[33-menu-link.png]] ![[34-menu-aba.png]]

| Item | Medida |
|---|---|
| Fundo | `#1f1f1f`, sem borda, raio 8 |
| Linha | 28 de altura, 13 de fonte, texto `#e3e3e3` |
| Texto | começa 48 da borda (coluna de ícone sempre reservada) |
| Primeira linha | 13 abaixo do topo |
| Separador | 1 `#5e5e5e` de ponta a ponta, 7 acima e 9 abaixo |
| Menu V | File, Edit, View, Bookmarks, Tools, Window, Help; largura ~127 |

Barra lateral e barra de status (DOM do Vivaldi, medido por CDP): botões 34x34 (barra de status 34x28), raio 8, passo de 37, ícone SVG 28, largura do trilho 41, barra de status 34 de altura.

Como capturar de novo: iniciar o Vivaldi com `--user-data-dir` novo e `--remote-debugging-port`, abrir o menu pelo alvo `window.html` (CDP) e fotografar a janela `Chrome_WidgetWin_*` do processo. Em área de trabalho oculta o Vivaldi não abre (falha de DLL); minimizado funciona.
