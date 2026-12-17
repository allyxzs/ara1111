<p align="center"><img src="assets/demo.gif" alt="ARA 1111 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1111 logo" width="120"></p>

# ARA 1111 — Guía de Movimiento Diario

**Un sendero de caminata suave en lenguaje simple: tu nivel, tus minutos, tus días — una rutina gradual de 4 semanas con marcas de distancia, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1111/actions/workflows/ci.yml/badge.svg)

> ARA 1111 · Guia de Movimento Diário — orienta com linguagem simples sobre movimento diário (família ARA 11xx)

## Qué hace

ARA 1111 orienta el movimiento diario en lenguaje simple. Indicas tu nivel actual (`starting`, `light` o `regular`), los minutos que tienes por día y los días por semana; arma una rutina de caminata simple y gradual de 4 semanas (60% → 75% → 90% → 100% de una meta suave por nivel), reparte los días de caminata en la semana con días de descanso, divide cada caminata en calentar / caminata principal / bajar el ritmo y coloca marcas de distancia en 25/50/75/100% con recordatorios simples: empieza despacio, respira tranquilo, toma agua, termina suave.

- Sendero de caminata turquesa con marcas de distancia y números grandes
- Consejos generales en lenguaje simple: empezar despacio, calentar, hidratarse, descansar, calzado cómodo, detenerse si duele
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1111](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1111 demo
./bin/ara1111 plan exemplo/rotina.json
./bin/ara1111 grafico assets/grafico.svg
./bin/ara1111 serve   # http://127.0.0.1:11110
make check
```

La CLI también acepta `--lang en|pt|es` (ej.: `./bin/ara1111 demo --lang es`).

## Demo determinista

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

## Ejemplo de entrada

Ver [`exemplo/rotina.json`](exemplo/rotina.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión:

```json
{"level": "starting", "minutes_available": 20, "days_per_week": 5}
```

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1111","porta":11110}` |
| GET | `/api/demo` | plan demo determinista |
| POST | `/api/plan` | arma un plan desde `{"level":"starting","minutes_available":20,"days_per_week":5}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Solo información general en lenguaje simple — **no es consejo médico**. Esta guía **no sustituye a un profesional de salud**, **no hace diagnóstico** ni **prescripción individual**. Las distancias son estimaciones aproximadas a ritmo suave. Si sientes dolor, mareo o falta de aire, detente y busca orientación profesional.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
