# France (FR) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

For ordinary listed share and equity-ETF sales, the default flat levy (PFU) is 12.8% income tax plus 18.6% social levies (31.4% total) from 2026, subject to the taxpayer opting for the progressive scale in appropriate cases. Pre-2018 securities may qualify for holding-period abatements under the progressive option; no general holding-period exemption for new acquisitions.

**Tax category:** Separate capital gains on securities, default PFU / optional progressive income tax....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=10; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general personal annual allowance for ordinary listed securities gains; legacy holding-period abatements may apply to pre-2018 assets under progressive option.

**Rates and additional layers:** Capital-gains rates: 12.8%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 18.6; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate capital gains on securities, default PFU / optional progressive income tax. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Combined default PFU headline = 12.8% income tax + 18.6% social levies = 31.4%; do not apply 31.4 as capital_gains_pct and add social again.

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

Country-specific rule: Separate capital gains on securities, default PFU / optional progressive income tax. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Combined default PFU headline = 12.8% income tax + 18.6% social levies = 31.4%; do not apply 31.4 as capital_gains_pct and add social again.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: under the 2026 PFU headline rate, €1,980 × (12.8% + 18.6%) = €621.72, before any foreign-tax credit or optional progressive-scale election.
2. Loss sale: assuming the loss is eligible and in the same capital-gains bucket, €1,980 − €1,000 = €980; €980 × 31.4% = €307.72.
3. Loss larger than gains: gain €1,980 less loss €2,980 = €−1,000; unused eligible loss can be carried forward for up to 10 years. It does not create a cash refund by itself.
4. 365 vs 366 days: for securities acquired on/after 1 January 2018, no general holding-period exemption. Legacy abatements can apply only to qualifying pre-2018 securities under the progressive option.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** French intermediaries may provide tax prepayment/annual reporting; foreign broker gains are self-reported using annual return and relevant forms (2074/2042-C). Broker reporting: French intermediaries may provide tax prepayment/annual reporting; foreign broker gains are self-reported using annual return and relevant forms (2074/2042-C)..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Calendar tax year; report gains in annual income-tax return, commonly Form 2074 / 2042-C. Exact electronic filing deadlines vary by department and year.
- **Trade vs settlement:** settlement_date
- **Cost basis:** ['fifo']
- **Reporting forms:** ['2042', '2042-C', '2074 (where required)']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No numeric statutory wash-sale window verified; general abuse doctrine may deny artificial loss. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: French financial transaction tax may apply to acquisitions of shares of certain large French companies; it is not a capital-gains tax.; transaction tax: FTT scope/threshold depends on issuer and transaction; not generally all ETF sales.; exit tax: French exit tax may apply to substantial shareholdings and unrealised gains when transferring tax residence abroad; private retail share holdings often below thresholds..

## Primary sources and pinpoint references

1. **How are securities capital gains taxed?** — French Public Finances Directorate (DGFiP). https://www.impots.gouv.fr/particulier/questions/jai-realise-une-plus-value-mobiliere-comment-est-elle-imposee (pinpoint: PFU 2026 rate 31.4%, including social levies; accessed 2026-12-23).
2. **Holding-period allowance for securities gains** — French Public Finances Directorate (DGFiP). https://www.impots.gouv.fr/particulier/questions/jai-realise-des-plus-values-ai-je-droit-un-abattement-pour-duree-de-detention (pinpoint: Legacy securities acquired before 1 January 2018; progressive option and abatements; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- A 200-day holding does not qualify for legacy duration abatements unless the asset was acquired before 1 January 2018 and conditions met.
- The 31.4% is a combined headline rate (12.8% + 18.6%), not a single income-tax rate.
- The progressive-rate election changes the calculation stack and requires household income.
- loss carry legal confirmation
- exit tax threshold details
- trade-versus-settlement exact scope
- FX conversion basis

### Open questions requiring local review

- Confirm precise 2026 legal effective date and whether 18.6% social levy applies to every retail equity-gain fact pattern.
- Confirm loss categories and ten-year carry-forward under current CGI text.
- Confirm settlement-date realisation and foreign-currency translation rule.
- Confirm ETF-specific PEA / fund tax exclusions are outside this scope.
- Confirm exit tax thresholds and treaty/deferral.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
