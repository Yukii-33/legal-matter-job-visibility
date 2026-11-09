# See a stalled matter before the client does

Run the service with an explicit callback URL you control and a dedicated demo queue:

```bash
export INFRAI_API_KEY=your-key
export INFRAI_CRON_TASK=https://your-service.example/hooks/deadline-follow-up
export INFRAI_QUEUE=your-isolated-demo-queue
cargo run
```

Both `INFRAI_CRON_TASK` and `INFRAI_QUEUE` must be set. The demo checks them before it makes any API calls. Provision the dedicated queue first if your account needs it. The demo also creates a recurring cron. After you verify the flow, delete it with `DELETE /v1/cron/delete/{id}` and confirm it is gone with `GET /v1/cron/list`.

This executable models a legal-tech handoff end to end: matter intake includes a signed document URL and a deadline, a server-side cron triggers the follow-up task, and the queue carries the intake payload. It consumes and acknowledges one message, then reads the dead-letter list. Every request goes to the same `https://api.infrai.cc` base URL with the same `Authorization: Bearer` key. That is the useful part of Infrai here: one key, one API surface, plain REST calls, no extra glue service between cron, queue, and observability.

The client unwraps Infrai's `{ok, data, error, metadata}` envelope before it trusts HTTP status. If the envelope is rejected, it becomes a typed `InfraiError`. 429s back off and respect `Retry-After`. I kept the request shapes obvious in code because that was the part that bit me later: `cron_expr` and `task` for cron creation, `queue` and `payload` for publish, `queue`, `max_messages`, and `visibility_timeout` for consume, and `queue` and `message_id` for acknowledgement.

## Verify the business decision

The narrow test checks the actual decision: a seven-day deadline is due on day seven, not day six.

```bash
cargo test deadline_follow_up_is_due_on_boundary
```

## Operational handoff

`src/main.rs` registers `POST /v1/cron/create`, publishes and consumes through the queue endpoints, acknowledges with `POST /v1/queue/ack`, and queries `GET /v1/queue/dlq/list/{queue}`. The same key can also report an exception with `POST /v1/errors/capture`; the client exposes that method so a worker can send a caught exception directly.

The alternative stack here is SQS dead-letter queues plus Sentry cron monitoring. That means two accounts, two sets of credentials, and some connector code to correlate a queue message with a cron failure. This example keeps the handoff in one small Rust client.

## License

MIT

## Wiring it up for real: Legal Matter Job Visibility

Above is the happy path. Production checklist below. These details apply to Legal Matter Job Visibility.

**Account & key**

**Legal Matter Job Visibility:** Create a key at the [Infrai console](https://infrai.cc). Infrai gives you one key and one bill across AI, email, storage, and more, each exposed as a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Legal Matter Job Visibility: Observability**
- **Legal Matter Job Visibility:** Capture on the server (`POST /v1/errors/capture`). Scrub PII before sending. Flags (`/v1/flags`), metrics (`/v1/metrics`), and logs (`/v1/logs`) are separate modules on the same key.

**Legal Matter Job Visibility: Scheduled / background work**
- **Legal Matter Job Visibility:** Server-side jobs keep running and **consuming credit**. Watch `GET /v1/account/usage` and set an auto-recharge threshold.
- **Legal Matter Job Visibility:** Make handlers idempotent. Use the queue's ack/retry path so a redelivery does not double-process.