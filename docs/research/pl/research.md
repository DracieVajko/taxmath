# Poland (PL) — Tax-year 2026 retail securities rules

**Evidence status:** MEDIUM overall confidence; source-reported first-pass research, not a local tax opinion. Individual non-null fields are not all equally verified. **Access date recorded:** 2026-12-23. **Scope:** resident individual, non-professional, ordinary taxable brokerage, long-only listed shares and equity ETFs. Bonds, derivatives, crypto, dividends and interest are outside the main calculation except where noted. ETF legal form may change the result.

## Summary

Income from disposal of shares and securities is generally taxed at 19% under a separate capital-income source. Gains and losses from the same source are reported on PIT-38; capital losses can be carried forward for five subsequent years, generally limited to 50% of the loss in each year, with a possible one-off PLN 5 million allowance mechanism.

**Tax category:** Separate capital gains / capital income category (19% flat)....

**Holding period:** No general statutory holding-period test identified in the sources reviewed.

**Loss matching and carry:** same_category_only=True; against_other_capital_income=False; against_ordinary_income=False; carry_forward_years=5; carry_back_years=0. See research.md. null means not verified or not applicable as a numeric finite period; do not interpret as zero.

**Allowance:** 0 PLN; applies to: No general personal annual share-gains allowance.

**Rates and additional layers:** Capital-gains rates: 19%. Income-tax rates: UNKNOWN / NOT VERIFIED. Surtax: UNKNOWN / NOT VERIFIED; social: 0; health: 0. Local tax: UNKNOWN / NOT VERIFIED. Notes: Separate capital gains / capital income category (19% flat). Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.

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

Country-specific rule: Separate capital gains / capital income category (19% flat). Values marked null are not yet verified as an engine-safe rate. Rates may depend on household income, account type, residence, instrument or dates.
Unknown fields must fail closed; never borrow a rule from another country.
```

## Worked examples

Base scenario supplied: stock X has a 1,980 EUR-equivalent gain after 200 days; stock Y has a 1,000 EUR-equivalent loss after 180 days. For non-EUR countries, the numeric EUR-equivalent is only an illustration; actual return values must be converted lot by lot using the official local FX method. Where the source bundle does not settle offset or rates, the example explicitly remains conditional.

1. No loss sale: assuming 19% Polish securities capital-gains tax, PLN-equivalent tax is 19% × gain measured in PLN. A EUR gain of €1,980 cannot be translated to PLN without transaction-date FX; therefore no PLN amount is invented.
2. Loss sale: if same-source losses are deductible, net gain = 980 EUR-equivalent, converted transaction-by-transaction into PLN; tax = 19% × PLN net base. Do not convert a single year-end net EUR amount.
3. Loss larger than gains: a PLN loss can generally be carried to five subsequent years, usually no more than 50% of the loss in each year, subject to statutory one-time PLN 5m deduction option.
4. 365 vs 366 days: no general holding-period exemption for ordinary share disposals.

## Withholding, reporting and harvesting

- **Broker withholding / reporting:** Polish broker generally issues PIT-8C; foreign broker gains are calculated and reported by taxpayer in PIT-38. No general domestic capital-gains withholding on ordinary market sales. Broker reporting: Polish broker generally issues PIT-8C; foreign broker gains are calculated and reported by taxpayer in PIT-38. No general domestic capital-gains withholding on ordinary market sales..
- **Withholding on dividends / interest (out of scope):** UNKNOWN / NOT VERIFIED / UNKNOWN / NOT VERIFIED; included only as interaction placeholder.
- **Tax deadline:** PIT-38 annual return, generally by 30 April following tax year.
- **Trade vs settlement:** UNKNOWN / NOT VERIFIED
- **Cost basis:** ['fifo']
- **Reporting forms:** ['PIT-38', 'PIT-8C (broker information form)']
- **Advance payments:** UNKNOWN / NOT VERIFIED
- **Wash-sale / reacquisition:** exists = UNKNOWN / NOT VERIFIED; window_days = UNKNOWN / NOT VERIFIED; No statutory retail wash-sale window verified; general abuse doctrine may apply. Consequence: UNKNOWN / NOT VERIFIED
- **Other levies:** stamp duty: UNKNOWN / NOT VERIFIED; transaction tax: No general Polish stock-sale transaction tax identified for ordinary exchange disposals.; exit tax: Exit tax under PIT/CIT may apply to transfer of assets/residence in specified conditions; ordinary small retail securities portfolio applicability needs threshold review..

## Primary sources and pinpoint references

1. **Sale of shares** — Polish Ministry of Finance tax portal. https://podatki.gov.pl/podatki-osobiste/pit/informacje-podstawowe/co-jest-opodatkowane/zbycie-akcji (pinpoint: 19% tax, PIT-8C, PIT-38 and capital-loss rules; accessed 2026-12-23).
2. **Tax portal** — Polish Ministry of Finance. https://podatki.gov.pl/ (pinpoint: Official individual income tax guidance; current PIT instructions; accessed 2026-12-23).

The listed sources are official government, tax authority or statutory sources (unless explicitly identified in the profile notes). Search-result discovery is not treated as conclusive legal verification. An official explanatory page establishes the authority’s published position; statute and current consolidated legal text control where they differ. Access date is recorded per URL.

## Conflicts, limitations and implementation notes

- 19% is a flat tax on eligible securities gains; no holding-period exemption.
- Loss carry-forward requires loss to be declared in the proper year and is limited by statutory deduction rules.
- ETF treatment
- trade/settlement date
- FX basis
- PCC/transaction tax in edge cases

### Open questions requiring local review

- Confirm statutory 50% annual limitation and PLN5m one-off deduction option in PIT Act Art.9(3).
- Confirm same-source offset between listed shares and ETF units/fund redemption.
- Confirm FIFO statutory default and foreign currency conversion.
- Confirm actual 2026 PIT-38 instructions/deadline.
- Check share transfer tax (PCC) exceptions for foreign brokers/OTC transactions.
- Verify the domestic statutory tax-residence test and applicable treaty tie-breaker rules; residency.rule remains null in this evidence bundle.

### Required data for engine implementation

Broker lot data: acquisition date per lot, quantity and cost basis, transaction/commission costs, currency and transaction date, instrument identifier and legal form, broker custody/account identifier.

Tax-year data: 2026 rate thresholds and surtaxes, tax calendar and filing deadlines, annual exemption/thresholds, ETF classification by ISIN/legal form, FX reference rates.

**Important gaps:** residency.rule is null in the machine file because the statutory domestic residence criteria and treaty tie-breakers were not verified in this package. Tax-year rate boundaries, FX convention, ETF legal form, trade/settlement timing, loss buckets, and exit rules are explicitly unresolved where listed as null/open questions.

**Disclaimer:** informational technical research for tax-software design only; not tax advice. Local professional review is required before production deployment.
