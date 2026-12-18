# ARA 1427 — Astronaut Training Log

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Treine como um astronauta: carga, recuperação e prontidão em um só anel.

## O que faz

Plano de treino estilo astronauta e registro de prontidão — ARA 1427 (Rust, port 14270, 127.0.0.1 only).
Trilingual interface (EN/PT/ES, English default, saved preference).

## Saída da demo (determinística, offline)

```console
$ ./bin/ara1427 demo
{
  "input": {
    "sleep_h": 7.2,
    "resting_hr": 52,
    "baseline_hr": 50,
    "chronic_weekly_load": 1800,
    "sessions": [
      {
        "type": "run",
        "duration_min": 45,
        "rpe": 7
      },
      {
        "type": "strength",
        "duration_min": 60,
        "rpe": 8
      },
      {
        "type": "bike",
        "duration_min": 50,
        "rpe": 6
      },
      {
        "type": "mobility",
        "duration_min": 30,
        "rpe": 3
      },
      {
        "type": "run",
        "duration_min": 40,
        "rpe": 8
      }
    ]
  },
  "result": {
    "readiness": 92.2,
    "verdict": "green - go for full training",
    "weekly_load": 1505,
    "total_minutes": 225,
    "acwr": 0.84,
    "sessions": [
      {
        "type": "run",
        "duration_min": 45,
        "rpe": 7,
        "load": 315
      },
      {
        "type": "strength",
        "duration_min": 60,
        "rpe": 8,
        "load": 480
      },
      {
        "type": "bike",
        "duration_min": 50,
        "rpe": 6,
        "load": 300
      },
      {
        "type": "mobility",
        "duration_min": 30,
        "rpe": 3,
        "load": 90
      },
      {
        "type": "run",
        "duration_min": 40,
        "rpe": 8,
        "load": 320
      }
    ],
    "warnings": [
      
    ],
    "assumptions": "load=duration x RPE; readiness=sleep(45)+resting HR(25)+ACWR(30)"
  }
}
```

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

```console
./bin/ara1427 demo
./bin/ara1427 assess exemplo/training.json
./bin/ara1427 grafico assets/grafico.svg
./bin/ara1427 serve   # http://127.0.0.1:14270
./bin/ara1427 --version
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1427","porta":14270}`
- `GET /api/demo` → demo input + result
- `POST /api/assess` → JSON body as in `exemplo/training.json`

## Testes

```console
make check
```

## Privacidade e limites

Local e privado: escuta só em 127.0.0.1, sem chamadas de rede, sem telemetria, só biblioteca padrão. Ajuda de planejamento com hipóteses simplificadas e declaradas — não substitui procedimentos profissionais, médicos, de engenharia ou de agência espacial. Dados da demo são fictícios.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
