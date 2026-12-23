# Ireland (IE) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Most ordinary share disposals are subject to capital gains tax at 31% from 7 October 2026, with a €1,270 annual personal exemption. Investment funds and offshore funds are separate: an 8-year deemed disposal regime applies to relevant funds, with a 38% rate for 2026. Losses generally offset chargeable gains and can be carried forward.

**Tax category:** Separate CGT for shares; special exit-tax regime for investment undertakings/offshore funds....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 1270 EUR; applies to: Annual personal CGT exemption; shared across chargeable gains and not a per-trade amount.

**Rates and additional layers:** Capital-gains rates: 31%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate CGT for shares; special exit-tax regime for investment undertakings/offshore funds. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. 2026 CGT rate is date-dependent: 33% applied before 7 October 2026; 31% applies from 7 October 2026. A calendar-year calculation must branch by disposal date.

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

Country-specific rule: Separate CGT for shares; special exit-tax regime for investment undertakings/offshore funds. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. 2026 CGT rate is date-dependent: 33% applied before 7 October 2026; 31% applies from 7 October 2026. A calendar-year calculation must branch by disposal date.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: rate depends on disposal date in 2026. Before 7 October: €1,980 × 33% = €653.40; on/after 7 October: €1,980 × 31% = €613.80. Both are below €1,270 annual exemption, so actual ordinary-share CGT is €0 if the full exemption remains unused.
2. Loss sale: net gain €980 is below the €1,270 annual exemption; ordinary-share CGT = €0 if the exemption is unused. Loss ordering and any carry rules still apply.
3. Loss larger than gains: gain €1,980, loss €2,980 gives €1,000 net loss; carry-forward and interaction with special investment-fund exit-tax buckets require separate classification.
4. 365 vs 366 days: no general holding-period exemption for ordinary shares. An ETF may be subject to a separate 8-year deemed disposal regime, independent of the actual disposal holding period.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** CGT withholding by broker generally not routine for ordinary share disposals; self-assessment / CGT return obligations apply. Investment undertakings may operate exit-tax withholding. Broker reporting: CGT withholding by broker generally not routine for ordinary share disposals; self-assessment / CGT return obligations apply. Investment undertakings may operate exit-tax withholding..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** CGT payment deadlines split: disposals Jan–Nov due 15 December of same year; December disposals due 31 January following year; annual return generally by 31 October (date can be extended). Verify tax-year instructions.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo']
- **Reporting forms:** ['CGT return / Form 11 or Form 12 as applicable']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific statutory retail wash-sale window verified; loss restriction and anti-avoidance rules may apply. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: Irish stamp duty generally applies to transfers of Irish shares (commonly 1%); ETF units and foreign shares differ.; transaction tax: Stamp duty is transaction-level and does not apply universally to all ETFs/shares.; exit tax: Exit tax for investment undertakings/offshore funds includes 8-year deemed disposal; general CGT departure rules need separate checking..

## Primary sources and pinpoint references

1. **How to calculate CGT** — Irish Revenue Commissioners. https://www.revenue.ie/en/gains-gifts-and-inheritance/transfering-an-asset/how-to-calculate-CGT.aspx (pinpoint: 2026 rate 31% from 7 October 2026; annual exemption €1,270; accessed 2026-12-23).
2. **eBrief No. 016/2026** — Irish Revenue Commissioners. https://www.revenue.ie/en/tax-professionals/ebrief/2026/no-0162026.aspx (pinpoint: 2026 tax rate on investment undertakings / offshore funds; accessed 2026-12-23).
3. **Offshore Funds Tax and Exit Tax manual** — Irish Revenue Commissioners. https://www.revenue.ie/en/tax-professionals/tdm/income-tax-capital-gains-tax-corporation-tax/part-27/27-02-01.pdf (pinpoint: TCA 1997 Part 27, including deemed disposal rules; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- 31% is effective from 7 October 2026; 33% applied before that date in 2026. A calendar-year module must split disposals by date.
- €1,270 exemption is a general CGT annual exemption; investment-fund exit-tax treatment may not share it.
- Do not apply a one-rate model to ETFs without determining whether the instrument is an investment undertaking/offshore fund.
- fund type / 8-year deemed disposal scope
- share cost basis matching
- foreign currency and trade date
- loss matching between CGT and exit-tax regimes

### Open questions requiring local review

- Confirm 38% effective 2026 rate and relevant fund categories under eBrief and Finance Act.
- Confirm losses can/cannot offset gains from special offshore funds versus ordinary shares.
- Confirm specific lot-matching order for shares under current Irish Revenue guidance.
- Confirm foreign currency conversion rules and sale date.
- Confirm stamp-duty coverage for foreign exchange and ETF units.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
