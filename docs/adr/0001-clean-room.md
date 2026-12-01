# ADR 0001 — Clean-room implementation and licensing

**Status** · Accepted project boundary. Release-specific license review pending.

## Decision

Use public IB documentation and permitted protocol observations to write an independent specification and Rust implementation. Authorized contributors may consult the private `Praevis-Quant/twsapi-mirror` for protocol reference. Capture interoperability facts in original wording with the source, version and observation method. Review the public change for independent authorship and provenance.

Keep IB's SDK source, samples, verbatim `.proto` files, generated bindings and descriptors derived from those files out of this public repository and its build artifacts. Any proposed reuse requires review of the actual license for the selected release and explicit approval of the intended distribution. Use only independently authored protocol descriptions for generation under the current boundary. Keep full captures and vendor material private as described in the [verification plan](../plan.md#emulator-and-fixtures).

## What IB documents

IB's release notes state that TWS API 10.49 and later are released under the GPL. The private mirror contains a GPLv3 license file, and the mirrored Python client header identifies GPLv3 or later. GPLv3 permits use, modification and redistribution of covered code subject to its terms, including preserving notices, licensing covered modified works under the GPL and providing corresponding source when conveying covered binaries. Review the exact release and artifact before relying on that grant. **Check** the scope for any specific schema, generated output or proposed integration. [IB 10.49 release notes][ib-gpl] · [GPLv3 sections 4–6][gpl]

IB's older FAQ and SDK lesson describe a free non-commercial agreement for writing custom applications and a commercial agreement available on request. Check the actual agreement for any earlier SDK release. IB's protocol introduction describes independently implementing compatible formats. The SDK download notice separately requires prior written approval to disseminate licensed or copyrighted information to third parties or non-registered IB customers. [License FAQ][faq] · [IB SDK lesson][lesson] · [Protocol introduction][protocol] · [Download notice][download]

The project's MIT OR Apache-2.0 terms cover its original work. Operator use of the broker interfaces and data remains subject to applicable IB agreements and entitlements.

**Trace** · [L1](../requirements/L1.md) IBKR-L1-003 · [L3](../requirements/L3.md) IBKR-L3-012.

[faq]: https://www.interactivebrokers.com/support/faq/content/tws-api-free-download-29091390
[lesson]: https://www.interactivebrokers.com/campus/trading-lessons/what-is-the-tws-api/
[protocol]: https://www.interactivebrokers.com/docs/tws-api/doc/introduction
[download]: https://download2.interactivebrokers.com/installers/tws-api/index.html
[ib-gpl]: https://www.interactivebrokers.com/docs/tws-api/changelog/2026/8/3
[gpl]: https://www.gnu.org/licenses/gpl-3.0.en.html#section4
