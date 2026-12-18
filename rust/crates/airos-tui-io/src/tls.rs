//! TLS toward an antenna (AD-13, AD-39): 1.2 and 1.3, with any certificate, as the Python's
//! `_tls_context` with its `CERT_NONE`. An antenna's certificate is its own, so there is nobody to
//! check it with; Ubiquiti's servers are asked with a TLS that does check theirs (E08).

use std::io::{self, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::{Arc, LazyLock};

use rustls::client::Resumption;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, Error, SignatureScheme, StreamOwned,
};

use crate::error::Transport;
use crate::http::{Failure, Source};

/// A connection over TLS. It ends where its bytes end, also with no `close_notify`, which the webs
/// of many devices do not send: whoever reads it tells whether something is missing, as with
/// Python's `suppress_ragged_eofs`.
pub struct Stream<'a>(StreamOwned<ClientConnection, &'a TcpStream>);

impl Read for Stream<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.0.read(buffer) {
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => Ok(0),
            read => read,
        }
    }
}

impl Write for Stream<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }

    /// A signal does not end it: `write_all` tries again by itself, and `flush` does not.
    fn flush(&mut self) -> io::Result<()> {
        loop {
            match self.0.flush() {
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                flushed => return flushed,
            }
        }
    }
}

/// Makes the handshake over `stream`, whose timeouts are set. `name` is the host in ASCII: it goes
/// in the SNI, unless it is an address or rustls takes it for no name (`127.1`, `a-`).
pub fn open<'a>(stream: &'a TcpStream, name: &str) -> Result<Stream<'a>, Failure> {
    let config = CONFIG.as_ref().map_err(|error| failed(error, false))?;
    // (an address goes with no SNI, and nothing else looks at it)
    let name = ServerName::try_from(name.to_owned()).unwrap_or(Ipv4Addr::UNSPECIFIED.into());
    let mut connection =
        ClientConnection::new(Arc::clone(config), name).map_err(|error| failed(&error, false))?;
    let mut wire = stream;
    while connection.is_handshaking() {
        match connection.complete_io(&mut wire) {
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            // (it closed in the middle: an `SSLError` in the Python too)
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => {
                return Err(Failure::other(error.to_string(), Source::Tls));
            }
            Err(error) => {
                return Err(match rustls_error(&error) {
                    Some(error) => failed(error, true),
                    None => Failure::from_io(&error),
                });
            }
        }
    }
    Ok(Stream(StreamOwned::new(connection, stream)))
}

/// rustls's error inside one of a connection, if it is what went wrong.
pub fn rustls_error(error: &io::Error) -> Option<&Error> {
    error.get_ref()?.downcast_ref()
}

/// What rustls's error is, by its type and never by its text: the table of AD-39, which is about
/// the handshake.
pub fn failed(error: &Error, handshake: bool) -> Failure {
    let reason = error.to_string();
    let error = match error {
        Error::AlertReceived(_) | Error::PeerIncompatible(_) if handshake => {
            Transport::UnsupportedTls
        }
        Error::InvalidMessage(_) if handshake => Transport::NotTls,
        _ => return Failure::other(reason, Source::Tls),
    };
    Failure {
        error,
        reason,
        source: Source::Tls,
    }
}

/// Made once, and with no session to resume: a Python context keeps none either.
static CONFIG: LazyLock<Result<Arc<ClientConfig>, Error>> = LazyLock::new(|| {
    // (deprecated for lack of post-quantum algorithms, which no antenna has)
    #[expect(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    let mut config = ClientConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12])?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Anyone))
        .with_no_client_auth();
    config.resumption = Resumption::disabled();
    Ok(Arc::new(config))
});

/// Accepts any certificate and any signature, with none of rustls's own checks, which refuse RSA
/// 1024.
#[derive(Debug)]
struct Anyone;

impl ServerCertVerifier for Anyone {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    /// What the program says that it takes: also the old ones with SHA-1.
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![
            SignatureScheme::ECDSA_NISTP256_SHA256,
            SignatureScheme::ECDSA_NISTP384_SHA384,
            SignatureScheme::ECDSA_NISTP521_SHA512,
            SignatureScheme::ED25519,
            SignatureScheme::ED448,
            SignatureScheme::RSA_PSS_SHA256,
            SignatureScheme::RSA_PSS_SHA384,
            SignatureScheme::RSA_PSS_SHA512,
            SignatureScheme::RSA_PKCS1_SHA256,
            SignatureScheme::RSA_PKCS1_SHA384,
            SignatureScheme::RSA_PKCS1_SHA512,
            SignatureScheme::RSA_PKCS1_SHA1,
            SignatureScheme::ECDSA_SHA1_Legacy,
        ]
    }
}
