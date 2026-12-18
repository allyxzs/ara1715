# ARA 1715 — Cross Training Circuit Builder

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1715 logo">

> Cada estación en un solo bucle — ningún grupo muscular trabaja dos veces seguidas.

## Qué hace

Crea circuitos de acondicionamiento cross training equilibrados: las estaciones giran los patrones piernas → empuje → tirón → core → cardio (nunca el mismo grupo seguido), los ejercicios escalan con tu nivel, y el plan muestra tiempo total, razón trabajo:descanso, densidad de trabajo, calorías estimadas e índice de equilibrio. La página web incluye un temporizador de estaciones que recorre trabajo, descanso y descanso entre rondas.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, determinística)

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

## Cómo ejecutarlo

```console
./bin/ara1715 serve        # http://127.0.0.1:17150
./bin/ara1715 build exemplo/circuito.json
./bin/ara1715 grafico assets/grafico.svg
make check
```

Solo local: el servidor escucha en `127.0.0.1:17150`. Sin red, sin telemetría, sin dependencias — solo la biblioteca estándar de Rust. La interfaz web es trilingüe completa (selector EN/PT/ES, preferencia guardada en el navegador, inglés por defecto).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1715","porta":17150}` · `GET /api/demo` · `POST /api/build` with the example JSON.

## Pruebas

`make check` ejecuta la suite de pruebas (incluida la cobertura trilingüe de UI/READMEs), regenera el gráfico y lo compara byte a byte, y corre la demo y el comando principal en el ejemplo incluido.

## Privacidad

Todo corre en tu máquina. Tus datos nunca salen de `127.0.0.1`; la única preferencia guardada es el idioma de la interfaz en localStorage.

## Límites honestos

Los datos de la demo determinística son ficticios. Las calorías suponen 70 kg y un MET fijo por nivel; la elección de ejercicios es un conjunto pequeño integrado, no un programa personalizado.

⚠️ Esto es una ayuda de planificación, no consejo médico ni de entrenador. Calienta antes, prioriza la técnica sobre la velocidad y detente si sientes dolor, mareo o malestar en el pecho; habla con un profesional cualificado antes del entrenamiento intenso.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
