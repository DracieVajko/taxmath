# Switzerland (CH) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Private individuals’ gains from sale of movable private assets such as shares are generally tax-exempt federally and in cantons. If the taxpayer is classified as a professional securities dealer, gains become taxable business income and losses may be deductible. Federal Tax Administration Circular No.36 safe-harbour criteria inform but do not replace overall assessment.

**Tax category:** Private capital gains exempt; professional securities dealing is self-employment/business income....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=False; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=0; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 CHF; applies to: Not applicable for private tax-exempt capital gains.

**Rates and additional layers:** Capital-gains rates: 0%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: Cantonal and communal wealth tax on year-end securities value may apply; not a capital-gains tax.. Notes: Private capital gains exempt; professional securities dealing is self-employment/business income. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Private capital gains exempt; professional securities dealing is self-employment/business income. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: for a private investor, a 1,980 EUR-equivalent gain on movable private assets such as shares is generally exempt from federal and cantonal income tax; cantonal wealth tax may still apply to the year-end holding.
2. Loss sale: private capital losses are generally not deductible, so the 1,000 loss does not reduce taxable income. The gain remains tax-exempt for a private investor.
3. Loss larger than gains: a 1,000 EUR-equivalent net private capital loss is generally not carried to offset other income. If classified as professional securities trading, a different business-income result may apply.
4. 365 vs 366 days: no general holding-period test for private share gains; classification as private vs professional is more important than lot age.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** No Swiss income-tax withholding on ordinary private secondary-market share sale gains; foreign withholding and dividend taxes are separate. Broker reporting: No Swiss income-tax withholding on ordinary private secondary-market share sale gains; foreign withholding and dividend taxes are separate..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual cantonal tax return; report securities for wealth-tax purposes and disclose income as required by canton.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No statutory wash-sale rule for private tax-exempt gains identified; professional-trader classification and anti-abuse remain relevant. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: Swiss securities transfer stamp duty may apply when a Swiss securities dealer intermediates a transaction: generally 0.075% Swiss and 0.15% foreign securities, subject to exemptions and dealer status.; transaction tax: Federal securities transfer stamp duty (Umsatzabgabe) is transaction-level; not a private capital-gains tax.; exit tax: UNKNOWN / NOT VERIFIED.

## Primary sources and pinpoint references

1. **Swiss tax system – dossier on income tax** — Swiss Federal Tax Administration (ESTV). https://www.estv.admin.ch/estv/en/home/federal-direct-tax/information/swiss-tax-system/dossier-tax-information.html (pinpoint: DBG Art.16(3), private movable-capital gains exempt; Art.18 professional income; accessed 2026-12-23).
2. **Income tax on natural persons – complete dossier** — Swiss Federal Tax Administration (ESTV). https://www.estv.admin.ch/dam/estv/de/dokumente/estv/steuersystem/dossier-steuerinformationen/d/d-einkommenssteuer-natuerlicher-personen-gesamter-text.pdf.download.pdf/d-einkommenssteuer-natuerlicher-personen-gesamter-text.pdf (pinpoint: Private capital gains and professional securities trader criteria; PDF page around 47; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- For the stated non-professional profile, private gains are generally exempt; the critical risk is reclassification as a professional securities trader.
- The source PDF needs direct page screenshot and full text review before production; current profile is summary-level.
- Private loss deductions are generally not available against taxable income.
- canton-specific wealth tax
- stamp-duty exemptions
- professional trader classification facts
- source PDF page-level verification

### Open questions requiring local review

- Confirm cantonal implementation and 2026 wealth tax by canton of residence.
- Confirm all applicable Circular No.36 safe-harbour criteria and whether failure automatically means professional status (it does not necessarily).
- Confirm federal/cantonal stamp-duty exemptions, including foreign brokers and qualifying securities dealers.
- Confirm exit tax, migration and professional trader treatment.
- Check ETF legal form and foreign tax credit separately.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
