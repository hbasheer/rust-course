use std::error::Error;
use std::net::SocketAddr;
use std::sync::Arc;

use quinn::{ClientConfig, Endpoint, ServerConfig};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};

type BoxError = Box<dyn Error + Send + Sync>;

fn self_signed() -> Result<(CertificateDer<'static>, PrivatePkcs8KeyDer<'static>), BoxError> {
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()])?; // for local testing only
    Ok((cert.cert.der().clone(), PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der())))
}

#[tokio::main]
async fn main() -> Result<(), BoxError> {
    rustls::crypto::aws_lc_rs::default_provider().install_default().ok(); // pick the crypto backend once

    let (cert, key) = self_signed()?;
    let server_config = ServerConfig::with_single_cert(vec![cert.clone()], key.into())?;
    let server = Endpoint::server(server_config, "127.0.0.1:0".parse::<SocketAddr>()?)?;
    let addr = server.local_addr()?;

    tokio::spawn(async move {
        while let Some(incoming) = server.accept().await {
            tokio::spawn(async move {
                let conn = incoming.await?;
                while let Ok((mut send, mut recv)) = conn.accept_bi().await {
                    // each bidirectional stream is one request and its reply
                    let request = recv.read_to_end(1024).await?;
                    send.write_all(format!("pong: {}", String::from_utf8_lossy(&request)).as_bytes()).await?;
                    send.finish()?;
                }
                Ok::<_, BoxError>(()) // accept_bi fails once the client closes the connection
            });
        }
    });

    let mut roots = rustls::RootCertStore::empty();
    roots.add(cert)?; // trust our self-signed certificate
    let mut client = Endpoint::client("127.0.0.1:0".parse::<SocketAddr>()?)?;
    client.set_default_client_config(ClientConfig::with_root_certificates(Arc::new(roots))?);

    let conn = client.connect(addr, "localhost")?.await?;
    println!("connected over QUIC to {}", conn.remote_address().ip()); // the port is random
    for msg in ["ping 1", "ping 2"] {
        let (mut send, mut recv) = conn.open_bi().await?; // many streams share one connection
        send.write_all(msg.as_bytes()).await?;
        send.finish()?;
        let reply = recv.read_to_end(1024).await?;
        println!("{}", String::from_utf8_lossy(&reply));
    }
    conn.close(0u32.into(), b"done");
    client.wait_idle().await;
    Ok(())
}
