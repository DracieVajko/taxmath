# Slovakia (SK) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Personal sale of securities outside business is generally other income under §8(1)(e) of Act 595/2003. Exemption under §9(1)(k) applies only where the security was held for more than one year AND was admitted to a regulated market for more than one year before sale (with statutory exceptions). A €500 exemption under §9(1)(i) is shared with specified other income; excess purchase costs over proceeds cannot be used to create a tax loss. Health insurance contributions may apply to the relevant §8 base at 16% for an insured person in 2026, subject to personal insurance status and coordination rules.

**Tax category:** Other income under §8(1)(e), not an independent CGT schedule; qualifying regulated-market securities can be exempt under §9....

**Holding period:** Both security ownership and admission to a regulated market must each exceed one year; calendar-date computation and statutory exceptions apply. Do not use a fixed 365-day proxy. [No fixed-day proxy encoded; use local statutory date arithmetic.]

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=0; carry_back_years=0. No negative loss can be created where acquisition and related expenses exceed proceeds; no carry-forward of such non-recognised excess is identified. Whether a negative amount from one disposal offsets a separate positive §8 disposal in the same year is unresolved.

**Allowance:** 500 EUR; applies to: Annual shared exemption for specified §8/other income under §9(1)(i); not a dedicated net securities profit allowance.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: 19% up to 43983.32; 25% up to 60349.21; 30% up to 75010.32; 35%. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 16. Local tax: UNKNOWN / NOT VERIFIED. Notes: Other income under §8(1)(e), not an independent CGT schedule; qualifying regulated-market securities can be exempt under §9. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Other income under §8(1)(e), not an independent CGT schedule; qualifying regulated-market securities can be exempt under §9. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. Conditional: no loss sale, taxable gain €1,980; annual shared exemption €500 leaves €1,480 in §8 tax base before aggregation with other taxable bases. Income tax must be computed against the taxpayer’s total §4(1)(a) base and progressive thresholds; health insurance contribution is conditional on insured status and statutory assessment rules.
2. Loss sale: a €1,000 acquisition-cost loss cannot itself be deducted as a negative amount. Whether it may reduce a separate positive §8 sale gain in the same year is not conclusively resolved by the sources retrieved; do not net automatically. If same-year set-off is ruled out, taxable gain remains €1,980 before €500 exemption; if allowed, it is €980 before exemption.
3. Loss larger than gains: excess expenses cannot create negative §8 income; no carry-forward of the excess is identified.
4. 365 vs 366 days: the exempt bucket requires both periods to be more than one year; exactly 365 days is not safely equivalent to “more than one year”. Use calendar anniversary plus the exact statutory counting convention; 366 days may still fail if regulated-market admission has not exceeded one year.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** No general final tax withholding by foreign retail brokers; report taxable sales in Type B individual income tax return. Health insurer reconciles contribution after annual settlement for relevant insured persons. Broker reporting: No general final tax withholding by foreign retail brokers; report taxable sales in Type B individual income tax return. Health insurer reconciles contribution after annual settlement for relevant insured persons..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Calendar year; Type B tax return normally by 31 March following year, with extension where legally available (including foreign-source income).
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['documented_acquisition_cost']
- **Reporting forms:** ['Type B personal income tax return']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No specific numeric statutory wash-sale window verified; general anti-abuse principle applies. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: UNKNOWN / NOT VERIFIED; exit tax: No general deemed disposal on emigration for ordinary private listed securities confirmed; EU/EEA and business-asset rules must be separated..

## Primary sources and pinpoint references

1. **Act No. 595/2003 Coll. on Income Tax – 1 January 2026 consolidated text** — Slov-Lex / Ministry of Justice of the Slovak Republic. https://static.slov-lex.sk/static/SK/ZZ/2003/595/20260101.print.html (pinpoint: §§4, 8(1)(e), 9(1)(i), 9(1)(k), taxable income, exemptions and rates; accessed 2026-12-23).
2. **Income of an individual from sale of securities** — Financial Administration of the Slovak Republic. https://podpora.financnasprava.sk/575795-Pr%C3%ADjmy-fyzickej-osoby-z-predaja-cennych-papierov (pinpoint: §8(1)(e), acquisition costs, loss not recognised beyond proceeds, €500 exemption; accessed 2026-12-23).
3. **Exemption of income from sale of securities** — Financial Administration of the Slovak Republic. https://podpora.financnasprava.sk/798719-Oslobodenie-pr%C3%ADjmov-z-predaja-cennych-papierov (pinpoint: §9(1)(k), dual one-year test: ownership and regulated-market admission; accessed 2026-12-23).
4. **Information on individual income tax** — Financial Administration of the Slovak Republic. https://www.financnasprava.sk/sk/podnikatelia/dane/dan-z-prijmov/fyzicke-osoby/informovanie-dan-prijem-fo (pinpoint: 2026 progressive rates for personal income tax; accessed 2026-12-23).
5. **Act No. 580/2004 Coll. on Health Insurance – 1 July 2026 consolidated text** — Slov-Lex / Ministry of Justice of the Slovak Republic. https://static.slov-lex.sk/static/SK/ZZ/2004/580/20260701.print.html (pinpoint: §13(7), §38ezk; assessment base and 2026/27 contribution rates; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The supplied reference implementation is not legally equivalent: it incorrectly models a generic <1-year taxable bucket; exemption requires both >1 year ownership and >1 year regulated-market admission.
- Private securities sale is §8(1)(e) other income, not ordinary §7 capital income.
- A loss cannot be created where acquisition and related expenses exceed sale proceeds; no carry-forward of that excess is supported.
- €500 exemption is shared among specified income categories, not a securities-only net capital-gain deduction.
- 2026 personal income-tax brackets shown: 19%, 25%, 30%, 35% with thresholds from FS 2026 guidance.
- 16% health contribution is the 2026 statutory rate for persons within the relevant health-insurance assessment base; not a universally applicable flat surcharge for every investor.
- within-year cross-disposal netting rule
- health contribution applicability by insurance status
- trade date/settlement date
- ETF qualification

### Open questions requiring local review

- Confirm whether two separate §8 securities disposal gains/losses may be offset against one another within the same tax year despite the prohibition on creating a negative loss; statutory text and FS FAQ require harmonised interpretation.
- Confirm whether the relevant 16% health rate applies to every resident investor, and how EU/EEA insured or otherwise exempt persons are handled.
- Confirm trade date vs settlement date for exchange disposals.
- Confirm ETF unit legal classification and whether units admitted to regulated market satisfy §9(1)(k).
- Confirm exact scope of the shared €500 exemption when multiple §8 income types coexist.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
