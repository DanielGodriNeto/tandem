# Guia do Tandem

Este guia mostra os recursos prontos do Tandem.
Quando um recurso é parcial, o item diz o que falta.
Os atalhos são os padrões. Você pode mudá-los em Configurações > Atalhos.

## Abas

### Barra de abas
- Arraste uma aba para mudar a ordem.
- Fixe uma aba pelo menu dela, em "Fixar aba".
- Abas fixadas não fecham com "Fechar outras abas" nem com "Fechar abas à direita".
- Mude a posição em Configurações > Abas > "Posição das abas".
- Opções: topo, embaixo, esquerda e direita. Esquerda e direita mostram uma lista vertical.

### Grupos e pilhas
- Para agrupar uma aba, use "Mover para grupo" no menu da aba.
- Para criar uma pilha, solte uma aba sobre o meio de outra aba solta.
- Escolha o estilo em Configurações > Abas > "Pilhas de abas".
- Os estilos são "Em linha" e "Dois níveis".
- Na lista vertical, a pilha vira sanfona. Só a pilha ativa fica aberta.
- Para desfazer um grupo, use "Desagrupar abas".

### Organizar lado a lado
- Ctrl+clique nas abas que quer juntar.
- Depois, use "Organizar lado a lado" no menu da aba ou na paleta (Ctrl+K).
- Arraste as divisórias para mudar o tamanho.
- Clique duas vezes na divisória para voltar ao tamanho padrão.
- Clicar dentro de um bloco torna essa aba a ativa. A barra de endereço segue a aba.
- Para desfazer, use "Separar abas lado a lado".
- Salve um layout com "Salvar layout lado a lado…" na paleta.
- Os layouts ficam por espaço de trabalho. Aparecem no painel de janela e na paleta.
- Limite: junte de duas a quatro abas Chromium. Com quatro, a grade fica em 2x2.
- Limite: abas Servo não entram em lado a lado.

### Hibernar abas
- Use "Hibernar aba" no menu da aba, ou "Hibernar aba atual" na paleta.
- Hibernação automática: abas paradas hibernam sozinhas. O tempo é ajustável em Configurações > Abas.
- Limite: a aba ativa não hiberna.

### Ctrl+Tab
- Ctrl+Tab vai para a aba usada antes. Ctrl+Shift+Tab vai para a anterior.
- Segure Ctrl para ver a lista com miniaturas.
- Solte Ctrl para escolher a aba.
- Limite: as miniaturas são de abas Chromium. Outras abas mostram o ícone do site.

### Prévia ao passar o mouse
- Passe o mouse sobre uma aba para ver título, endereço e miniatura.
- As miniaturas vêm do WebView2, em abas Chromium.
- Ficam só na memória, até 40. Nunca são salvas em disco.

### Menu da aba
- Ações: duplicar, copiar endereço, fechar aba, fechar outras, fechar à direita e fechar duplicadas.
- "Fechar aba" tem o atalho Ctrl+W.
- "Fechar abas duplicadas" também está na paleta.

### Silenciar aba
- Clique no alto-falante da aba para silenciá-la.
- Ou use "Silenciar aba" no menu da aba.
- Limite: só abas Chromium. O Servo não tem essa função.
- O silêncio dura até trocar ou hibernar o motor da aba.

### Espaços de trabalho
- Um espaço agrupa abas. Troque de espaço pelo seletor na barra de abas.
- Crie um espaço com "Novo espaço de trabalho" na paleta.
- Mova uma aba com "Mover para espaço" no menu da aba.
- Ctrl+1 a Ctrl+9 vão para a aba de número N no espaço atual. Ctrl+9 vai para a última.

### Sessões
- Abra o painel de janela pelo trilho ou pela paleta, em "Painel de janela (árvore de abas)".
- Salve todas as abas, ou só um espaço, com um nome.
- Abra uma sessão salva ao lado das abas atuais.
- Exclua uma sessão pelo mesmo painel.
- As sessões ficam no arquivo `sessions.json`.

### Reabrir aba fechada
- Use Ctrl+Shift+T ou "Reabrir aba fechada" na paleta.

### Motor da aba
- Clique no selo do motor na barra de endereço para trocar entre Servo e Chromium.
- Páginas internas não têm motor.
- A troca leva os cookies do site junto. O login não cai.

## Barra de endereço

### Sugestões
- Ao digitar, a lista mostra abas abertas, favoritos, histórico e busca.
- Com o campo vazio, a lista mostra páginas recentes.
- A seção "Mais usados" ordena os sites pelo número de visitas.
- Limite: não há sugestões de busca online.

### Apelidos de busca
- Digite o apelido, um espaço e a busca. Exemplo: `g rust`.
- Há cinco mecanismos prontos.
- Crie o seu em Configurações > Barra de endereço e busca > "Mecanismos personalizados".
- Informe o nome, o apelido e o endereço com `%s` no lugar da busca.
- O mecanismo personalizado pode ser o padrão.

### Paleta de comandos
- Abra com Ctrl+K ou F2.
- A paleta busca abas, ações, configurações, favoritos e histórico.

### Abrir em nova aba
- Digite o endereço ou a busca e pressione Alt+Enter.
- Ctrl+T abre uma aba nova.

### Selos
- A barra mostra o selo de segurança, a pílula de zoom e o selo do motor.
- Clique no selo do motor para trocar de motor.

### Ações do site
- Abra pelo botão do site na barra de endereço, ou pela paleta, em "Ações deste site".
- Zoom do site: fica salvo para aquele site.
- Carregar imagens: liga e desliga as imagens. Vale para os dois motores.
- JavaScript: liga e desliga o script. Só em abas Chromium.
- "Redefinir tudo neste site" volta as opções do site ao padrão.
- Limite: não há permissões nem cookies por site.

## Painéis

### Trilho e painel lateral
- O trilho mostra um botão por painel.
- Mude o lado do painel em Configurações > Painéis > "Lado do painel".
- Escolha os painéis visíveis em Configurações > Painéis > "Painéis visíveis".
- Mostre ou oculte o painel com "Mostrar/ocultar painel lateral" na paleta.
- Ajuste a largura arrastando a borda do painel.

### Painéis prontos
- Favoritos: Ctrl+B. Ctrl+D adiciona ou remove a página atual dos favoritos. Pastas de favoritos funcionam.
- Histórico: Ctrl+H.
- Downloads: Ctrl+J.
- Notas: sem atalho. Você escreve notas livres. Limite: não há destaques ligados à página.
- Lista de leitura: sem atalho.
- Janela: sem atalho. Mostra a árvore de abas e as sessões.
- Memória: sem atalho.

### Painéis web
- Abra qualquer site http ou https como painel lateral.
- Limite: até 12 painéis web.
- Adicione um site pelo painel "+", que lista os painéis.
- Cada painel web tem um botão no trilho.
- Os painéis usam o mesmo perfil das abas. O login vale nas duas.
- Zoom: fica salvo para cada painel.
- Layout de celular: alterna para o modo de celular e recarrega a página.
- Badge de não lidas: aparece no trilho quando o título tem um prefixo "(N)".
- Limite: cada painel já aberto continua na memória até fechar o Tandem.

## Página inicial

- Abra com "Abrir página inicial" na paleta, ou pelo botão de casa.
- Atalhos e pastas: arraste um atalho sobre outro para criar uma pasta.
- Arraste um atalho sobre uma pasta para adicioná-lo.
- Abra a pasta para usar os atalhos ou tirar alguns.
- Limite: uma pasta não pode ter outra pasta dentro.
- Widgets: relógio, clima e estatísticas do Tandem.
- Ligue ou desligue os widgets em Configurações > Página inicial.
- O clima usa a cidade de Configurações > Página inicial > "Cidade do clima". Essa cidade vai ao Open-Meteo.
- Listas: favoritos e recentes, com seis linhas cada. Ligue ou desligue em Configurações > Página inicial.
- Fundo: escolha entre texturas. Limite: não há upload de imagem.

## Personalização

### Tema e aparência
- Configurações > Aparência: tema claro, escuro ou do sistema.
- Também em Aparência: cor de destaque, densidade e zoom da interface.
- Densidade "Compacta" reduz a altura de barras e listas.
- Limite: não há editor de tema nem compartilhamento de temas.

### Agendar tema
- Em Aparência, ative "Agendar tema".
- Escolha horários fixos em "Horários do tema".
- Ou ative "Seguir o sol" para trocar no nascer e no pôr do sol da sua cidade.
- O nome da cidade vai ao Open-Meteo. Só o nome e a posição ficam guardados.
- O horário do sol tem margem de alguns minutos. No inverno, em latitudes altas, pode chegar a cerca de dez minutos.
- Em dia de sol constante ou noite constante, o Tandem usa os horários fixos.

### Atalhos de teclado
- Abra Configurações > Atalhos.
- Clique no atalho e pressione a nova combinação.
- Esc cancela. Backspace ou Delete remove o atalho.
- Use Ctrl, Alt ou uma tecla F. Outras teclas não são aceitas.
- Se a combinação já é de outra ação, o Tandem avisa.
- "Restaurar atalhos" volta tudo ao padrão.
- Limite: não há combinações em duas etapas nem atalhos de mouse.
- Limite: fora da lista fixa, o atalho só funciona com o foco na interface do Tandem.

### Gestos do mouse
- Ligados por padrão. Desligue em Configurações > Motores > "Gestos do mouse".
- Segure o botão direito e arraste.
- Para a esquerda: voltar. Para a direita: avançar.
- Para cima: nova aba. Para baixo e depois para a direita: fechar a aba.
- Limite: só em abas Chromium. O Servo não tem gestos.
- Limite: não funcionam dentro de iframes.
- Gestos personalizados e gestos de dois botões (rocker) não existem.

### Configurações
- Seções: Geral, Aparência, Abas, Painéis, Página inicial, Barra de endereço e busca, Motores, Privacidade, IA (agentes), Atalhos e Sobre.
- Pasta de downloads: Configurações > Geral.
- Limite: não há idiomas, proxy, senhas nem sincronização.

## Página

### Bloqueador de anúncios e rastreadores
- Abra Configurações > Privacidade.
- Escolha entre "Desligado", "Só rastreadores" e "Rastreadores e anúncios".
- O escudo na barra de endereço mostra quantos itens foram bloqueados.
- Exceções por site ficam na mesma seção.
- Ao ligar, o Tandem baixa as listas EasyList e EasyPrivacy. Depois, atualiza uma vez por semana.
- Sem a lista baixada, o Tandem usa uma lista pequena embutida.
- No modo "Rastreadores e anúncios", abas Chromium também escondem os espaços vazios.
- Limite: as regras de script ainda não fazem nada. As listas atuais não têm essas regras.
- Limite: abas de IA e painéis web não são filtrados.
- Limite no Servo: esconde elementos só depois do cabeçalho e no fim do carregamento. Vale só para a página principal.

### Modo leitura
- Abra com F9 ou pelo botão da barra.
- Ajuste o texto com A- e A+. Escolha serifa ou sem serifa.
- Limite: só abas Chromium.
- Limite: só mostra imagens https.

### Capturas de tela
- Capture com o botão da barra, ou pela paleta.
- Ctrl+Shift+S captura a página. Ctrl+Shift+A captura uma área.
- Capture a página inteira ou copie a página visível. A cópia também está na paleta.
- Limite da captura inteira: 8000 x 16000 px CSS e 32 milhões de pixels.
- O arquivo PNG vai para `Pictures\Godri`.
- Limite: só abas Chromium. O Servo não captura.
- Limite: não há anotação.

### Localizar na página
- Abra com Ctrl+F. F3 também funciona.
- A barra mostra a contagem de resultados.
- Enter vai para o próximo. Shift+Enter vai para o anterior. Esc fecha.
- Limite: só abas Chromium. O Servo não tem busca na página.

### Imprimir e salvar em PDF
- Ctrl+P abre a caixa de impressão.
- "Salvar como PDF" está no menu e na paleta. O arquivo vai para a pasta de downloads, sem sobrescrever outro.
- Em Configurações, escolha orientação, margens, fundos, papel (A4, Carta ou Ofício), cabeçalho e rodapé.
- Limite: só abas Chromium.

### Notas
- O painel de notas guarda notas livres.
- Limite: não há notas ligadas a trechos da página.

### Menu de contexto
- Clique com o botão direito numa página.
- Abas Chromium: abrir link em nova aba, em segundo plano ou em pilha. Copiar link, salvar imagem, pesquisar seleção e inspecionar.
- Também: voltar, avançar, recarregar, imprimir e as ações de edição.
- Sugestões de ortografia do navegador ainda não foram vistas numa palavra errada.
- Abas Servo têm um menu menor: voltar, avançar, recarregar, link, imagem, pesquisar seleção e edição.
- Limite: o Servo não tem inspetor.

### Barra de status
- Mostra zoom, memória e relógio.
- Ligue ou desligue em Configurações > Aparência > "Barra de status".
- Ou use "Mostrar/ocultar barra de status" na paleta.

### Downloads
- Abra o painel de downloads com Ctrl+J.
- A pasta de downloads fica em Configurações > Geral.

## Modo IA

O Modo IA deixa uma IA controlar abas do espaço "Agentes", pela CLI do próprio Tandem.
Ligue em Configurações > IA (agentes). Com o modo desligado, a resposta é `disabled`.
Os comandos usam o executável `Godri.exe`.

```
Godri.exe agent open https://example.com      # {"ok":true,"data":{"id":3}}
Godri.exe agent tabs
Godri.exe agent read 3                        # título, url e innerText (até ~256 KB)
Godri.exe agent click 3 "a.entrar"
Godri.exe agent type 3 "input[name=q]" "texto"
Godri.exe agent wait 3 load [timeout_ms]      # ou um seletor CSS
Godri.exe agent eval 3 "document.title"
Godri.exe agent handoff 3 "preciso do seu login"
Godri.exe agent status [3]
Godri.exe agent close 3
```

- A saída é uma linha JSON.
- O código de saída é 0 quando `ok`, e 1 quando não.
- Com o Tandem fechado, a resposta é `{"ok":false,"error":"godri_not_running"}`.
- Erros possíveis: `unauthorized`, `revoked`, `rate_limited`, `no_such_tab`, `waiting_human`, `not_found`, `unsupported`, `timeout`, `disabled`, `blocked_host`, `eval_denied`, `denied_by_user`, `too_many_tabs`, `tab_create_failed` e `cancelled`.
- `type` recusa campos de senha e de cartão.
- O CLI anexa o console de quem chama, mas o PowerShell não espera o executável. Use `| Out-String`, ou `Start-Process` com `-Wait` e `-RedirectStandardOutput`.
- `screenshot` salva um PNG da aba. O caminho deve ser absoluto, local e terminar em `.png`.
- Arquivo existente dá erro `file_exists`. Use `--force` para sobrescrever.
- `eval` falha em páginas com CSP que bloqueia `eval`.
- Campos em shadow DOM e em iframes de outra origem não são lidos.
- Conexões ociosas por 60 s são fechadas. O limite é de 16 ao mesmo tempo.
- Antivírus como o Avast podem rodar o CLI duas vezes. Se isso acontecer, libere a pasta de instalação do Tandem.

## Ainda não existe

- Sincronização.
- Senhas.
- Proxy.
- Idiomas.
- Tradução de página.
- Sugestões de busca online.
- Email, calendário e leitor de feeds.
