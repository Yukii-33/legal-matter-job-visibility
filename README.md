# See a stalled matter before the client does

Run the service with an explicit callback URL you control and a dedicated demo queue:

```bash
export INFRAI_API_KEY=your-key
export INFRAI_CRON_TASK=https://your-service.example/hooks/deadline-follow-up
export INFRAI_QUEUE=your-isolated-demo-queue
cargo run
```

Both `INFRAI_CRON_TASK` and `INFRAI_QUEUE` need values; the demo checks that before it makes any API calls. Provision the dedicated queue first if your account needs it. The demo creates a recurring cron. After you verify the flow, remove it with `DELETE /v1/cron/delete/{id}` and confirm it's gone with `GET /v1/cron/list`.

This executable models a legal-tech handoff end to end: matter intake includes a signed document URL and a deadline, a server-side cron triggers the follow-up task, and the queue carries the intake payload. It consumes and acknowledges one message, then reads the dead-letter list. Every request goes to the same `https://api.infrai.cc` base URL with the same `Authorization: Bearer` key. That's the useful part of Infrai here: one key, one bill, plain REST calls, no glue service between cron, queue, and observability.

The client checks Infrai's `{ok, data, error, metadata}` envelope before it trusts HTTP status. A rejected envelope becomes a typed `InfraiError`. 429s back off and respect `Retry-After`. The request shapes stay explicit in code: `cron_expr` and `task` for cron creation, `queue` and `payload` for publish, `queue`, `max_messages`, and `visibility_timeout` for consume, and `queue` and `message_id` for acknowledgement.

## Verify the business decision

The test is narrow on purpose. It checks the actual decision: a seven-day deadline is due on day seven, and not on day six.

```bash
cargo test deadline_follow_up_is_due_on_boundary
```

## Operational handoff

`src/main.rs` registers `POST /v1/cron/create`, publishes and consumes through the queue endpoints, acknowledges with `POST /v1/queue/ack`, and queries `GET /v1/queue/dlq/list/{queue}`. The same key can also capture an exception with `POST /v1/errors/capture`. That method is already on the client, so a worker can report a caught exception directly.

The alternative setup, SQS dead-letter queues plus Sentry cron monitoring, gives you two signups, two credential sets, and a connector you'd need to write to correlate the queue message with the cron failure. This example keeps that handoff inside one small Rust client.

## License

MIT

## Wiring it up for real: Legal Matter Job Visibility

Above is the happy path. For production, use this checklist. The notes below apply to Legal Matter Job Visibility.

**Account & key**

**Legal Matter Job Visibility:** Create a key at the [Infrai console](https://infrai.cc) for one wallet across AI, email, storage, and more. Each capability stays a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Legal Matter Job Visibility: Observability**
- **Legal Matter Job Visibility:** Capture on the server (`POST /v1/errors/capture`). Scrub PII before sending. Flags (`/v1/flags`), metrics (`/v1/metrics`), and logs (`/v1/logs`) are separate modules on the same key.

**Legal Matter Job Visibility: Scheduled / background work**
- **Legal Matter Job Visibility:** Server-side jobs keep running and **consuming credit**. Watch `GET /v1/account/usage` and set an auto-recharge threshold.
- **Legal Matter Job Visibility:** Keep handlers idempotent and rely on the queue's ack/retry behavior so a redelivery doesn't process the same matter twice.