# ara1999 · Central Food Hub

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**O mercado central da família 19xx: os 99 agentes de comida, pesquisáveis.**

## O que faz

Catálogo, busca e porta de entrada dos 99 agentes da família 19xx (1900–1998): cada entrada traz número, nome, função, linguagem, porta local e link para https://github.com/allyxzs/araNNNN. Filtre por texto ou linguagem na página, via `search`/`catalog` com exemplo JSON, ou via `POST /api/search`. O gráfico conta agentes por linguagem a partir do próprio catálogo.

## Demo (determinística, offline)

```bash
./bin/ara1999 demo
./bin/ara1999 search exemplo/search.json
```

```json
{
  "count": 99,
  "total": 99,
  "by_language": {"Go": 25, "TypeScript": 25, "Python": 25, "Rust": 24},
  "entries": [
    {"n": 1900, "name": "Receituário Vivo · Feiras e Mercados", "function": "organiza receitas a partir do que a feira oferece", "lang": "Go", "port": 19000, "link": "https://github.com/allyxzs/ara1900"},
    {"n": 1901, "name": "Seasonal Produce Calendar", "function": "seasonal fruits and vegetables calendar by month and region", "lang": "TypeScript", "port": 19010, "link": "https://github.com/allyxzs/ara1901"},
    {"n": 1902, "name": "Pantry Inventory Keeper", "function": "pantry stock, expiry and shopping-gap keeper", "lang": "Python", "port": 19020, "link": "https://github.com/allyxzs/ara1902"},
    {"n": 1903, "name": "Recipe Scaler Lab", "function": "scale recipes by servings with unit conversion", "lang": "Rust", "port": 19030, "link": "https://github.com/allyxzs/ara1903"},
    {"n": 1904, "name": "Ingredient Substitution Guide", "function": "ingredient substitutions with ratio and flavor notes", "lang": "Go", "port": 19040, "link": "https://github.com/allyxzs/ara1904"},
    {"n": 1905, "name": "Knife Skills Notebook", "function": "knife cuts, grip and sharpening practice notebook", "lang": "TypeScript", "port": 19050, "link": "https://github.com/allyxzs/ara1905"},
    {"n": 1906, "name": "Fermentation Logbook", "function": "ferments log with salt ratio, temperature and tasting notes", "lang": "Python", "port": 19060, "link": "https://github.com/allyxzs/ara1906"},
    {"n": 1907, "name": "Sourdough Starter Tracker", "function": "sourdough starter feeding, rise and bake planner", "lang": "Rust", "port": 19070, "link": "https://github.com/allyxzs/ara1907"},
    {"n": 1908, "name": "Bread Baking Planner", "function": "bread dough hydration, proofing and bake schedule planner", "lang": "Go", "port": 19080, "link": "https://github.com/allyxzs/ara1908"},
    {"n": 1909, "name": "Pizza Dough Lab", "function": "pizza dough hydration, fermentation and topping planner", "lang": "TypeScript", "port": 19090, "link": "https://github.com/allyxzs/ara1909"},
    {"n": 1910, "name": "Pasta Making Notebook", "function": "fresh pasta ratios, shapes and drying notebook", "lang": "Python", "port": 19100, "link": "https://github.com/allyxzs/ara1910"},
    {"n": 1911, "name": "Rice and Grains Guide", "function": "rice and grains water ratios and resting guide", "lang": "Rust", "port": 19110, "link": "https://github.com/allyxzs/ara1911"},
    {"n": 1912, "name": "Beans and Legumes Planner", "function": "soaking, pressure cooking and seasoning planner for legumes", "lang": "Go", "port": 19120, "link": "https://github.com/allyxzs/ara1912"},
    {"n": 1913, "name": "Spice Blend Builder", "function": "spice blends by cuisine with heat and aroma balance", "lang": "TypeScript", "port": 19130, "link": "https://github.com/allyxzs/ara1913"},
    {"n": 1914, "name": "Herb Garden Kitchen Planner", "function": "kitchen herb planting, harvest and preservation planner", "lang": "Python", "port": 19140, "link": "https://github.com/allyxzs/ara1914"},
  ... (full catalog in the demo output) ...
    {"n": 1995, "name": "Food Origins Timeline", "function": "history and origin journeys of foods timeline", "lang": "Rust", "port": 19950, "link": "https://github.com/allyxzs/ara1995"},
    {"n": 1996, "name": "Breakfast and Brunch Planner", "function": "breakfast and brunch menu, eggs and timing planner", "lang": "Go", "port": 19960, "link": "https://github.com/allyxzs/ara1996"},
    {"n": 1997, "name": "Holiday Feast Planner", "function": "holiday feast menu, oven schedule and leftovers planner", "lang": "TypeScript", "port": 19970, "link": "https://github.com/allyxzs/ara1997"},
    {"n": 1998, "name": "Food Glossary Trilingual", "function": "trilingual food and cooking glossary EN PT ES", "lang": "Python", "port": 19980, "link": "https://github.com/allyxzs/ara1998"}
  ]
}
```

![Screenshot](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1999 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1999 serve        # http://127.0.0.1:19990
./bin/ara1999 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1999","porta":19990}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/search` | cálculo principal, corpo JSON como `exemplo/search.json` |

## Testes

```bash
make check
```

Os testes cobrem os cálculos do núcleo, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: escuta só em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

Esta central cataloga nomes, funções, linguagens e portas do plano da família e linka cada repositório; ela não executa, atualiza nem garante os 99 agentes. Cada agente é local-first e documenta os próprios limites.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (19xx — Comida, Sabor & Origens).
