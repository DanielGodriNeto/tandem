# Provedor de modelo de IA (BYOM)

O usuário escolhe o modelo: local (Ollama, LM Studio) ou API (compatível com OpenAI, Anthropic). O resto do app usa **uma** chamada, `ai_chat::complete`. Padrão: nenhum provedor (IA desligada). Quem já usa o app não muda nada.

## Interface para as outras frentes (Rust, núcleo)
```rust
// settings: provedor escolhido, ou None (padrão, ou configuração inválida)
let config: Option<ProviderConfig> = model.settings.ai_provider();

// numa thread de trabalho, nunca no laço da UI (bloqueia, até 120 s)
let answer: Result<String, AiError> = ai_chat::complete(&config, &ChatRequest {
    messages: vec![Message { role: Role::System, content: "...".into() },
                   Message { role: Role::User,   content: "...".into() }],
    max_tokens: 512,                  // limitado a 8192
});
```
- `ProviderConfig` é `Clone + Send`: clone na thread da UI e entregue à thread de trabalho.
- `AiError`: `NoProvider`, `MissingKey`, `KeyNeedsHttps`, `NotLocal`, `EmptyRequest`, `Network`, `Status(u32)` (401 costuma ser chave errada), `BadResponse`. Nenhum guarda texto do prompt, da resposta ou da chave.
- v1 não faz streaming (resposta inteira, até 1 MiB). Não há `complete` assíncrono: quem precisa avisar a UI usa um `UserEvent` novo, como as sugestões de busca.
- Testes das outras frentes: `ai_chat::complete_with(config, &MemoryStore, &transport, &req)` aceita um transporte falso.

## IPC para a UI
Comandos `ai_provider_set`, `ai_provider_clear`, `ai_key_set`, `ai_key_clear` (ver `docs/IPC.md`). Em `state.ai` a UI recebe `configured`, `ready` (provedor válido e, se for remoto, com chave), `kind`, `baseUrl`, `model`, `needsKey` e `keyHints` (`"••••1234"` por provedor). A UI nunca recebe uma chave.

## Regras de segurança (checklist)
- [x] Chaves só no Windows Credential Manager (`Tandem/ai/<provedor>`), nunca em `settings.json`, log, trace, Debug, IPC ou estado da UI. `Secret` não tem `Serialize` e o `Debug` esconde o texto. `Settings::from_value` remove qualquer campo extra de `aiProvider` (inclusive uma chave colada por engano).
- [x] A mensagem da UI (`UiBody`) esconde o conteúdo no `Debug`, porque `ai_key_set` carrega a chave.
- [x] Remoto: só HTTPS. HTTP só para IP de loopback literal (127.0.0.0/8, `::1`) ou o nome exato `localhost`. `localhost.evil.com`, `x.localhost` e IPs de rede local são recusados. Ollama e LM Studio só aceitam loopback. Sem usuário/senha, query ou fragmento na URL.
- [x] `localhost` é resolvido uma vez, todos os endereços têm de ser loopback, e a conexão vai para o IP (sem nova resolução).
- [x] A chave nunca vai numa requisição sem HTTPS: chave salva + endereço http = `KeyNeedsHttps`, sem enviar nada. Provedores locais nunca leem chave.
- [x] Sem redirecionamentos (a chave não pode seguir um) e sem cookies. Chave só ASCII imprimível (sem quebra de linha: não forja cabeçalhos). Nome de modelo só `[A-Za-z0-9._:/@-]`.
- [x] Prompts e respostas não são registrados; os erros não carregam texto da rede.
- [x] Configuração inválida ou ausente volta para o padrão (IA desligada), nunca meio aplicada.

## Limites conhecidos
- A UI de Configurações para escolher o provedor ainda não existe (só IPC e estado); a frente do painel assistente a consome.
- Uma UI comprometida pode apontar `base_url` para um servidor HTTPS do atacante e enviar o prompt para lá. A chave só sai se o usuário a salvou para aquele provedor. O token de DevTools (`TANDEM_DEVTOOLS_PORT`) dá acesso à UI: nunca ligar no uso normal.
- A chave fica num `String` normal durante a chamada (não é zerada na memória).
- Sem teste de conexão pela UI ainda.
