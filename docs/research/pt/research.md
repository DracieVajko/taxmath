# Portugal (PT) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Capital gains on securities are generally taxed autonomously at 28%, with aggregation possible/effectively mandatory in certain short-holding cases where taxable income reaches the top progressive bracket. Loss carry-forward is conditional and may depend on aggregation election. The holding-period rule is not a general tax-free exemption.

**Tax category:** Category G capital gains under CIRS; autonomous rate or mandatory aggregation in statutory cases....

**Holding period:** For compulsory aggregation test on disposals of assets held less than 365 days if total taxable income reaches highest bracket; not a general exemption. [Numeric proxy: 365 days]

**Loss matching and carry:** same_category_only=True; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=5; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general annual securities-gain allowance verified.

**Rates and additional layers:** Capital-gains rates: 28%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Category G capital gains under CIRS; autonomous rate or mandatory aggregation in statutory cases. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Category G capital gains under CIRS; autonomous rate or mandatory aggregation in statutory cases. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: at the 28% autonomous rate, a 1,980 EUR gain would produce €554.40 tax, unless mandatory aggregation applies because the asset was held less than 365 days and the taxpayer meets the top-bracket condition.
2. Loss sale: assuming same-category netting and autonomous taxation, €1,980 − €1,000 = €980; €980 × 28% = €274.40. If taxpayer elects/has mandatory aggregation, apply progressive rates instead.
3. Loss larger than gains: any net capital loss carry is conditional on statutory aggregation and current CIRS restrictions; five-year period must be confirmed before software stores it.
4. 365 vs 366 days: less than 365 days can trigger aggregation under Art.72(14) only in qualifying higher-income cases; more than 365 days does not generally make gain exempt.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Foreign broker disposals are self-reported in Annex G / applicable IRS return; Portuguese intermediaries may report transactions. No routine withholding on all exchange sales. Broker reporting: Foreign broker disposals are self-reported in Annex G / applicable IRS return; Portuguese intermediaries may report transactions. No routine withholding on all exchange sales..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual IRS return (Modelo 3) in the following year, normally 1 April–30 June; special deadlines may apply.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo']
- **Reporting forms:** ['Modelo 3 IRS', 'Annex G']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific numeric wash-sale rule verified; general anti-abuse provisions can apply. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: Stamp duty and financial transaction levies require instrument-specific review; no general Portuguese retail equity sale tax verified.; exit tax: Change of residence may trigger deemed realisation for certain financial assets / exit tax; ordinary listed shares treatment requires current code review..

## Primary sources and pinpoint references

1. **Capital gains from sale of securities** — Portuguese Tax and Customs Authority (AT). https://info.portaldasfinancas.gov.pt/pt/apoio_contribuinte/questoes_frequentes/pages/faqs-00350.aspx (pinpoint: CIRS Art.10, securities and fund units; accessed 2026-12-23).
2. **Personal Income Tax Code – Article 72** — Portuguese Tax and Customs Authority (AT). https://info.portaldasfinancas.gov.pt/pt/informacao_fiscal/codigos_tributarios/cirs_rep/Pages/irs72.aspx (pinpoint: Autonomous rate and mandatory aggregation for short-term gains; accessed 2026-12-23).
3. **Tax rates 2026** — Portuguese Tax and Customs Authority (AT). https://info.portaldasfinancas.gov.pt/pt/apoio_contribuinte/Folhetos_informativos/Documents/SFP-Taxas-2026.pdf (pinpoint: 2026 tax-rate pamphlet; PDF should be visually checked before extracting detailed tables; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- A holding of less than 365 days can cause aggregation in certain top-bracket cases; it does not mean gains held longer than 365 days are tax-free.
- The official 2026 rate pamphlet is listed as a source but detailed numerical brackets have not been extracted here.
- loss carry conditions
- trade date
- FX method
- exit tax
- exact 2026 top bracket threshold

### Open questions requiring local review

- Confirm the 2026 28% rate and short-term mandatory aggregation trigger using current consolidated CIRS Art.72.
- Confirm carry-forward of capital losses for five years and conditions for aggregation/election.
- Confirm FIFO and currency conversion methods for foreign securities.
- Confirm exact disposal date for exchange trades and ETF special rules.
- Confirm exit tax / deemed-disposal provisions for individuals.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
