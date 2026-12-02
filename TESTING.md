# Testing & acceptance

A short, manual acceptance checklist for **legal-matter-job-visibility**. Everything here is verifiable with a key from https://infrai.cc.

## Setup

```sh
export INFRAI_API_KEY=...
```

## Run

```sh
cargo run
```

## Acceptance criteria

- [ ] `infrai.cron.create(...)` returns an `ok: true` envelope (inspect `data` for the expected fields).
- [ ] `infrai.queue.publish(...)` returns an `ok: true` envelope (inspect `data` for the expected fields).
- [ ] `infrai.queue.consume(...)` returns an `ok: true` envelope (inspect `data` for the expected fields).
- [ ] `infrai.queue.ack(...)` returns an `ok: true` envelope (inspect `data` for the expected fields).
- [ ] `infrai.queue.dlq.list(...)` returns an `ok: true` envelope (inspect `data` for the expected fields).
- [ ] `infrai.errors.capture(...)` returns an `ok: true` envelope (inspect `data` for the expected fields).
- [ ] `infrai.errors.groups(...)` returns an `ok: true` envelope (inspect `data` for the expected fields).
- [ ] The program exits 0 and prints the returned identifiers (e.g. `message_id` / `job_id`).
- [ ] Removing `INFRAI_API_KEY` produces a clear auth error (fails loudly, not silently).

If every box checks, the example is working end-to-end.
