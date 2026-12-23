# 2026 Retail Securities Tax Research — 33 jurisdictions

Generated 2026-12-23. Each country folder contains `rules.json` and `research.md`.

**Research status:** first-pass structured research bundle. This is not a complete legal opinion or a fully verified production rulebook. Confidence is per-country; unresolved rules are null or listed in `open_questions`. In particular, ETF classification, lot basis, exact disposal date, cross-category losses, wash-sale anti-avoidance and 2026 effective amendments often require further local statutory review.

The schema intentionally distinguishes unknown (`null`) from confirmed zero/false. Do not turn missing data into a tax-engine default. `scope.assets` is the requested scope, not a statement that all ETF products are taxed exactly like listed shares.

Source access date recorded in each source item: 2026-12-23. All rates/thresholds must be versioned by tax year and country.

Countries: AT, BE, BG, HR, CY, CZ, DK, EE, FI, FR, DE, GR, HU, IE, IT, LV, LT, LU, MT, NL, PL, PT, SK, SI, ES, SE, GB, US, CA, AU, CH, NO, JP.

## Material coverage gap

The schema intentionally leaves `residency.rule` null for all 33 jurisdictions in this first-pass bundle. Statutory tax residence, treaty tie-breakers, and the facts needed to determine dual residence still need country-by-country primary-source verification. Several 2026 rates, loss buckets, ETF classifications, FX conventions and transaction dates are also marked unknown. This is a research baseline, not a complete or production-ready legal ruleset.
