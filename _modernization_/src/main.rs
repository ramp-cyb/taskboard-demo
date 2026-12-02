use axum_server::tls_rustls::RustlsConfig;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{DerSignature, SigningKey};
use p256::pkcs8::{EncodePrivateKey, LineEnding};
use taskboard::{app, config, default_wwwroot, AppState};

/// A P-256 key for rcgen to sign with. Pure Rust: no C compiler is needed to build the server.
struct EcKey {
    key: SigningKey,
    public: Vec<u8>,
}

impl rcgen::RemoteKeyPair for EcKey {
    fn public_key(&self) -> &[u8] {
        &self.public
    }
    fn sign(&self, msg: &[u8]) -> Result<Vec<u8>, rcgen::Error> {
        let signature: DerSignature = self.key.sign(msg);
        Ok(signature.as_bytes().to_vec())
    }
    fn algorithm(&self) -> &'static rcgen::SignatureAlgorithm {
        &rcgen::PKCS_ECDSA_P256_SHA256
    }
}

/// A self-signed certificate for localhost, made at each start (Q-7).
async fn self_signed() -> RustlsConfig {
    let _ = rustls::crypto::CryptoProvider::install_default(rustls_rustcrypto::provider());
    let key = SigningKey::random(&mut rand_core::OsRng);
    let key_pem = key.to_pkcs8_pem(LineEnding::LF).expect("private key").to_string();
    let public = key.verifying_key().to_encoded_point(false).as_bytes().to_vec();
    let key_pair = rcgen::KeyPair::from_remote(Box::new(EcKey { key, public })).expect("key pair");
    let mut params = rcgen::CertificateParams::new(vec!["localhost".to_string()]).expect("certificate parameters");
    // rcgen makes the serial number only with its own crypto backend, so it is made here: positive, 16 bytes.
    let mut serial = [0u8; 16];
    rand_core::RngCore::fill_bytes(&mut rand_core::OsRng, &mut serial);
    serial[0] &= 0x7f;
    params.serial_number = Some(rcgen::SerialNumber::from_slice(&serial));
    let cert = params.self_signed(&key_pair).expect("certificate");
    RustlsConfig::from_pem(cert.pem().into_bytes(), key_pem.into_bytes()).await.expect("TLS configuration")
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let setting = config::urls_setting(&args, std::env::var("ASPNETCORE_URLS").ok());
    let listens = config::parse_urls(&setting).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    });

    let router = app(AppState::new(default_wwwroot()));
    let mut servers = tokio::task::JoinSet::new();
    let mut tls: Option<RustlsConfig> = None;

    for listen in listens {
        let mut bound = false;
        for addr in listen.addrs.iter().copied() {
            let listener = match std::net::TcpListener::bind(addr) {
                Ok(l) => l,
                // localhost also tries ::1; a machine without IPv6 still listens on 127.0.0.1.
                Err(e) if addr.is_ipv6() && bound => {
                    eprintln!("not listening on {addr}: {e}");
                    continue;
                }
                Err(e) => {
                    eprintln!("cannot listen on {addr}: {e}");
                    std::process::exit(1)
                }
            };
            listener.set_nonblocking(true).expect("non-blocking socket");
            let router = router.clone();
            if listen.https {
                if tls.is_none() {
                    tls = Some(self_signed().await);
                }
                let server = axum_server::from_tcp_rustls(listener, tls.clone().expect("set above"));
                servers.spawn(async move { server.serve(router.into_make_service()).await });
            } else {
                let listener = tokio::net::TcpListener::from_std(listener).expect("tokio listener");
                servers.spawn(async move { axum::serve(listener, router).await });
            }
            bound = true;
        }
        println!("Now listening on: {}", listen.url);
    }

    while let Some(result) = servers.join_next().await {
        if let Ok(Err(e)) | Err(e) = result.map_err(std::io::Error::other) {
            eprintln!("server stopped: {e}");
            std::process::exit(1);
        }
    }
}
