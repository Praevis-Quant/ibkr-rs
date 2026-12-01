# Interactive Brokers interfaces

Source review dated 2026-12-01. **Documented** capabilities are supported by the linked IB material. **Check** marks an unresolved capability, limit or operator-specific condition. Paper behavior for every capability remains **check** until an approved PC run records evidence. See [ADR 0003](../adr/0003-paper-first.md) for run authorization.

| Capability | TWS API via IB Gateway or TWS | Flex Web Service | Client Portal / Trading Web API |
| --- | --- | --- | --- |
| Access | TCP to Gateway or TWS. The logged-in application owns the IB session. [TWS API introduction][tws] | Standalone HTTPS generation and retrieval of a configured report. Requires a Flex access token and template query ID. [Flex introduction][flex] | HTTP and WebSocket. IB documents Client Portal Gateway for individual authentication and Web API authorization paths for other integrations. Portfolio access and the brokerage session needed by trading and market-data endpoints have distinct requirements. **Check** the applicable auth path and session coexistence for Joey. [Trading Web API][web] |
| Account, cash, positions, P&L | Account summary and updates, positions and P&L callbacks for the connected session. Historical balances and positions come from reporting. [Account summary][accounts] · [Positions][pos] · [Historical account FAQ][history] | Activity Flex Query can include account information, cash, NAV, open/prior positions and P&L sections. Values are report-period observations. [Activity Flex fields][activity] | Portfolio accounts, balances and positions and a brokerage-session P&L endpoint. [Trading Web API][web] |
| Executions and commissions | `reqExecutions` returns recent executions. Separate commission/fee reports carry execution IDs for correlation. **Check** retention, client-ID scope, correction and commission timing on the selected build. [Execution details][exec] · [Commission and fees][fees] | Template-selected trades and commission details in Activity Flex; trade confirmations cover executions. **Check** which fields, date ranges and update delays apply to the selected templates. [Activity Flex fields][activity] · [Trade Confirmation FAQ][confirm] | `GET /iserver/account/trades` documents execution ID and commission for the selected account for the current day plus six prior days. **Check** visibility and fee completeness. [Trades][webtrades] |
| What-if margin | Documented preview via `placeOrder` with the what-if flag and margin changes in `OrderState`. **Check** paper results, read-only settings behavior and account/margin model coverage before any approval. This path is excluded from the initial client. [TWS what-if][whatif] | **Check** any relevant statement margin fields. Flex downloads reports from predefined templates. | Dedicated preview endpoint for margin and commission estimates, with a preceding market-data snapshot request documented by IB. **Check** entitlement and account support. [Web API preview][webwhatif] |
| Contract details and option chains | `reqContractDetails` resolves instruments and trading sessions. `reqSecDefOptParams` gives strikes and expirations by chain. Individual combinations still need validation. [Contract details][contract] · [Option chains][chains] | Reported instruments can include identifiers and instrument information. **Check** field coverage by template. [Activity Flex fields][activity] | Security-definition lookup plus strike and contract-detail endpoints for option discovery. **Check** trading-class and exchange coverage. [Trading Web API][web] · [Strike lookup][strikes] |
| Market data | Streaming quotes, snapshots, depth, historical bars and eligible tick data. Entitlements and limits vary by request family. [Market data limitations][historical] · [IB historical-data FAQ][mdfaq] | Position marks and trade prices are report fields. **Check** available valuation fields and their timing. [Open Positions][openpos] | Snapshots, WebSocket streaming and historical bars require the appropriate permissions and brokerage session. **Check** subscribed markets, delayed alternatives and current WebSocket lifetime for the selected access path. [Trading Web API][web] · [IB API changelog][webchanges] |
| Wall Street Horizon corporate events | IB documents an API-specific WSH subscription, metadata and event queries. **Check** cost, paper entitlement, date coverage, announcement timestamps and revision history. [WSH entitlement][wshfaq] · [WSH event data][wsh] | **Check** WSH coverage. The Activity Flex Corporate Actions section describes account reporting. [Activity Flex fields][activity] | **Check** WSH API availability. The documented TWS WSH path is the candidate for further review. [WSH entitlement][wshfaq] |

## Subscription and pacing limits

- TWS counts market-data lines shared with TWS displays and API subscriptions. IB documents 100 default lines and a per-connection request rate derived by dividing allocated lines by two. With the default allocation, that is 50 requests per second. Venue subscriptions and specialized feeds may have additional limits. **Check** actual allocations and entitlements. [TWS pacing][twspace] · [IB error codes][error]
- For TWS historical bars of 30 seconds or less, IB documents a 15-second window for identical requests, fewer than six requests for the same contract, exchange and tick type in two seconds, and at most 60 in ten minutes. BID_ASK counts twice. **Check** the limits and content coverage for each selected endpoint and bar size. [Historical market-data limitations][historical]
- IB documents 10 HTTP requests per second through the Client Portal Gateway and endpoint-specific budgets. The trading guide also lists five concurrent historical requests. The September 2026 change lists a limit of 10 requests/second or 50/minute for the historical market-data endpoint. The adapter would need to respect both the global and endpoint budgets and handle HTTP 429. **Check** current limits for the actual authentication path. [Web API pacing][webpace] · [September 2026 change][webhistory]
- Flex report generation has documented limits of one request per second and ten per minute. A successful generation request returns a reference code for retrieval. **Check** current retrieval pacing and report readiness on the chosen template. [Generate a report][generate] · [Retrieve a report][retrieve]

In the [library plan](../plan.md), use TWS for current state and contract discovery, Flex for statement-based costs and history, and IB quotes for secondary validation of ThetaData. The Trading Web API is an alternative interface for future review.

[tws]: https://www.interactivebrokers.com/docs/tws-api/doc/introduction
[accounts]: https://www.interactivebrokers.com/docs/tws-api/doc/accounts/summary
[pos]: https://www.interactivebrokers.com/docs/tws-api/doc/accounts/positions
[history]: https://www.interactivebrokers.com/support/faq/content/29095953
[exec]: https://www.interactivebrokers.com/docs/tws-api/doc/order-management/execution-details
[fees]: https://www.interactivebrokers.com/docs/tws-api/doc/order-management/commission-and-fees-report
[whatif]: https://www.interactivebrokers.com/docs/tws-api/doc/orders/whatif
[contract]: https://www.interactivebrokers.com/docs/tws-api/doc/contracts/details
[chains]: https://www.interactivebrokers.com/docs/tws-api/doc/contracts/option-chains
[twspace]: https://www.interactivebrokers.com/docs/tws-api/doc/pacing-limitations
[error]: https://www.interactivebrokers.com/docs/tws-api/doc/error/codes
[historical]: https://www.interactivebrokers.com/docs/tws-api/doc/md/market-data-limitations
[mdfaq]: https://www.interactivebrokers.com/support/faq/content/historical-data-limitations-tws-api-71885105
[wshfaq]: https://www.interactivebrokers.com/support/faq/content/see-wall-street-horizon-data-74605212
[wsh]: https://www.interactivebrokers.com/docs/tws-api/doc/wall-street-horizon/event-data
[flex]: https://www.interactivebrokers.com/docs/web-api/flex-web-service/introduction
[activity]: https://www.ibkrguides.com/reportingreference/reportguide/activity%20flex%20query%20reference.htm
[openpos]: https://www.ibkrguides.com/reportingreference/reportguide/open%20positionsfq.htm
[confirm]: https://www.interactivebrokers.com/support/faq/content/download-trade-confirmation-reports-43883490
[generate]: https://www.interactivebrokers.com/docs/web-api/flex-web-service/using-flex-web-service/generate-the-report
[retrieve]: https://www.interactivebrokers.com/docs/web-api/api-reference/get-statement
[web]: https://www.interactivebrokers.com/campus/ibkr-api-page/web-api-trading/
[webtrades]: https://www.interactivebrokers.com/docs/web-api/v1/endpoints/order-monitoring/trades
[webwhatif]: https://www.interactivebrokers.com/docs/web-api/v1/endpoints/orders/preview-order-what-if-order
[strikes]: https://www.interactivebrokers.com/docs/web-api/api-reference/trading/trading-contracts/get-contract-strikes
[webpace]: https://www.interactivebrokers.com/campus/ibkr-api-page/web-api-trading/#pacing-limitations
[webchanges]: https://www.interactivebrokers.com/docs/web-api/changelog
[webhistory]: https://www.interactivebrokers.com/docs/web-api/changelog/2026/9/9
