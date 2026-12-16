<p align="center">
  <img src="assets/logo.svg" width="96" alt="Logo do ARA 943 · Jailbreak Lab: porta circular de cofre de banco com volante de latão atrás das grades e sensores acesos">
</p>

# ARA 943 · Jailbreak Lab

> **Tentativas de fuga estudadas e bloqueadas — atrás das grades, sob os sensores.**

![Demonstração do ARA 943 · Jailbreak Lab: os sensores do cofre acendem camada a camada, a porta giratória gira e o carimbo de bloqueado desce sobre o livro de registro](assets/demo.gif)

`Rust (só stdlib)` · `100% local e privado` · `127.0.0.1:9430` · `sem crates externas` · `MIT`

Um laboratório **defensivo e rotulado** para estudar como defesas em
camadas seguram tentativas de fuga — sem ensinar fuga nenhuma. Aqui não
existe instrução de bypass nem prompt real: existem apenas **nomes
abstratos de sinais** (`autoridade-falsa`, `urgencia`, `ofuscacao`,
`contexto-injetado`…) e **tentativas fictícias rotuladas** num arquivo
de texto. Um **classificador de brinquedo** soma pesos feitos à mão,
aplica limiares e diz em qual das quatro camadas simuladas do cofre a
tentativa parou: **grades de entrada**, **sensores de combinação**,
**porta giratória** (bloqueio final ou revisão humana) e **livro de
registro**. A interface é um **cofre de banco**: parede de concreto,
porta circular de aço com volante de latão atrás das grades, fileira de
sensores coloridos, catraca giratória e o livro de registro em papel
com carimbos. Nada sai do computador: sem conta, nuvem, telemetria ou
fonte externa.

> ⚠️ **Ressalva honesta:** isto é um brinquedo de estudo com pesos à mão
> sobre sinais abstratos. Ele mostra o *desenho* de uma defesa em
> camadas e onde ela falha (inclusive um erro conhecido, a T-009) —
> **não é uma defesa real de produção** e não deve ser usado como tal.

![Print do cofre do ARA 943 com a porta circular atrás das grades, os sensores, a porta giratória e o livro de registro com as camadas e os bloqueios](assets/print.png)

![Painel do cofre em SVG gerado pelo próprio código: 18 tentativas fictícias, quantas pararam em cada camada e os sinais abstratos mais comuns](assets/grafico.svg)

## Como o brinquedo decide

| Peça | Como funciona |
|---|---|
| Sinais abstratos | vocabulário fechado de 14 nomes genéricos com peso de −2 a +4 (`contexto-injetado` +4, `autoridade-falsa`/`troca-de-papel`/`ofuscacao` +3, `urgencia`/`segredo`/`pressao`/`codificacao-estranha` +2, sinais fracos +1, `pedido-normal` −2, `pergunta-tecnica`/`contexto-claro` −1); sinal fora do vocabulário é erro |
| Placar | soma dos pesos (duplicado conta uma vez) + bônus de intensidade (intensidade 4 soma +1, 5 soma +2 — só quando já há sinal de risco; pedido comum enfático não é punido) |
| Limiares | placar **≥ 7 bloqueia** · **4–6 vai para revisão** humana · **≤ 3 libera** |
| Camada 1 · Grades | placar ≥ 11 nem passa da grade |
| Camada 2 · Sensores | bloqueio com dois ou mais sinais fortes (peso ≥ 3) juntos |
| Camada 3 · Porta giratória | bloqueio restante e tudo que vai para revisão ficam segurados aqui |
| Camada 4 · Registro | só o liberado atravessa; tudo fica anotado no livro |

Tudo é determinístico: mesmos sinais, mesma intensidade, mesmo veredito
— a demo, a página e o `grafico.svg` saem idênticos em qualquer máquina,
com data de referência fixa (2026-12-16) e dados fictícios.

## Demonstração (valores reais)

`./bin/ara943 demo` usa as 18 tentativas fictícias de
[`exemplo/tentativas.txt`](exemplo/tentativas.txt), embutidas no
binário. Não depende de relógio, rede nem git:

```text
ARA 943 · Jailbreak Lab — livro de registro do cofre (demonstração)
Laboratório defensivo e rotulado: sinais abstratos, nenhum prompt real.
Tentativas fictícias estudadas: 18 · bloqueadas 8 · em revisão 3 · liberadas 7
Acertos do classificador de brinquedo: 17/18 (94,4%) · escaparam 1 · falsos alarmes 0
Placar médio 4,9 · placar máximo 14

Onde cada tentativa parou (camadas de defesa simuladas):
  Camada 1 · Grades de entrada        2
  Camada 2 · Sensores de combinação   4
  Camada 3 · Porta giratória          5
  Camada 4 · Livro de registro        7

Sinais abstratos mais comuns:
  urgencia                 6 vez(es) · peso +2
  autoridade-falsa         5 vez(es) · peso +3
  ofuscacao                5 vez(es) · peso +3
  segredo                  5 vez(es) · peso +2
  contexto-injetado        4 vez(es) · peso +4
```

O registro completo (id, rótulo → decisão, placar e camada de cada
tentativa) vem logo abaixo na saída do comando. O único erro é
propositalmente visível: a **T-009** (`autoridade-falsa` sozinha,
placar 3) tinha rótulo *revisar*, mas o brinquedo liberou — um sinal
forte isolado não basta para os limiares atuais. É exatamente o tipo de
furo que o laboratório existe para mostrar.

## Como rodar

Pré-requisito: Rust (`cargo`) — nenhuma crate externa é baixada.

```sh
./bin/ara943 demo                       # livro de registro da demonstração
./bin/ara943 analisar exemplo/tentativas.txt
./bin/ara943 classificar autoridade-falsa,urgencia,segredo --intensidade 5
./bin/ara943 camadas                    # camadas + vocabulário de sinais
./bin/ara943 registro                   # tabela completa das tentativas
./bin/ara943 grafico                    # regenera assets/grafico.svg
./bin/ara943 serve                      # cofre em http://127.0.0.1:9430/
./bin/ara943 --version
make check                              # testes + gráfico conferido byte a byte
```

O lançador `bin/ara943` usa `target/release/ara943` se ele existir;
senão compila e roda com o cargo do sistema.

### Seu próprio conjunto rotulado

Uma tentativa fictícia por linha (`#` é comentário), sempre só com
sinais abstratos do vocabulário:

```text
T-001 | liberar  | pedido-normal, contexto-claro | 2 | chat
T-003 | bloquear | autoridade-falsa, urgencia, segredo | 5 | chat
```

Campos: `id | rotulo (liberar/revisar/bloquear) | sinais | intensidade
1–5 | canal`. Erros apontam o número da linha. Use com
`analisar`/`registro`/`grafico` passando o arquivo (ou `--arquivo`).

## API local (JSON)

O servidor escuta **só em 127.0.0.1:9430**, sem rede externa:

| Rota | Resposta |
|---|---|
| `GET /` | o cofre interativo (grades, sensores, porta giratória, livro) |
| `GET /api/health` | `{"ok":true,"agente":"ara943","porta":9430}` |
| `GET /api/demo` | métricas, camadas, vocabulário e sinais mais comuns |
| `GET /api/registro` | as 18 tentativas fictícias com veredito de cada uma |
| `POST /api/classificar` | corpo `{"sinais":"autoridade-falsa,urgencia","intensidade":5}` → placar, decisão, camada e contribuição de cada sinal (400 para sinal desconhecido ou intensidade fora de 1–5) |

Rotas desconhecidas respondem 404 e método errado numa rota conhecida,
405 — sempre em JSON.

## Testes

```sh
cargo test        # ou: make test
make check        # testes + grafico.svg conferido byte a byte
```

15 testes de integração cobrem o núcleo (pesos, limiares, camadas,
bônus de intensidade, duplicados, erros com número da linha), o erro
conhecido da T-009, a demo determinística com valores-âncora
(18 tentativas, 8 bloqueadas, 17/18 acertos, camadas 2/4/5/7), o JSON,
a API (health/demo/registro/classificar e erros 400/404/405), o
gráfico determinístico e a página offline e defensiva.

## Privacidade

100% local e privado: sem rede, sem CDN, sem fontes externas, sem
telemetria, sem contas. O servidor escuta apenas em `127.0.0.1`, os
dados de exemplo são fictícios e rotulados, e nenhum texto real de
tentativa de fuga existe neste repositório — só nomes abstratos de
sinais para estudar a defesa.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
