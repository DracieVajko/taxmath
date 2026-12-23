# Greece (GR) — Tax-year 2026 retail securities rules

**Evidence status:** LOW overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Capital gains from listed shares may be taxed at 15% where the participation threshold is met; small retail holdings below the statutory percentage threshold may be exempt. The applicable percentage threshold, acquisition-date transition and ETF unit classification need direct verification before engine use.

**Tax category:** Separate capital gains category under Greek Income Tax Code (Law 4172/2013)....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general annual share-gain allowance verified.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate capital gains category under Greek Income Tax Code (Law 4172/2013). Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Headline rate/tiers are described as source-reported or likely in research.md but are not sufficiently verified against the current 2026 consolidated primary statute; not an engine constant.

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

Country-specific rule: Separate capital gains category under Greek Income Tax Code (Law 4172/2013). Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Headline rate/tiers are described as source-reported or likely in research.md but are not sufficiently verified against the current 2026 consolidated primary statute; not an engine constant.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: if the taxpayer’s listed-company holding is below the statutory participation threshold and the exemption applies, tax may be zero; if the 15% charge applies, tax on 1,980 EUR-equivalent is 297 EUR before other statutory adjustments.
2. Loss sale: if both gain and loss fall in the same taxable Greek capital-gains category, a 980 EUR-equivalent net gain at 15% would be 147 EUR. The participation threshold and loss netting must be confirmed first.
3. Loss larger than gains: no loss carry-forward/offset amount is asserted because the current rules were not fully verified. A net loss must not offset salary or ordinary income by default.
4. 365 vs 366 days: no general holding-period exemption identified; participation percentage, acquisition date and whether the instrument is a listed share are key.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Listed-share gains generally reported by taxpayer; Greek intermediaries may withhold tax in certain cases. Foreign broker obligations require self-declaration. Broker reporting: Listed-share gains generally reported by taxpayer; Greek intermediaries may withhold tax in certain cases. Foreign broker obligations require self-declaration..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual income tax return; exact codes and deadlines for 2026 need AADE instructions.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific wash-sale window verified. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: Greek transaction/stock exchange levies may apply to sales of listed shares; exact rates and exemption scope must be confirmed for relevant venue and instrument.; transaction tax: Transaction levies may apply independently of CGT.; exit tax: No personal share-portfolio exit tax verified..

## Primary sources and pinpoint references

1. **Income categories and taxation** — Independent Authority for Public Revenue (AADE). https://www.aade.gr/en/greeks-abroad-non-residents/income-taxation/income-categories-and-income-taxation-greece (pinpoint: Income Tax Code Arts.42–43, capital gains; accessed 2026-12-23).
2. **Tax residence of natural persons** — Independent Authority for Public Revenue (AADE). https://www.aade.gr/en/greeks-abroad-non-residents/income-taxation/tax-residence-natural-persons-itc (pinpoint: Greek tax-residency criteria; accessed 2026-12-23).
3. **Income Tax Code Law 4172/2013 consolidated** — AADE legislation portal. https://nomothesia-pre.aade.gr/eli/pri/law/2013/07/23/4172/consolidated/20251212 (pinpoint: Arts.42–43, capital gains; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The 15% headline rate should not be applied without checking the participation threshold and statutory exception.
- This module cannot yet calculate a normal small retail portfolio as a definitive 15% tax result.
- participation threshold exact value
- ETF classification
- loss netting/carry
- transaction taxes
- 2026 filing and withholding

### Open questions requiring local review

- Confirm exact listed-company participation threshold (commonly 0.5%) and relevant acquisition date condition in 2026 text.
- Confirm ETF units and UCITS/fund units are subject to identical or separate rules.
- Confirm losses net against eligible gains and carry-forward period.
- Confirm transaction levy rates and settlement rules for foreign exchanges.
- Confirm any non-resident/source tax or exit taxation.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
