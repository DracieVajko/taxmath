# Súkromie / Privacy

TaxMath nemá telemetriu, účet ani server. Výpisy, projekty, Excel, stiahnuté kurzy a záznam o behu ostávajú v počítači.

## Kedy ide na internet

| Kedy | Kam | Čo odíde |
| --- | --- | --- |
| klikneš na stiahnutie kurzov | `www.ecb.europa.eu` | nič, iba sa stiahne verejný súbor |
| klikneš na **Skontrolovať teraz** alebo zapneš dennú kontrolu | `api.github.com` | nič o tebe, iba otázka na najnovšie vydanie |
| klikneš na **Nainštalovať** | `github.com` | nič, stiahne sa vydanie |
| pošleš otázku asistentovi | adresa, ktorú si nastavíš | otázka, súhrn výsledku, pridané dokumenty a kľúč |

GitHub a ECB pri tom ako každá stránka vidia IP adresu. Denná kontrola je na začiatku vypnutá. Asistent prijme iba adresu
`https://`, výnimkou je server v tom istom počítači, a nenasleduje presmerovanie na inú adresu.

## Kľúč asistenta

Drží sa iba počas behu alebo sa číta z `TAXMATH_API_KEY` či `OPENAI_API_KEY`. Neukladá sa do projektu, nastavení ani záznamu.

## Záznam o behu

Obsahuje názvy súborov a chybové hlásenia; hlásenie môže uviesť aj hodnotu z riadka, ktorý sa nepodarilo prečítať. Pri kopírovaní z Nastavení sa domovský priečinok nahradí
znakom `~`. Aj tak si ho pred odoslaním prečítaj.

## Odstránenie

Zmaž projekty, ktoré si uložil, a priečinky z tabuľky v [návode na inštaláciu](INSTALLATION.md#files-the-app-creates).

---

**English.** No telemetry, no account, no server. The app goes online only when you download ECB rates, check for or install
an update (the daily check is off by default), or send a question to the assistant address you configured. Only the
assistant receives your data: the question, the result summary, the documents you added and the key. Everything else stays
on the computer.
