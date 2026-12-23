# Spain (ES) — Tax-year 2026 retail securities rules

**Evidence status:** LOW overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Listed-share and ETF disposal gains generally form part of the savings tax base and are taxed progressively. Capital losses offset other savings-base gains; remaining negative balance may offset certain positive savings income up to a 25% limit and unused losses carry forward for four years. A two-month reacquisition rule for homogeneous securities can defer loss recognition.

**Tax category:** Savings tax base (base imponible del ahorro), separate from general income base....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=True; against_ordinary_income=False; carry_forward_years=4; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 EUR; applies to: No general personal annual allowance for share gains verified.

**Rates and additional layers:** Capital-gains rates: UNKNOWN / NOT VERIFIED. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: Regional tax may affect general income but savings-base rates are national; wealth and solidarity taxes are separate and outside sale-GT calculation.. Notes: Savings tax base (base imponible del ahorro), separate from general income base. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Headline rate/tiers are described as source-reported or likely in research.md but are not sufficiently verified against the current 2026 consolidated primary statute; not an engine constant.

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

Country-specific rule: Savings tax base (base imponible del ahorro), separate from general income base. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates. Headline rate/tiers are described as source-reported or likely in research.md but are not sufficiently verified against the current 2026 consolidated primary statute; not an engine constant.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: assuming the first savings-base bracket remains 19% in 2026 and total savings income remains within €6,000, €1,980 × 19% = €376.20. The 2026 brackets need statutory confirmation.
2. Loss sale: if the €1,000 loss is deductible against savings-base capital gains, net €980 × 19% = €186.20 under the same first-bracket assumption.
3. Loss larger than gains: a €1,000 negative balance can generally offset certain positive savings income up to 25%; remaining loss carries forward four years. Reacquisition of homogeneous securities inside two calendar months can defer loss recognition.
4. 365 vs 366 days: no general tax-free holding period; the two-month homogeneous-security reacquisition rule is separate. The short-term period is not a tax exemption.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Spanish intermediaries may withhold on certain capital income but generally not on all share disposal gains; foreign broker gains are self-reported in Modelo 100. Broker reporting: Spanish intermediaries may withhold on certain capital income but generally not on all share disposal gains; foreign broker gains are self-reported in Modelo 100..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual IRPF return, normally April–June of following year; models/information duties may apply to foreign accounts/assets.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo']
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = True; window_days = UNKNOWN / NOT VERIFIED; Homogeneous securities acquired in the two calendar months before or after a loss disposal (longer window may apply to unlisted securities); exact statutory time period is calendar months, not 60 fixed days. Consequence: Loss is not immediately deductible where the taxpayer reacquires homogeneous securities within the statutory window; deferred until subsequent disposal of replacement lot.
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: Spanish financial transaction tax applies to acquisitions of shares in certain large Spanish companies; not a general tax on all share disposals or ETFs.; exit tax: Exit tax may apply to qualifying shareholdings on change of residence (IRPF Art.95 bis), subject to value/ownership thresholds and EU/EEA deferral..

## Primary sources and pinpoint references

1. **Integration and offsetting of savings-base income** — Spanish Tax Agency (AEAT). https://sede.agenciatributaria.gob.es/Sede/ayuda/manuales-videos-folletos/manuales-practicos/irpf-2025/c12-integracion-compensacion-rentas/reglas-integracion-compensacion-rentas/integracion-compensacion-rentas-base-imponible-ahorro.html (pinpoint: IRPF loss offset rules; up to 25% cross-set-off and four-year carry-forward; accessed 2026-12-23).
2. **Income Tax Manual** — Spanish Tax Agency (AEAT). https://sede.agenciatributaria.gob.es/ (pinpoint: 2025/2026 savings tax rates and IRPF guidance; 2026 manual not fully extracted; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- The five rate tiers shown are commonly published savings-base rates; the 2026 table has not been independently confirmed here and must be treated as unverified.
- The two-month anti-repurchase rule is a loss-deferral rule, not a conventional U.S.-style 30-day wash-sale rule.
- A separate foreign asset reporting regime (Modelo 720) may matter depending on foreign asset balances; it is not triggered by a sale alone.
- 2026 rates and thresholds
- homogeneous asset anti-repurchase scope
- current ETF loss category
- FX and sale date

### Open questions requiring local review

- Verify 2026 savings brackets and exact threshold figures against 2026 IRPF legislation.
- Confirm two-month homogeneous-security reacquisition window in current Art.33 LIRPF and ETF equivalence.
- Confirm carry-forward and set-off order for all loss buckets.
- Confirm foreign-exchange conversion rule, trade date and FIFO across brokers.
- Confirm exit-tax thresholds and EU/EEA deferral for retail holdings.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
