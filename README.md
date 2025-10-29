# rust-sentry-events-analyzer

Small CLI to pull Sentry issues, events, and run Discover-like queries. Can be used to triage and to export NDJSON for other tools. Use `--format json` for NDJSON (legacy `--json` also works).

## Steps
- Install Rust (`rustup`)
- Create a Sentry API token with read access
- Set `SENTRY_TOKEN` or pass `--token`

## Local Usage
```
# Issues
cargo run -- issues --org acme --project web --query 'is:unresolved' --format json

# Events
cargo run -- events --org acme --project web --query 'event.type:error' --format json

# Discover
cargo run -- discover --org acme --query 'event.type:error user.email:*@example.com' --format json
```

## Docker
```
docker build -t rust-sentry-events-analyzer .
```
Run:
```
docker run --rm -it -e SENTRY_TOKEN rust-sentry-events-analyzer ^
  issues --org acme --project web --query 'is:unresolved' --format json
```

## Docker Compose
```
docker compose run --rm cli issues --org acme --project web --query 'is:unresolved' --format json
```

## JSON Examples
```
{"id":"123","title":"TypeError in /dashboard"}
{"eventID":"abc","message":"Unhandled exception"}
```
