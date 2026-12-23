# Czechia (CZ) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

For individuals, share-sale income may be exempt where gross annual proceeds stay within CZK 100,000 or the statutory three-year holding time test is met. Otherwise the gain is generally other income taxed through the progressive personal income-tax scale. A 2026 statutory change removed the CZK 40 million cap on the time-test exemption.

**Tax category:** Other income under Income Tax Act §10, with statutory exemption tests....

**Holding period:** Three-year securities time test; use statutory calendar dates, not a fixed 1,095-day counter. [No fixed-day proxy encoded; use local statutory date arithmetic.]

**Loss matching and carry:** same_category_only=False; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=0; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 100000 CZK; applies to: Gross annual sale-proceeds exemption threshold (not a net-gain allowance); applies to qualifying securities disposals.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: 15%; 23%. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Other income under Income Tax Act §10, with statutory exemption tests. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Other income under Income Tax Act §10, with statutory exemption tests. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: first check whether aggregate gross annual sale proceeds from securities are at or below CZK 100,000; if so, the exemption may apply regardless of the 200-day holding. Otherwise, a 200-day lot fails the three-year time test and gain is included in §10 other income under the 15%/23% progressive scale.
2. Loss sale: the 1,000 loss cannot automatically be netted against the 1,980 gain as a separate negative §10 item; expenses are limited by the source-specific rules. Current netting treatment requires statutory confirmation.
3. Loss larger than gains: no general capital-loss carry-forward for private §10 security disposals is encoded; excess costs cannot be assumed to offset salary or future-year gains.
4. 365 vs 366 days: both are far below the three-year test. The relevant comparison is three calendar years and/or the CZK 100,000 gross-proceeds exemption.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Czech broker may report/withhold in specific cases; ordinary resident individuals generally include taxable sale income in annual return. Foreign broker sales are self-reported. Broker reporting: Czech broker may report/withhold in specific cases; ordinary resident individuals generally include taxable sale income in annual return. Foreign broker sales are self-reported..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual personal income tax return; ordinary deadline and electronic/foreign-income extensions should be parameterised by filing year.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['documented_acquisition_cost']
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific wash-sale window verified; general substance/abuse doctrine may apply. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: No general Czech stock exchange transfer tax identified.; exit tax: Exit taxation may apply to certain transfers of assets to a foreign permanent establishment / business; ordinary private retail portfolio exit-tax application not verified..

## Primary sources and pinpoint references

1. **Other income – individuals** — Czech Financial Administration. https://financnisprava.gov.cz/cs/dane/dane/dan-z-prijmu/fyzicke-osoby/ostatni (pinpoint: Securities sale exemption: CZK 100,000 proceeds and 3-year holding test; accessed 2026-12-23).
2. **Tax changes for 2026** — Czech Financial Administration. https://financnisprava.gov.cz/cs/financni-sprava/media-a-verejnost/tiskove-zpravy-gfr/tiskove-zpravy-2026/danove-novinky-pro-rok-2026 (pinpoint: 2026 changes including removal of CZK 40m ceiling for qualifying time-test exemption; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- CZK 100,000 is a gross proceeds threshold, not an annual profit allowance.
- The three-year test is a statutory time test; exactly 365/366 days is irrelevant.
- 15%/23% are personal income-tax bands; annual threshold figures for 2026 are intentionally not encoded without verification.
- exact 2026 bracket thresholds
- ETF classification
- cost basis and losses between disposals
- trade/settlement timing
- 2026 legal text exact effective status

### Open questions requiring local review

- Verify 2026 consolidated wording in Act No. 586/1992 Coll. §§4, 10 and effective date of CZK 40m cap removal.
- Confirm whether ETF units are securities for both exemption tests.
- Confirm computation where expenses exceed proceeds and whether same-source losses from multiple disposals net within §10.
- Confirm current CZK 100,000 proceeds threshold and aggregation rules.
- Confirm trade-date vs settlement-date disposal for exchange transactions.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
