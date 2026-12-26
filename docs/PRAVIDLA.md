# Pravidlá použité vo výpočte

Platí pre fyzickú osobu – nepodnikateľa s daňovou rezidenciou v SR. Iné rezidencie sa nepočítajú. Stav k 26. 12. 2026. Sadzby a limity sú v `crates/core/rules/`.

| Príjem | Paragraf | Daň | Oslobodenie | Zdravotné poistenie |
| --- | --- | --- | --- | --- |
| Predaj akcií, ETF, ETC | § 8 ods. 1 písm. e) | progresívne | držba nad 1 rok na regulovanom trhu, inak 500 EUR zo zisku | áno |
| CFD a deriváty | § 8 ods. 1 písm. k) | progresívne | žiadne | áno |
| Kryptoaktíva | § 8 ods. 1 písm. t) | progresívne | žiadne | áno |
| Úroky | § 7 | 19 % | žiadne | áno |
| Výplaty ETF | nastaviteľné: § 7 alebo § 51e | 19 % alebo ako dividenda | žiadne | iba pri § 7 |
| Dividendy | § 51e | 7 %, zo zisku za rok 2024 10 % | žiadne | nie |

## Postup

1. Suma v cudzej mene sa delí kurzom ECB platným v deň obchodu (alebo ročným priemerom).
2. Predaj sa páruje s nákupmi u toho istého brokera, predvolene FIFO.
3. Výdavok = nákupná cena + poplatky pri nákupe a predaji.
4. Straty sa započítajú iba v rámci rovnakého druhu príjmu a roka. Oslobodené obchody sa nezapočítavajú.
5. Daň z § 8 = daň zo základu so ziskami mínus daň zo základu bez nich.
6. Ak pre deň obchodu kurz nevyšiel (víkend, sviatok), použije sa posledný predchádzajúci. Chýbajúce alebo zastarané kurzy sú chyba, nie odhad.
7. Zahraničná daň sa prepočíta ročným priemerným kurzom. Zápočet po štátoch = najmenšia zo súm: zaplatená daň, 15 % hrubého príjmu, slovenská daň.
8. Povinnosť podať priznanie sa posudzuje podľa príjmov, nie ziskov.

## Neoverené alebo sporné

- zaradenie výplat z ETF,
- metóda FIFO alebo vážený priemer (v podkladoch Finančnej správy k cenným papierom nie je určená),
- zlomkové akcie a podmienka regulovaného trhu,
- deň obchodu alebo deň vyrovnania pri dobe držby,
- čísla riadkov pre rok 2026 (použité sú z tlačiva 2025),
- kurz ECB vyhlásený v deň obchodu alebo v predchádzajúci deň,
- ročný priemer počítaný z denných kurzov ECB sa môže mierne líšiť od priemeru zverejneného NBS.

## Zdroje

Paragrafy boli 26. 12. 2026 porovnané s konsolidovaným znením na Slov-Lex. Presné odkazy sú v komentároch súborov `crates/core/rules/sk-*.toml`.

- zákon č. 595/2003 Z. z.: https://www.zakonypreludi.sk/zz/2003-595
- deriváty: https://podpora.financnasprava.sk/150797-Pr%C3%ADjem-z-deriv%C3%A1tov%C3%BDch-oper%C3%A1ci%C3%AD
- cenné papiere: https://podpora.financnasprava.sk/575795-Pr%C3%ADjmy-fyzickej-osoby-z-predaja-cenn%C3%BDch-papierov
- prepočet meny: https://podpora.financnasprava.sk/943521-Prepo%C4%8Det-zahrani%C4%8Dnej-meny-na-EUR
