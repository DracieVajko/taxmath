# Malta (MT) — Tax-year 2026 retail securities rules

**Evidence status:** LOW overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Malta taxation depends strongly on residence and domicile. A resident non-domiciled person is generally taxed on Malta-source income and foreign income remitted to Malta, while capital gains arising outside Malta may be outside the remittance basis. Malta Income Tax Act capital-gains rules and listing/market categories must be checked before applying ordinary rates.

**Tax category:** Capital gains under Income Tax Act Art.5, with residence/domicile/remittance-basis overlay....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** UNKNOWN / NOT VERIFIED EUR; applies to: No universal capital-gains exemption established for every resident/domicile combination.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: UNKNOWN / NOT VERIFIED; health: UNKNOWN / NOT VERIFIED. Local tax: UNKNOWN / NOT VERIFIED. Notes: Capital gains under Income Tax Act Art.5, with residence/domicile/remittance-basis overlay. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Capital gains under Income Tax Act Art.5, with residence/domicile/remittance-basis overlay. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: tax cannot be calculated without confirming the individual’s Malta residence, domicile, source of gain and remittance to Malta. A foreign-source gain of a resident non-domiciled person may be treated differently from Malta-source gains.
2. Loss sale: netting between listed securities gains and losses depends on the applicable Art.5 capital-gains category and domicile/remittance status; no amount is asserted.
3. Loss larger than gains: carry-forward, source matching and remittance treatment require current Malta Income Tax Act review; do not create an automatic capital-loss carry.
4. 365 vs 366 days: no general holding-period exemption identified from the reviewed MTCA pages; the residence/domicile/remittance classification is more important.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Malta domestic capital-gain withholding/reporting schedules may apply to transfers of shares; foreign brokers typically do not withhold Maltese tax. Broker reporting: Malta domestic capital-gain withholding/reporting schedules may apply to transfers of shares; foreign brokers typically do not withhold Maltese tax..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual income tax return and capital-gains schedules; exact form and deadline depend on taxpayer status.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific retail wash-sale window verified. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: Malta duty on documents and transfers may apply to transfers of marketable securities; listed-market exceptions and treaty/issuer scope must be checked.; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Exit/deemed disposal treatment depends on residence, domicile and asset location; not verified for all portfolio cases..

## Primary sources and pinpoint references

1. **2026 tax rates – individuals** — Malta Tax and Customs Administration. https://mtca.gov.mt/personal-tax/tax-rates/tax-ratesindividuals/2026 (pinpoint: 2026 individual rate tables; not a substitute for capital-gains-specific rules; accessed 2026-12-23).
2. **Taxation for individuals** — Malta Tax and Customs Administration. https://mtca.gov.mt/personal-tax/individual/taxationforindividuals (pinpoint: Residence, domicile and remittance basis overview; accessed 2026-12-23).
3. **Submission of schedules under Capital Gains Rules** — Malta Tax and Customs Administration. https://mtca.gov.mt/personal-tax/legal-and-technical/test/submission-of-schedules-under-the-capital-gains-rules (pinpoint: Capital Gains Rules schedules and company-share transfers; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- 2026 individual income-rate tables do not by themselves establish the capital-gains rate.
- No single Malta rate should be hard-coded without domicile and remittance-status inputs.
- capital gains rates and exemptions
- residence/domicile test details
- loss carry
- social contributions
- ETF status
- reporting/FX

### Open questions requiring local review

- Determine resident-domiciled vs resident-non-domiciled treatment for foreign listed shares/ETFs.
- Verify Art.5 capital gains computation, exemptions and listed-market share exceptions.
- Confirm loss offset and carry-forward for capital gains.
- Confirm whether foreign-source gains remitted to Malta are taxable and how remittance is traced.
- Confirm duty on transfers of listed shares and ETF units.
- Confirm current rate and treatment for each possible investor filing status.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
