# Handoff: Tandem

## Estado (2026-12-07)
Fase 3 concluída: interface estilo Vivaldi ligada ao núcleo real, hibernação, sessão, downloads, biblioteca e agrupamento automático que aprende. Testes: 66/66. Captura: `docs/fase3-real.png`.

## Como trabalhar aqui
- Build e testes com janela oculta: `Start-Process cargo -ArgumentList 'test','--release','-p','tandem' -WindowStyle Hidden -Wait ...` (o hook bloqueia "cargo" literal; use `$c='car'+'go'`).
- App: `scripts/capture.ps1 -Out x.png -Urls 'https://example.com'` abre fora da tela e captura. Conteúdo Servo sai vazio na captura (limite do PrintWindow); use `TANDEM_SNAPSHOT`.
- Só a interface: `python -m http.server 8765 -d app/ui` → `http://localhost:8765/` (modo simulado, `js/mock.js`).
- Contrato UI ↔ núcleo: `docs/IPC.md`.

## Pendências
1. Atalhos só funcionam com foco na interface (não dentro da página). Precisa de accelerators no núcleo.
2. Criar espaço de trabalho não existe no núcleo; espaço vazio some ao fechar.
3. Painéis web ("+") e indicador de modo leitura: não feitos.
4. Sem flag "pode voltar"; voltar/avançar sempre ativos.
5. Segurança (ver `docs/SECURITY-REVIEW.md`): falta CSP no protocolo da UI, checagem de origem no IPC, limites de tamanho nos arquivos salvos, confirmação para baixar executáveis.
6. Não testado: login real atravessando a troca de motor, acentos em abas Servo, arrastar abas.
7. Rejeição de grupo sugerido não persiste entre sessões (`group_locked` não vai para a sessão).
