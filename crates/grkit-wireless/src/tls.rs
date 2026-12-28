//! The encrypted connection to a device. Its certificate is self-signed.

use anyhow::Result;
use rustls::{
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{ring as provider, CryptoProvider},
    pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime},
    ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme, StreamOwned,
};
use std::{
    net::{SocketAddr, TcpStream},
    sync::Arc,
    time::Duration,
};

pub type Stream = StreamOwned<ClientConnection, TcpStream>;

/// The certificate of the camera and its key.
pub struct Identity {
    pub certificate: Vec<u8>,
    pub key: Vec<u8>,
}

/// Who the device has to be.
pub enum Peer<'a> {
    /// The one whose certificate has the fingerprint. It gets the certificate
    /// of the camera.
    Pinned(&'a str, &'a Identity),
    /// Any device: AirDrop has nothing that proves who the device is to a
    /// camera without an Apple account.
    Any,
}

pub fn fingerprint(certificate: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, certificate)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect()
}

/// Takes the certificate with the fingerprint, or any without one.
#[derive(Debug)]
struct Verifier {
    fingerprint: Option<String>,
    provider: Arc<CryptoProvider>,
}
impl ServerCertVerifier for Verifier {
    fn verify_server_cert(
        &self,
        certificate: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let is = |wanted: &String| fingerprint(certificate).eq_ignore_ascii_case(wanted);
        if self.fingerprint.as_ref().is_none_or(is) {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General("another device".into()))
        }
    }
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message,
            certificate,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            certificate,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// Connect to `address`. Each step can take `limit`.
pub fn open(address: SocketAddr, peer: Peer, limit: Duration) -> Result<Stream> {
    #[allow(deprecated)] // A key exchange against quantum computers needs another library.
    let mut provider = provider::default_provider();
    // The camera has no AES instructions: ChaCha20 is three times faster.
    provider
        .cipher_suites
        .sort_by_key(|suite| !format!("{:?}", suite.suite()).contains("CHACHA20"));
    let provider = Arc::new(provider);
    let versions: &[_] = match peer {
        Peer::Pinned(..) => &[&rustls::version::TLS13],
        Peer::Any => &[&rustls::version::TLS13, &rustls::version::TLS12],
    };
    let config = ClientConfig::builder_with_provider(Arc::clone(&provider))
        .with_protocol_versions(versions)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Verifier {
            fingerprint: match peer {
                Peer::Pinned(fingerprint, _) => Some(fingerprint.into()),
                Peer::Any => None,
            },
            provider,
        }));
    let config = match peer {
        Peer::Pinned(_, identity) => config.with_client_auth_cert(
            vec![CertificateDer::from(identity.certificate.clone())],
            PrivateKeyDer::Pkcs8(identity.key.clone().into()),
        )?,
        Peer::Any => config.with_no_client_auth(),
    };
    let mut socket = TcpStream::connect_timeout(&address, limit)?;
    socket.set_nodelay(true)?;
    socket.set_read_timeout(Some(limit))?;
    socket.set_write_timeout(Some(limit))?;
    let name = match peer {
        Peer::Pinned(..) => ServerName::IpAddress(address.ip().into()),
        Peer::Any => ServerName::try_from("airdrop.local")?,
    };
    let mut tls = ClientConnection::new(Arc::new(config), name)?;
    while tls.is_handshaking() {
        tls.complete_io(&mut socket)?;
    }
    Ok(StreamOwned::new(tls, socket))
}
/// The bytes of `stream` that the device did not confirm yet.
#[cfg(target_os = "linux")]
pub fn unsent(stream: &std::net::TcpStream) -> u64 {
    use std::os::fd::AsRawFd;
    let mut count: libc::c_int = 0;
    // SAFETY: the descriptor is open, and TIOCOUTQ writes one integer.
    let result = unsafe { libc::ioctl(stream.as_raw_fd(), libc::TIOCOUTQ as _, &mut count) };
    if result == 0 {
        count.max(0) as u64
    } else {
        0
    }
}
#[cfg(not(target_os = "linux"))]
pub fn unsent(_: &std::net::TcpStream) -> u64 {
    0
}
