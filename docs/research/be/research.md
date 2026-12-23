# Belgium (BE) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

From 1 January 2026 Belgium introduced a 10% tax on realised capital gains on financial assets, including shares and trackers, subject to a general annual exemption. The official tax authority page confirms the broad scope and effective date; detailed loss and basis rules need further pinpoint verification.

**Tax category:** Separate capital-gains levy under 2026 reform; pre-2026 regime differs materially....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=UNKNOWN / NOT VERIFIED; against_other_capital_income=UNKNOWN / NOT VERIFIED; against_ordinary_income=False; carry_forward_years=UNKNOWN / NOT VERIFIED; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 10000 EUR; applies to: Annual exemption on realised gains under the 2026 financial-assets capital gains regime; taper/carry detail not fully verified.

**Rates and additional layers:** Capital-gains rates: 10%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate capital-gains levy under 2026 reform; pre-2026 regime differs materially. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Separate capital-gains levy under 2026 reform; pre-2026 regime differs materially. Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: €1,980 gain is below the €10,000 annual exemption stated by FPS Finance; estimated tax = €0 assuming no other gains have consumed the annual exemption.
2. Loss sale: whether the €1,000 realised loss is netted before the annual exemption is not yet verified. If netting is permitted, net gain €980 and tax €0; do not assume until the statutory ordering is verified.
3. Loss larger than gains: gain €1,980 and loss €2,980; the excess-loss carry-forward and whether losses reduce annual exempt gains are unresolved. Do not create a negative tax asset.
4. 365 vs 366 days: no general holding-period exemption is recorded for the 2026 financial-assets gains tax; a disposal-date holding period does not change the default 10% rate.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** 2026 regime includes optional/withholding collection arrangements; investor self-reporting may remain necessary where no Belgian intermediary withholds. Exact broker and opt-out workflows need verification. Broker reporting: 2026 regime includes optional/withholding collection arrangements; investor self-reporting may remain necessary where no Belgian intermediary withholds. Exact broker and opt-out workflows need verification..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** Annual personal income tax declaration / 2026 reform reporting. The exact forms and due dates depend on withholding election and broker information.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** UNKNOWN / NOT VERIFIED
- **Reporting forms:** []
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No statutory share wash-sale window verified; general anti-abuse and related-party rules may affect artificial loss/gain realisation. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: Belgian stock-exchange transaction tax (TOB) may apply on purchases and sales; rates depend on instrument and cap.; transaction tax: TOB applies independently of capital gains tax for covered transactions.; exit tax: 2026 reform includes an exit-tax mechanism for unrealised gains on departure; exact scope and EU/EEA relief need verification..

## Primary sources and pinpoint references

1. **Meerwaardebelasting op financiële activa** — FPS Finance Belgium. https://fin.belgium.be/nl/particulieren/belastingaangifte/inkomsten/meerwaardebelasting (pinpoint: 2026 capital gains tax, 10%, annual exemption, effective 1 January 2026; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- Official FPS Finance page says 10% applies from 1 January 2026 to realised gains on financial assets, including listed shares and trackers, domestic and foreign.
- The 2026 €10,000 exemption is stated on the same government reform page; further allowance increments/carry-forward not encoded until confirmed.
- TOB is a transaction tax and not an income-tax credit.
- loss matching and carry-forward
- cost-basis transition rules
- withholding election and reporting
- exact exit tax provisions
- trade-versus-settlement realisation date

### Open questions requiring local review

- Confirm full statutory basis and transitional valuation on 31 December 2025, including share acquisition-cost step-up.
- Confirm whether losses offset gains before the €10,000 exemption and whether unused allowance is transferable.
- Confirm carry-forward of losses and whether losses across financial-asset types are aggregated.
- Confirm exact tax return codes, opt-in withholding, reporting and 2026 transition procedure.
- Confirm exit tax and constitutional/administrative status as at 23 December 2026.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
