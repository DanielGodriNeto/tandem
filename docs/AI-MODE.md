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
- [ ] Só abas do workspace "Agentes" aceitam comandos; abas do usuário são invisíveis para a IA.
- [ ] Token obrigatório; pipe sem acesso de outros usuários; sem TCP.
- [ ] Indicador visível: badge "IA" nas abas e barra com botão **Parar IA** (revoga a sessão e fecha o pipe até reabrir).
- [ ] Log de ações em `%APPDATA%\Tandem\agent.log` (comando, aba, host; nunca texto digitado, cookies ou conteúdo de campos de senha).
- [ ] Handoff automático: campo de senha, cartão, captcha detectado ou página de pagamento → IA recebe `waiting_human`; humano resolve e clica "Devolver para a IA".
- [ ] `type` recusa campos `password` e de cartão (autocomplete cc-*).
- [ ] Downloads vindos de abas Agentes pedem confirmação.
- [ ] Limite de taxa (ex.: 20 comandos/s) e tamanho máximo de resposta.

## Pendências de desenho
- Abas Servo não têm screenshot/eval iguais ao Chromium; v1 força abas Agentes em Chromium.
