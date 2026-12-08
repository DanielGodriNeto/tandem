# Modo IA (agentes no Godri)

Objetivo: qualquer IA (Claude Code, scripts, outros agentes) controla o Godri por uma CLI, num espaço próprio, e devolve o controle ao humano quando precisa (captcha, dado pessoal, pagamento).

## Decisão do usuário (2026-12-08)
Abas de IA usam **os logins do usuário** (mesmo perfil de cookies). Por isso as proteções abaixo são obrigatórias.

## Arquitetura
```
IA ──> godri-cli (godri.exe agent ...) ──named pipe \\.\pipe\godri-agent──> núcleo Godri
                                                       │ token obrigatório
                                                       ▼
                                   workspace "Agentes" (só ele é controlável)
```
- Transporte: named pipe local com ACL só do usuário atual; nunca porta TCP.
- Autenticação: token aleatório de 32 bytes em `%APPDATA%\Tandem\agent.token` (criado ao ligar o Modo IA, ACL só do usuário). Toda requisição leva o token; comparação em tempo constante.
- Protocolo: JSON por linha. `{token, cmd, args}` → `{ok, data | error}`.

## Comandos (v1)
`open <url>` (cria aba em Agentes) · `tabs` · `goto <id> <url>` · `read <id>` (texto/árvore acessível) · `click <id> <seletor>` · `type <id> <seletor> <texto>` · `eval <id> <js>` (só abas Agentes) · `screenshot <id> <arquivo.png> [--force]` · `wait <id> <seletor|load>` · `close <id>` · `handoff <id> <motivo>` (pausa e chama o humano) · `status <id>` (inclui `waiting_human`).

## Proteções (checklist de segurança)
- [x] Só abas do workspace "Agentes" aceitam comandos; abas do usuário são invisíveis para a IA.
- [x] Token obrigatório; pipe sem acesso de outros usuários; sem TCP.
- [x] Indicador visível: badge "IA" nas abas e barra com botão **Parar IA** (revoga a sessão e fecha o pipe até reabrir).
- [x] Log de ações em `%APPDATA%\Tandem\agent.log` (comando, aba, host; nunca texto digitado, cookies ou conteúdo de campos de senha).
- [x] Handoff automático: campo de senha, cartão, captcha detectado ou página de pagamento → IA recebe `waiting_human`; humano resolve e clica "Devolver para a IA".
- [x] `type` recusa campos `password` e de cartão (autocomplete cc-*).
- [x] Downloads vindos de abas Agentes pedem confirmação (caixa Sim/Não, padrão Não).
- [x] Opt-in: o Modo IA vem desligado (`agentMode`, Configurações > IA). Desligado, o pipe responde `disabled` e fecha a conexão.
- [x] `eval` pede confirmação por site ("Permitir que a IA execute scripts em <site>?", padrão Não). A resposta Sim fica em `agentEvalHosts` e pode ser revogada em Configurações > IA.
- [x] Antes da 1ª navegação da IA a um site onde você tem cookies (ou a qualquer site novo, se não der para checar), o Godri pergunta (Sim/Não, padrão Não); vale até reiniciar.
- [x] `open`/`goto` recusam localhost, IPs privados, loopback, link-local, nomes sem ponto e `.local`/`.lan`/`.internal` (`blocked_host`), e se o DNS resolver para a rede local. Cada navegação de uma aba da IA, redirecionamentos incluídos, passa por um filtro do WebView2 (NavigationStarting) que cancela esses destinos. Limite: o filtro só vê a URL, então rebinding de DNS entre a checagem e a conexão e requisições de subrecursos ou `fetch` não são cobertos.
- [x] Antes de todo comando que toca a página, o Godri lê o `location.href` real da página (não o último valor que o navegador informou): host privado ou ainda não aprovado (redirect, link, navegação interna) interrompe o comando e a aba volta para about:blank.
- [x] `eval` fica preso ao host aprovado: o script injetado confere `location.hostname` e recusa (`eval_denied`) se a página mudou de host.
- [x] `eval` roda com guarda: escritas em campos de senha e cartão (`value`, `setRangeText`, `setAttribute`, `execCommand`) lançam erro. Limite: um script pode contornar a guarda por caminhos que ela não cobre (por exemplo `fetch` direto com a sessão).
- [x] "Devolver para a IA" libera só o motivo tratado e só naquela URL; qualquer mudança de URL (inclusive pushState/hash) rearma a detecção.
- [x] Detecção ampliada: dicas de senha/cartão em português e espanhol, autocomplete, nome/id/aria-label, iframes de mesma origem e iframes de provedores de pagamento/captcha.
- [x] Banner com texto fixo do Godri ("A IA pediu sua ajuda nesta aba"); o motivo da IA aparece à parte como "Mensagem da IA (não verificada)", em texto puro, até 140 caracteres. A aba da IA não é trazida à frente sozinha: aparece um aviso.
- [x] Máximo de abas da IA (padrão 8, `agentMaxTabs`): acima disso, `too_many_tabs`.
- [x] Limite de taxa (20 comandos/s) só depois da autenticação; 3 falhas de autenticação fecham a conexão; linha máxima de 64 KB (resposta e desconexão); conexão ociosa por 60 s é fechada; "Parar IA" cancela passos em andamento.

## Uso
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
Saída: uma linha JSON; código de saída 0 quando `ok`, 1 quando não. Com o Godri fechado: `{"ok":false,"error":"godri_not_running"}`.

Erros do protocolo: `unauthorized`, `revoked` (depois de "Parar IA"), `rate_limited`, `no_such_tab` (aba fora de Agentes também cai aqui), `waiting_human` (com `reason`), `not_found`, `unsupported`, `timeout`, `disabled` (Modo IA desligado), `blocked_host`, `eval_denied`, `denied_by_user`, `too_many_tabs`, `tab_create_failed`, `cancelled`. `type` recusa campos de senha e de cartão.

Detalhes que valem saber:
- O exe usa `windows_subsystem="windows"`. O CLI anexa o console do chamador, mas o PowerShell não espera exes GUI: use `Godri.exe agent ... | Out-String` ou Start-Process com `-Wait` e `-RedirectStandardOutput`.
- A detecção automática (senha, cartão, captcha, URL de pagamento) roda antes de cada comando que toca a página e no `status`. Ela não vigia a página sozinha.
- `eval` falha em páginas com CSP que bloqueia `eval`.
- `screenshot` salva um PNG da aba (WebView2 `CapturePreview`). O caminho tem de ser absoluto, local, terminar em `.png`, sem `..` nem compartilhamento de rede. Arquivo existente dá `file_exists`, a menos que use `--force`. Sem caminho: `file_required`.
- Campos em shadow DOM e dentro de iframes de outra origem não são inspecionados (só os provedores de pagamento/captcha conhecidos disparam handoff).
- Conexões ociosas por 60 s são fechadas (limite de 16 ao mesmo tempo).
- Antivírus que executam programas novos numa sandbox (visto com Avast) rodam o CLI duas vezes: `open` e `click` se repetem. Libere a pasta de instalação do Godri no antivírus.

## Pendências de desenho
- Abas Servo não têm screenshot/eval iguais ao Chromium; v1 força abas Agentes em Chromium.
