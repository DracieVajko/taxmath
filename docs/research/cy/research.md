# Cyprus (CY) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Cyprus generally exempts profits from disposal of “titles”; shares are expressly within the definition, subject to the Income Tax Law definition. ETF units need instrument-by-instrument qualification. A qualifying share disposal is not subject to a holding-period test under this exemption.

**Tax category:** Exempt capital gain on qualifying titles; Cyprus CGT principally applies to Cyprus immovable property and certain property-rich entities....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No personal annual allowance relevant to qualifying title disposals; exempt by asset classification.

**Rates and additional layers:** Capital-gains rates: 0%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Exempt capital gain on qualifying titles; Cyprus CGT principally applies to Cyprus immovable property and certain property-rich entities. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Exempt capital gain on qualifying titles; Cyprus CGT principally applies to Cyprus immovable property and certain property-rich entities. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: if stock X is a qualifying “title” under Income Tax Law Art.2, the €1,980 disposal gain is exempt; Cyprus income tax on that gain = €0.
2. Loss sale: if both shares qualify as exempt titles, neither the gain nor the loss enters a taxable CGT computation. Loss deduction for exempt titles is not established and must not be used to reduce taxable gains elsewhere.
3. Loss larger than gains: if both assets are qualifying titles, both disposals remain outside taxable income; no tax-loss carry asset should be created without explicit statutory authority.
4. 365 vs 366 days: qualifying title gains are generally exempt without a holding-period test; classification of ETF units remains essential.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Ordinary qualifying title disposal gains generally have no Cyprus capital-gains withholding; other tax regimes and non-resident source-country withholding remain separate. Broker reporting: Ordinary qualifying title disposal gains generally have no Cyprus capital-gains withholding; other tax regimes and non-resident source-country withholding remain separate..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** No Cyprus income tax return reporting for fully exempt qualifying share gains identified; non-resident/source reporting and other disclosures require checking.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No statutory retail wash-sale window verified. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: Cyprus stamp duty may apply to certain documents/transactions; coverage of exchange-traded securities not verified.; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: No individual securities exit tax verified..

## Primary sources and pinpoint references

1. **Tax Incentives** — Cyprus Ministry of Finance. https://www.gov.cy/mof/en/documents/tax-incentives/ (pinpoint: Exemption of profits from disposal of securities/titles; accessed 2026-12-23).
2. **Tax guide / definition of titles** — Cyprus Securities and Exchange Commission. https://www.cysec.gov.cy/CMSPages/GetFile.aspx?guid=5dea6995-5554-491e-94ce-3f326d75371d (pinpoint: Income Tax Law 118(I)/2002, Art.2 definition of titles; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The official Ministry tax-incentive page confirms the exemption for profits from disposal of securities/titles.
- Do not automatically classify every ETF as a share/title; inspect legal form and prospectus.
- ETF unit qualification
- loss treatment for non-qualifying assets
- reporting and exit rules

### Open questions requiring local review

- Confirm current 2026 Art.2 definition of titles and whether listed ETF units, UCITS units and foreign ETF legal wrappers qualify.
- Confirm losses on exempt titles are non-deductible and treatment of taxable non-title disposal gains.
- Confirm source-country tax and any Cyprus reporting/foreign asset disclosures.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
