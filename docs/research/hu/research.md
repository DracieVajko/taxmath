# Hungary (HU) — Tax-year 2026 retail securities rules

**Evidence status:** LOW overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Taxable securities gains of private individuals may be treated as controlled capital-market transactions (ETÜ) when statutory conditions are met, generally subject to 15% personal income tax; losses may be eligible for tax equalisation across years when properly declared. Social contribution tax treatment differs by transaction category.

**Tax category:** Separate controlled capital-market transaction / capital income category depending on conditions....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. Tax equalisation/loss carry mechanics for eligible ETÜ transactions not yet verified for 2026; no numeric carry-forward period is asserted.

**Allowance:** 0 HUF; applies to: No general annual personal capital gains allowance verified.

**Rates and additional layers:** Capital-gains rates: 15%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: UNKNOWN / NOT VERIFIED; health: UNKNOWN / NOT VERIFIED. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate controlled capital-market transaction / capital income category depending on conditions. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Separate controlled capital-market transaction / capital income category depending on conditions. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: if transaction qualifies as a controlled capital-market transaction (ETÜ), 1,980 EUR-equivalent is converted into HUF and generally taxed at 15% PIT. Any SZOCHO is transaction-category dependent and is not included without verification.
2. Loss sale: where both transactions qualify as ETÜ, calculate annual eligible ETÜ result after allowable costs; if net HUF result is 980 EUR-equivalent, 15% PIT would be the headline tax before any verified contribution layer.
3. Loss larger than gains: eligible ETÜ loss equalisation may be available only with proper declarations; the current carry window is not verified, so no deferred loss asset is computed.
4. 365 vs 366 days: no general one-year exemption identified for ETÜ securities gains.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Hungarian investment service providers may report and withhold in specified domestic cases; foreign broker accounts require annual self-reporting. Broker reporting: Hungarian investment service providers may report and withhold in specified domestic cases; foreign broker accounts require annual self-reporting..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual personal income tax return; exact 2026 ETÜ reporting and tax equalisation process needs NAV instruction review.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['documented_transaction_costs']
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific statutory retail wash-sale window verified; ETÜ rules and general anti-abuse apply. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: Financial transaction duty may affect some financial service providers; ordinary retail stock trades require instrument/broker-specific verification.; exit tax: UNKNOWN / NOT VERIFIED.

## Primary sources and pinpoint references

1. **A short summary on the taxation of private persons** — Hungarian National Tax and Customs Administration (NAV). https://nav.gov.hu/pfile/file?path=%2Fen%2Ftaxation%2Ftaxinfo%2Fa-short-summary-on-the-taxation-of-private-persons (pinpoint: 2026 private income-tax summary; securities income and controlled capital-market transactions; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- 15% PIT is an ETÜ/general securities income headline only where statutory conditions hold.
- Do not apply SZOCHO to every brokerage gain without checking ETÜ qualification and contribution ceilings/exceptions.
- SZOCHO base and thresholds
- loss carry mechanics
- ETF status
- 2026 filing/withholding

### Open questions requiring local review

- Verify current 2026 Personal Income Tax Act and Social Contribution Tax Act provisions for ETÜ.
- Confirm carry-forward duration and tax equalisation eligibility, including declaration requirements.
- Confirm when 13% SZOCHO applies or is excluded for ETÜ and other listed share gains.
- Confirm ETF units qualify as ETÜ instruments and fund-specific rules.
- Confirm cost-basis method, wash sale and transaction date.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
