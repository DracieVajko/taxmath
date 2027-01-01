# Pravidlá použité vo výpočte

Platí pre fyzickú osobu – nepodnikateľa s daňovou rezidenciou v SR. Iné rezidencie sa nepočítajú. Stav k 1. 1. 2027. Sadzby a limity sú v `crates/core/rules/`.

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
7. Zahraničná daň sa prepočíta ročným priemerným kurzom. Zápočet po štátoch a druhu príjmu (§ 45 ods. 1) = najmenšia zo súm: zaplatená daň, strop zo zmluvy (dividendy čl. 10, úroky a kupóny čl. 11; `crates/core/rules/sk-treaties.toml`), slovenská daň. Ak strop pre štát nie je overený, zostávajú len zaplatená a slovenská daň a výpočet pridá upozornenie.
8. Povinnosť podať priznanie sa posudzuje podľa príjmov, nie ziskov.

## Neoverené alebo sporné

- zaradenie výplat z ETF,
- metóda FIFO alebo vážený priemer (v podkladoch Finančnej správy k cenným papierom nie je určená),
- zlomkové akcie a podmienka regulovaného trhu,
- deň obchodu alebo deň vyrovnania pri dobe držby,
- čísla riadkov pre rok 2026 (použité sú z tlačiva 2025),
- kurz ECB vyhlásený v deň obchodu alebo v predchádzajúci deň,
- ročný priemer počítaný z denných kurzov ECB sa môže mierne líšiť od priemeru zverejneného NBS.

## Overené 1. 1. 2027

| Pravidlo | Hodnota | Zdroj |
| --- | --- | --- |
| Pásma § 15 písm. a) bod 1 | 19/25/30/35 %, 154,8 / 212,4 / 264-násobok ŽM | ZDP v znení od 1. 1. 2026 |
| § 7 / dividendy / nespolupracujúci štát | 19 % / 7 % / 35 % | § 15 písm. a) body 4–6 |
| Dividendy zo zisku za obdobia pred 2025 | sadzba podľa znenia do 31. 12. 2024 (10 % pri zisku za 2024) | § 52zzzb ods. 5 |
| Oslobodenie 500 EUR, držba nad 1 rok | bez ročného limitu pri držbe nad 1 rok | § 9 ods. 1 písm. i), § 9 ods. 2 |
| Hranica podania priznania | 50 % z 21-násobku ŽM = 2 983,37 EUR (pri ŽM 284,13) | § 32 ods. 1, § 11 ods. 2 písm. a), § 52zzzj ods. 1 |
| Kurz (nie účtovná jednotka) | mesačný priemer, kurz dňa prijatia, ročný priemer alebo priemer mesačných | § 31 ods. 2 písm. a) |
| Zaokrúhľovanie | 2 desatinné miesta, od 5 nahor | § 47 |
| Novela účinná 31. 12. 2026 (406/2025 Z. z.) | mení len § 9 ods. 1 písm. t), ods. 6 a § 11 ods. 4 (neformálna starostlivosť), od roku 2027; na výpočet nemá vplyv | § 52zzzm |
| Zdravotné poistenie | 16 % z § 7 a § 8 (základ dane); dividendy zdanené podľa § 51e nie sú zárobkovou činnosťou | zákon 580/2004 § 38ezk, § 13 ods. 7, § 10b ods. 1 písm. c) až e) |
| Stropy zmlúv | US/DE/GB/CZ/LU/CH 15 %, IE/NL/FR/AT 10 % z dividend; úroky 0 % (CH neoverené) | FR SR, prehľady sadzieb 23. 6. 2022 (informatívne) |

Texty: https://static.slov-lex.sk/static/SK/ZZ/2003/595/20260101.print.html, …/20261231.print.html, https://static.slov-lex.sk/static/SK/ZZ/2004/580/20260101.print.html, https://www.financnasprava.sk/_img/pfsedit/Dokumenty_PFS/Obcania/Dan_z_prijmov/2022/2022.06.23_dividendy_ZZDZ.pdf, …/2022.06.23_uroky_ZZDZ.pdf.

Neoverené: čísla riadkov tlačiva DPFOBv26 (eForm na financnasprava.sk 1. 1. 2027 stále vracia DPFOBv25; riadky v kóde zodpovedajú DPFOBv25), životné minimum 284,13 EUR z primárneho zdroja, články zmlúv priamo v ich texte, úroky zo Švajčiarska.

## Zdroje

Paragrafy boli 26. 12. 2026 porovnané s konsolidovaným znením na Slov-Lex. Presné odkazy sú v komentároch súborov `crates/core/rules/sk-*.toml`.

- zákon č. 595/2003 Z. z.: https://www.zakonypreludi.sk/zz/2003-595
- deriváty: https://podpora.financnasprava.sk/150797-Pr%C3%ADjem-z-deriv%C3%A1tov%C3%BDch-oper%C3%A1ci%C3%AD
- cenné papiere: https://podpora.financnasprava.sk/575795-Pr%C3%ADjmy-fyzickej-osoby-z-predaja-cenn%C3%BDch-papierov
- prepočet meny: https://podpora.financnasprava.sk/943521-Prepo%C4%8Det-zahrani%C4%8Dnej-meny-na-EUR
