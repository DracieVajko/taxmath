# Návod na používanie

Aplikácia ťa vedie štyrmi krokmi vľavo. Pri každom vidíš, či je hotový alebo si pýta pozornosť.
Na vyskúšanie zvoľ na úvodnej obrazovke **Vyskúšať ukážku**; údaje v nej sú vymyslené.

## 1. Výpisy

Pretiahni súbory do okna alebo ich vyber. Potrebuješ **celú históriu účtu**, nie iba jeden rok: bez pôvodného nákupu
sa nedá zistiť zisk ani dĺžka držby. Výpisy sa môžu prekrývať, rovnaká operácia sa započíta raz.

| Broker | Súbor |
| --- | --- |
| Trading 212 | PDF Activity Statement, PDF Transactions Statement, CSV z Invest a CFD |
| Revolut | PDF Profit and Loss Statement (zisky a straty) za celú históriu, zvlášť za každý účet |
| eToro | Account Statement `.xlsx` |
| XTB | export histórie `.xlsx` |
| Interactive Brokers | Activity Statement `.csv` v angličtine |
| iný | [vlastné CSV alebo XLSX](VLASTNE-CSV.md) |

Pri inej mene ako euro sú potrebné kurzy ECB. Aplikácia na to upozorní a stiahne ich jedným kliknutím.

## 2. Kontrola

- **Na vyriešenie**: chyby treba opraviť, bez toho je výsledok neúplný. Ďalej sú body, pri ktorých rozhoduješ ty.
- **Tvoje údaje**: rezidencia, základ dane z iných príjmov, zdravotné poistenie, dividendy a spôsob výpočtu.
- **Nástroje**: druh papiera, štát a či je na burze. Výpis často neuvádza, že ide o ETF; aplikácia na takéto papiere
  iba upozorní, rozhodneš ty. Viac naraz označíš tlačidlami nad zoznamom po vyhľadaní.

## 3. Výsledok

Daň z investícií navyše k iným príjmom, povinnosť podať priznanie a odhad zdravotného poistenia. Jednotlivé predaje sa
dajú rozbaliť aj s dátumami, príjmom a výdavkom v eurách.

## 4. Podanie

Riadky priznania typu B, termíny a postup. **Uložiť podklady do Excelu** vytvorí zošit so všetkými predajmi, dividendami
a upozorneniami. Aplikácia priznanie nepodáva.

## Projekt

Prácu ulož cez ponuku vľavo hore (`Ctrl+S`). Projekt je jeden súbor `.json` s výpismi, opravami a údajmi; obsahuje osobné
finančné údaje, zaobchádzaj s ním podľa toho.

## Asistent

Nepovinný. Pripojíš ho na službu kompatibilnú s OpenAI alebo na server v tomto počítači. Dostane otázku, súhrn výsledku
a dokumenty, ktoré pridáš. Kľúč sa neukladá.

## Nastavenia

Téma, farba, veľkosť, obmedzenie pohybu, jazyk, aktualizácie, ponuka Štart, spustenie pri prihlásení a záznam o behu.
Ukladajú sa samy.

## Čo aplikácia nevie

- opcie, štátne dlhopisy, staking a airdropy, akcie od zamestnávateľa, dlhodobé investičné sporenie
- prevody papierov medzi brokermi a zmeny spoločností okrem delenia akcií
- obchodný majetok, inú daňovú rezidenciu, elektronické podanie
- roky mimo 2025 a 2026

Revolut páruje predaje s nákupmi sám metódou FIFO, preto sa pri ňom nedá použiť vážený priemer. Jeho výpis obchodov
(Account Statement) netreba: nemá ISIN ani zrazenú daň a aplikácia ho odmietne. Výkaz robo poradcu neobsahuje poplatky.

Výpisy okrem PDF z Trading 212 a Revolutu sú overené iba na vymyslených vzorkách. Prvý výsledok porovnaj so súčtami u brokera.
