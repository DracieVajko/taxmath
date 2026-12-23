# Canada (CA) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Capital gains are generally included in income at a 50% inclusion rate for 2026 under current enacted law after the proposed increase was cancelled. Net capital losses offset taxable capital gains, can be carried back three years and forward indefinitely, but cannot generally offset ordinary income. Superficial-loss rules apply to identical property acquired in the 30 days before/after a loss sale and still held by the taxpayer/affiliated person at the end of the period.

**Tax category:** Capital gains included in taxable income at statutory inclusion rate; federal and provincial marginal rates apply....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=3. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 CAD; applies to: No general annual CGT exemption for listed securities.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: Provincial/territorial income-tax rates apply to taxable capital gains as part of taxable income; province is required.. Notes: Capital gains included in taxable income at statutory inclusion rate; federal and provincial marginal rates apply. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Capital gains included in taxable income at statutory inclusion rate; federal and provincial marginal rates apply. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: capital gain 1,980 EUR-equivalent is translated into CAD using the applicable event-date exchange rates. At a 50% inclusion rate, 990 EUR-equivalent enters taxable income before applying federal/provincial marginal rates.
2. Loss sale: net capital gain 980 EUR-equivalent, assuming both transactions are eligible and no superficial-loss rule applies. Taxable capital gain at 50% inclusion = 490 EUR-equivalent, converted transaction by transaction to CAD.
3. Loss larger than gains: net capital loss 1,000 EUR-equivalent is not deductible against ordinary income; it may be carried back three taxation years or forward indefinitely to offset taxable capital gains.
4. 365 vs 366 days: no general holding-period exemption or discount for ordinary Canadian listed shares. A superficial loss can be denied if identical property is acquired within the statutory 30-day window.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Canadian brokers report T5008 in applicable cases; taxpayer calculates adjusted cost base and reports Schedule 3. Foreign brokers may not issue Canadian slips. Broker reporting: Canadian brokers report T5008 in applicable cases; taxpayer calculates adjusted cost base and reports Schedule 3. Foreign brokers may not issue Canadian slips..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual T1 income tax return; capital gains reported on Schedule 3. Foreign property reporting (T1135) if specified foreign property cost exceeds threshold.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['average_cost_acb_per_identical_property']
- **Reporting forms:** ['T1', 'Schedule 3', 'T1135 if applicable']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = True; window_days = 30; Identical property acquired by taxpayer or affiliated person in period beginning 30 days before and ending 30 days after disposition, with ownership at end of period. Consequence: Loss is a superficial loss and is denied currently; generally added to adjusted cost base of replacement property under statutory conditions.
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Deemed disposition at fair market value on emigration for many capital properties, subject to exclusions and deferral; shares/ETF holdings may qualify..

## Primary sources and pinpoint references

1. **T4037 Capital Gains** — Canada Revenue Agency (CRA). https://www.canada.ca/en/revenue-agency/services/forms-publications/publications/t4037/capital-gains.html (pinpoint: Net capital losses: carry back 3 years, forward indefinitely; accessed 2026-12-23).
2. **Superficial losses** — Canada Revenue Agency (CRA). https://www.canada.ca/en/revenue-agency/services/tax/individuals/topics/about-your-tax-return/completing-a-tax-return/reporting-income/line-12700-capital-gains/superficial-losses.html (pinpoint: 30-day before/after identical property repurchase test; accessed 2026-12-23).
3. **Update on proposed capital gains taxation changes** — Canada Revenue Agency (CRA). https://www.canada.ca/en/revenue-agency/news/newsroom/tax-tips/tax-tips-2025/update-cra-administration-proposed-capital-gains-taxation-changes.html (pinpoint: 2025 cancellation/update of proposed inclusion-rate increase; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- ACB is averaged across identical properties; no specific-lot selection for identical shares.
- Province/territory required to estimate tax rate.
- T1135 foreign-property reporting may be relevant even though it does not itself impose capital gains tax.
- 2026 enacted inclusion rate check
- provincial rate table
- trade date and FX basis
- specific ETF identification

### Open questions requiring local review

- Confirm 50% inclusion rate is unchanged for all 2026 capital gains through enacted Finance Act / ITA text.
- Confirm capital gains inclusion rate treatment for high-value gains and any 2026 draft proposals not enacted.
- Confirm FX conversion method, transaction dates and ACB pooling for foreign brokerage accounts.
- Confirm superficial-loss affiliated-person scope and ETF replacement equivalence.
- Confirm provincial tax, AMT and principal-residence rules are out of scope.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
