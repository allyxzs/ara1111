<p align="center"><img src="assets/demo.gif" alt="ARA 1111 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1111 logo" width="120"></p>

# ARA 1111 — Guia de Movimento Diário

**Uma trilha de caminhada suave em linguagem simples: seu nível, seus minutos, seus dias — um roteiro gradual de 4 semanas com marcos de distância, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1111/actions/workflows/ci.yml/badge.svg)

> ARA 1111 · Guia de Movimento Diário — orienta com linguagem simples sobre movimento diário (família ARA 11xx)

## O que faz

O ARA 1111 orienta o movimento diário em linguagem simples. Você diz seu nível atual (`starting`, `light` ou `regular`), os minutos que tem por dia e os dias por semana; ele monta um roteiro de caminhada simples e gradual de 4 semanas (60% → 75% → 90% → 100% de uma meta suave por nível), distribui os dias de caminhada pela semana com dias de descanso, divide cada caminhada em aquecer / caminhada principal / desacelerar e coloca marcos de distância em 25/50/75/100% com lembretes simples: comece devagar, respire tranquilo, tome água, termine leve.

- Trilha de caminhada turquesa com marcos de distância e números grandes
- Dicas gerais em linguagem simples: começar devagar, aquecer, hidratar, descansar, calçado confortável, parar se doer
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1111](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1111 demo
./bin/ara1111 plan exemplo/rotina.json
./bin/ara1111 grafico assets/grafico.svg
./bin/ara1111 serve   # http://127.0.0.1:11110
make check
```

A CLI também aceita `--lang en|pt|es` (ex.: `./bin/ara1111 demo --lang pt`).

## Demo determinística

```text
ARA 1111 — Daily Movement Guide (demo, 2026-12-17)
level starting · 20 min available · 5 days/week -> target 20 min/walk (warm-up 3 + main 14 + cool-down 3)
schedule: mon tue wed fri sat
- Week 1: 12 min/walk · 60 min/week · ~0.84 km/walk · ~4.20 km/week
- Week 2: 15 min/walk · 75 min/week · ~1.05 km/walk · ~5.25 km/week
- Week 3: 18 min/walk · 90 min/week · ~1.26 km/walk · ~6.30 km/week
- Week 4: 20 min/walk · 100 min/week · ~1.40 km/walk · ~7.00 km/week
- marker 25%: 5 min · ~0.35 km · cue_start_slow
- marker 100%: 20 min · ~1.40 km · cue_finish_easy
```

## Exemplo de entrada

Veja [`exemplo/rotina.json`](exemplo/rotina.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline:

```json
{"level": "starting", "minutes_available": 20, "days_per_week": 5}
```

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1111","porta":11110}` |
| GET | `/api/demo` | plano demo determinístico |
| POST | `/api/plan` | monta plano de `{"level":"starting","minutes_available":20,"days_per_week":5}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Informação geral em linguagem simples apenas — **não é orientação médica**. Este guia **não substitui um profissional de saúde**, **não faz diagnóstico** nem **prescrição individual**. As distâncias são estimativas aproximadas em ritmo leve. Se sentir dor, tontura ou falta de ar, pare e procure orientação profissional.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
