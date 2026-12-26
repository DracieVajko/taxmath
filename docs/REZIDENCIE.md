# Iné daňové rezidencie

**Stav: experimentálny výskum. Plne implementovaný a testovaný výpočet je iba pre rezidenta Slovenskej republiky (SK).**
Výskumné podklady pre 33 krajín sú v `docs/research/` a zhrnuté v `docs/COUNTRIES.md`;
aplikácia ich zobrazí v Kontrola → Tvoje údaje po výbere krajiny, ale výpočet pre inú rezidenciu
odmietne. Ide o AI-assisted research, nie o právne overené pravidlá – môžu byť neúplné
alebo nesprávne. Pred použitím akéhokoľvek čísla sa poraď s daňovým poradcom.

## Čo je pripravené

Import, kurzy a párovanie nákupov od krajiny nezávisia. Slovenské pravidlá sú oddelené v `crates/core/src/sk.rs` a v `crates/core/rules/sk-ROK.toml`.

## Čo treba pri novej krajine

1. Overiť pravidlá v zákone a u daňovej správy, zdroj zapísať do TOML súboru.
2. Pridať modul vedľa `sk.rs` a jeho nastavenia. Spoločné rozhranie navrhnúť až podľa druhej krajiny, nie vopred.
3. Pridať výber rezidencie do kroku Kontrola a do projektu (zvýšiť `PROJECT_VERSION`).
4. Napísať scenáre s ručne vypočítanými výsledkami, najlepšie z príkladov daňovej správy.
5. Vyriešiť zmenu rezidencie počas roka. Dovtedy ju aplikácia má odmietnuť.

Prvý kandidát je Česko: iné sú časový test, limity oslobodenia a formulár.
