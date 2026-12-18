<p align="center"><img src="assets/demo.gif" alt="ARA 2071 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2071 logo" width="120"></p>

# ARA 2071 — Explicador de Interfaz Cerebro-Computadora

**Señales, usos y límites de BCI — con números reales, solo en su máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2071/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 2071 explica cómo funcionan realmente las interfaces cerebro-computadora: elija una modalidad (EEG, ECoG, matrices intracorticales o fNIRS), canales, frecuencia de muestreo y latencia, y calcula la tasa de datos, el ancho de banda útil y una puntuación transparente de calidad de señal, además de lo que la configuración puede y no puede hacer.

- Cuatro modalidades comparadas con la misma aritmética honesta
- Tasa de datos (kbit/s), ancho de banda de Nyquist y presupuesto de latencia en vivo
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 2071](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar de Rust, sin crates externas.

```bash
./bin/ara2071 demo
./bin/ara2071 explain exemplo/bci.json
./bin/ara2071 grafico assets/grafico.svg
./bin/ara2071 serve   # http://127.0.0.1:20710
make check
```

## Demo determinista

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

## Ejemplo de entrada

Vea [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2071","porta":20710}` |
| GET | `/api/demo?lang=en\|pt\|es` | deterministic demo result |
| POST | `/api/explain` | explica una configuración de BCI `{modality, channels, sampling_hz, latency_ms, lang}` |

## Pruebas

`make check` ejecuta la suite de pruebas (incluidas las comprobaciones trilingües de UI/README), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el comando del ejemplo.

## Privacidad

Funciona solo en `127.0.0.1:20710`. Sin red externa, sin CDN, sin telemetría, sin cuentas. Solo biblioteca estándar, cero dependencias. Sus datos nunca salen de esta máquina.

## Límites honestos

Solo un explicador educativo — **no es un dispositivo médico ni consejo médico**. Las puntuaciones son un modelo didáctico simplificado, no rendimiento clínico. No lee su cerebro, no diagnostica, no trata y no reemplaza a clínicos, investigadores, comités de ética ni reguladores. El uso real de BCI pertenece a la investigación supervisada y a entornos clínicos.

## Licencia

MIT © 2026 allyxzs. Vea [LICENSE](LICENSE).
