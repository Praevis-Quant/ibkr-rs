# ADR 0001 — Clean-room implementation and licensing

**Status** · Accepted project boundary. Release-specific license review pending.

## Decision

Use public IB documentation and permitted protocol observations to write an independent specification and Rust implementation. Authorized contributors may consult the private `Praevis-Quant/twsapi-mirror` for protocol reference. Capture interoperability facts in original wording with the source, version and observation method. Review the public change for independent authorship and provenance.

Keep IB's SDK source, samples, verbatim `.proto` files, generated bindings and descriptors derived from those files out of this public repository and its build artifacts. Any proposed reuse requires review of the actual license for the selected release and explicit approval of the intended distribution. Use only independently authored protocol descriptions for generation under the current boundary. Keep full captures and vendor material private as described in the [verification plan](../plan.md#emulator-and-fixtures).

## What IB documents

IB offers its SDK free under a non-commercial agreement and offers a commercial agreement on request. IB describes using its SDK source to build a custom application connecting to TWS under the applicable terms. Its protocol introduction describes independently implementing compatible formats. The download notice says dissemination of licensed or copyrighted information to third parties or non-registered IB customers requires prior written approval. [License FAQ][faq] · [IB SDK lesson][lesson] · [Protocol introduction][protocol] · [Download notice][download]

The scope of modification, redistribution and schema or generated-code reuse for the selected SDK release is **check**. Record the applicable grant and any permissions before proposing reuse. The project's own license covers its original work. Operator use of the SDK, broker interfaces and data remains subject to the applicable IB agreements and entitlements.

**Trace** · [L1](../requirements/L1.md) IBKR-L1-003 · [L3](../requirements/L3.md) IBKR-L3-012.

[faq]: https://www.interactivebrokers.com/support/faq/content/tws-api-free-download-29091390
[lesson]: https://www.interactivebrokers.com/campus/trading-lessons/what-is-the-tws-api/
[protocol]: https://www.interactivebrokers.com/docs/tws-api/doc/introduction
[download]: https://download2.interactivebrokers.com/installers/tws-api/index.html
