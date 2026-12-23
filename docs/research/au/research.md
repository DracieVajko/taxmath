# Australia (AU) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Capital gains from shares and ETFs are included in assessable income. Individuals may receive a 50% CGT discount for assets held at least 12 months; losses offset capital gains only and unused net capital losses carry forward indefinitely. For shares, CGT event timing generally follows contract date, not settlement.

**Tax category:** Capital gains are included in assessable income and taxed at marginal income-tax rates; CGT discount may apply....

**Holding period:** At least 12 months holding for 50% individual CGT discount; calendar-month calculation, not a universal 365-day counter. [No fixed-day proxy encoded; use local statutory date arithmetic.]

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 AUD; applies to: No annual general share-gains exemption; discount reduces eligible capital gain by 50%.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 2. Local tax: Medicare levy generally 2% may apply on taxable income; Medicare levy surcharge may apply depending on income and private health insurance status.. Notes: Capital gains are included in assessable income and taxed at marginal income-tax rates; CGT discount may apply. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Capital gains are included in assessable income and taxed at marginal income-tax rates; CGT discount may apply. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: a 200-day holding does not qualify for the individual 50% CGT discount. The capital gain of 1,980 EUR-equivalent is converted to AUD under ATO event-date FX rules and included in assessable income; tax = marginal income-tax impact plus any applicable Medicare levy. Exact tax requires total taxable income and residency/levy status.
2. Loss sale: assuming the 1,000 EUR-equivalent loss is a recognised capital loss, net capital gain before discount = 980 EUR-equivalent. Because both lots are held less than 12 months, no 50% discount applies. The AUD result is computed per transaction/event date, not by converting the net EUR total.
3. Loss larger than gains: net capital loss = 1,000 EUR-equivalent after a 2,980 loss; capital losses offset capital gains only and unused losses carry forward indefinitely. They cannot offset salary or ordinary income.
4. 365 vs 366 days: the discount requires at least 12 months, calculated by calendar dates; use ATO statutory timing, not a universal fixed 365-day rule.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** No standard CGT withholding for ordinary listed shares held by resident individual; foreign residents and certain transactions have special withholding. Taxpayer reports in annual return. Broker reporting: No standard CGT withholding for ordinary listed shares held by resident individual; foreign residents and certain transactions have special withholding. Taxpayer reports in annual return..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Australian income year 1 July–30 June; report capital gains in annual income tax return. Contract date usually triggers CGT event A1.
- **Trade vs settlement:** trade_date
- **Cost basis:** ['specific_identification_or_fifo_requires_records']
- **Reporting forms:** ['Individual income tax return']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No prescribed statutory 30-day wash-sale period; ATO may apply Part IVA/general anti-avoidance to artificial wash sales. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Departure may trigger CGT event I1 deemed disposal of many assets when ceasing Australian residency, subject to exclusions/elections..

## Primary sources and pinpoint references

1. **CGT discount** — Australian Taxation Office (ATO). https://www.ato.gov.au/individuals-and-families/investments-and-assets/capital-gains-tax/capital-gains-tax-discount (pinpoint: 50% discount for individuals where asset held at least 12 months; accessed 2026-12-23).
2. **Capital losses** — Australian Taxation Office (ATO). https://www.ato.gov.au/individuals-and-families/investments-and-assets/capital-gains-tax/capital-losses (pinpoint: Capital losses offset capital gains and carry forward; accessed 2026-12-23).
3. **Shares and units** — Australian Taxation Office (ATO). https://www.ato.gov.au/individuals-and-families/investments-and-assets/capital-gains-tax/shares-and-units (pinpoint: CGT treatment of shares and units/ETFs; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- Australia uses income year 1 July–30 June, not calendar year.
- For shares, contract date is normally CGT event A1; settlement date generally does not control.
- The 50% discount is a reduction in capital gain, not a tax rate.
- No Medicare contribution is a flat capital-gains tax; 2% is a levy on taxable income subject to statutory rules.
- specific lot method
- 2026 Medicare threshold and surcharge
- FX conversion detail
- wash-sale anti-avoidance edge cases

### Open questions requiring local review

- Confirm Medicare levy applicability and 2026 income thresholds for investor-specific case.
- Confirm 12-month period counting where acquisition/disposal date exact; discount exclusion when held less than 12 months.
- Confirm wash-sale anti-avoidance case law examples and same-security reacquisition.
- Confirm FX conversion rate source and treatment per acquisition/disposal event.
- Confirm ETF trusts vs foreign ETFs and capital gains attribution.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
