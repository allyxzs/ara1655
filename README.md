# ARA 1655 — Enzyme Kinetics Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1655 logo">

> See Michaelis–Menten saturation happen.

## What it does

Enzyme Kinetics Lab is a local-first Rust agent for enzyme activity and Michaelis-Menten intuition. It serves a dark premium dashboard (saturation curve plot, accent #38bdf8) with a complete EN/PT/ES interface (English by default, preference saved), a JSON API and a CLI. Zero dependencies, standard library only, no external network, no telemetry.

## Demo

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

![Screenshot](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run it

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

## Tests

```bash
make test    # core logic + trilingual (EN/PT/ES keys, selector, README links)
make check   # tests + deterministic chart diff + demo + example
```

## Privacy

Everything runs on your machine at 127.0.0.1:16550. No data leaves the device; the demo uses fixed fictional data and works fully offline.

## Honest limits

Ideal Michaelis–Menten model: no inhibition, cooperativity or diffusion limits. Teaching intuition, not assay analysis.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
