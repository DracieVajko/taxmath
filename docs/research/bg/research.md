# Bulgaria (BG) — Tax-year 2026 retail securities rules

**Evidence status:** LOW overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Capital gains of individuals from qualifying transactions in financial instruments on regulated markets / qualifying growth markets can be exempt. Other taxable private disposal gains generally fall within the 10% personal income tax regime. Venue, instrument and ETF legal form determine eligibility.

**Tax category:** Ordinary personal income category; qualifying financial-instrument transactions may be exempt....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 BGN; applies to: No general annual share-capital-gain allowance verified.

**Rates and additional layers:** Capital-gains rates: 10%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Ordinary personal income category; qualifying financial-instrument transactions may be exempt. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Ordinary personal income category; qualifying financial-instrument transactions may be exempt. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: if stock X is a qualifying financial instrument sold on a qualifying regulated market/growth market, the disposal gain may be exempt (tax = 0). If it does not qualify, a 10% personal income tax may apply to the taxable gain after statutory cost rules.
2. Loss sale: whether the 1,000 loss offsets the 1,980 gain depends on the transaction exemption/category and statutory expense rules; this pass does not verify same-year loss netting. Do not automatically calculate a 980 net base.
3. Loss larger than gains: no carry-forward or offset rule is encoded. Treat excess expenses and losses as non-deductible until the current consolidated Act is checked.
4. 365 vs 366 days: no general holding-period exemption identified. Eligibility is primarily a market/instrument test, not a one-year holding test.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:**  Broker reporting: .
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual tax return under the Personal Income Taxes Act; 30 April following tax year is the general filing deadline, subject to current-year statutory confirmation.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific statutory retail wash-sale period verified; general anti-avoidance applies. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: No general securities capital-gains transaction tax identified; market and intermediary fees are not tax.; exit tax: No individual securities exit-tax rule verified for this profile..

## Primary sources and pinpoint references

1. **Personal Income Taxes Act (ЗДДФЛ), 2026 consolidated text** — National Revenue Agency / Bulgaria. https://nra.bg/wps/wcm/connect/nra.bg25863/e0dae38-32b9-40b7-8c21-ff7feed98935/%D0%97%D0%94%D0%94%D0%A4%D0%9B%2B2026.pdf (pinpoint: Art.13(1)(3), Additional Provisions §1(11) qualifying financial instruments; general rate provisions; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The legal exemption is market/instrument-specific; never apply it solely because a ticker is listed.
- 10% rate applies only to taxable income outside an exemption; other special capital-income rules may exist.
- 2026 official law full text not independently inspected in this pass
- ETF eligibility
- loss offset/carry
- cost basis method
- withholding/reporting detail

### Open questions requiring local review

- Confirm current legal definition of qualifying regulated-market and growth-market transactions, including non-EU venues and MTFs.
- Confirm if equity ETF units qualify as statutory financial instruments and whether fund type changes exemption.
- Confirm treatment of expenses, loss netting and whether unused losses are carried forward.
- Confirm cost-basis calculation and trade/settlement realisation date from official guidance.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
