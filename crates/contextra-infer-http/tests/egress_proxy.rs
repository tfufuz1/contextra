//! Proxy-Umgebungsvariablen dürfen keine Texte vom Rechner lenken (B-650).
//! Eigene Testdatei, weil Umgebungsvariablen den ganzen Prozess betreffen.
#![cfg(feature = "client")]
#![allow(clippy::unwrap_used)]

use contextra_infer_http::OllamaClient;
use std::time::Duration;
use tokio::net::TcpListener;

#[tokio::test]
async fn proxy_variablen_werden_ignoriert() {
    let proxy = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_url = format!("http://{}", proxy.local_addr().unwrap());
    for name in ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
        std::env::set_var(name, &proxy_url);
    }
    std::env::remove_var("NO_PROXY");
    std::env::remove_var("no_proxy");

    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client = OllamaClient::new(format!("http://{}", server.local_addr().unwrap()));
    let request = tokio::spawn(async move { client.try_embed("m", "GEHEIMTEXT").await });

    let via_proxy = tokio::select! {
        _ = proxy.accept() => true,
        _ = server.accept() => false,
        () = tokio::time::sleep(Duration::from_secs(5)) => true,
    };
    request.abort();
    assert!(!via_proxy, "Anfrage lief über den Proxy");
}
