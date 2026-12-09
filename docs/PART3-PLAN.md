# Parte 3: senhas (fase A) e extensões, plano e riscos

Rota R4. Sem crates novos. Commits atômicos, um por entrega.

## Entregas
1. **Senhas fase A.** `ICoreWebView2Settings4`: `IsPasswordAutosaveEnabled` e `IsGeneralAutofillEnabled`.
   Ligados só em abas de usuário (`ViewRole::Tab`), com a opção "Salvar e preencher senhas" (padrão ligado, chave `passwords`).
   Desligados em abas do agente e painéis web. Não existe janela privada no Tandem hoje: a regra fica registrada no código de papel.
   Mudar a opção vale na hora para as abas abertas.
2. **Extensões ligadas.** wry já expõe `with_browser_extensions_enabled`. Todas as views WebView2 (UI e páginas) recebem o mesmo valor,
   porque o WebView2 compartilha um processo e exige opções iguais (mesma regra do `devtools.rs`).
3. **Instalar.** Pasta descompactada e ID da Chrome Web Store. Download com WinHTTP (feature do crate `windows`, já existente).
   SHA-256 pelo BCrypt do Windows. Descompactar com o `tar.exe` do Windows (bsdtar lê zip); não há crate zip no projeto.
   Pré-checagem dos nomes das entradas do zip (sem `..`, sem caminho absoluto, sem `:`).
   Descompacta numa pasta de preparo, lê o `manifest.json`, mostra as permissões numa caixa de confirmação,
   só então move para `%LOCALAPPDATA%\Tandem\extensions\<id>\<versão>` e chama `AddBrowserExtension`.
4. **Tela "Extensões"** em Configurações: listar, ligar/desligar, remover.
5. Ícones na barra e popup: meta opcional, só se sobrar tempo.

## Riscos e controles
| Risco | Controle |
|---|---|
| Extensão é código de terceiros com acesso às páginas | Confirmação nativa com as permissões antes de instalar; nada instala sem clique |
| CRX adulterado ou de outro ID | Cabeçalho CRX3 conferido; ID calculado da chave pública (SHA-256, 16 bytes, a-p) precisa bater com o pedido e com o `crx_id` assinado |
| Zip malicioso (zip-slip, arquivo enorme) | Nomes validados antes de extrair; limite de tamanho do download (64 MB); vigia que mede a pasta durante a extração e mata o `tar` acima de 200 MB (apaga a pasta); preparo numa pasta nova e vazia; nunca executa nada |
| ID digitado vira URL ou caminho | ID aceito só como 32 letras a-p; link da loja reduzido ao ID |
| Senha no log | Nenhum log novo; o Tandem nunca lê nem guarda senha, quem guarda é o Chromium (DPAPI) |
| Comando da UI com caminho | A pasta vem de um seletor nativo no núcleo, nunca de texto da UI para o disco |
| Preencher em frame de terceiro | Comportamento nativo do Chromium (preenche por origem); fora do nosso controle |
| Extensão roda também nas abas do agente (o WebView2 não tem chave por view) | O texto da confirmação avisa quando o modo agente está ligado; sem isolamento por aba |
| Assinatura RSA do CRX | Ver "Limites" abaixo |

## Limites conhecidos
- O download vai por HTTPS do domínio do Google. Se a verificação criptográfica da assinatura RSA do CRX não couber, ela fica
  como pendência; a ligação chave pública / ID é checada.
- Se uma ação do WebView2 só funcionar com o app real, o resultado fica em "não verificado".
