# Obscura e o modo stealth

Este documento registra uma decisão de design. A implementação ainda não existe.

## Contexto

O Obscura (projeto open source h4ckf0r0day/obscura) é um navegador headless escrito em Rust. Ele expõe servidores CDP e MCP.

Ele entra no Tandem como motor auxiliar da área "Agentes". Um subagente pequeno o usa para fazer pesquisa na web em massa.

## Decisão

O Tandem terá um toggle global de stealth. Ele vem desligado por padrão.

Quando o usuário liga o toggle, o modo vale para todos os sites. O stealth do Obscura roda normalmente.

Na primeira ativação, o Tandem mostra um aviso explícito:

- o uso é responsabilidade do usuário;
- o uso pode violar os termos de uso de sites;
- o projeto não se responsabiliza.

O toggle só liga depois de um aceite marcado e confirmado. O Tandem registra o aceite localmente, com a data e a versão do texto. Se o texto do aviso mudar, o aviso aparece de novo e exige novo aceite.

## O que o modo faz

O subagente de pesquisa é só leitura. Ele abre páginas, lê o conteúdo e devolve texto.

O texto das páginas chega ao modelo marcado como dado não confiável. A camada ai-guard faz essa marcação.

Mesmo com o toggle ligado, estes limites continuam fixos:

- **Não resolve CAPTCHA.** Ao encontrar um, o agente para e avisa o usuário. Resolver CAPTCHA contorna uma barreira que o site pôs de propósito para separar humanos de robôs. A decisão de seguir fica com uma pessoa.
- **Limita a velocidade por domínio.** O agente espaça as requisições a cada site. Isso evita sobrecarregar servidores alheios e reduz o risco de bloqueio ou abuso.
- **Usa um perfil isolado.** O perfil é novo a cada tarefa e o Tandem o apaga ao fim dela. Nada de uma pesquisa vaza para a próxima, e nenhum rastro da navegação fica no disco.
- **Escuta só em 127.0.0.1.** Os servidores CDP e MCP do Obscura aceitam conexões apenas da própria máquina. Isso impede que outro dispositivo da rede controle o navegador.
- **Fixa o binário do Obscura por hash.** O Tandem confere o hash antes de iniciar o processo. Um binário trocado ou adulterado não roda.
- **Grava log de auditoria só com host e hora.** O log não guarda conteúdo, URL completa nem consulta. Assim ele permite conferir o que o agente acessou sem criar um histórico sensível. O "limpar histórico" apaga esse log.

## O que ele nunca faz

O subagente lida com a internet inteira. Por isso ele é o alvo principal de injeção de prompt. Sem ferramentas de ação, uma injeção não tem o que executar. Cada item abaixo existe por esse motivo.

- **Nunca preenche nem envia formulários.** Enviar formulário é uma ação com efeito no mundo. Uma página hostil poderia induzir o agente a enviar dados ou a agir em nome do usuário.
- **Nunca faz login, nem digita senhas ou dados de cartão.** Credenciais e dados de pagamento não podem passar por um agente exposto a conteúdo não confiável.
- **Nunca baixa nem executa arquivos.** Um download pode trazer código malicioso. A execução daria à página controle sobre a máquina.
- **Nunca lê nem grava arquivos locais.** Uma injeção poderia tentar ler arquivos do usuário e vazá-los, ou gravar um payload no disco.
- **Nunca lê cookies, senhas ou o histórico do usuário.** Esses dados identificam o usuário e dão acesso às contas dele. Uma página hostil não pode ter caminho até eles.
- **Nunca muda configurações do Tandem.** Uma injeção poderia usar essa via para afrouxar as próprias defesas, por exemplo desligar o ai-guard.
- **Nunca usa a sessão nem o perfil do usuário.** Se o agente usasse as sessões logadas, qualquer injeção herdaria o acesso às contas dele. O perfil isolado corta esse risco.

## Riscos aceitos

- O stealth pode violar os termos de uso de sites. O aviso e o aceite deixam essa responsabilidade com o usuário.
- O stealth não garante acesso. Sites podem bloquear o agente mesmo assim.
- Uma página ainda pode tentar injeção de prompt no texto que o agente lê. A defesa é estrutural: o agente não tem ferramentas de ação, e o ai-guard marca o texto como não confiável. Uma injeção bem-sucedida pode, no pior caso, distorcer o texto devolvido.
- O Obscura é um projeto de terceiros. A fixação por hash protege contra troca do binário, mas não contra um defeito na versão fixada.
- O limite de velocidade deixa a pesquisa em massa mais lenta. Aceitamos isso em troca de não sobrecarregar sites.

## Estado

Decisão tomada em 2026-12-10. Não implementada.

A implementação vem depois do merge da frente ai-guard.
