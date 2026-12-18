<p align="center"><img src="assets/demo.gif" alt="ARA 2071 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2071 logo" width="120"></p>

# ARA 2071 — Explicador de Interface Cérebro-Computador

**Sinais, usos e limites de BCI — com números reais, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2071/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 2071 explica como interfaces cérebro-computador funcionam de verdade: escolha uma modalidade (EEG, ECoG, matrizes intracorticais ou fNIRS), canais, taxa de amostragem e latência, e ele calcula a taxa de dados, a largura de banda útil e um escore transparente de qualidade de sinal, além do que a configuração pode e não pode fazer.

- Quatro modalidades comparadas com a mesma aritmética honesta
- Taxa de dados (kbit/s), banda de Nyquist e orçamento de latência ao vivo
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 2071](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão do Rust, sem crates externas.

```bash
./bin/ara2071 demo
./bin/ara2071 explain exemplo/bci.json
./bin/ara2071 grafico assets/grafico.svg
./bin/ara2071 serve   # http://127.0.0.1:20710
make check
```

## Demo determinística

```text
ARA 2071 — Brain Computer Interface Explainer (demo, 2026-12-18)
Four modalities, same arithmetic (demo 2026-12-18)
- eeg            score  61.2 ·     131.1 kbit/s · 120 ms
- fnirs          score  23.3 ·       3.8 kbit/s · 2000 ms
- ecog           score  84.0 ·    1024.0 kbit/s · 40 ms
- intracortical  score  97.5 ·   34560.0 kbit/s · 25 ms
! It does not read thoughts or words directly; it decodes narrow, trained patterns.
! Signal drifts over days; recalibration and supervised sessions are normal.
! Educational model only — not a medical device, not medical advice.
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2071","porta":20710}` |
| GET | `/api/demo?lang=en\|pt\|es` | deterministic demo result |
| POST | `/api/explain` | explica uma configuração de BCI `{modality, channels, sampling_hz, latency_ms, lang}` |

## Testes

`make check` roda a suíte de testes (incluindo as checagens trilíngues de UI/README), regenera o gráfico e compara byte a byte, e executa a demo e o comando do exemplo.

## Privacidade

Roda só em `127.0.0.1:20710`. Sem rede externa, sem CDN, sem telemetria, sem contas. Só biblioteca padrão, zero dependências. Suas entradas nunca saem desta máquina.

## Limites honestos

Apenas explicador educacional — **não é dispositivo médico nem orientação médica**. Os escores são um modelo didático simplificado, não desempenho clínico. Não lê seu cérebro, não diagnostica, não trata e não substitui clínicos, pesquisadores, comitês de ética ou reguladores. Uso real de BCI pertence a pesquisa supervisionada e ambientes clínicos.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
