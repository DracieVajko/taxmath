# Italy (IT) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Private individual gains from disposal of listed shares and qualifying ETFs are generally subject to 26% substitute tax. Losses are carried forward for four following tax years within the relevant “redditi diversi” category, subject to declaration and instrument classification. Some funds have different withholding/partial-tax treatments.

**Tax category:** Separate substitute-tax capital gains category (redditi diversi / financial income)....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=4; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general annual allowance for ordinary listed-share capital gains verified.

**Rates and additional layers:** Capital-gains rates: 26%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate substitute-tax capital gains category (redditi diversi / financial income). Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Separate substitute-tax capital gains category (redditi diversi / financial income). Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: assuming the 26% substitute-tax regime applies, €1,980 × 26% = €514.80.
2. Loss sale: if the €1,000 loss is eligible in the same redditi-diversi bucket, net €980 × 26% = €254.80.
3. Loss larger than gains: €1,980 − €2,980 = €−1,000; unused eligible losses can generally be carried forward for four following tax years if reported and statutory conditions are met.
4. 365 vs 366 days: no general holding-period exemption for ordinary listed-share disposals; the 26% rate generally does not depend on age of lot.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Italian intermediaries may apply substitute tax under administered/managed regimes; foreign brokers generally require taxpayer reporting in Quadro RT and foreign asset monitoring in Quadro RW where applicable. Broker reporting: Italian intermediaries may apply substitute tax under administered/managed regimes; foreign brokers generally require taxpayer reporting in Quadro RT and foreign asset monitoring in Quadro RW where applicable..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual Redditi PF return; Quadro RT for capital gains and Quadro RW / IVAFE for foreign financial assets where applicable.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['lifo_or_statutory_average_not_fully_verified']
- **Reporting forms:** ['Redditi PF', 'Quadro RT', 'Quadro RW']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific statutory retail wash-sale window verified; general anti-abuse rules remain. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: Italian financial transaction tax (Tobin tax) can apply to purchases of shares in Italian companies above statutory thresholds; not all listed foreign equities/ETFs.; transaction tax: Tobin tax is acquisition-side and issuer/venue-specific.; exit tax: Exit taxation may apply to latent gains on transfer of residence under TUIR Art.166 in relevant cases; ordinary private portfolio coverage needs review..

## Primary sources and pinpoint references

1. **Quadro RT – Capital gains** — Italian Revenue Agency (Agenzia delle Entrate). https://infoprecompilata.agenziaentrate.gov.it/portale/quadro-rt (pinpoint: 2026 return framework for financial capital gains and 26% substitute tax; accessed 2026-12-23).
2. **Quadro RW – Foreign investments** — Italian Revenue Agency (Agenzia delle Entrate). https://infoprecompilata.agenziaentrate.gov.it/portale/quadro-rw (pinpoint: Foreign financial assets monitoring and IVAFE; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- 26% is the ordinary substitute-tax headline rate; government bonds and some fund income may be subject to different rates and are outside the requested scope.
- Quadro RW and IVAFE are reporting/wealth-tax items, not CGT itself.
- cost-basis method
- loss offsets between instrument classes
- ETF legal-form exceptions
- transaction date

### Open questions requiring local review

- Confirm four-year loss carry-forward and eligible category from current TUIR / 2026 Quadro RT instructions.
- Confirm lot-cost methodology (LIFO/average/cost by instrument) for ordinary foreign broker accounts.
- Confirm ETF legal form, distributing/accumulating and UCITS reporting treatment.
- Confirm trade/settlement realisation date and currency conversion rate rule.
- Confirm IVAFE/exit tax thresholds and whether any apply to standard portfolio holdings.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
