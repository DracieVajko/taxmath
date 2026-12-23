# Slovenia (SI) — Tax-year 2026 retail securities rules

**Evidence status:** LOW overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Private capital gains on securities are taxed in a separate capital-income category with a rate that decreases with holding period; the historical schedule is 25% up to five years, 20% after five, 15% after ten and exemption after fifteen years. The 2026 consolidated law and any recent changes require verification before exact engine coding.

**Tax category:** Separate capital-income tax on capital gains from securities....

**Holding period:** Holding-period rate bands are expressed in years; current 2026 schedule is not verified. [No fixed-day proxy encoded; use local statutory date arithmetic.]

**Loss matching and carry:** same_category_only=True; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general personal annual allowance verified.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate capital-income tax on capital gains from securities. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Headline rate/tiers are described as source-reported or likely in research.md but are not sufficiently verified against the current 2026 consolidated primary statute; not an engine constant.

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

Country-specific rule: Separate capital-income tax on capital gains from securities. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Headline rate/tiers are described as source-reported or likely in research.md but are not sufficiently verified against the current 2026 consolidated primary statute; not an engine constant.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: under the historic/likely sub-five-year 25% rate, €1,980 × 25% = €495. This is illustrative only; the precise 2026 rate schedule is not verified.
2. Loss sale: assuming same-category offset is permitted and the 25% rate applies, net €980 × 25% = €245; the loss matching and rate remain unverified.
3. Loss larger than gains: a net loss of €1,000 cannot be assumed to carry forward; confirm the current ZDoh-2 loss ledger before implementing.
4. 365 vs 366 days: both remain within the under-five-year rate tier under the historic schedule; exact 2026 schedule and anniversary counting need statutory verification.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Foreign broker gains generally self-reported to FURS; domestic intermediary withholding/reporting depends on instrument and account. Broker reporting: Foreign broker gains generally self-reported to FURS; domestic intermediary withholding/reporting depends on instrument and account..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual return for capital gains from securities; filing deadline and form (DOHKAP) are set by FURS each year.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo']
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific statutory wash-sale window verified; anti-abuse and rules for artificial loss may apply. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: No general private-portfolio exit tax verified..

## Primary sources and pinpoint references

1. **Income tax – capital income** — Financial Administration of the Republic of Slovenia (FURS). https://www.fu.gov.si/davki_in_druge_dajatve/podrocja/dohodnina/dohodnina_dohodek_iz_kapitala (pinpoint: Capital gains from securities, shares and investment coupons; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- Rates in summary are historic/likely schedule and are not encoded as confirmed 2026 tiers pending statutory audit.
- Slovenia has separate individual investment account (INR) provisions which must not be conflated with standard taxable brokerage.
- current 2026 holding-period schedule
- loss carry/offset
- ETF rules
- cost basis and realization date

### Open questions requiring local review

- Verify 2026 progressive holding-period rates and exemption threshold in current ZDoh-2 amendments.
- Confirm loss offset among shares and investment fund units, and carry-forward duration.
- Confirm ETF classification and special INR regime transition.
- Confirm trade/settlement realization date and cost basis.
- Confirm transaction tax and exit/deemed-disposal rules.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
