# Finland (FI) — Tax-year 2026 retail securities rules

**Evidence status:** HIGH overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Share disposals are capital income; gains are calculated by selling price less acquisition cost and expenses. A small-sales rule may exempt gains if total gross sale prices for qualifying assets are no more than €1,000 in the tax year. Losses offset capital gains and then other capital income; unused losses carry forward five years, not against earned income. FIFO applies per securities account.

**Tax category:** Capital income under Income Tax Act; progressive two-rate capital-income schedule....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=True; against_ordinary_income=False; carry_forward_years=5; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 1000 EUR; applies to: Gross annual sales-price threshold for certain property disposals; not a €1,000 net gain exemption.

**Rates and additional layers:** Capital-gains rates: 30% up to 30000; 34%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Capital income under Income Tax Act; progressive two-rate capital-income schedule. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Capital income under Income Tax Act; progressive two-rate capital-income schedule. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: assuming aggregate gross sale proceeds exceed €1,000, capital-income tax on €1,980 = €594 at 30% (and would be €673.20 if the investor is already above €30,000 of annual capital income). Gross proceeds, not just gain, determine the small-sales rule.
2. Loss sale: if net taxable capital income remains below €30,000 and the loss is deductible, €1,980 − €1,000 = €980; €980 × 30% = €294. Remaining loss can offset other capital income after capital gains.
3. Loss larger than gains: €1,980 − €2,980 = €−1,000. It can reduce other capital income; any unused amount carries forward five years. It cannot offset earned income.
4. 365 vs 366 days: no general holding-period exemption for ordinary listed shares. FIFO applies per securities account regardless of holding age.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Finnish brokers may withhold/pay tax on certain domestic income, but share-sale gains are generally self-reported; foreign broker transactions reported by taxpayer. Broker reporting: Finnish brokers may withhold/pay tax on certain domestic income, but share-sale gains are generally self-reported; foreign broker transactions reported by taxpayer..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual pre-completed tax return, normally corrected by the deadline assigned by Vero; no general advance withholding on foreign broker share-sale gains.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo_per_securities_account']
- **Reporting forms:** ['Pre-completed tax return / securities gains schedule']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No numeric wash-sale window verified; artificial loss realisation can be challenged under general anti-avoidance rules. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: No general deemed-disposal exit tax for private securities portfolio verified..

## Primary sources and pinpoint references

1. **Selling shares** — Finnish Tax Administration (Vero). https://www.vero.fi/en/individuals/property/investments/selling-shares/ (pinpoint: Gain calculation, €1,000 gross sales threshold, tax rates, losses, five-year carry-forward and FIFO; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The €1,000 test is based on aggregate gross sales prices, not net gain.
- Loss offset is broader than share-gains-only: after offsetting capital gains, remaining losses may offset other capital income.
- No carry-back.
- ETF product exceptions
- exact realization date
- numeric anti-wash window (none identified)

### Open questions requiring local review

- Confirm 2026 capital-income thresholds and rates remain €30,000 / 30% / 34%.
- Check whether all ETF units are treated like shares or some fund redemptions have separate tax treatment.
- Confirm trade date or settlement date for exchange-traded shares.
- Clarify scope of anti-avoidance in repeated same-security reacquisitions.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
