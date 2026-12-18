# ARA 1655 — Laboratório de Cinética Enzimática

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1655 logo">

> Veja a saturação de Michaelis–Menten acontecer.

## O que faz

Laboratório de Cinética Enzimática é um agente Rust local e privado (saturation curve plot, acento #38bdf8), com interface completa EN/PT/ES (inglês padrão, preferência salva), API JSON e CLI. Zero dependências, só biblioteca padrão, sem rede externa, sem telemetria.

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

![Print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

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

## Testes

```bash
make test    # core logic + trilingual (EN/PT/ES keys, selector, README links)
make check   # tests + deterministic chart diff + demo + example
```

## Privacidade

Tudo roda na sua máquina em 127.0.0.1:16550. Nenhum dado sai do dispositivo; a demo usa dados fictícios fixos e funciona totalmente offline.

## Limites honestos

Modelo ideal de Michaelis–Menten: sem inibição, cooperatividade ou limites de difusão. Intuição para ensino, não análise de ensaio.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
