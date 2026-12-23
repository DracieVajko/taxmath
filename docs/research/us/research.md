# United States (US) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Federal tax distinguishes short-term capital gains (held one year or less; taxed at ordinary income rates) and long-term gains (held more than one year; generally 0%, 15% or 20%). Net capital losses can offset gains and then up to $3,000 of ordinary income ($1,500 married filing separately), with excess carried forward. IRC §1091 wash-sale rules disallow losses for substantially identical securities acquired 30 days before or after sale.

**Tax category:** Federal capital gains category; short-term gains taxed as ordinary income, long-term preferential rates....

**Holding period:** Long-term rate applies only when held more than one year; statutory anniversary rule, not a generic 365-day cutoff. [No fixed-day proxy encoded; use local statutory date arithmetic.]

**Loss matching and carry:** same_category_only=True; against_other_capital_income=True; against_ordinary_income=True; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 3000 USD; applies to: Annual net capital loss deduction against ordinary income up to $3,000 ($1,500 MFS); not a capital gain exemption.

**Rates and additional layers:** Capital-gains rates: 0%; 15%; 20%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: 3.8; social: 0; health: 0. Local tax: State/local income taxes may apply; rates and treatment vary by residence. Net Investment Income Tax 3.8% may apply above statutory MAGI thresholds.. Notes: Federal capital gains category; short-term gains taxed as ordinary income, long-term preferential rates. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Long-term capital-gains rates are 0/15/20% depending on taxable income and filing status; 3.8% NIIT may apply above MAGI thresholds. Thresholds are not populated because the 2026 values were not verified in this pass.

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

Country-specific rule: Federal capital gains category; short-term gains taxed as ordinary income, long-term preferential rates. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Long-term capital-gains rates are 0/15/20% depending on taxable income and filing status; 3.8% NIIT may apply above MAGI thresholds. Thresholds are not populated because the 2026 values were not verified in this pass.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: a 200-day holding is short-term and taxed at ordinary federal rates; a 366-day holding is long-term and potentially taxed at 0%, 15% or 20% based on filing status and taxable income. A numeric amount needs the taxpayer’s 2026 bracket.
2. Loss sale: a 180-day loss is short-term. Netting follows the federal short/long-term capital-loss ordering. If the combined net result is a $980-equivalent short-term gain, it is still ordinary-rate tax; local currency conversion must occur per transaction.
3. Loss larger than gains: net capital loss may offset up to $3,000 of ordinary income ($1,500 MFS); remaining loss carries forward. Wash-sale restrictions can deny a loss if substantially identical securities are acquired within the 30-day window.
4. 365 vs 366 days: exactly one year is not long-term; an asset must be held more than one year. Use acquisition/disposition date calculations, not a fixed leap-year day count.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Brokers issue Form 1099-B; backup withholding only in specified cases. Investor reports disposals on Form 8949 and Schedule D; foreign brokers may not issue US forms. Broker reporting: Brokers issue Form 1099-B; backup withholding only in specified cases. Investor reports disposals on Form 8949 and Schedule D; foreign brokers may not issue US forms..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Calendar tax year; Form 8949 and Schedule D with Form 1040 by normal filing deadline. Estimated tax payments may be required.
- **Trade vs settlement:** trade_date
- **Cost basis:** ['specific_identification', 'fifo_default']
- **Reporting forms:** ['Form 8949', 'Schedule D', 'Form 1040']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = True; window_days = 30; Substantially identical stock or securities acquired within 30 days before or after loss sale, including spouse/controlled accounts; IRA replacement can cause permanently disallowed loss. Consequence: Loss disallowed currently and added to replacement security basis, except certain IRA acquisitions where loss may be permanently disallowed.
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: Expatriation tax under IRC §877A for covered expatriates; not a general tax on every person leaving the US..

## Primary sources and pinpoint references

1. **Topic no. 409, Capital Gains and Losses** — Internal Revenue Service (IRS). https://www.irs.gov/taxtopics/tc409 (pinpoint: Short/long holding period, netting and capital loss limit; accessed 2026-12-23).
2. **Publication 550, Investment Income and Expenses** — Internal Revenue Service (IRS). https://www.irs.gov/publications/p550 (pinpoint: Capital losses, holding periods, wash sales and investment basis; accessed 2026-12-23).
3. **26 U.S.C. §1091 — Losses from wash sales of stock or securities** — Office of the Law Revision Counsel, U.S. House of Representatives. https://uscode.house.gov/view.xhtml?req=granuleid:USC-prelim-title26-section1091&num=0&edition=prelim (pinpoint: Internal Revenue Code §1091; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The rate list is not a complete 2026 calculation: long-term rates 0/15/20 depend on taxable income and filing status; 2026 thresholds intentionally omitted.
- Short term means one year or less; 365/366-day arithmetic must be replaced with statutory anniversary calculation.
- Wash-sale matching is a tax basis rule, not a simple global 30-day loss prohibition.
- NIIT and state/local taxes are separate layers and require income and residency inputs.
- 2026 marginal rate thresholds
- state and local tax rates
- ETF-specific basis and distributions
- foreign FX conventions

### Open questions requiring local review

- Verify 2026 ordinary income brackets, long-term capital gain thresholds and net investment income tax thresholds using current IRS Revenue Procedure.
- Confirm state/local income tax and wash-sale rules for each state; there is no national one-rate all-state table.
- Confirm foreign currency translation for each acquisition/disposal at transaction-date rates.
- Confirm IRS holding-period date counting and trade-date rule for ETF/share dispositions.
- Confirm substantially-identical test and spouse/IRA edge cases from IRS regulations.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
