# Croatia (HR) — Tax-year 2026 retail securities rules

**Evidence status:** LOW overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Private financial-asset capital gains are generally taxed at 12% if disposal occurs within a two-year holding period; disposal after two years is generally exempt. Annual aggregation and loss carry rules require confirmation in the 2026 consolidated statute.

**Tax category:** Separate capital income / capital gains category under Personal Income Tax Act....

**Holding period:** Two-year holding period; implement as statutory calendar period after confirming counting rule, not as 730 fixed days. [No fixed-day proxy encoded; use local statutory date arithmetic.]

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=0; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general personal annual exemption verified.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate capital income / capital gains category under Personal Income Tax Act. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Headline rate/tiers are described as source-reported or likely in research.md but are not sufficiently verified against the current 2026 consolidated primary statute; not an engine constant.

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

Country-specific rule: Separate capital income / capital gains category under Personal Income Tax Act. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Headline rate/tiers are described as source-reported or likely in research.md but are not sufficiently verified against the current 2026 consolidated primary statute; not an engine constant.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: both 200-day and 180-day holdings are within the stated two-year period; if the 12% capital-income treatment applies, €1,980 × 12% = €237.60.
2. Loss sale: assuming same-year same-category set-off is permitted, net €980 × 12% = €117.60. Offset conditions should be verified before engine deployment.
3. Loss larger than gains: gain €1,980 less loss €2,980 would create a €1,000 negative amount only if the loss set-off applies; current carry-forward treatment is not encoded. No carry-back assumed.
4. 365 vs 366 days: both are clearly less than two calendar years; the statutory exemption generally turns on a two-year period, not 365/366 days.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Croatian payer/custodian withholding may apply; foreign broker gains are generally self-reported. Exact obligations depend on instrument and tax residence. Broker reporting: Croatian payer/custodian withholding may apply; foreign broker gains are generally self-reported. Exact obligations depend on instrument and tax residence..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual capital-income reporting; Croatian forms and deadlines need official 2026 verification.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No statutory retail wash-sale window verified. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: No general stock-transfer stamp duty verified.; exit tax: No specific personal portfolio exit tax verified..

## Primary sources and pinpoint references

1. **Zakon o porezu na dohodak** — Croatia, statutory text portal (not official gazette). https://www.zakon.hr/z/85/Zakon-o-porezu-na-dohodak (pinpoint: Capital income / capital gains provisions; portal text must be cross-checked against Narodne Novine consolidated version; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The cited Zakon.hr page is a statutory text portal but not itself the official gazette; source quality is therefore lower than required.
- Do not hardcode 730 days: a statutory two-year anniversary test should be implemented as calendar date arithmetic once exact counting rule is confirmed.
- primary gazette source and current consolidation
- loss carry/offset
- ETF coverage
- realisation date
- wash-sale rule

### Open questions requiring local review

- Replace/confirm source against official Narodne Novine gazette and current 2026 amendments.
- Confirm exact two-year day-count convention and whether time test includes acquisition/disposal day.
- Confirm listed equity ETF units fall within same financial asset category.
- Confirm whether same-year losses offset only same asset type, the carry rules and 2026 reporting date.
- Confirm sale realisation date for exchange-traded securities.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
