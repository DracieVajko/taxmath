# Norway (NO) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Share gains/losses and share-component investment products are subject to an upward adjustment factor; for 2026 the effective rate is 37.84% (22% general income tax × factor 1.72). Taxable gains may be reduced by unused shielding allowance; losses receive corresponding uplift. Share savings account (ASK) has a separate deferral regime.

**Tax category:** Share income category with gross-up factor; effective tax 37.84% for 2026....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** UNKNOWN / NOT VERIFIED NOK; applies to: Annual shielding allowance may reduce share gains; exact amount depends on share/account history and is not a fixed personal allowance.

**Rates and additional layers:** Capital-gains rates: 37.84%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Share income category with gross-up factor; effective tax 37.84% for 2026. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Share income category with gross-up factor; effective tax 37.84% for 2026. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: headline share-gain tax is 37.84% before shielding allowance. On 1,980 EUR-equivalent, gross tax would be 749.23 EUR-equivalent before NOK conversion and any unused shielding deduction.
2. Loss sale: if the 1,000 loss is eligible and both positions are ordinary share income, net 980 EUR-equivalent × 37.84% = 370.83 EUR-equivalent before shielding and currency conversion.
3. Loss larger than gains: net share loss is generally deductible within the share-income regime at the uplifted rate; exact carry/offset ledger and interaction with shielding must be computed under Norwegian rules, not a generic capital-loss carry.
4. 365 vs 366 days: no general holding-period exemption; shielding allowance and ASK account rules matter instead.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Norwegian brokers report through third-party reporting; foreign brokers require taxpayer reporting in annual tax return. ASK defers tax until withdrawals exceed deposits. Broker reporting: Norwegian brokers report through third-party reporting; foreign brokers require taxpayer reporting in annual tax return. ASK defers tax until withdrawals exceed deposits..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Calendar income year; annual tax return and advance tax where required.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo']
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No numeric wash-sale window verified; general tax avoidance rules may apply. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Norwegian exit tax on latent gains for shares/financial instruments has material rules; threshold, security scope and payment/deferral changed in recent years and require 2026 statute verification..

## Primary sources and pinpoint references

1. **Factor for upward adjustment of gain/loss or dividend on shares** — Norwegian Tax Administration (Skatteetaten). https://www.skatteetaten.no/en/rates/factor-for-upward-adjustment-of-gainloss-or-dividend-on-shares/ (pinpoint: 2026 adjustment factor 1.72; effective 37.84%; accessed 2026-12-23).
2. **Shares and securities** — Norwegian Tax Administration (Skatteetaten). https://www.skatteetaten.no/en/person/taxes/get-the-taxes-right/shares-and-securities/ (pinpoint: Shares, losses, shielding and ASK treatment; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- 37.84% is effective rate from factor 1.72 applied to 22% base tax; it is not a nominal separate statutory CGT rate.
- ASK and ordinary brokerage accounts require separate state machines.
- Do not treat all equity ETFs as share-component products; determine share proportion and statutory category.
- shielding allowance amount/carry
- exit tax details
- ETF share-component classification
- loss carry mechanics

### Open questions requiring local review

- Confirm 2026 shielding deduction, carry-forward and exact allocation by share class.
- Confirm loss offset/carry and whether share losses can offset any other share income categories.
- Confirm share savings account withdrawal rules and whether loss is recognised only on closure.
- Confirm 2026 exit-tax threshold, payment/deferral and treatment of foreign share accounts.
- Confirm currency conversion and trade date.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
