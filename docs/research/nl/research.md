# Netherlands (NL) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

For a resident individual with ordinary portfolio holdings, listed shares and most ETFs are usually Box 3 assets rather than taxed per realised sale. In 2026 Box 3 applies a 36% tax rate to calculated Box 3 income, with a €59,357 tax-free asset amount per person. The system includes a deemed-return calculation and a counter-calculation based on actual return where applicable.

**Tax category:** Box 3 wealth/investment income system; not conventional realised capital-gains tax....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 59357 EUR; applies to: Tax-free Box 3 net asset amount per person, not a realised gains allowance.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: 36%. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Box 3 wealth/investment income system; not conventional realised capital-gains tax. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. The 36% rate applies to calculated Box 3 income, not to each realised securities gain.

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

Country-specific rule: Box 3 wealth/investment income system; not conventional realised capital-gains tax. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. The 36% rate applies to calculated Box 3 income, not to each realised securities gain.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: a realised gain of 1,980 EUR is not taxed directly as a transaction. The 2026 Box 3 liability depends on total 1 January asset value, debt, tax-free asset amount (€59,357 per person), deemed return/actual-return comparison and the 36% Box 3 tax rate.
2. Loss sale: selling a security at a 1,000 loss does not automatically create a deductible capital loss under standard Box 3. Portfolio-wide actual return and asset valuation data are needed; per-trade 980 gain is not the base.
3. Loss larger than gains: no per-sale carry-forward loss bucket exists in the standard Box 3 model. Negative actual return treatment is a separate Box 3 computation and should not be modeled as capital-loss carry without legal authority.
4. 365 vs 366 days: holding period of the individual share generally does not affect Box 3 tax. Account/asset values at the statutory valuation date matter.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** No standard broker withholding on private Box 3 share gains; assets and balances are included in annual income-tax return. Foreign accounts require disclosure. Broker reporting: No standard broker withholding on private Box 3 share gains; assets and balances are included in annual income-tax return. Foreign accounts require disclosure..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual income tax return (Box 3). Year-end/valuation-date asset data, liabilities and asset category are required.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No statutory wash-sale rule for per-sale gains because ordinary retail portfolio shares are generally not taxed on each disposal; anti-abuse applies to Box 3 shifting. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: No general Dutch stock transfer tax on ordinary retail market purchases verified.; exit tax: Emigration can trigger deemed disposal/exit claims for substantial interests (Box 2); ordinary Box 3 holdings generally treated differently..

## Primary sources and pinpoint references

1. **Calculation of Box 3 income 2026** — Dutch Tax Administration (Belastingdienst). https://www.belastingdienst.nl/wps/wcm/connect/nl/box-3/content/berekening-box-3-inkomen-2026 (pinpoint: 2026 Box 3 36% rate and €59,357 tax-free amount; accessed 2026-12-23).
2. **What is my actual return?** — Dutch Tax Administration (Belastingdienst). https://www.belastingdienst.nl/wps/wcm/connect/nl/box-3/content/wat-is-mijn-werkelijk-rendement (pinpoint: Actual-return counter-calculation and Box 3 methodology; accessed 2026-12-23).
3. **New Box 3 legislation definitive – what does it mean?** — Dutch Tax Administration. https://fiscaaldienstverleners.belastingdienst.nl/nieuwe-box-3-wetgeving-definitief-wat-betekent-dit-voor-u-en-uw-klanten/ (pinpoint: Future Box 3 legislation and planned 2029 commencement; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- Do not feed realized_gains and realized_losses into a conventional CGT function for ordinary Box 3 assets.
- Engine needs net asset value, debt, reference date, asset classification and actual return data.
- The 36% and €59,357 values are confirmed on Belastingdienst 2026 guidance.
- final deemed-return percentages
- negative actual-return loss carry
- special substantial holdings and funds
- asset valuation FX

### Open questions requiring local review

- Confirm the final 2026 deemed return percentage for shares/other assets and the exact annual formula.
- Confirm whether taxpayer can use actual return as lower amount and negative actual return treatment/carryforward.
- Confirm exact asset valuation date and valuation method for listed securities/ETFs.
- Confirm 2026 treatment of foreign tax credit and foreign brokerage accounts.
- Track new Box 3 law enacted in December 2026 and effective date 1 January 2029.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
