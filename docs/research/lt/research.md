# Lithuania (LT) — Tax-year 2026 retail securities rules

**Evidence status:** LOW overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Ordinary taxable-account gains from disposal of financial instruments are calculated from proceeds minus acquisition cost and mandatory costs, with a general €500 annual exemption. A separate investment-account regime is available. The 2026 progressive bands and the special treatment of instruments held at least five years require precise statutory confirmation.

**Tax category:** Property-disposal income / financial-instrument gains in personal income tax; separate investment-account regime....

**Holding period:** UNKNOWN: holding-period treatment is not sufficiently verified.

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 500 EUR; applies to: Annual exemption on qualifying financial-instrument disposal gains in ordinary account; not available in the same manner under investment-account regime.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Property-disposal income / financial-instrument gains in personal income tax; separate investment-account regime. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Reported 2026 rate bands were not retained because thresholds and scope were not verified at statutory level.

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

Country-specific rule: Property-disposal income / financial-instrument gains in personal income tax; separate investment-account regime. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Reported 2026 rate bands were not retained because thresholds and scope were not verified at statutory level.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: ordinary account gain is reduced by the stated €500 annual exemption if the transaction qualifies; €1,980 − €500 = €1,480 taxable amount before the applicable 2026 rate. The rate band and threshold are deliberately null pending official statutory verification.
2. Loss sale: the effect of a €1,000 realised loss on another securities gain is not verified. Do not calculate 1,480 − 1,000 unless current GPM law confirms netting order before the annual exemption.
3. Loss larger than gains: no carry-forward or ordinary-income offset is asserted. Preserve the disposal-level loss record for review but do not book a tax loss asset.
4. 365 vs 366 days: the reported five-year holding provision was not verified as a general securities exemption; no time test should be enabled in production from this package.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Domestic brokers may report; foreign-account income and financial-instrument gains generally self-reported in annual GPM return. Broker reporting: Domestic brokers may report; foreign-account income and financial-instrument gains generally self-reported in annual GPM return..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual GPM311 return; ordinary filing deadline generally 1 May following year, subject to official 2026 instruction.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['documented_acquisition_cost']
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific statutory retail wash-sale window verified. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Exit tax on ordinary individual share portfolio not verified..

## Primary sources and pinpoint references

1. **How are proceeds from sale of financial instruments taxed?** — Lithuanian State Tax Inspectorate (VMI). https://www.vmi.lt/evmi/kaip-apmokestinamos-finansini%C5%B3-priemoni%C5%B3-pardavimo-pajamos- (pinpoint: Financial instrument sales, acquisition costs and annual €500 exemption; accessed 2026-12-23).
2. **Taxation of residents / financial instruments** — Lithuanian State Tax Inspectorate (VMI). https://www.vmi.lt/evmi/5737 (pinpoint: Personal income tax treatment of financial instrument disposal; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The four nominal rate values shown are indicative only pending official 2026 thresholds; band boundaries are intentionally null.
- Do not interpret the five-year rule as automatically tax-free without current statute.
- 2026 progressive thresholds
- five-year treatment exact scope
- loss offset/carry
- ETF classification
- trade date

### Open questions requiring local review

- Verify exact 2026 income-tax bands and annual VDU thresholds; do not populate band boundaries from estimates.
- Verify five-year holding treatment and whether it is a separate rate or exemption.
- Confirm losses between securities and carry-forward under current GPM law.
- Confirm investment-account election and €500 exemption interaction.
- Confirm ETF unit tax categories and FX conversion.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
