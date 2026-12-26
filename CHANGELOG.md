# Changelog

## 0.2.0

- `spend` and `can_afford` refuse negative, NaN and infinite costs. A budget that is not finite and non-negative is zero. A NaN autonomy limit allows nothing.
- `refund` returns `bool` and works once, only for a receipt this ledger issued. Receipts issued before this version, in a saved ledger, can no longer be refunded.
- `report().by_operation` adds all operations of one kind (before, all but one payload were dropped).
- `verify_conservation` checks the totals instead of an identity that always held.
- `should_allow` never allows what does not fit, and is false under `CriticalOnly`; use the new `allows_operation`.
- README examples compile.
