# Denmark (DK) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Listed-share gains and losses are generally share income taxed at 27% up to the annual threshold and 42% above. Loss deductibility for listed shares depends on the tax authority having received acquisition information by the statutory deadline. ETFs can be taxed annually mark-to-market and classified as share or capital income depending on instrument status.

**Tax category:** Separate share-income category for shares; ETF classification may be share income or capital income with mark-to-market taxation....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 DKK; applies to: No general annual share-income exemption; DKK 79,400 is the 2026 27%/42% rate-band threshold and is recorded in rates.capital_gains_pct.

**Rates and additional layers:** Capital-gains rates: 27% up to 79400; 42%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate share-income category for shares; ETF classification may be share income or capital income with mark-to-market taxation. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Separate share-income category for shares; ETF classification may be share income or capital income with mark-to-market taxation. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: convert the 1,980 EUR gain into DKK under the applicable tax conversion method. Assuming the annual share-income amount remains below the DKK 79,400 2026 threshold, the 27% rate applies; above it the excess is taxed at 42%.
2. Loss sale: if the 1,000 loss is on listed shares and acquisition information was delivered to SKAT by the required deadline, the deductible loss can reduce eligible share income. If reporting condition is unmet, deduction may be denied; do not assume 980 net gain.
3. Loss larger than gains: carry-forward and matching are subject to SKAT share-loss rules and timely purchase reporting; the period and detailed carry mechanism need further verification.
4. 365 vs 366 days: no general share holding-period exemption. ETF mark-to-market classification can override a realised-gains model.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Danish banks/brokers generally report domestic listed-security transactions; foreign custody and foreign brokers require investor reporting. Acquisition data should reach SKAT by 1 July following purchase for loss deduction conditions. Broker reporting: Danish banks/brokers generally report domestic listed-security transactions; foreign custody and foreign brokers require investor reporting. Acquisition data should reach SKAT by 1 July following purchase for loss deduction conditions..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Calendar-year basis; share loss data must satisfy reporting-by-1-July condition after purchase. Annual tax return dates are set by SKAT.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo']
- **Reporting forms:** ['Annual tax return / foreign securities information']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No general statutory wash-sale window verified; anti-avoidance and timing rules may affect artificial transactions. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: No general Danish share transfer stamp duty identified.; exit tax: Exit taxation may apply to share gains on emigration; eligibility and deferral rules require review..

## Primary sources and pinpoint references

1. **Tax rates** — Danish Tax Agency (Skattestyrelsen). https://skat.dk/en-us/help/tax-rates (pinpoint: 2026 share-income thresholds and 27% / 42% rates; accessed 2026-12-23).
2. **Buying and selling shares and securities** — Danish Tax Agency (Skattestyrelsen). https://skat.dk/en-us/individuals/shares-and-securities/buying-and-selling-shares-and-securities (pinpoint: Share income treatment, losses and acquisition data deadline; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- A listed-stock-only implementation is insufficient for ETFs: a maintained security classification table is needed.
- The DKK79,400 value is the 2026 threshold for 27% share income, not an allowance.
- The 1 July reporting rule is a condition for loss deduction, not a wash-sale window.
- ETF ISIN classification details
- loss carry mechanics
- trade date
- exit tax specifics

### Open questions requiring local review

- Confirm whether DKK 79,400 threshold is for single taxpayers and exact married-couple aggregation mechanics.
- Classify each ETF by Danish tax list / ISIN and determine mark-to-market and income category.
- Confirm loss carry-forward and expiry conditions, and matching of listed share losses.
- Confirm whether exact disposal time is trade date for listed instruments.
- Verify emigration exit-tax threshold, deferral and treaty interaction.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
