# ARA 1715 — Cross Training Circuit Builder

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1715 logo">

> Every station on one loop — no muscle group works twice in a row.

## What it does

Builds balanced cross-training conditioning circuits: stations rotate the legs → push → pull → core → cardio patterns (never the same group back to back), exercises scale with your level, and the plan reports total time, work:rest ratio, work density, estimated calories and a balance score. The web page includes a built-in station timer that walks work, rest and round-rest phases.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, deterministic)

```console
$ ./bin/ara1715 demo
station 1 squat            legs    work 40s rest 20s
station 2 pushup           push    work 40s rest 20s
station 3 band_row         pull    work 40s rest 20s
station 4 plank            core    work 40s rest 20s
station 5 jumping_jack     cardio  work 40s rest 20s
station 6 jump_squat       legs    work 40s rest 20s
station 7 diamond_pushup   push    work 40s rest 20s
station 8 pullup           pull    work 40s rest 20s
3 rounds | total 25:00 | work 16:00 | work:rest 2.0:1 | density 64% | est. 157 kcal
round rest 60s | balance 100/100 | patterns 5/5 | recommendation: balanced
```

## Run it

```console
./bin/ara1715 serve        # http://127.0.0.1:17150
./bin/ara1715 build exemplo/circuito.json
./bin/ara1715 grafico assets/grafico.svg
make check
```

Local only: the server binds to `127.0.0.1:17150`. No network calls, no telemetry, no dependencies — Rust standard library only. The web UI is fully trilingual (EN/PT/ES selector, preference saved in your browser, English by default).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1715","porta":17150}` · `GET /api/demo` · `POST /api/build` with the example JSON.

## Tests

`make check` runs the test suite (including trilingual UI/README coverage), regenerates the chart and diffs it byte-for-byte, and runs the demo plus the main command on the bundled example.

## Privacy

Everything runs on your machine. Your data never leaves `127.0.0.1`; the only stored preference is the UI language in localStorage.

## Honest limits

Deterministic demo data is fictional. Calorie estimates assume 70 kg and a fixed MET per level; exercise choice is a small built-in pool, not a personalised programme.

⚠️ This is a planning aid, not medical or coaching advice. Warm up first, keep technique over speed, and stop if you feel pain, dizziness or chest discomfort; talk to a qualified professional before starting intense training.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
