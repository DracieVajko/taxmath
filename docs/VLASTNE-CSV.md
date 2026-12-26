# Vlastné CSV alebo Excel

Použi ho pre brokera bez priameho importu, pre kryptoburzy a na doplnenie chýbajúcich záznamov. Kódovanie UTF-8, jeden riadok na operáciu. Desatinné číslo píš s bodkou (`1234.56`); zápis ako `1,234` aplikácia odmietne, lebo môže znamenať 1,234 aj 1234. Vzor je `samples/DEMO-vlastne.csv`.

Rovnaké stĺpce môžeš dať aj do `.xlsx`: aplikácia prejde hárky a použije prvý, ktorý má hlavičku nižšie (úvodné riadky s názvom výpisu nevadia).

| Stĺpec | Povinný | Význam |
| --- | --- | --- |
| `time` | áno | `2026-02-01 10:00:00` alebo `2026-02-01` |
| `type` | áno | `buy`, `sell`, `dividend`, `interest`, `derivative`, `split` |
| `asset` | pri nákupe, predaji a dividende | `stock`, `etf`, `etc`, `bond`, `crypto`, `derivative` |
| `amount` | okrem `split` | suma bez poplatkov; pri dividende hrubá; pri `derivative` zisk alebo strata |
| `currency` | okrem `split` | `EUR`, `USD` a podobne |
| `quantity` | pri nákupe, predaji a delení | počet kusov; pri `split` pomer, napríklad `4` pri delení 4:1 |
| `isin`, `symbol`, `name` | aspoň jeden | nákup a predaj musia mať rovnaký ISIN alebo symbol |
| `fee`, `fee_currency` | nie | poplatok |
| `tax`, `tax_currency` | nie | daň zrazená v zahraničí |
| `country` | nie | štát zdroja, napríklad `US` |
| `id` | nie | číslo operácie, bráni dvojitému započítaniu |
| `broker` | nie | jeden broker na súbor |

## Doplnenie chýbajúceho nákupu alebo delenia

Nákupy sa párujú v rámci jedného brokera. Pri dopĺňaní preto do `broker` napíš presne jeho názov z obrazovky Výpisy, napríklad `Trading 212`.

## Výmena krypta za krypto

Zapíš ju ako dva riadky s rovnakou trhovou hodnotou v čase výmeny: `sell` pôvodného a `buy` nového kryptoaktíva.
