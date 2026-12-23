# Estonia (EE) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

In an ordinary taxable account, disposal gain on securities is taxable as transfer-of-property income: sale proceeds less documented acquisition cost and qualifying expenses. FIFO or weighted average may be used for same-class securities. Losses on securities can offset securities gains and unused losses may be carried forward when declared. A separate investment-account regime defers taxation until withdrawals exceed contributions.

**Tax category:** Ordinary income tax on property-transfer gains; optional investment-account deferral system....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general annual personal capital gains allowance verified for ordinary taxable account.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: 22%. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Ordinary income tax on property-transfer gains; optional investment-account deferral system. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Ordinary income tax on property-transfer gains; optional investment-account deferral system. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: €1,980 gain × 22% = €435.60 before any eligible cost deductions. This assumes ordinary taxable-account treatment and excludes special investment-account deferral.
2. Loss sale: if both disposals are declared eligible securities disposals, net €980 × 22% = €215.60. FIFO or weighted-average basis applies by same-class security; the annual result depends on deductible costs.
3. Loss larger than gains: gain €1,980 and loss €2,980 yields €1,000 net securities loss only if the loss is declared and the statutory offset conditions are met; carry-forward duration still needs confirmation.
4. 365 vs 366 days: no general holding-period exemption identified for ordinary listed shares. A separate investment-account regime defers taxation based on contributions/withdrawals, not the lot age.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Estonian providers may report/withhold in limited cases; foreign brokers generally require investor self-declaration. Investment-account statements must satisfy reporting requirements. Broker reporting: Estonian providers may report/withhold in limited cases; foreign brokers generally require investor self-declaration. Investment-account statements must satisfy reporting requirements..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual personal income tax return, generally by 30 April; securities income is reported in the capital gains/investment account schedules.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo', 'weighted_average']
- **Reporting forms:** ['Form A / securities schedules; investment-account statement']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No statutory retail wash-sale window verified; artificial arrangements may be subject to general anti-avoidance. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Exit taxation for ordinary private securities holdings not verified; investment-account residency change treatment requires separate analysis..

## Primary sources and pinpoint references

1. **Securities and investment account** — Estonian Tax and Customs Board. https://emta.ee/en/private-client/taxes-and-payment/taxable-income/securities-and-investment-account (pinpoint: Income Tax Act §§15, 37, 38(6), 39; acquisition cost, FIFO/weighted average, losses and investment account; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- Standard taxable-account disposal and the investment-account regime are separate tax computations.
- FIFO or weighted average is accepted for same-class securities under EMTA guidance.
- No time test identified.
- loss carry expiry details
- 2026 precise rate confirmation
- ETF-specific rules
- trade/settlement date

### Open questions requiring local review

- Confirm current 2026 income tax rate and statutory effective date with consolidated Income Tax Act.
- Confirm loss carry-forward duration and whether all securities categories can be netted.
- Confirm sale date for listed shares and ETFs (transaction vs settlement).
- Determine ETF/fund unit treatment, including distributing and accumulating funds.
- Confirm exit tax and investment-account closeout if tax residence changes.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
