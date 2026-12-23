# Luxembourg (LU) — Tax-year 2026 retail securities rules

**Evidence status:** LOW overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

For private portfolios, share disposals may be speculative and taxable as ordinary income if sold within six months; long-term gains on a substantial participation (more than 10%) may remain taxable, while ordinary small holdings held beyond the period may be exempt. A €500 annual minor-gains threshold and other allowances require exact statutory verification.

**Tax category:** Speculative income vs non-speculative capital gain; significant participation has special treatment....

**Holding period:** Six-month speculative-disposal period; use calendar-month arithmetic. A substantial participation (>10%) is subject to separate rules. [No fixed-day proxy encoded; use local statutory date arithmetic.]

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 500 EUR; applies to: Threshold for certain non-speculative capital gains; exact applicability and netting conditions require current statute verification.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: UNKNOWN / NOT VERIFIED. Local tax: UNKNOWN / NOT VERIFIED. Notes: Speculative income vs non-speculative capital gain; significant participation has special treatment. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. 1.4% long-term care contribution applicability to private investment gains is not established.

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

Country-specific rule: Speculative income vs non-speculative capital gain; significant participation has special treatment. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. 1.4% long-term care contribution applicability to private investment gains is not established.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: a 200-day holding is likely beyond the six-month speculative period, but the exact calendar-month interval and participation test must be checked. For a small private holding, ordinary long-term gains may be exempt; a substantial participation is treated separately.
2. Loss sale: the 180-day lot may be within six months while the 200-day gain lot may be outside; do not net a speculative loss against an exempt long-term gain unless Luxembourg law expressly permits it.
3. Loss larger than gains: loss offset and carry-forward for speculative gains are not established in this source bundle; no negative carry amount is encoded.
4. 365 vs 366 days: both are beyond six months, but the substantial participation exception and calendar-month test continue to matter.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Foreign broker share disposals generally self-reported; domestic custody does not necessarily withhold CGT on private sales. Broker reporting: Foreign broker share disposals generally self-reported; domestic custody does not necessarily withhold CGT on private sales..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual income tax return; non-speculative capital gains may be reported under the relevant miscellaneous income schedules if taxable.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific statutory retail wash-sale window verified. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Exit tax/deemed disposal may apply to substantial participations or loss of residence; thresholds and treaty/EU deferral need review..

## Primary sources and pinpoint references

1. **Buying and selling shares** — Luxembourg Government (Guichet.lu). https://guichet.public.lu/en/citoyens/fiscalite/declaration-impot-decompte/capitaux-mobiliers/banque-dividende-interets/achat-vente-actions.html (pinpoint: Taxation of private share sales, substantial holdings and €500 threshold; accessed 2026-12-23).
2. **Income Tax Law (LIR), coordinated text** — Luxembourg Direct Tax Administration. https://impotsdirects.public.lu/dam-assets/fr/legislation/LIR/texte-coordonn-en-vigueur-au-1er-janvier-2025.pdf (pinpoint: Art.99bis speculative disposals; 2025 consolidated text, 2026 amendments need checking; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- Official Guichet page was updated in 2023; statutory 2026 text should control where later law differs.
- The 1.4% long-term care contribution is generally associated with professional/earned income; application to private capital gains is not established here and is therefore not encoded as health_rate.
- 2026 LIR effective text
- substantial participation tax rates
- loss carry
- social/health contribution base
- transaction date

### Open questions requiring local review

- Verify 2026 LIR consolidated text and exact six-month holding-period day-count.
- Confirm substantial participation definition, five-year lookback and rate calculation.
- Confirm €500 threshold and whether additional half-rate allowance applies.
- Confirm losses on speculative sales and carry-forward/restrictions.
- Confirm 1.4% long-term care contribution base for capital gains and applicability to private securities gains.
- Confirm FX conversion and sale date.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
