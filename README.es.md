# ARA 1655 — Laboratorio de Cinética Enzimática

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1655 logo">

> Mira cómo ocurre la saturación de Michaelis–Menten.

## Qué hace

Laboratorio de Cinética Enzimática es un agente Rust local y privado (saturation curve plot, acento #38bdf8), con interfaz completa EN/PT/ES (inglés por defecto, preferencia guardada), API JSON y CLI. Cero dependencias, solo biblioteca estándar, sin red externa, sin telemetría.

## Demostración

```bash
./bin/ara1655 demo
./bin/ara1655 kinetics exemplo/enzima.json
```

Input (`exemplo/enzima.json`):

```json
{
  "vmax": 100,
  "km": 2.5,
  "substrate": 5
}
```

Output:

```json
{"vmax":100,"km":2.5,"substrate":5,"velocity":66.667,"saturation_percent":66.67,"half_max_at_km":2.5,"curve":[{"substrate":0.625,"velocity":20.00},{"substrate":1.250,"velocity":33.33},{"substrate":2.500,"velocity":50.00},{"substrate":5.000,"velocity":66.67},{"substrate":10.000,"velocity":80.00},{"substrate":20.000,"velocity":88.89}]}
```

![Captura](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1655 serve        # http://127.0.0.1:16550
./bin/ara1655 --version
./bin/ara1655 grafico assets/grafico.svg
make check
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1655","porta":16550}`
- `GET /api/demo` → deterministic offline demo result
- `POST /api/kinetics` → JSON body like `exemplo/enzima.json`, returns the analysis

## Pruebas

```bash
make test    # core logic + trilingual (EN/PT/ES keys, selector, README links)
make check   # tests + deterministic chart diff + demo + example
```

## Privacidad

Todo funciona en tu máquina en 127.0.0.1:16550. Ningún dato sale del dispositivo; la demostración usa datos ficticios fijos y funciona totalmente sin conexión.

## Límites honestos

Modelo ideal de Michaelis–Menten: sin inhibición, cooperatividad ni límites de difusión. Intuición para enseñanza, no análisis de ensayo.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
