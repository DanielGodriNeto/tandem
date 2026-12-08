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
- Autenticação: token aleatório de 32 bytes em `%APPDATA%\Tandem\agent.token` (criado na 1ª execução, ACL só do usuário). Toda requisição leva o token; comparação em tempo constante.
- Protocolo: JSON por linha. `{token, cmd, args}` → `{ok, data | error}`.

## Comandos (v1)
`open <url>` (cria aba em Agentes) · `tabs` · `goto <id> <url>` · `read <id>` (texto/árvore acessível) · `click <id> <seletor>` · `type <id> <seletor> <texto>` · `eval <id> <js>` (só abas Agentes) · `screenshot <id> <arquivo>` · `wait <id> <seletor|load>` · `close <id>` · `handoff <id> <motivo>` (pausa e chama o humano) · `status <id>` (inclui `waiting_human`).

## Proteções (checklist de segurança)
- [x] Só abas do workspace "Agentes" aceitam comandos; abas do usuário são invisíveis para a IA.
- [x] Token obrigatório; pipe sem acesso de outros usuários; sem TCP.
- [x] Indicador visível: badge "IA" nas abas e barra com botão **Parar IA** (revoga a sessão e fecha o pipe até reabrir).
- [x] Log de ações em `%APPDATA%\Tandem\agent.log` (comando, aba, host; nunca texto digitado, cookies ou conteúdo de campos de senha).
- [x] Handoff automático: campo de senha, cartão, captcha detectado ou página de pagamento → IA recebe `waiting_human`; humano resolve e clica "Devolver para a IA".
- [x] `type` recusa campos `password` e de cartão (autocomplete cc-*).
- [x] Downloads vindos de abas Agentes pedem confirmação (caixa Sim/Não, padrão Não).
- [x] Limite de taxa (ex.: 20 comandos/s) e tamanho máximo de resposta.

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

Erros do protocolo: `unauthorized`, `revoked` (depois de "Parar IA"), `rate_limited`, `no_such_tab` (aba fora de Agentes também cai aqui), `waiting_human` (com `reason`), `not_found`, `unsupported`, `timeout`. `type` recusa campos de senha e de cartão.

Detalhes que valem saber:
- O exe usa `windows_subsystem="windows"`. O CLI anexa o console do chamador, mas o PowerShell não espera exes GUI: use `Godri.exe agent ... | Out-String` ou Start-Process com `-Wait` e `-RedirectStandardOutput`.
- A detecção automática (senha, cartão, captcha, URL de pagamento) roda antes de cada comando que toca a página e no `status`. Ela não vigia a página sozinha.
- `eval` falha em páginas com CSP que bloqueia `eval`.
- `screenshot` responde `unsupported`: o wry 0.58 não captura a página.
- Campos dentro de shadow DOM ou iframes de outra origem não são inspecionados.
- Conexões ociosas no pipe não expiram (limite de 16 ao mesmo tempo).
- Antivírus que executam programas novos numa sandbox (visto com Avast) rodam o CLI duas vezes: `open` e `click` se repetem. Libere a pasta de instalação do Godri no antivírus.

## Pendências de desenho
- Abas Servo não têm screenshot/eval iguais ao Chromium; v1 força abas Agentes em Chromium.
