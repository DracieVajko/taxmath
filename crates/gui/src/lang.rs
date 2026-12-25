//! Jazyky rozhrania. Predvolená je angličtina; slovenčina je druhý jazyk.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Sk,
}

static LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    LANG.store(
        match lang {
            Lang::En => 0,
            Lang::Sk => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn lang() -> Lang {
    if LANG.load(Ordering::Relaxed) == 1 { Lang::Sk } else { Lang::En }
}

pub fn from_code(code: &str) -> Lang {
    if code.eq_ignore_ascii_case("sk") { Lang::Sk } else { Lang::En }
}

/// Preklady kľúčované pôvodným slovenským textom. Chýbajúci preklad sa zobrazí po slovensky.
const PAIRS: &[(&str, &str)] = &[
    ("0 nevyriešených", "0 unresolved"),
    ("2024: 10 %", "2024: 10 %"),
    ("2025 a neskôr alebo 2017 až 2023: 7 %", "2025 and later, or 2017–2023: 7 %"),
    ("API kľúč", "API key"),
    ("API kľúč chýba", "API key missing"),
    ("API kľúč nastavený", "API key set"),
    ("Ako podať", "How to file"),
    ("Ako podať priznanie", "How to file the return"),
    (
        "Aplikácia pripraví čísla. Priznanie vypĺňaš a odosielaš ty.",
        "The app prepares the numbers. You fill in and submit the return.",
    ),
    ("Asistent", "Assistant"),
    ("Asistent pre dane a investície", "Assistant for taxes and investments"),
    ("Asistent premýšľa…", "The assistant is thinking…"),
    ("Asistent číta iba to, čo mu tu pridáš.", "The assistant reads only what you add here."),
    ("Asistent – API pripojenie", "Assistant – API connection"),
    ("Bez chýb v dátach", "No errors in the data"),
    ("Bez poznámok", "No notes"),
    (
        "Bez uloženia budeš musieť výpisy a opravy zadať znova.",
        "Without saving you will have to enter the statements and corrections again.",
    ),
    ("CFD a deriváty", "CFDs and derivatives"),
    ("Cenné papiere do 1 roka", "Securities held under 1 year"),
    ("Cenné papiere nad 1 rok", "Securities held over 1 year"),
    ("Daň 19 % a zdravotné poistenie 16 %.", "Tax 19 % and health insurance 16 %."),
    ("Daň z investícií spolu", "Investment tax total"),
    ("Daňovník", "Taxpayer"),
    ("Daňová rezidencia", "Tax residency"),
    ("Dividendy (§ 51e)", "Dividends (§ 51e)"),
    ("Doba držby sa určuje podľa FIFO.", "Holding period is determined by FIFO."),
    ("Dokumenty pre odpovede", "Documents for answers"),
    ("Doplatok dane", "Tax due"),
    (
        "Doplň osobné údaje a príjmy zo zamestnania z potvrdenia od zamestnávateľa.",
        "Fill in personal details and employment income from the employer's certificate.",
    ),
    (
        "Druh papiera odhadujem z tickeru a ISIN. Skontroluj hlavne ETF, ETC a papiere mimo regulovaného trhu.",
        "I estimate the instrument type from the ticker and ISIN. Check mainly ETFs, ETCs and instruments outside a regulated market.",
    ),
    ("Druh papiera sa odhaduje", "Instrument type is estimated"),
    ("Dáta zostávajú v tomto počítači", "Your data stays on this computer"),
    ("ETF a ETC nie sú sporné", "ETF and ETC are not in doubt"),
    ("Endpoint", "Endpoint"),
    ("FIFO: najstarší nákup sa predáva prvý", "FIFO: the oldest purchase is sold first"),
    ("Hranice aplikácie", "Limits of the app"),
    ("Hrubé príjmy mimo investícií", "Gross income outside investments"),
    ("Hrubý príjem", "Gross income"),
    ("Hľadať", "Search"),
    ("ISIN / symbol", "ISIN / symbol"),
    ("ISIN, ticker alebo názov", "ISIN, ticker or name"),
    (
        "Iba tvoja otázka, obsah priložených dokumentov a súhrn výsledku. Kľúč a celý projekt sa nikam neposielajú.",
        "Only your question, the content of attached documents and a summary of the result. The key and the whole project are never sent.",
    ),
    ("Informácia", "Information"),
    ("Iná rezidencia", "Other residency"),
    ("Kapitálový príjem § 7: 19 % a zdravotné poistenie", "Capital income § 7: 19 % and health insurance"),
    ("Koľko zaplatím z dividend?", "How much will I pay on dividends?"),
    ("Kryptoaktíva", "Crypto assets"),
    ("Kurz ECB platný v deň transakcie", "ECB rate valid on the transaction date"),
    ("Kurzy ECB", "ECB rates"),
    ("Kurzy ECB nenačítané", "ECB rates not loaded"),
    ("Kurzy ECB sú prázdne", "ECB rates are empty"),
    ("Kôš", "Bucket"),
    ("Kľúč", "Key"),
    (
        "Kľúč sa ukladá do lokálneho projektu. Dokumenty pre asistenta pridáš na obrazovke Asistent.",
        "The key is stored in the local project. Add assistant documents on the Assistant screen.",
    ),
    ("Maďarsko (HU)", "Hungary (HU)"),
    ("Model", "Model"),
    ("Mám zdravotné postihnutie (polovičná sadzba)", "I have a disability (half rate)"),
    ("Najprv pridaj výpisy.", "Add statements first."),
    ("Napíš otázku…", "Type a question…"),
    ("Nastavenia výpočtu", "Calculation settings"),
    ("Aplikácia", "Application"),
    ("Systém a spustenie", "System and startup"),
    (
        "Nájdeš ma vo vyhľadávaní systému (Štart, Spotlight, spúšťač aplikácií)",
        "Find TaxMath in system search (Start, Spotlight, app launcher)",
    ),
    ("Spúšťať pri prihlásení do systému", "Start when I sign in to the system"),
    ("Položka vyhľadávania", "Search entry"),
    ("Položka prihlásenia", "Sign-in entry"),
    (
        "Aplikácia beží z .app balíka; Spotlight ho indexuje automaticky.",
        "The app runs from an .app bundle; Spotlight indexes it automatically.",
    ),
    (
        "Položka ukazuje na starú kópiu aplikácie — obnoví sa pri štarte alebo tlačidlom nižšie.",
        "The entry points to an old copy of the app — it will be refreshed on start or with the button below.",
    ),
    (
        "Položky sú obyčajné súbory na uvedených cestách. Môžeš ich zmazať aj ručne (napr. priečinok Startup vo Windows); aplikácia si to pri ďalšom štarte všimne a prepínač tomu prispôsobí.",
        "The entries are plain files at the paths shown. You can also delete them manually (for example the Startup folder on Windows); the app notices on the next start and adjusts the toggle.",
    ),
    ("Znova skontrolovať", "Check again"),
    ("TaxMath nájdeš vo vyhľadávaní systému: {path}", "Find TaxMath in system search: {path}"),
    ("Položka vo vyhľadávaní systému bola odstránená", "Removed the entry from system search"),
    (
        "Vyhľadávanie v systéme sa nepodarilo zmeniť: {error}",
        "Could not change system search visibility: {error}",
    ),
    ("TaxMath sa spustí pri prihlásení: {path}", "TaxMath will start at sign-in: {path}"),
    ("Spustenie pri prihlásení bolo vypnuté", "Start at sign-in turned off"),
    ("Spustenie pri prihlásení sa nepodarilo zmeniť: {error}", "Could not change start at sign-in: {error}"),
    ("Systémová integrácia sa nepodarila: {error}", "System integration failed: {error}"),
    (
        "Načítaj celú históriu účtu, nie iba jeden rok. Bez starších nákupov sa zisk nedá vypočítať.",
        "Load the whole account history, not just one year. Without older purchases the profit cannot be computed.",
    ),
    ("Načítať súbor", "Load file"),
    ("Nemecko (DE)", "Germany (DE)"),
    ("Nepodarilo sa", "Something went wrong"),
    ("Nie", "No"),
    ("Nákup", "Purchase"),
    ("Nákupná cena predaných kusov", "Cost of the units sold"),
    ("Nástroj", "Instrument"),
    ("Nástroje", "Instruments"),
    ("Nástroje a ich zaradenie", "Instruments and their classification"),
    ("Názov", "Name"),
    ("Odhad zdravotného poistenia", "Estimated health insurance"),
    ("Odstrániť", "Remove"),
    (
        "Odvodený zo vzoru 2025; pred platbou ho skontroluj na portáli.",
        "Derived from the 2025 template; check it on the portal before paying.",
    ),
    ("OpenAI", "OpenAI"),
    ("Oslobodené", "Exempt"),
    ("Oslobodené predaje (držba nad 1 rok)", "Exempt sales (held over 1 year)"),
    ("Ostatné príjmy", "Other income"),
    (
        "Otvor priznanie k dani z príjmov FO typu B na portáli Finančnej správy.",
        "Open the type B personal income tax return on the Financial Administration portal.",
    ),
    ("Otvoriť projekt", "Open project"),
    (
        "Ovplyvňuje odhad zdravotných odvodov a ročné zúčtovanie.",
        "Affects the estimated health contributions and the annual settlement.",
    ),
    (
        "PDF výpis neuvádza názov fondu, iba ticker a ISIN, preto sa ETF nedá spoľahlivo určiť automaticky. Pri každom nástroji je návrh, ktorý môžeš potvrdiť hromadne alebo prepísať; oprava sa uloží k ISIN a pri ďalšom importe sa použije sama.",
        "The PDF statement has no fund name, only the ticker and ISIN, so an ETF cannot be identified reliably automatically. Each instrument shows a suggestion you can confirm in bulk or override; the correction is stored per ISIN and reused on the next import.",
    ),
    (
        "Po oznámení o predĺžení o 3 mesiace (podané do 31. 3.)",
        "After notice of a 3-month extension (filed by 31 March)",
    ),
    (
        "Po oznámení o predĺžení o 6 mesiacov, ak máš príjmy zo zahraničia",
        "After notice of a 6-month extension, if you have foreign income",
    ),
    (
        "Podaj ho elektronicky, poštou alebo osobne na daňovom úrade. Podnikatelia iba elektronicky.",
        "File it electronically, by post or in person at the tax office. Businesses only electronically.",
    ),
    ("Podiel na zisku § 51e: ako dividenda", "Profit share § 51e: like a dividend"),
    ("Podľa druhu príjmu", "By income type"),
    ("Podľa údajov netreba", "Not required by the data"),
    ("Pokračovať na Nástroje", "Continue to Instruments"),
    ("Poslať", "Send"),
    (
        "Potrebné, ak máš obchody alebo dividendy v inej mene ako euro.",
        "Needed if you have trades or dividends in a currency other than euro.",
    ),
    ("Povinnosť podať priznanie", "Filing obligation"),
    (
        "Počíta sa zatiaľ iba pre SK; iné krajiny appka odmietne.",
        "Only SK is computed for now; other countries are refused.",
    ),
    ("Poľsko (PL)", "Poland (PL)"),
    ("Predvolená sadzba pre rok 2026.", "Default rate for 2026."),
    ("Prepočet na eurá", "Conversion to euro"),
    (
        "Prepíš riadky z Výsledku: tabuľka č. 3 (§ 8), oddiel VII (§ 7) a príloha č. 2 (dividendy).",
        "Copy the lines from Result: table 3 (§ 8), section VII (§ 7) and annex 2 (dividends).",
    ),
    ("Pridať dokument", "Add document"),
    ("Pridať výpisy", "Add statements"),
    ("Pridať ďalšie výpisy", "Add more statements"),
    ("Priznanie podať", "Return required"),
    ("Projekt nie je uložený", "The project is not saved"),
    (
        "Projekt, výpisy a opravy sú v lokálnom súbore. Na internet sa aplikácia pripája iba pri stiahnutí kurzov ECB.",
        "The project, statements and corrections are in a local file. The app goes online only to download ECB rates.",
    ),
    ("Príjem", "Proceeds"),
    ("Príjmy", "Income"),
    (
        "Pýtaj sa na svoje dane. Odpovedá z tvojich dokumentov a z vypočítaného výsledku.",
        "Ask about your taxes. It answers from your documents and the computed result.",
    ),
    ("Rakúsko (AT)", "Austria (AT)"),
    ("Regulovaný", "Regulated"),
    ("Rezident Slovenskej republiky", "Slovak tax resident"),
    ("Riadky priznania", "Return lines"),
    ("Riadky tlačiva overené", "Form lines verified"),
    ("Riadky tlačiva treba porovnať", "Form lines need checking"),
    ("Riadne podanie a platba dane", "Regular filing and tax payment"),
    (
        "Rok, rezidencia, stav daňovníka, odvody aj pripojenie asistenta na jednom mieste.",
        "Year, residency, taxpayer status, contributions and the assistant connection in one place.",
    ),
    ("Ročný priemerný kurz ECB", "Annual average ECB rate"),
    ("Sadzba je v podkladoch označená ako neoverená.", "The rate is marked unverified in the research."),
    ("Skontroluj môj výsledok", "Check my result"),
    ("Slovensko (SK)", "Slovakia (SK)"),
    ("Som verejne zdravotne poistený v SR", "I am publicly health-insured in Slovakia"),
    ("Spojené kráľovstvo (GB)", "United Kingdom (GB)"),
    ("Spojené štáty (US)", "United States (US)"),
    ("Spracúvam", "Working"),
    ("Späť", "Back"),
    ("Spôsob výpočtu", "Calculation method"),
    ("Staršie výpisy", "Older statements"),
    ("Stav daňovníka", "Taxpayer status"),
    ("Stav pripojenia", "Connection status"),
    ("Stiahnuť z ECB", "Download from ECB"),
    (
        "Suma navyše k tomu, čo platíš z iných príjmov. Každé číslo sa dá rozbaliť až po jednotlivú transakciu.",
        "Amount on top of what you pay on other income. Every number can be expanded down to a single transaction.",
    ),
    ("Svetlý režim", "Light mode"),
    ("SÚBOR", "FILE"),
    ("Termíny", "Deadlines"),
    ("Tmavý režim", "Dark mode"),
    ("Typ B", "Type B"),
    ("Uložiť a zavrieť", "Save and close"),
    ("Uložiť do Excelu", "Save to Excel"),
    ("Uložiť projekt", "Save project"),
    ("Unsloth", "Unsloth"),
    ("Upozornenia: ", "Warnings: "),
    ("Upraviť v Nastaveniach", "Edit in Settings"),
    ("Uznaný zápočet", "Recognised credit"),
    ("Variabilný symbol", "Variable symbol"),
    ("Vlastný", "Custom"),
    ("Vybrať súbory", "Choose files"),
    (
        "Vyrieš všetky chyby vo Výsledku a ulož podklady do Excelu.",
        "Resolve all errors in Result and save the supporting data to Excel.",
    ),
    ("Vysvetli časový test", "Explain the holding-period test"),
    ("Vážený priemer ceny", "Weighted average price"),
    ("Výdavky", "Expenses"),
    ("Výdavok", "Expense"),
    ("Výpisy", "Statements"),
    ("Výpisy z účtov", "Account statements"),
    (
        "Výpisy, kurzy a podklady odlož pre prípad kontroly.",
        "Keep statements, rates and supporting documents for an audit.",
    ),
    ("Výplaty z distribučných ETF", "Distributions from distributing ETFs"),
    ("Výpočet nehlási žiadny sporný bod.", "The calculation reports no contested point."),
    ("Výsledok", "Result"),
    ("Výsledok za rok", "Result for"),
    ("Výsledok za tento rok zatiaľ nie je vypočítaný.", "This year's result has not been computed yet."),
    ("Z ktorého roka je vyplatený zisk?", "Which year is the profit from?"),
    ("Zadaj sumu, napríklad 18 500,00", "Enter an amount, e.g. 18 500.00"),
    ("Zahodiť zmeny", "Discard changes"),
    (
        "Zahraničná daň sa vždy prepočítava ročným priemerom.",
        "Foreign tax is always converted at the annual average rate.",
    ),
    (
        "Zahraničné príjmy rozpíš po štátoch v oddiele XIII.",
        "Break foreign income down by country in section XIII.",
    ),
    (
        "Zaplať daň na svoj účet daňovníka s predčíslím 500208 v Štátnej pokladnici (8180).",
        "Pay the tax to your taxpayer account with prefix 500208 at the State Treasury (8180).",
    ),
    ("Zatiaľ nie je čo počítať.", "There is nothing to compute yet."),
    ("Zavrieť správy", "Close messages"),
    ("Zdaniteľné predaje cenných papierov", "Taxable securities sales"),
    ("Zdaňovací rok", "Tax year"),
    ("Zdravotná poisťovňa", "Health insurer"),
    ("Zdravotné poistenie", "Health insurance"),
    (
        "Zdravotné poistenie doplatíš až po ročnom zúčtovaní od zdravotnej poisťovne.",
        "Health insurance is settled after the annual reconciliation by your health insurer.",
    ),
    ("Zrazené v zahraničí", "Withheld abroad"),
    ("Základ dane", "Tax base"),
    ("Základ dane z iných príjmov", "Tax base from other income"),
    ("Základ dane § 8", "Tax base § 8"),
    (
        "Zákon pre nepodnikateľa metódu výslovne neurčuje; skontroluj s poradcom.",
        "The law does not explicitly set the method for a non-entrepreneur; check with an adviser.",
    ),
    ("chýba", "missing"),
    ("duplicitné", "duplicate"),
    ("iba pre hranicu povinného podania", "only for the mandatory filing threshold"),
    ("možný fond podľa ISIN – over typ", "possible fund by ISIN – check the type"),
    (
        "mzda po odpočte poistného a nezdaniteľnej časti (r. 78)",
        "salary after contributions and the non-taxable part (line 78)",
    ),
    ("nechaj prázdne a použi OPENAI_API_KEY", "leave empty to use OPENAI_API_KEY"),
    ("skontrolovať", "review"),
    ("sporné body nezakrývame", "we do not hide contested points"),
    ("súbor sa nenašiel", "file not found"),
    ("typ B", "type B"),
    ("z projektu", "from project"),
    ("z prostredia", "from environment"),
    ("zdaňuje sa každý kôš zvlášť", "each bucket is taxed separately"),
    ("{docs} dokumentov", "{docs} documents"),
    ("{overrides} ručných opráv", "{overrides} manual corrections"),
    ("§ 8 ods. 1 písm. e)", "§ 8(1)(e)"),
    ("§ 8 ods. 1 písm. k)", "§ 8(1)(k)"),
    ("§ 8 ods. 1 písm. t)", "§ 8(1)(t)"),
    ("Áno", "Yes"),
    ("Úroky a výplaty ETF (§ 7)", "Interest and ETF distributions (§ 7)"),
    ("Česko (CZ)", "Czechia (CZ)"),
    ("Čo importér overuje", "What the importer checks"),
    ("Čo sa posiela", "What is sent"),
    ("Čo treba skontrolovať", "What to review"),
    ("časový test a regulovaný trh", "holding test and regulated market"),
    ("Ďalšie roky pribudnú po overení pravidiel.", "More years will be added once their rules are verified."),
    ("Štát", "Country"),
    ("Žiadny príjem sa do priznania neuvádza.", "No income is reported in the return."),
    ("Jazyk aplikácie", "App language"),
    (
        "Predvolená je angličtina; ďalšie jazyky sa pridajú do katalógu.",
        "English is the default; more languages will be added to the catalogue.",
    ),
    ("{overrides} ručných opráv", "{overrides} manual corrections"),
    ("{docs} dokumentov", "{docs} documents"),
    ("Kurzy sa nenačítali: {error}", "Could not load exchange rates: {error}"),
    ("Projekt sa neotvoril: {error}", "Could not open the project: {error}"),
    ("Projekt sa neuložil: {error}", "Could not save the project: {error}"),
    ("{file}: tento výpis už je načítaný", "{file}: this statement is already loaded"),
    ("{file}: {broker}, {count} záznamov", "{file}: {broker}, {count} records"),
    ("Uložené: {path}", "Saved: {path}"),
    ("Rok", "Year"),
    ("daňový rezident SR", "Slovak tax resident"),
    ("Kurzy ECB načítané do", "ECB rates loaded to"),
    ("{count} súborov", "{count} files"),
    ("{count} záznamov", "{count} records"),
    ("{open} nevyriešených", "{open} unresolved"),
    ("Načítané do", "Loaded to"),
    (
        "Rezident SR · zdaňovací rok {year} · pravidlá podľa roka",
        "SK resident · tax year {year} · rules per year",
    ),
    ("{count} nástrojov", "{count} instruments"),
    ("{unclear} možných ETF/ETC na overenie", "{unclear} possible ETFs/ETCs to check"),
    ("{shown} z {total} nástrojov", "{shown} of {total} instruments"),
    ("Označiť ako", "Mark as"),
    ("Rezidencia {residency} – zatiaľ nepodporovaná", "Residency {residency} – not supported yet"),
    (
        "Pre rezidenciu {residency} zatiaľ nie sú pravidlá. V Nastaveniach prepni na Slovensko (SK).",
        "There are no rules for residency {residency} yet. Switch to Slovakia (SK) in Settings.",
    ),
    ("Chyby v dátach: {errors}", "Data errors: {errors}"),
    (
        "Zdaniteľné príjmy {income} sú nad hranicou {threshold}.",
        "Taxable income {income} is above the threshold {threshold}.",
    ),
    (
        "Zdaniteľné príjmy {income} sú pod hranicou {threshold}. Oslobodené príjmy sa nerátajú.",
        "Taxable income {income} is below the threshold {threshold}. Exempt income is not counted.",
    ),
    (
        "16 % zo základu § 7 + § 8. Zdravotná poisťovňa zúčtuje v roku {year}.",
        "16 % of the § 7 + § 8 base. The health insurer settles it in {year}.",
    ),
    ("Zobraziť riadky priznania typu B ({count} riadkov)", "Show type B return lines ({count} lines)"),
    (
        "Sadzba {rate} %. Ak zisk pochádza z roku 2024, sadzba je 10 % a doplatok by vyšiel {alternative}.",
        "Rate {rate} %. If the profit is from 2024, the rate is 10 % and the tax due would be {alternative}.",
    ),
    ("Akcia", "Stock"),
    ("Dlhopis", "Bond"),
    ("Kryptoaktívum", "Crypto"),
    ("CFD / derivát", "CFD / derivative"),
    ("Zamestnanec", "Employee"),
    ("Študent", "Student"),
    ("SZČO", "Self-employed"),
    ("Samoplatiteľ", "Self-payer"),
    ("Dôchodca", "Pensioner"),
    ("Nezamestnaný", "Unemployed"),
    ("Iný stav", "Other status"),
    ("Neviem", "Unknown"),
    ("Rezidencia", "Residency"),
    ("Cenné papiere", "Securities"),
    ("Deriváty", "Derivatives"),
    ("Príjmy § 8 spolu", "§ 8 income total"),
    ("Výdavky § 8 spolu", "§ 8 expenses total"),
    ("Čiastkový základ dane § 8", "Partial tax base § 8"),
    ("Príjmy § 7 (tab. 2, r. 11)", "§ 7 income (table 2, line 11)"),
    ("Osobitný základ dane § 7", "Separate tax base § 7"),
    ("Daň 19 % z r. 68", "Tax 19 % of line 68"),
    ("Úhrn zahraničných príjmov § 7", "Total foreign income § 7"),
    ("Daň zaplatená v zahraničí", "Tax paid abroad"),
    ("Daň uznaná na zápočet", "Tax recognised for credit"),
    ("Daň § 7 po zápočte", "§ 7 tax after credit"),
    ("Podiely na zisku spolu", "Profit shares total"),
    ("Osobitný základ dane § 51e", "Separate tax base § 51e"),
    ("Sadzba dane v %", "Tax rate %"),
    ("Daň", "Tax"),
    ("Úhrn podielov na zápočet", "Total shares for credit"),
    ("Daň po zápočte", "Tax after credit"),
    ("Daň § 51e spolu", "§ 51e tax total"),
    ("Nastavenia", "Settings"),
    ("{reviews} bodov na kontrolu", "{reviews} points to review"),
    (
        "Projekt, výpisy a opravy sú v lokálnom súbore. Na internet sa aplikácia pripája iba pri stiahnutí kurzov ECB.",
        "The project, statements and corrections are in a local file. The app goes online only to download ECB rates.",
    ),
    (
        "Oslobodenie 500 € podľa § 9 ods. 1 písm. i) je ročné a spoločné pre vybrané príjmy § 8. Uplatní sa na rozdiel príjmov a výdavkov, nie na hrubý príjem.",
        "The €500 exemption under § 9(1)(i) is annual and shared across selected § 8 income. It applies to the difference between income and expenses, not to gross income.",
    ),
    (
        "Opýtaj sa na svoje dane alebo pridaj dokument. Odpovedám z tvojich podkladov a z vypočítaného výsledku.",
        "Ask about your taxes or add a document. I answer from your files and the computed result.",
    ),
    (
        "PDF, XLSX, CSV, MD alebo TXT. Text sa číta lokálne a posiela sa iba v otázke, ktorú odošleš.",
        "PDF, XLSX, CSV, MD or TXT. Text is read locally and sent only with the question you submit.",
    ),
    ("Logovanie a diagnostika", "Logging and diagnostics"),
    ("Úroveň logovania", "Log level"),
    (
        "Zmena platí hneď; log sa ukladá do súboru v priečinku aplikácie.",
        "The change applies immediately; the log is stored in a file in the app folder.",
    ),
    ("Otvoriť priečinok", "Open folder"),
    ("Kopírovať diagnostiku", "Copy diagnostics"),
    ("Posledné záznamy", "Recent entries"),
    ("Zobraziť egui debug pri prejdení myšou", "Show egui debug on hover"),
    ("Chyba", "Error"),
    ("Upozornenie", "Warning"),
    (
        "Kľúč sa neukladá do projektu, platí len pre toto spustenie. Prázdne pole použije TAXMATH_API_KEY alebo OPENAI_API_KEY.",
        "The key is not saved to the project; it is valid for this run only. An empty field uses TAXMATH_API_KEY or OPENAI_API_KEY.",
    ),
    ("Krajina a pravidlá (research)", "Country and rules (research)"),
    ("Pravidlá pre {country} ({code})", "Rules for {country} ({code})"),
    (
        "Výpočet pre túto rezidenciu zatiaľ nie je implementovaný. Zobrazené sú iba research podklady; môžu byť nesprávne a nie sú daňovým poradenstvom.",
        "The calculation for this residency is not implemented yet. Only research notes are shown; they may be wrong and are not tax advice.",
    ),
    ("Sadzba (cap. zisk)", "Rate (capital gains)"),
    ("Daň z príjmu", "Income tax"),
    ("Časový test", "Time test"),
    ("Oslobodenie", "Allowance"),
    ("Odvody", "Contributions"),
    ("Spoľahlivosť researchu", "Research confidence"),
    ("Poznámky", "Notes"),
    ("Neoverené", "Unverified"),
    (
        "Daň z investícií sa počíta iba pre slovenskú rezidenciu (SK). Zvoľ SK alebo si prečítaj research pravidlá krajiny nižšie.",
        "Investment tax is computed only for Slovak residency (SK). Choose SK or read the country's research rules below.",
    ),
    ("Daňová rezidencia", "Tax residency"),
    ("Kľúč sa neukladá do projektu.", "The key is not stored in the project."),
    ("{count} dokumentov", "{count} documents"),
    ("Loss offset", "Loss offset"),
    ("Experimentálny nástroj", "Experimental tool"),
    (
        "Experimentálny nástroj – nie je daňové poradenstvo. Plne overené sú zatiaľ iba pravidlá pre slovenskú rezidenciu; ostatné krajiny sú AI research odhady a môžu byť nesprávne.",
        "Experimental tool – not tax advice. Only Slovak residency rules are implemented; other countries are AI research estimates and may be wrong.",
    ),
    (
        "Experimentálny nástroj – nie je daňové poradenstvo. Plne overené sú zatiaľ iba pravidlá pre slovenskú rezidenciu; ostatné krajiny sú AI research a môžu byť nesprávne.",
        "Experimental tool – not tax advice. Only Slovak residency rules are implemented; other countries are AI research and may be wrong.",
    ),
    ("Aktualizovať z GitHubu", "Update from GitHub"),
    ("Aktualizácia zlyhala", "Update failed"),
    (
        "Stiahne najnovšiu verziu z GitHubu a prepíše súbory aplikácie. Osobné dáta ostávajú nedotknuté.",
        "Downloads the latest version from GitHub and replaces the application files. Personal data stays untouched.",
    ),
    ("Aktualizácia dokončená.", "Update finished."),
    ("Skontrolovať aktualizáciu", "Check for update"),
];

fn catalog() -> &'static std::collections::HashMap<&'static str, &'static str> {
    static CATALOG: OnceLock<std::collections::HashMap<&'static str, &'static str>> = OnceLock::new();
    CATALOG.get_or_init(|| PAIRS.iter().copied().collect())
}

pub fn t(key: &'static str) -> &'static str {
    match lang() {
        Lang::Sk => key,
        Lang::En => catalog().get(key).copied().unwrap_or(key),
    }
}

/// Preklad šablóny s doplnením hodnôt: `tf("Daň: {sum}", &[("sum", "1,21 €")])`.
pub fn tf(key: &str, values: &[(&str, String)]) -> String {
    let mut text = if lang() == Lang::Sk {
        key.to_owned()
    } else {
        catalog().get(key).map(|value| (*value).to_owned()).unwrap_or_else(|| key.to_owned())
    };
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_default_and_slovak_keeps_source() {
        set_lang(Lang::En);
        assert_eq!(t("Výsledok"), "Result");
        set_lang(Lang::Sk);
        assert_eq!(t("Výsledok"), "Výsledok");
        set_lang(Lang::En);
    }
}
