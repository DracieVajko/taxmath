# Austria (AT) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Private portfolio gains on listed shares and fund units generally fall under special-taxed capital income (KESt/27.5%); domestic withholding may discharge the liability, while foreign-custody income is generally self-assessed. Loss netting is restricted to capital-income categories.

**Tax category:** Private capital income under EStG §27; generally special rate under §27a....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=True; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general personal capital-gains allowance identified for private share disposal; verify any special exemptions.

**Rates and additional layers:** Capital-gains rates: 27.5%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Private capital income under EStG §27; generally special rate under §27a. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

## Calculation formula — pseudocode

```text
INPUT: resident tax status, tax-year calendar, account regime, instrument/ETF legal
       classification, lot dates, quantities, allowable costs, transaction dates,
       FX rates, total income/filing status, other capital income and prior losses.

1. Establish tax residence, treaty position and taxable account regime.
2. Classify each security / ETF under the local statutory definition.
3. Apply any holding-period, admission-to-market or special-account test.
4. Determine disposal date under domestic tax law (do not assume trade/settlement).
5. Convert each acquisition and disposal amount using the official FX method.
6. Compute proceeds - allowable basis - expenses and apply local matching buckets.
7. Apply permitted loss carry, loss caps and exemptions in statutory order.
8. Compute tax under the correct annual rate table and personal-income context.
9. Add only applicable surtaxes, local taxes, social/health contribution layers.
10. Reconcile withholding, foreign credits, broker reporting and return forms.

Country-specific rule: Private capital income under EStG §27; generally special rate under §27a. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: assuming the 27.5% special rate applies and no regular-tax option, €1,980 × 27.5% = €544.50 before any tax credit/foreign tax adjustment.
2. Loss sale: assuming the €1,000 loss is eligible for set-off in the same Austrian capital-income bucket, net €980 × 27.5% = €269.50. Actual permitted loss bucket must be confirmed from §27(8); no universal cross-category netting is assumed.
3. Loss larger than gains: gain €1,980, loss €2,980 gives a €1,000 negative balance only if both trades qualify for same-year set-off in the same bucket; carry and bucket not fully verified, so no carry amount encoded.
4. 365 vs 366 days: no general holding-period exemption for ordinary private share gains; the same special rate normally applies. Legacy pre-2011 transitional rules are a separate acquisition-date test.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Domestic Austrian paying agents generally withhold KESt; foreign broker/custodian income is generally declared in the tax return. Verify fund reporting and foreign withholding credits. Broker reporting: Domestic Austrian paying agents generally withhold KESt; foreign broker/custodian income is generally declared in the tax return. Verify fund reporting and foreign withholding credits..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Calendar tax year; foreign broker gains normally included in annual income-tax return. Exact filing deadlines depend on filing method.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo']
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; General anti-abuse rules may apply; no statutory retail-share wash-sale window verified. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: No general Austrian share-transfer stamp duty identified for ordinary retail exchange trades.; transaction tax: Not verified for all venue/product cases.; exit tax: Austrian exit taxation may apply on loss of Austrian taxing rights over shares; thresholds and relief depend on destination and legal form..

## Primary sources and pinpoint references

1. **Besteuerung von Kapitalerträgen im Inland** — Austrian Federal Ministry of Finance. https://www.bmf.gv.at/themen/steuern/sparen-veranlagen/besteuerung-kapitalertraege-inland.html (pinpoint: EStG §§27, 27a; special tax rate 27.5%; accessed 2026-12-23).
2. **Verluste aus der Veräußerung von Kapitalvermögen und Derivaten** — Austrian Federal Ministry of Finance. https://www.bmf.gv.at/themen/steuern/sparen-veranlagen/verluste-aus-veraeusserung-von-kapitalvermoegen-und-derivaten.html (pinpoint: EStG §27(8), loss offset restrictions; accessed 2026-12-23).
3. **Substanzgewinne / realisierte Wertsteigerungen** — Austrian Federal Ministry of Finance. https://www.bmf.gv.at/themen/steuern/sparen-veranlagen/substanzgewinne-bzw-einkuenfte-aus-realisierten-wertsteigerungen.html (pinpoint: Shares and investment fund units; grandfathering / disposal; accessed 2026-12-23).
4. **Einkommensteuerrichtlinien 2026** — Austrian Federal Ministry of Finance. https://findok.bmf.gv.at/findok/volltext?segmentId=0c42b002-5cd8-4905-a656-af90403fa2f1 (pinpoint: Administrative guidance, §27; 2026 edition; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- 27.5% is confirmed by BMF guidance for most realised private capital gains; savings-deposit interest is a different 25% category.
- Ordinary share disposals acquired before 1 January 2011 may be grandfathered under transitional rules; this is not a general one-year exemption.
- A regular-rate option may apply where lower; do not model as a universal flat rate.
- loss carry-forward duration
- wash-sale / anti-abuse application
- trade versus settlement date
- 2026 ETF product-specific classifications

### Open questions requiring local review

- Exact loss buckets and carry-forward mechanics for each listed-share/ETF classification require statutory-level review.
- Exact statutory time of disposal for exchange-traded securities (trade vs settlement) not verified.
- ETF fund reporting/qualification and foreign broker reporting requirements need ISIN-level analysis.
- Exit-tax thresholds and EU/EEA deferral details need verification.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
