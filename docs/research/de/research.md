# Germany (DE) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Private share and ETF gains are generally investment income taxed at 25% withholding tax plus solidarity surcharge (26.375% combined, before church tax), with €1,000 saver allowance per individual. Losses from share disposals are ring-fenced to gains from share disposals; other capital losses have their own offset limits. ETFs have partial-exemption rules by fund type.

**Tax category:** Separate investment income (Einkünfte aus Kapitalvermögen), flat withholding tax under §32d....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 1000 EUR; applies to: Sparer-Pauschbetrag per individual, generally shared across investment income.

**Rates and additional layers:** Capital-gains rates: 26.375%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: UNKNOWN / NOT VERIFIED. Local tax: Church tax may apply (8% or 9% of income-tax component); no general municipal income tax on private capital income.. Notes: Separate investment income (Einkünfte aus Kapitalvermögen), flat withholding tax under §32d. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Health and long-term-care contributions may apply to investment income for some voluntarily insured statutory-health-insurance members; no universal zero rate is safe.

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

Country-specific rule: Separate investment income (Einkünfte aus Kapitalvermögen), flat withholding tax under §32d. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Health and long-term-care contributions may apply to investment income for some voluntarily insured statutory-health-insurance members; no universal zero rate is safe.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: €1,980 × 26.375% = €522.23 (rounded to cents), assuming the whole gain is subject to the 25% flat tax plus solidarity surcharge, no church tax and no remaining €1,000 saver allowance.
2. Loss sale: if the €1,000 loss and €1,980 gain are both qualifying share disposals, net €980 × 26.375% = €258.48. The stock-loss ring-fence applies; a share loss cannot offset ETF distributions or interest.
3. Loss larger than gains: share gain €1,980 and share loss €2,980 gives €1,000 net share loss; it cannot offset other income categories and may be carried forward within the share-sale-loss bucket subject to required certificates/assessment.
4. 365 vs 366 days: no holding-period test for ordinary private share/ETF investment income; the same flat tax generally applies.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** German paying agents normally withhold Kapitalertragsteuer/solidarity/church tax and provide annual tax certificate; foreign brokers generally require declaration in Anlage KAP. Broker reporting: German paying agents normally withhold Kapitalertragsteuer/solidarity/church tax and provide annual tax certificate; foreign brokers generally require declaration in Anlage KAP..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual income tax return where no domestic withholding or correction/assessment is required; ordinary filing deadlines apply.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo_per_custody_account']
- **Reporting forms:** ['Anlage KAP']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No numeric wash-sale window verified; §42 AO general abuse doctrine and case law may apply to artificial loss transactions. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Exit tax under EStG §6 generally concerns substantial corporate shareholdings (typically at least 1% in past five years), not an ordinary diversified retail portfolio..

## Primary sources and pinpoint references

1. **Einkommensteuer-Hinweise 2026, §20** — German Federal Ministry of Finance. https://esth.bundesfinanzministerium.de/lsth/2026/A-Einkommensteuergesetz/II-Einkommen-2-24b/8-Die-einzelnen-Einkunftsarten-13-24b/e-Kapitalvermoegen-20/Paragraf-20/paragraf-20.html (pinpoint: EStG §20(6) capital loss offset restrictions including share-sale loss ring-fence; accessed 2026-12-23).
2. **Abgeltungsteuer** — German Federal Ministry of Finance. https://www.bundesfinanzministerium.de/Content/DE/Standardartikel/Themen/Steuern/Steuerarten/Abgeltungsteuer/abgeltungsteuer.html (pinpoint: 25% withholding tax and solidarity surcharge framework; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- §20(6) share-sale loss bucket cannot offset ETF distributions, interest or ordinary income; only qualifying share-sale gains.
- 25% + 5.5% solidarity surcharge on the tax amount = 26.375%, before church tax.
- No holding-period test.
- ETF tax partial exemption values by fund class
- trade date
- anti-abuse scope
- carry-forward administrative mechanics

### Open questions requiring local review

- Verify €1,000 saver allowance and 2026 rate text in current §20/§32d law.
- Check ETF partial exemptions and minimum equity ratio under Investment Tax Act.
- Confirm unlimited carry-forward and required loss certificates for the special stock-loss bucket.
- Confirm trade vs settlement realization date.
- Check foreign broker data, reporting and church-tax status fields.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
