# ARA 807 — Roteiros

![Demonstração do ARA 807: fichas de cena sendo pregadas no quadro de cortiça](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 807: quadro de cortiça com fichas coloridas presas por alfinetes vermelhos">

**Cada cena uma ficha, cada ficha um alfinete.**

Estrutura, diálogos e revisão para cinema e séries, na sua máquina. O
ARA 807 lê roteiros em formato **Fountain** (simplificado), separa cenas,
personagens, diálogos, parentéticos e transições, e devolve o que o
roteirista precisa enxergar: **estatísticas** (falas por personagem, % de
diálogo, páginas estimadas com a regra clássica **1 página ≈ 1 minuto**),
o **mapa de estrutura em 3 atos** com os pontos de virada, e uma
**revisão automática** que aponta cena longa demais, cena sem diálogo,
personagem que some no meio do filme, fala única com nome próprio e
diálogo repetido. Exporta **HTML formatado como roteiro impresso**
(Courier, margens clássicas).

> **100% local e privado.** Sem nuvem, sem conta, sem telemetria: o
> roteiro não sai do seu computador. A interface web é um **quadro de
> cortiça** com fichas coloridas por ato, servido só em `127.0.0.1:8070`.

![Print do quadro de cortiça do ARA 807 com as 9 fichas da demo](assets/print.png)

## O que ele entende do Fountain

- Página de título: `Title:` / `Author:` (ou `Título:` / `Autor:`).
- Cabeçalhos de cena: `INT.`, `EXT.`, `INT/EXT`, `EST.` (ou `.` forçado).
- Personagem em caixa alta (inclusive `MARINA (V.O.)` e acentos: `VÓ LIA`),
  seguido do diálogo; `(parentéticos)` entre parênteses.
- Transições: `CORTE PARA:`, `CUT TO:`, `FADE OUT.` …
- Todo o resto é ação. Linha em caixa alta seguida de linha em branco
  **não** vira personagem — é ação gritada, como deve ser.

As páginas são estimadas pelas linhas formatadas (ação ≈ 60 caracteres
por linha, diálogo ≈ 33; 55 linhas = 1 página). O ato de cada cena vem do
ponto médio dela na paginação: ato 1 até 25%, ato 2 até 75%, ato 3 até o
fim; os pontos de virada são as cenas cujo fim fica mais perto de 25%,
50% (meio) e 75%.

## Exemplos reais (demo offline, valores conferidos)

`./bin/ara807 demo` analisa o roteiro embutido **“O Farol da Maré Baixa”**
(o mesmo de `exemplo/roteiro.fountain`), sem rede:

```text
ARA 807 · Roteiros — demonstração
Roteiro: O Farol da Maré Baixa (de Equipe ARA)
Cenas: 9 · falas: 35 · palavras de diálogo: 410 · de ação: 198 (67,4% diálogo)
Páginas estimadas: 3,8 (≈ 3,8 min de tela, 1 pág. ≈ 1 min)
Falas por personagem: MARINA 15 falas/202 palavras · TOMÁS 12 falas/130 palavras · VÓ LIA 3 falas/28 palavras · CARTEIRO 2 falas/18 palavras · INSPETOR 2 falas/22 palavras · VELHO PESCADOR 1 falas/10 palavras
Estrutura em 3 atos: ato 1 = 2 cenas (0,9 pág.) · ato 2 = 4 cenas (1,9 pág.) · ato 3 = 3 cenas (0,9 pág.)
Pontos de virada: 1º por volta da cena 2 · meio na cena 4 · 2º por volta da cena 6
Revisão:
  - Cena 5 longa demais: 1,1 páginas estimadas (média das cenas: 0,4) — considere dividir.
  - Cena 6 sem diálogo: só ação — é respiro ou esquecimento?
  - CARTEIRO some depois da cena 3 (de 9): personagem esquecido ou saída definitiva?
  - VELHO PESCADOR tem uma única fala (cena 2): vale dar nome a quem fala uma vez?
  - Diálogo repetido 2x (cenas 1, 7): “o farol não apaga sozinho” — bordão intencional ou cópia?
```

A revisão acerta os cinco casos plantados na demo: a cena da lâmpada
(cena 5, 11 falas) concentra o confronto; a cena 6 é só o barco no mar;
o carteiro some depois de entregar o telegrama; o velho pescador fala uma
vez só; e o bordão da vó volta na boca da Marina — intencional, no caso.

![Gráfico gerado pelo próprio código: arco de cenas por ato](assets/grafico.svg)

## Como rodar

Só Rust (stdlib, **nenhuma crate externa** — compila offline).

```bash
./bin/ara807 demo                                   # roteiro embutido
./bin/ara807 analisar exemplo/roteiro.fountain      # o seu roteiro
./bin/ara807 exportar exemplo/roteiro.fountain roteiro.html
./bin/ara807 exportar                               # HTML da demo no terminal
./bin/ara807 grafico                                # regenera assets/grafico.svg
./bin/ara807 serve                                  # cortiça em 127.0.0.1:8070
./bin/ara807 --version
```

## Interface web — o quadro de cortiça

`./bin/ara807 serve` abre em `http://127.0.0.1:8070` o quadro da sala dos
roteiristas: cada cena é uma **ficha** presa por alfinete, **amarela no
ato 1, laranja no ato 2, verde no ato 3**. Arraste as fichas para
reorganizar o filme, clique numa para detalhar, e cole o seu roteiro
Fountain na caixa abaixo para pregar as fichas dele no quadro — com
estatísticas e revisão no painel.

## API JSON (só localhost)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ARA 807 Roteiros"}` |
| `GET /api/demo` | resumo completo da demo (cenas, atos, revisão) |
| `POST /api/analisar` | corpo = texto Fountain → mesmo resumo |
| `GET /api/exportar` | HTML formatado da demo |

## Testes

```bash
make test    # 12 testes: parser, estatísticas, atos, revisão,
             # exportação, gráfico, JSON e rotas do servidor
make check   # testes + gráfico regenerado idêntico byte a byte
make assets  # regenera print.png e demo.gif (PIL)
```

## Privacidade

Tudo local: o servidor escuta apenas em `127.0.0.1`, a demo e os testes
são 100% offline e nenhum roteiro sai da sua máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
