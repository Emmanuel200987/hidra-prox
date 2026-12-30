# hidra-prox

HTTP reverse proxy with cache and rate limiting, built in Rust.

## Overview

`hidra-prox` is a single executable that provides:

- Reverse proxy with in-memory cache (TTL configurable)
- Rate limiting by client IP (token bucket)
- Built-in upstream test server
- Interactive menu and CLI flags
- Configuration persisted to `hidra-prox.toml`

No application code is modified, patched, or injected. Blocking happens at the proxy level only.

## Build

```powershell
cargo build --release
```

The executable is produced at:

```
C:\Users\juanm\hidra-prox\target\release\hidra-prox.exe
```

## Usage

Run from the project directory:

```powershell
.\target\release\hidra-prox.exe
```

With no arguments, the interactive menu appears:

```
========================================
       HIDRA-PROX CONTROL MENU
========================================
1. Start proxy
2. Start upstream
3. Run cache MISS/HIT test
4. Check rate limiting
5. Configure settings
6. Exit
----------------------------------------
Select option:
```

### CLI flags

All flags are optional. They override defaults and any saved `hidra-prox.toml`.

```powershell
.\target\release\hidra-prox.exe start --listen-addr 127.0.0.1 --listen-port 8080 --upstream http://127.0.0.1:9001 --cache-ttl-secs 60 --rate-limit-max 100 --rate-limit-per-secs 60 --request-timeout-secs 30
```

Available subcommands:

| Subcommand | Description |
|------------|-------------|
| `start` | Start the reverse proxy |
| `upstream` | Start the built-in upstream test server on `127.0.0.1:9001` |
| `test` | Run cache MISS/HIT and rate limiting checks |
| `config` | Configure settings interactively and save to `hidra-prox.toml` |
| `exit` | Exit immediately |

### Configuration file

Settings are saved to `hidra-prox.toml` in the current directory when you use option 5 or the `config` subcommand. Example:

```toml
listen_addr = "127.0.0.1"
listen_port = 8080
upstream = "http://127.0.0.1:9001"
cache_ttl_secs = 60
rate_limit_max = 100
rate_limit_per_secs = 60
request_timeout_secs = 30
```

### Testing the proxy

1. Start the upstream (option 2 or `upstream` subcommand).
2. Start the proxy (option 1 or `start` subcommand).
3. From another terminal:

```powershell
# First request: MISS
curl -i http://127.0.0.1:8080/hello

# Second request: HIT
curl -i http://127.0.0.1:8080/hello
```

### Running built-in tests

```powershell
.\target\release\hidra-prox.exe test
```

Or from the menu, option 3.

## Project Structure

| File | Responsibility |
|------|----------------|
| `src/main.rs` | Entry point, ASCII banner, CLI dispatch |
| `src/cli.rs` | Clap argument and subcommand definitions |
| `src/config.rs` | Configuration struct, TOML load/save |
| `src/error.rs` | Typed error handling |
| `src/cache.rs` | In-memory cache with TTL |
| `src/limiter.rs` | Token-bucket rate limiter by IP |
| `src/proxy.rs` | Axum reverse proxy server |
| `src/upstream.rs` | Built-in upstream test server |
| `src/menu.rs` | Interactive menu and configuration |
| `src/test_runner.rs` | Cache and rate limit test execution |
