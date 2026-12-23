# Latvia (LV) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Income from capital gains is taxed at 25.5% from 2025 onward. A qualifying investment-account regime can defer tax until withdrawals exceed contributions. Quarterly declaration and payment thresholds depend on gross proceeds; loss offset mechanics require more detailed current statutory verification.

**Tax category:** Separate capital gains category under Personal Income Tax Law....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general personal annual exemption verified for share disposal gains.

**Rates and additional layers:** Capital-gains rates: 25.5%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate capital gains category under Personal Income Tax Law. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Separate capital gains category under Personal Income Tax Law. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: assuming a 25.5% capital-gains rate and taxable gain of 1,980 EUR, gross tax = 504.90 EUR. This assumes the gain is measured in EUR and there are no allowable deductions; real foreign-currency trades must be converted under VID rules.
2. Loss sale: assuming the 1,000 loss is deductible in the same capital-gains category, net 980 EUR × 25.5% = 249.90 EUR. Same-year loss netting is not yet verified to statutory level, so this is a conditional result.
3. Loss larger than gains: gain 1,980 less loss 2,980 produces a net loss of 1,000 only if same-category offset is authorised. Carry-forward is not verified; engine must not retain a loss balance without legal support.
4. 365 vs 366 days: no general holding-period exemption for listed share disposal gains.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Latvian domestic payer may report; foreign broker transactions are declared by taxpayer. Investment account reporting can defer taxable event. Broker reporting: Latvian domestic payer may report; foreign broker transactions are declared by taxpayer. Investment account reporting can defer taxable event..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Quarterly declaration where aggregate capital-asset proceeds exceed €1,000: generally by the 15th of following month with payment by the 23rd; annual declaration may apply below threshold. Verify current VID instructions.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No numeric wash-sale window verified. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Exit taxation for private capital assets not verified..

## Primary sources and pinpoint references

1. **Income tax on capital gains** — Latvian State Revenue Service (VID). https://www.vid.gov.lv/en/income-tax-capital-gains (pinpoint: 25.5% capital gains tax and declaration deadlines; accessed 2026-12-23).
2. **Ienākuma nodoklis no kapitāla pieauguma** — Latvian State Revenue Service (VID). https://www.vid.gov.lv/lv/ienakuma-nodoklis-no-kapitala-pieauguma (pinpoint: Latvian guidance on taxable capital gains; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The 25.5% rate is a post-2025 rate; do not use older 20% rate.
- Investment-account regime is a deferral system, not an exemption.
- €1,000 quarterly threshold relates to declaration timing, not a tax-free gain allowance.
- loss carry/offset rules
- cost-basis method
- FX method
- ETF tax classification

### Open questions requiring local review

- Confirm loss netting and whether unused losses can be carried forward or back under 2026 law.
- Confirm threshold is gross sale proceeds and exact quarterly vs annual return timing.
- Confirm ETF units fall into same category and fund-specific tax treatment.
- Confirm official FX conversion basis for non-EUR trades.
- Confirm trade/settlement date and investment-account evidence requirements.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
