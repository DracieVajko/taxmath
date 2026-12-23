# Sweden (SE) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

In an ordinary taxable account, listed-share and listed-fund gains are generally taxed at 30% in the capital income category. Listed equity share losses can offset gains on listed shares; residual losses from qualifying listed shares/funds are generally deductible at 70% in the capital deficit computation. ISK and insurance accounts are separate regimes.

**Tax category:** Capital income; flat 30% tax on capital gains, with loss offset and capital-deficit reductions....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=True; against_ordinary_income=False; carry_forward_years=0; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 SEK; applies to: No general annual capital-gains allowance verified.

**Rates and additional layers:** Capital-gains rates: 30%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Capital income; flat 30% tax on capital gains, with loss offset and capital-deficit reductions. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Capital income; flat 30% tax on capital gains, with loss offset and capital-deficit reductions. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: assuming no other capital-income offsets and a 30% capital rate, €1,980-equivalent gain gives €594-equivalent tax; actual reporting and tax are in SEK using official FX rules.
2. Loss sale: if the €1,000-equivalent loss is a qualifying listed share loss, net €980 × 30% = €294-equivalent tax.
3. Loss larger than gains: net listed-share loss €1,000-equivalent remaining after gains is generally deductible at 70% in the capital deficit computation; the resulting tax reduction is not the same as a carried-forward capital loss.
4. 365 vs 366 days: no general holding-period exemption for ordinary listed shares. ISK is a separate annual standard-income model.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Domestic brokers typically report share disposals to Skatteverket; foreign brokers require taxpayer calculation and Schedule K4 reporting. Broker reporting: Domestic brokers typically report share disposals to Skatteverket; foreign brokers require taxpayer calculation and Schedule K4 reporting..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual income tax return; K4 annex for shares and securities; exact 2027 dates apply to 2026 disposals.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['average_cost_or_fifo_statutory_method_requires_review']
- **Reporting forms:** ['K4']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific statutory retail wash-sale window identified in sources retrieved. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: No general exit tax on private Swedish share holdings verified; deferral and treaty rules may apply to other assets..

## Primary sources and pinpoint references

1. **Offsetting and allocation of securities gains and losses** — Swedish Tax Agency (Skatteverket). https://www.skatteverket.se/privat/skatter/vardepapper/kvittningochkvotering.4.7be5268414bea0646945a21.html (pinpoint: Listed share loss offsets; 70% deduction of residual eligible losses; accessed 2026-12-23).
2. **Sale of shares and other securities** — Swedish Tax Agency (Skatteverket). https://www.skatteverket.se/privat/skatter/vardepapper/forsaljningavaktierochandravardepapper.4.7.4a47257e143e26725ae.html (pinpoint: K4 reporting and securities calculation; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- Do not treat ISK or capital insurance holdings as realised CGT; those are annual schablon-income systems.
- A residual 70% loss deduction is not equivalent to carry-forward; unused deficit is generally handled under the tax credit rules for that year.
- cost basis exact default
- cross-category loss rules
- trade/settlement date
- 2026 rate-credit boundaries

### Open questions requiring local review

- Confirm FIFO vs average-cost formula for each share class and broker lot.
- Confirm residual loss 70% reduction and capital-deficit tax reduction thresholds in 2026.
- Confirm fund/ETF category and which unlisted funds are outside listed-share offset rules.
- Confirm trade date, foreign currency conversion and cross-account matching.
- Confirm no specific wash-sale rule in statutory text (not just absence in guidance).
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
