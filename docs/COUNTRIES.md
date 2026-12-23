# Countries and rules (research only)

> **Experimental.** Only Slovakia (SK) has an implemented and tested calculation.
> All other entries are AI-assisted research notes, not legal advice; they may be
> incomplete or wrong. See `docs/research/` for sources per country.

| Code | Country | Capital gains | Income tax | Health | Social | Time test | Allowance | Loss offset | Confidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| AT | Austria | 27.5 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: None, spätne: 0 | medium |
| AU | Australia | neurčená | — | 2 % | 0 % | At least 12 months holding for 50% individual CGT discount; calendar-month calculation, not a universal 365-day counter. | žiadne | v rámci roka: True, prenos: None, spätne: 0 | medium |
| BE | Belgium | 10 % | — | 0 % | 0 % | neexistuje | 10000 EUR | v rámci roka: None, prenos: None, spätne: 0 | medium |
| BG | Bulgaria | 10 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: None, prenos: None, spätne: 0 | low |
| CA | Canada | neurčená | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: None, spätne: 3 | medium |
| CH | Switzerland | 0 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: False, prenos: 0, spätne: 0 | medium |
| CY | Cyprus | 0 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: None, prenos: None, spätne: 0 | medium |
| CZ | Czechia | 15 %, 23 % | 15 %, 23 % | 0 % | 0 % | Three-year securities time test; use statutory calendar dates, not a fixed 1,095-day counter. | 100000 CZK | v rámci roka: False, prenos: 0, spätne: 0 | medium |
| DE | Germany | 26.375 % | — | — | 0 % | neexistuje | 1000 EUR | v rámci roka: True, prenos: None, spätne: 0 | medium |
| DK | Denmark | 27 % do 79400, 42 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: None, spätne: 0 | medium |
| EE | Estonia | 22 % | 22 % | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: None, spätne: 0 | medium |
| ES | Spain | neurčená | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: 4, spätne: 0 | low |
| FI | Finland | 30 % do 30000, 34 % | — | 0 % | 0 % | neexistuje | 1000 EUR | v rámci roka: True, prenos: 5, spätne: 0 | high |
| FR | France | 12.8 % | — | 0 % | 18.6 % | neexistuje | žiadne | v rámci roka: True, prenos: 10, spätne: 0 | medium |
| GB | United Kingdom | 18 %, 24 % | — | 0 % | 0 % | neexistuje | 3000 GBP | v rámci roka: True, prenos: None, spätne: 0 | medium |
| GR | Greece | neurčená | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: None, prenos: None, spätne: 0 | low |
| HR | Croatia | neurčená | — | 0 % | 0 % | Two-year holding period; implement as statutory calendar period after confirming counting rule, not as 730 fixed days. | žiadne | v rámci roka: True, prenos: 0, spätne: 0 | low |
| HU | Hungary | 15 % | — | — | — | neexistuje | žiadne | v rámci roka: True, prenos: None, spätne: 0 | low |
| IE | Ireland | 31 % | — | 0 % | 0 % | neexistuje | 1270 EUR | v rámci roka: True, prenos: None, spätne: 0 | medium |
| IT | Italy | 26 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: 4, spätne: 0 | medium |
| JP | Japan | 15 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: 3, spätne: 0 | medium |
| LT | Lithuania | neurčená | — | 0 % | 0 % | Any five-year holding-related provision is unverified and must not be activated as a tax test. | 500 EUR | v rámci roka: None, prenos: None, spätne: 0 | low |
| LU | Luxembourg | neurčená | — | — | 0 % | Six-month speculative-disposal period; use calendar-month arithmetic. A substantial participation (>10%) is subject to separate rules. | 500 EUR | v rámci roka: None, prenos: None, spätne: 0 | low |
| LV | Latvia | 25.5 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: None, prenos: None, spätne: 0 | medium |
| MT | Malta | neurčená | — | — | — | neexistuje | žiadne | v rámci roka: None, prenos: None, spätne: 0 | low |
| NL | Netherlands | 36 % | 36 % | 0 % | 0 % | neexistuje | 59357 EUR | v rámci roka: None, prenos: None, spätne: 0 | medium |
| NO | Norway | 37.84 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: None, spätne: 0 | medium |
| PL | Poland | 19 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: 5, spätne: 0 | medium |
| PT | Portugal | 28 % | — | 0 % | 0 % | For compulsory aggregation test on disposals of assets held less than 365 days if total taxable income reaches highest bracket; not a general exemption. | žiadne | v rámci roka: True, prenos: 5, spätne: 0 | medium |
| SE | Sweden | 30 % | — | 0 % | 0 % | neexistuje | žiadne | v rámci roka: True, prenos: 0, spätne: 0 | medium |
| SI | Slovenia | neurčená | — | 0 % | 0 % | Holding-period rate bands are expressed in years; current 2026 schedule is not verified. | žiadne | v rámci roka: True, prenos: None, spätne: 0 | low |
| SK | Slovakia | 19 % do 43983.32, 25 % do 60349.21, 30 % do 75010.32, 35 % | 19 % do 43983.32, 25 % do 60349.21, 30 % do 75010.32, 35 % | 16 % | 0 % | Both security ownership and admission to a regulated market must each exceed one year; calendar-date computation and statutory exceptions apply. Do not use a fixed 365-day proxy. | 500 EUR | v rámci roka: None, prenos: 0, spätne: 0 | medium |
| US | United States | 0 %, 15 %, 20 % | — | 0 % | 0 % | Long-term rate applies only when held more than one year; statutory anniversary rule, not a generic 365-day cutoff. | 3000 USD | v rámci roka: True, prenos: None, spätne: 0 | medium |
