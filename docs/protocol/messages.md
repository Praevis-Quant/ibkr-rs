# Read-only TWS message catalogue

Target one paper IB Gateway 10.50-series build. The exact Gateway build and negotiated version are **check**. The SDK used for static observations was 10.50.01, as identified by its version file (private mirror revision `170e8cbf15974ace5ecdd3bb18452dc0862424f4`). Public IB documentation establishes API behavior and the meaning of parameters. The numeric IDs, ordered field notes and SDK send switches below come from our independent notes on the SDK's protocol behavior and the existing [wire constants](../../crates/ibkr-wire/src/consts.rs). See [ADR 0001](../adr/0001-clean-room.md). No paper capture was used.

Every row's wire interoperability is **check**. In particular, inbound protobuf switch thresholds and acceptance of a legacy request after the SDK switches to protobuf are **check**. The SDK's outbound switch is evidence about its encoder. Record receipt-side gates separately when Gateway evidence is available.

## Conventions

- IDs are normalized and directional. The TCP frame starts with a four-byte big-endian payload length. The legacy message ID is the first NUL-terminated decimal field below server v201 and a four-byte big-endian integer from v201. In binary-ID mode, protobuf messages add 200 to their normalized ID. Body order below is for legacy encoding and excludes the ID.
- `v` means a legacy body version field. `v=1` denotes a known literal. `s` is the negotiated server version. Gates below the workspace minimum (s100) are historical. The protobuf column gives the outbound SDK's switch only. A payload's protobuf field tags are outside this catalogue.
- Results that arrive separately may interleave. A finite request ends at its matching end event. Account summary and positions can continue sending updates after the initial end event until cancelled. An execution report may be followed by fees identified by execution ID. A market-data type callback refers to a ticker subscription. It has no separate completion event for setting the session's preferred type. [IB account summary][summary] · [IB positions][positions] · [IB execution details][executions] · [IB fees][fees] · [IB market-data types][market]

## Protobuf envelopes

Use `ibkr_wire::protobuf::ProtoRequest::write_frame` to append an encoded protobuf body. It checks the negotiated version against the SDK send gate for the selected operation, then writes the big-endian length and offset ID. The body codec and field validation belong to the caller. For the clock and managed-account requests, `LegacyRequest` can encode the legacy forms below their respective protobuf send gates. Startup uses ID 71 and its protobuf form starts at s213. [IB protobuf startup][start]

Use `read_frame` followed by `decode_server_envelope` on receipt. In s201+ sessions the envelope distinguishes legacy and protobuf per message. Pass a protobuf body to the matching message type by normalized ID. A bond detail response uses the same protobuf body as a contract detail response. Incoming switch thresholds are **check**, so the decoder classifies actual IDs without inferring an inbound gate from an outbound one.

## Session and account messages

| Direction | ID | API event or request | Ordered legacy body | Gates and evidence |
| --- | ---: | --- | --- | --- |
| Out | 49 | `reqCurrentTime` | `v=1` | SDK protobuf from s213. [IB quick reference][quick] |
| In | 49 | `currentTime` | `v, Unix seconds` | Supported legacy envelope depends on s201. Inbound switch **check**. [IB current time][time] |
| Out | 17 | `reqManagedAccts` | `v=1` | SDK protobuf from s207. [IB managed accounts][managed] |
| In | 15 | `managedAccounts` | `v, comma-separated account list` | Also sent at startup. Inbound switch **check**. [IB managed accounts][managed] |
| In | 9 | `nextValidId` | `v, next broker order ID` | Startup readiness. Inbound switch **check**. [IB next valid ID][next] |
| In | 4 | `error` | `[v below s194], request/order ID, code, message, [advanced reject JSON from s166], [error timestamp from s194]` | SDK uses escape interpretation for message text from s153. Exact escaping and inbound switch **check**. Error ID can be unscoped. [IB receiving errors][errors] |
| Out | 62 | `reqAccountSummary` | `v=1, request ID, account group, comma-separated tags` | SDK protobuf from s207. [IB account summary][summary] |
| Out | 63 | `cancelAccountSummary` | `v=1, request ID` | SDK protobuf from s207. [IB account summary][summary] |
| In | 63 | `accountSummary` | `v, request ID, account, tag, value, currency` | Inbound switch **check**. [IB account summary][summary] |
| In | 64 | `accountSummaryEnd` | `v, request ID` | Inbound switch **check**. [IB account summary][summary] |
| Out | 61 | `reqPositions` | `v=1` | Available from s67. SDK protobuf from s207. [IB positions][positions] |
| Out | 64 | `cancelPositions` | `v=1` | Available from s67. SDK protobuf from s207. [IB positions][positions] |
| In | 61 | `position` | `v, account, conId, symbol, security type, expiry/month, strike, right, multiplier, exchange, currency, local symbol, [trading class at v≥2], quantity, [average cost at v≥3]` | Inbound switch **check**. [IB positions][positions] |
| In | 62 | `positionEnd` | `v` | No request ID. Inbound switch **check**. [IB positions][positions] |

## Executions, instruments and data type

| Direction | ID | API event or request | Ordered legacy body | Gates and evidence |
| --- | ---: | --- | --- | --- |
| Out | 7 | `reqExecutions` | `v=3, request ID, filter client ID, account, time, symbol, security type, exchange, side, [last-N-days, date count, dates from s200]` | Request ID from s42. SDK protobuf from s201. [IB execution details][executions] |
| In | 11 | `execDetails` | See [execution body](#execution-body). | Version and layout conditional. Inbound switch **check**. [IB execution details][executions] |
| In | 55 | `execDetailsEnd` | `v, request ID` | Inbound switch **check**. [IB execution details][executions] |
| In | 59 | `commissionAndFeesReport` | `v, execution ID, commission and fees, currency, realized P&L, yield, yield redemption date` | No originating request. Historical callback name `commissionReport`. Inbound switch and unset values **check**. [IB fees][fees] |
| Out | 9 | `reqContractDetails` | `v=8, request ID, conId, symbol, security type, expiry/month, strike, right, multiplier, exchange, primary exchange, currency, local symbol, trading class, include expired, security identifier type, security identifier, [issuer ID from s176]` | Order shown for s100+. SDK protobuf from s205. [IB contract details][contracts] |
| In | 10 | `contractDetails` | See [contract body](#contract-body). | Version and layout conditional. Inbound switch **check**. [IB contract details][contracts] |
| In | 18 | `bondContractDetails` | See [bond body](#bond-body). | Specialization of contract details. Inbound switch **check**. [IB contract details][contracts] |
| In | 52 | `contractDetailsEnd` | `v, request ID` | Inbound switch **check**. [IB contract details][contracts] |
| Out | 106 | `cancelContractData` | No legacy form in the observed SDK. | SDK protobuf only from s215. Public support for the selected build **check**. [IB contract details][contracts] |
| Out | 78 | `reqSecDefOptParams` | `request ID, underlying symbol, futures/options exchange, underlying security type, underlying conId` | Available from s104. SDK protobuf from s212. [IB option chains][chains] |
| In | 75 | `securityDefinitionOptionParameter` | `request ID, exchange, underlying conId, trading class, multiplier, expiry count, expiries, strike count, strikes` | No body version. Inbound switch **check**. [IB option chains][chains] |
| In | 76 | `securityDefinitionOptionParameterEnd` | `request ID` | No body version. Inbound switch **check**. [IB option chains][chains] |
| Out | 59 | `reqMarketDataType` | `v=1, preferred type` | Available from s55. SDK protobuf from s206. Types 1 live, 2 frozen, 3 delayed, 4 delayed frozen. [IB market-data types][market] |
| In | 58 | `marketDataType` | `v, ticker request ID, actual type` | Inbound switch **check**. [IB market-data types][market] |

### Execution body

Below s136 the first field is `v`. From s136 there is no version field and all the older body-version fields apply. Following the optional version:

1. Request ID (v≥7), broker order ID, conId, symbol, security type, expiry/month, strike, right, multiplier (v≥9), contract exchange, currency, local symbol, trading class (v≥10).
2. Execution ID, trade time, account, execution exchange, side, quantity, price, permanent ID, client ID, liquidation.
3. Cumulative quantity and average price (v≥6), order reference (v≥8), economic value rule and multiplier (v≥9).
4. Model code (s≥103), last liquidity (s≥136), pending-price-revision flag (s≥178), submitter (s≥198).

### Contract body

Below s164 the first field is `v`. From s164 use the version-8 layout without a version field. The order after the optional version is:

1. Request ID (v≥3), symbol, security type, expiry/month and time as a combined field, separate last trade date (s≥182), strike, right, exchange, currency, local symbol, market name, trading class, conId, minimum tick, obsolete market-data size multiplier (s110–163).
2. Multiplier, order types, valid exchanges, price magnifier, underlying conId (v≥4), long name and primary exchange (v≥5), contract month, industry, category, subcategory, timezone, trading hours, liquid hours (v≥6).
3. Economic value rule and multiplier (v≥8), then identifier count and type/value pairs (v≥7).
4. Aggregate group (s≥121), underlying symbol and type (s≥122), market rule IDs (s≥126), real expiration date (s≥134), stock type (s≥152), obsolete size tick (s163 only), minimum size and two increments (s≥164).
5. Fund tail (s≥179, funds only) and ineligibility reason count plus ID/description pairs (s≥186). Fund field order **check**. Funds are outside the first contract slice.

### Bond body

Below s164 the first field is `v`. From s164 use the version-6 layout without a version field. The order after the optional version is:

1. Request ID (v≥3), symbol, security type, CUSIP, coupon, maturity/time field, issue date, ratings, bond type, coupon type, convertible, callable, putable, description, exchange, currency, market name, trading class, conId, minimum tick, obsolete market-data size multiplier (s110–163).
2. Order types, valid exchanges, next option date, next option type, next option partial flag, notes, long name (v≥4), timezone, trading hours and liquid hours (s≥188).
3. Economic value rule and multiplier (v≥6), identifier count and type/value pairs (v≥5), aggregate group (s≥121), market rule IDs (s≥126), minimum size and two increments (s≥164).

[quick]: https://ndcdyn.interactivebrokers.com/download/C%2B%2BAPIQuickReference.pdf
[time]: https://www.interactivebrokers.com/docs/tws-api/sync-doc/current-time
[managed]: https://www.interactivebrokers.com/docs/tws-api/doc/accounts/managed-accounts
[next]: https://www.interactivebrokers.com/docs/tws-api/doc/next-valid-id
[errors]: https://www.interactivebrokers.com/docs/tws-api/doc/error/messages
[summary]: https://www.interactivebrokers.com/docs/tws-api/doc/accounts/summary
[positions]: https://www.interactivebrokers.com/docs/tws-api/doc/accounts/positions
[executions]: https://www.interactivebrokers.com/docs/tws-api/doc/order-management/execution-details
[fees]: https://www.interactivebrokers.com/docs/tws-api/doc/order-management/commission-and-fees-report
[contracts]: https://www.interactivebrokers.com/docs/tws-api/doc/contracts/details
[chains]: https://www.interactivebrokers.com/docs/tws-api/doc/contracts/option-chains
[market]: https://www.interactivebrokers.com/docs/tws-api/doc/md/delayed-data
[start]: https://www.interactivebrokers.com/docs/tws-api/protobuf/start-api-request
