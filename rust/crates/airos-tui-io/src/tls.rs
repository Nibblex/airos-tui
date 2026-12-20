//! TLS toward an antenna (AD-13, AD-39): 1.2 and 1.3, with any certificate, as the Python's
//! `_tls_context` with its `CERT_NONE`. An antenna's certificate is its own, so there is nobody to
//! check it with; Ubiquiti's servers are asked with a TLS that does check theirs (E08).

use std::io::{self, ErrorKind, Read, Write};
use std::net::Ipv4Addr;
use std::sync::{Arc, LazyLock};

use rustls::client::Resumption;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, Error, SignatureScheme, StreamOwned,
};

use crate::failure::{Failure, Source, rustls_error};
use crate::wire::Wire;

/// A connection over TLS. It ends where its bytes end, also with no `close_notify`, which the webs
/// of many devices do not send: whoever reads it tells whether something is missing, as with
/// Python's `suppress_ragged_eofs`.
pub struct Stream<'a>(StreamOwned<ClientConnection, Wire<'a>>);

impl Read for Stream<'_> {
    /// It has the time of one read for a whole record, as in Python's `ssl`, however that comes.
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let wire = self.0.sock;
        self.0.sock = wire.for_one_step();
        let read = self.0.read(buffer);
        self.0.sock = wire;
        match read {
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

/// Makes the handshake over `wire`, all of it in the time of one read, as Python's `ssl` does.
/// `name` is the host in ASCII: it goes in the SNI, unless it is an address or rustls takes it for no
/// name (`127.1`, `a-`).
pub fn open<'a>(wire: Wire<'a>, name: &str) -> Result<Stream<'a>, Failure> {
    let config = CONFIG
        .as_ref()
        .map_err(|error| Failure::from_tls(error, false))?;
    // (an address goes with no SNI, and nothing else looks at it)
    let name = ServerName::try_from(name.to_owned()).unwrap_or(Ipv4Addr::UNSPECIFIED.into());
    let mut connection = ClientConnection::new(Arc::clone(config), name)
        .map_err(|error| Failure::from_tls(&error, false))?;
    let mut handshake = wire.for_one_step();
    while connection.is_handshaking() {
        match connection.complete_io(&mut handshake) {
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            // (it closed in the middle: an `SSLError` in the Python too)
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => {
                return Err(Failure::other(error.to_string(), Source::Tls));
            }
            Err(error) => {
                return Err(match rustls_error(&error) {
                    Some(error) => Failure::from_tls(error, true),
                    None => Failure::from_io(&error),
                });
            }
        }
    }
    Ok(Stream(StreamOwned::new(connection, wire)))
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
