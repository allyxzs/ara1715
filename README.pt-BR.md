# ARA 1715 — Cross Training Circuit Builder

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1715 logo">

> Cada estação num loop só — nenhum grupo muscular trabalha duas vezes seguidas.

## O que faz

Monta circuitos de condicionamento cross training equilibrados: as estações giram os padrões pernas → empurrar → puxar → core → cardio (nunca o mesmo grupo em seguida), os exercícios escalam com o seu nível, e o plano mostra tempo total, razão trabalho:descanso, densidade de trabalho, calorias estimadas e índice de equilíbrio. A página web traz um temporizador de estações embutido que percorre trabalho, descanso e descanso entre voltas.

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

## Como rodar

```console
./bin/ara1715 serve        # http://127.0.0.1:17150
./bin/ara1715 build exemplo/circuito.json
./bin/ara1715 grafico assets/grafico.svg
make check
```

Só local: o servidor escuta em `127.0.0.1:17150`. Sem rede, sem telemetria, sem dependências — só a biblioteca padrão do Rust. A interface web é trilíngue completa (seletor EN/PT/ES, preferência salva no navegador, inglês por padrão).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1715","porta":17150}` · `GET /api/demo` · `POST /api/build` with the example JSON.

## Testes

`make check` roda a suíte de testes (incluindo cobertura trilíngue de UI/READMEs), regenera o gráfico e compara byte a byte, e executa a demo e o comando principal no exemplo incluído.

## Privacidade

Tudo roda na sua máquina. Seus dados nunca saem de `127.0.0.1`; a única preferência guardada é o idioma da interface no localStorage.

## Limites honestos

Os dados da demo determinística são fictícios. As calorias assumem 70 kg e um MET fixo por nível; a escolha de exercícios é um conjunto pequeno embutido, não um programa personalizado.

⚠️ Isto é uma ajuda de planejamento, não orientação médica nem de treinador. Aqueça antes, priorize a técnica sobre a velocidade e pare se sentir dor, tontura ou desconforto no peito; fale com um profissional qualificado antes de treino intenso.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
