# Zmeny / Changelog

## 0.4.1 – 2027-01-01

- Zápočet zahraničnej dane je obmedzený stropom podľa zmluvy o zamedzení dvojitého zdanenia pre daný
  štát a druh príjmu. / Foreign tax credit is now capped per treaty and income type.
- Pri štáte bez overeného stropu sa použije náhradné pravidlo a aplikácia zobrazí upozornenie. /
  Countries without a verified cap fall back to a default with a warning.
- Pravidlá overené k 1. 1. 2027. / Rules verified on 1 January 2027.

## 0.4.0 – 2027-01-01

- Inštalátory: `TaxMath-windows-x64-setup.exe` (Inno Setup, bez práv správcu), `.dmg` pre macOS
  (Apple Silicon aj Intel) a `.deb` pre Debian/Ubuntu. Prenosné archívy ostávajú.
- Veľkosti písma v aplikácii zjednotené na stupnicu 12/14/16/20/24.
- Závislosť `zbus` 5.19.3 (RUSTSEC-2026-0752).

## 0.3.0 – 2026-12-27

- Čítanie PDF výkazu Profit and Loss z Revolutu; zapamätanie celých ciest k projektom.

## 0.2.0 – 2026-12-26

- Prvé verejné vydanie s archívmi pre Windows, Linux a macOS.
