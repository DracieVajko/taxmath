# Japan (JP) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Listed shares and eligible listed ETF units in ordinary taxable accounts are generally subject to separate taxation at 20.315% (15% national income tax + 0.315% reconstruction surtax + 5% resident tax). Eligible losses can offset listed gains and certain listed dividends under election; unused losses may carry forward three years if returns are filed. Broker “specified account with withholding” can settle tax at source.

**Tax category:** Separate taxation of listed-share capital gains under Income Tax Act; resident tax is a parallel layer....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=True; against_ordinary_income=False; carry_forward_years=3; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 JPY; applies to: No general annual share capital-gain allowance.

**Rates and additional layers:** Capital-gains rates: 15%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: 0.315; social: 0; health: 0. Local tax: 5% individual inhabitant/resident tax is added to the 15% national rate and 0.315% reconstruction special income tax.. Notes: Separate taxation of listed-share capital gains under Income Tax Act; resident tax is a parallel layer. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Combined statutory headline = 15% national + 0.315% reconstruction surtax + 5% resident tax = 20.315%.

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

Country-specific rule: Separate taxation of listed-share capital gains under Income Tax Act; resident tax is a parallel layer. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Combined statutory headline = 15% national + 0.315% reconstruction surtax + 5% resident tax = 20.315%.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: assuming listed share separate taxation, €1,980 × 20.315% = €402.24 (rounded to cents for illustration; actual return is in JPY and follows NTA rounding rules).
2. Loss sale: if eligible for offset against listed-share gains, net €980 × 20.315% = €199.09.
3. Loss larger than gains: net loss €1,000 may be carried forward for three years if the required return is filed; offset is limited to eligible listed-share gains and qualifying elected dividends.
4. 365 vs 366 days: no general holding-period exemption for listed shares under separate taxation.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Specified account (源泉徴収あり) brokers calculate/withhold national and resident tax; general accounts and foreign brokers require self-reporting. NISA account losses are not deductible. Broker reporting: Specified account (源泉徴収あり) brokers calculate/withhold national and resident tax; general accounts and foreign brokers require self-reporting. NISA account losses are not deductible..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual income tax return generally due 15 March; losses must be claimed in annual return to carry forward. Specified account withholding may satisfy tax for qualifying cases.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['broker_specific_account_basis']
- **Reporting forms:** ['Income tax return; specified-account annual statement']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific statutory wash-sale window verified for ordinary listed shares; anti-avoidance and account rules may apply. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: No general Japanese stamp tax on ordinary listed market share sale verified.; exit tax: Exit taxation may apply to high-value financial assets on departure under special rules; threshold and instrument coverage require separate verification..

## Primary sources and pinpoint references

1. **Listed shares: losses from sale** — National Tax Agency of Japan (NTA). https://www.nta.go.jp/taxes/shiraberu/taxanswer/shotoku/1474.htm (pinpoint: Listed-share loss offset and three-year carry-forward; accessed 2026-12-23).
2. **Taxation on transfer of listed shares** — National Tax Agency of Japan (NTA). https://www.nta.go.jp/taxes/shiraberu/taxanswer/shotoku/1463.htm (pinpoint: Separate taxation and listed share gains; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- 20.315% combines national income tax, reconstruction special income tax and local resident tax.
- Loss carry-forward is contingent on filing and limited to eligible listed-share transactions; general/unlisted shares differ.
- Broker withholding in specified accounts can mean no extra return in some situations, but loss carry claims generally require filing.
- ETF classification exact scope
- FX method
- cost basis
- exit tax thresholds

### Open questions requiring local review

- Confirm 20.315% rate applies identically to all ETF units and foreign-listed products.
- Confirm current 2026 NISA/ordinary account boundaries and non-deductibility of NISA losses.
- Confirm acquisition cost method and broker account lot matching.
- Confirm foreign currency conversion rate and sale date.
- Confirm exit tax thresholds and residency rules for high-value assets.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
