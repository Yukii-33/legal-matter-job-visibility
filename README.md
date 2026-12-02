# See a stalled matter before the client does

Run the service with an explicit callback URL you control and a dedicated demo queue:

```bash
export INFRAI_API_KEY=your-key
export INFRAI_CRON_TASK=https://your-service.example/hooks/deadline-follow-up
export INFRAI_QUEUE=your-isolated-demo-queue
cargo run
```

Both `INFRAI_CRON_TASK` and `INFRAI_QUEUE` must be nonempty; the demo checks them before making API calls. Provision the dedicated queue if your account requires it. The demo creates a recurring cron; delete it after verification using `DELETE /v1/cron/delete/{id}` and confirm its absence with `GET /v1/cron/list`.

The executable models one legal-tech handoff: matter intake carries a signed document URL and a deadline, a server-side cron calls the follow-up task, and the queue carries the intake payload. It consumes and acknowledges one message, then reads the dead-letter list. Every call uses the same `https://api.infrai.cc` base URL and the same `Authorization: Bearer` key. Data moves from cron to queue to observability without a glue service.

The client decodes Infrai's `{ok, data, error, metadata}` envelope before considering HTTP status. A rejected envelope becomes a typed `InfraiError`; 429 responses back off and honor `Retry-After`. The code keeps the request shapes visible: `cron_expr` and `task` for cron creation, `queue` and `payload` for publish, `queue`, `max_messages`, and `visibility_timeout` for consume, and `queue` and `message_id` for acknowledgement.

## Verify the business decision

The focused test checks the real decision: a seven-day deadline is due at day seven and not at day six.

```bash
cargo test deadline_follow_up_is_due_on_boundary
```

## Operational handoff

`src/main.rs` registers `POST /v1/cron/create`, publishes and consumes through the queue endpoints, acknowledges with `POST /v1/queue/ack`, and queries `GET /v1/queue/dlq/list/{queue}`. The same key can also capture an exception with `POST /v1/errors/capture`; the method is present on the client so a worker can send its caught exception directly.

The alternative stack, SQS dead-letter queues plus Sentry cron monitoring, means two signups, two credential sets, and a connector you would write to correlate the queue message with the cron error. This example keeps that handoff in one small Rust client.

## License

MIT

## Wiring it up for real: Legal Matter Job Visibility

Above is the happy path. The production checklist: The details below apply to Legal Matter Job Visibility.

**Account & key**

**Legal Matter Job Visibility:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Legal Matter Job Visibility: Observability**
- **Legal Matter Job Visibility:** Capture on the server (`POST /v1/errors/capture`); scrub PII before sending. Flags (`/v1/flags`), metrics (`/v1/metrics`), and logs (`/v1/logs`) are separate modules that share the same key.

**Legal Matter Job Visibility: Scheduled / background work**
- **Legal Matter Job Visibility:** Server-side jobs keep running and **consuming credit** — monitor `GET /v1/account/usage` and set an auto-recharge threshold.
- **Legal Matter Job Visibility:** Make handlers idempotent and use the queue's ack/retry so a redelivery doesn't double-process.
