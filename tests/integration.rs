use std::net::SocketAddr;
use std::time::Duration;

use hidra_prox::{config::Config, error::Error, proxy::run_server};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::sleep;

async fn wait_for_tcp(addr: String) {
    for _ in 0..100 {
        if tokio::net::TcpStream::connect(&addr).await.is_ok() {
            return;
        }
        sleep(Duration::from_millis(50)).await;
    }
    panic!("puerto no abierto en {addr}");
}

async fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("no se pudo obtener puerto libre");
    listener.local_addr().unwrap().port()
}

async fn spawn_upstream(port: u16) {
    let app = axum::Router::new().route(
        "/hello",
        axum::routing::get(|| async { "hello from upstream" }),
    );
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().expect("puerto inválido");
    let listener = TcpListener::bind(addr).await.expect("no se pudo bind al upstream");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    wait_for_http(format!("http://127.0.0.1:{port}/hello")).await;
}

async fn spawn_proxy(port: u16, upstream: &str, rate_max: u64, rate_per: u64) {
    let config = Config {
        listen_addr: "127.0.0.1".to_string(),
        listen_port: port,
        upstream: upstream.to_string(),
        cache_ttl_secs: 60,
        rate_limit_max: rate_max,
        rate_limit_per_secs: rate_per,
        request_timeout_secs: 30,
    };
    tokio::spawn(async move {
        let _ = run_server(config).await;
    });
    // Solo esperamos a que acepte conexiones TCP: no hacemos peticiones HTTP
    // aquí para no precalentar la caché antes del test.
    wait_for_tcp(format!("127.0.0.1:{port}")).await;
}

async fn wait_for_http(url: String) {
    let client = reqwest::Client::new();
    for _ in 0..100 {
        if client.get(&url).send().await.is_ok() {
            return;
        }
        sleep(Duration::from_millis(50)).await;
    }
    panic!("servidor no respondió en {url}");
}

fn cache_header(response: &reqwest::Response) -> String {
    response
        .headers()
        .get("x-cache")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("(ausente)")
        .to_string()
}

#[tokio::test]
async fn proxy_forward_guarda_en_cache_y_limite_tasa() -> Result<(), Error> {
    let upstream_port = free_port().await;
    let proxy_a_port = free_port().await;
    let proxy_b_port = free_port().await;

    let upstream_url = format!("http://127.0.0.1:{upstream_port}");

    // 1. Upstream real (en-proceso, espejo de src/bin/upstream.rs).
    spawn_upstream(upstream_port).await;

    // 2. Proxy A con valores por defecto.
    spawn_proxy(proxy_a_port, &upstream_url, 100, 60).await;
    let client = reqwest::Client::new();
    let url_a = format!("http://127.0.0.1:{proxy_a_port}/hello");

    // Primera petición: MISS de caché, se trae del upstream.
    let r1 = client.get(&url_a).send().await?;
    assert_eq!(r1.status(), 200);
    assert_eq!(cache_header(&r1), "MISS");
    assert_eq!(r1.text().await?, "hello from upstream");

    // Segunda petición igual: HIT de caché, mismo cuerpo.
    let r2 = client.get(&url_a).send().await?;
    assert_eq!(r2.status(), 200);
    assert_eq!(cache_header(&r2), "HIT");
    assert_eq!(r2.text().await?, "hello from upstream");

    // 3. Proxy B con rate limit muy ajustado: 2 peticiones por minuto.
    spawn_proxy(proxy_b_port, &upstream_url, 2, 60).await;
    let url_b = format!("http://127.0.0.1:{proxy_b_port}/hello");
    assert_eq!(client.get(&url_b).send().await?.status(), 200);
    assert_eq!(client.get(&url_b).send().await?.status(), 200);
    let r5 = client.get(&url_b).send().await?;
    assert_eq!(r5.status(), 429);
    let body = r5.text().await?;
    assert!(
        body.contains("rate limit"),
        "cuerpo inesperado en 429: {body}"
    );

    Ok(())
}
