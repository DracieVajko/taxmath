# United Kingdom (GB) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

For 2026/27, ordinary individual capital gains on shares are generally taxed at 18% to the extent they fall within unused basic-rate band and 24% above. Annual exempt amount is £3,000. Share matching is mandatory: same-day acquisitions, acquisitions in following 30 days, then Section 104 pooled average cost; this is a matching rule, not a total loss-denial wash-sale rule.

**Tax category:** Separate Capital Gains Tax regime....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 3000 GBP; applies to: Annual exempt amount for total chargeable gains, shared across assets.

**Rates and additional layers:** Capital-gains rates: 18%; 24%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate Capital Gains Tax regime. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Separate Capital Gains Tax regime. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: annual exempt amount is £3,000. The €1,980 gain must be translated to GBP at HMRC rules; tax is zero only if aggregate chargeable gains for the UK tax year remain within £3,000.
2. Loss sale: gain and loss are computed in GBP under transaction-date FX; if both are eligible, net gain is 980 EUR-equivalent but not a reportable GBP tax base until converted lot by lot. Annual £3,000 exemption applies to total gains.
3. Loss larger than gains: eligible net capital losses can be carried forward indefinitely if claimed within the required time; they cannot generally offset ordinary income.
4. 365 vs 366 days: no general holding-period exemption. Same-day/30-day acquisition matching and Section 104 pooling are basis-identification rules, not a holding-period tax rate.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** No general broker withholding on share CGT; taxpayer self-reports through Self Assessment or UK property/CGT real-time service where relevant. Reportable gains/losses may require UK return. Broker reporting: No general broker withholding on share CGT; taxpayer self-reports through Self Assessment or UK property/CGT real-time service where relevant. Reportable gains/losses may require UK return..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** UK tax year 6 April–5 April; disposal date generally unconditional contract date. Self Assessment filing and payment deadlines apply after the tax year.
- **Trade vs settlement:** trade_date
- **Cost basis:** ['same_day', '30_day_matching', 'section_104_pool']
- **Reporting forms:** ['Self Assessment', 'SA108']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = False; window_days = UNKNOWN / NOT VERIFIED; UK share identification rules match same-day acquisitions and acquisitions within 30 days after disposal before using the Section 104 pool; this is a basis-matching rule, not a U.S.-style wash-sale loss prohibition. Consequence: Acquired shares are matched under TCGA 1992 §106A; do not model this as automatic loss disallowance.
- **Other levies:** stamp duty: Stamp Duty Reserve Tax (SDRT) / Stamp Duty generally 0.5% on certain purchases of UK shares; not a tax on the seller’s capital gain.; transaction tax: SDRT/Stamp Duty on purchases; rates and exceptions depend on instrument and settlement system.; exit tax: UK does not generally impose a broad CGT exit tax on ordinary individuals leaving, but temporary non-residence rules may tax gains on return; special share/fund rules apply..

## Primary sources and pinpoint references

1. **Capital Gains Tax rates** — HM Revenue & Customs (HMRC). https://www.gov.uk/capital-gains-tax/rates (pinpoint: 2026/27 rates, 18% / 24%; accessed 2026-12-23).
2. **HS284 Shares and Capital Gains Tax 2026** — HM Revenue & Customs (HMRC). https://www.gov.uk/government/publications/shares-and-capital-gains-tax-hs284-self-assessment-helpsheet/hs284-shares-and-capital-gains-tax-2026 (pinpoint: Same-day, 30-day and Section 104 pool matching; accessed 2026-12-23).
3. **Share identification rules** — HM Revenue & Customs (HMRC). https://www.gov.uk/hmrc-internal-manuals/capital-gains-manual/cg51555 (pinpoint: TCGA 1992 §106A share matching rules; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- UK tax year is not calendar year; module must use 6 April–5 April.
- 30-day rule is share identification/cost-basis matching, not an automatic wash-sale loss disallowance.
- 18%/24% depend on the unused basic-rate band, not a flat rate for all gains.
- exact threshold interaction with income tax band
- foreign exchange conversion
- ETF/offshore fund-specific rules

### Open questions requiring local review

- Confirm current annual exempt amount and rate applicability for tax year 2026/27.
- Confirm if non-resident temporary absence rules capture this profile’s share disposals.
- Confirm foreign currency conversion method and reportable disposal thresholds.
- Confirm ETF classification including offshore funds, reporting funds and accumulation units.
- Confirm trade date rule for all listed instruments and stamp duty exceptions.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
