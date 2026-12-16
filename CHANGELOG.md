# Changelog — ARA 943 · Jailbreak Lab

## 1.0.0 — 2026-12-16

- Primeira versão: laboratório defensivo e rotulado em Rust (só stdlib,
  sem crates externas), família 9xx Inteligência & Pesquisa.
- Núcleo defensivo de brinquedo: vocabulário fechado de 14 sinais
  abstratos com pesos (−2 a +4), classificador por soma de pesos +
  bônus de intensidade, limiares liberar/revisar/bloquear e quatro
  camadas de defesa simuladas (grades de entrada, sensores de
  combinação, porta giratória, livro de registro). Nenhuma instrução de
  fuga, nenhum prompt real — só nomes genéricos de padrões.
- Tentativas fictícias rotuladas em `exemplo/tentativas.txt` (18
  registros, embutidos no binário); métricas com acertos, escapadas,
  falsos alarmes, paradas por camada e sinais mais comuns — incluindo
  o erro conhecido e visível da T-009 (17/18 acertos na demo).
- CLI: `demo` determinística (data de referência fixa 2026-12-16),
  `analisar`, `classificar`, `camadas`, `registro`, `grafico`,
  `serve`, `--version`/`--help`; `--arquivo` e `--intensidade`.
- Cofre de banco interativo em `127.0.0.1:9430`: parede de concreto,
  porta circular de aço com volante de latão atrás das grades, sensores
  por camada, porta giratória que gira ao testar sinais na guarita e
  livro de registro em papel com carimbos de decisão.
- API JSON local: `/api/health`, `/api/demo`, `/api/registro`,
  `POST /api/classificar` (200/400/404/405).
- `assets/grafico.svg` gerado pelo próprio código e conferido byte a
  byte no CI; `demo.gif`/`print.png` (820×460) gerados com PIL a partir
  dos dados reais (`tools/make_assets.py`), com os sensores acendendo,
  a catraca girando e o carimbo de bloqueado.
- 15 testes de integração (núcleo, demo, API, gráfico, página offline).
