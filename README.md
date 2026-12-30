# hidra-prox

HTTP reverse proxy con caché y rate limiting, escrito en Rust (axum + tokio + reqwest).

## Binarios

- `hidra-prox` — el proxy. Requiere `--upstream <URL>`.
- `hidra-prox-upstream` — servidor upstream de ejemplo: `GET /hello` responde `"hello from upstream"` en `127.0.0.1:9001`.

## Uso rápido

```bash
# 1. Arranca el upstream de ejemplo
./target/debug/hidra-prox-upstream &

# 2. Arranca el proxy apuntando al upstream
./target/debug/hidra-prox --listen-port 8080 --upstream http://127.0.0.1:9001

# 3. Prueba el flujo: primera respuesta es MISS de caché, la segunda es HIT
curl -i http://127.0.0.1:8080/hello   # x-cache: MISS
curl -i http://127.0.0.1:8080/hello   # x-cache: HIT
```

## Opciones

| Opción | Valor por defecto | Descripción |
|--------|-------------------|-------------|
| `--listen-addr` | `127.0.0.1` | Dirección donde escucha el proxy |
| `-p, --listen-port` | `8080` | Puerto donde escucha el proxy |
| `--upstream` | (requerido) | URL base del servidor upstream |
| `--cache-ttl-secs` | `60` | TTL de las entradas de caché (segundos) |
| `--rate-limit-max` | `100` | Capacidad del cubo de tokens (por IP) |
| `--rate-limit-per-secs` | `60` | Tasa de reposición del cubo (tokens/segundo) |
| `--request-timeout-secs` | `30` | Timeout de peticiones al upstream (segundos) |

## Comportamiento

- Las peticiones se rate-limitan por IP de origen con un cubo de tokens; al excederse se devuelve `429 Too Many Requests`.
- Las respuestas del upstream se cachéan por método + URI mientras no caduque el TTL.
- Las respuestas incluyen el encabezado `x-cache: HIT` o `x-cache: MISS`.

## Construir y probar

```bash
cargo check
cargo test          # unit tests de caché y rate limiter + test de integración end-to-end
cargo build --release
```

Los ejecutables quedan en `target/debug` (o `target/release`).
