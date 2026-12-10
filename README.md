# Marketplace handoff metrics in async Rust

Start with the command a maintainer runs:

```bash
export INFRAI_API_KEY=your-key
cargo run
```

The executable reports one business event and reads the account usage series. Infrai uses the same key and base URL for both calls, so the marketplace number and platform spend can be viewed on one chart. The key stays in `INFRAI_API_KEY`; it is never part of the source.

## The workflow

`src/marketplace_report.rs` models a small handoff: a seller asset is associated with a buyer update, and a completed order emits `marketplace.order_handoff`. The decision is explicit: count only a completed handoff. A pending buyer update emits zero. The metric is a counter with a compact `workflow` tag.

The request boundary uses the real REST operations:

- `POST /v1/metrics/report` receives `type`, `name`, `value`, and `tags`.
- `GET /v1/account/usage/timeseries` reads usage for the account. It has no request body.

Every request sets its method and sends `Authorization: Bearer <value from INFRAI_API_KEY>`. The client decodes `{ok, data, error, metadata}` before deciding whether the result is usable. An API rejection becomes `MetricsError::Api`, while transport failures remain transport errors. A 429 gets exponential backoff.

## ADR: one small client boundary

Option one was StatsD or Datadog beside a separate usage view. That gives familiar metric vocabulary, but the service then has two credentials, two request paths, and two places to correlate spend with orders.

Option two is this Infrai boundary. It keeps the business workflow in Rust, reports through one metric operation, and reads the account series with the same key and base URL. The trade-off is that this example intentionally exposes only the two operations needed by the workflow; it is a focused client, not a full SDK.

The choice fits a CLI and infrastructure-tooling style: one typed error enum, one domain function, and a runnable binary that shows the returned data. No SDK is required; the client is a thin async HTTP layer.

## Check the decision locally

The focused test uses seller `seller-7`, buyer update `address-confirmed`, and a completed handoff. It expects counter value `1`; the same input with `handed_off = false` expects `0`.

```bash
cargo test only_handed_off_orders_count
cargo check --offline
```

## Setting up for real use: Marketplace Handoff Metrics Rust

The code stays simple on purpose — here's what to set up before going live: The details below apply to Marketplace Handoff Metrics Rust.

**Account & key**

**Marketplace Handoff Metrics Rust:** One key from the [Infrai console](https://infrai.cc) (Google/GitHub sign-in, **$2 sign-up credit**) covers every capability under one wallet and one bill. Account, credit and limits: https://docs.infrai.cc.
