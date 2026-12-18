# ara1999 · Central Food Hub

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**El mercado central de la familia 19xx: los 99 agentes de comida, buscables.**

## Qué hace

Catálogo, búsqueda y puerta de entrada de los 99 agentes de la familia 19xx (1900–1998): cada entrada trae número, nombre, función, lenguaje, puerto local y enlace a https://github.com/allyxzs/araNNNN. Filtra por texto o lenguaje en la página, vía `search`/`catalog` con ejemplo JSON, o vía `POST /api/search`. El gráfico cuenta agentes por lenguaje desde el propio catálogo.

## Demo (determinista, sin conexión)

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

Gráfico generado por la propia herramienta (`./bin/ara1999 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1999 serve        # http://127.0.0.1:19990
./bin/ara1999 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1999","porta":19990}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/search` | cálculo principal, cuerpo JSON como `exemplo/search.json` |

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos del núcleo, la validación, el determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local-first: escucha solo en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Esta central cataloga nombres, funciones, lenguajes y puertos del plan de la familia y enlaza cada repositorio; no ejecuta, actualiza ni garantiza los 99 agentes. Cada agente es local-first y documenta sus propios límites.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (19xx — Comida, Sabor y Orígenes).
