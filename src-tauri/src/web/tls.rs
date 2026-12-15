use std::fs;
use std::io::BufReader;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rcgen::{
    BasicConstraints, CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa,
    KeyPair, KeyUsagePurpose, SanType,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::ServerConfig;

pub struct LocalTlsBundle {
    pub ca_cert_pem: String,
    pub server_config: Arc<ServerConfig>,
}

fn build_ca_params() -> CertificateParams {
    let mut params = CertificateParams::default();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, "Lumina Local Camera CA");
    dn.push(DnType::OrganizationName, "Lumina Presentation");
    params.distinguished_name = dn;
    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    params
}

fn load_or_create_ca(cert_dir: &Path) -> Result<(String, KeyPair), String> {
    let ca_cert_path = cert_dir.join("lumina-local-ca.crt");
    let ca_key_path = cert_dir.join("lumina-local-ca.key");

    if ca_cert_path.exists() && ca_key_path.exists() {
        if let (Ok(cert_pem), Ok(key_pem)) =
            (fs::read_to_string(&ca_cert_path), fs::read_to_string(&ca_key_path))
        {
            if let Ok(key_pair) = KeyPair::from_pem(&key_pem) {
                return Ok((cert_pem, key_pair));
            }
        }
    }

    let _ = fs::create_dir_all(cert_dir);
    let params = build_ca_params();

    let key_pair = KeyPair::generate().map_err(|e| format!("CA keygen failed: {e}"))?;
    let ca_cert = params
        .self_signed(&key_pair)
        .map_err(|e| format!("CA self-sign failed: {e}"))?;
    let cert_pem = ca_cert.pem();
    let key_pem = key_pair.serialize_pem();

    let _ = fs::write(&ca_cert_path, &cert_pem);
    let _ = fs::write(&ca_key_path, &key_pem);
    Ok((cert_pem, key_pair))
}

fn parse_certs(pem: &str) -> Result<Vec<CertificateDer<'static>>, String> {
    let mut reader = BufReader::new(pem.as_bytes());
    rustls_pemfile::certs(&mut reader)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Invalid cert PEM: {e}"))
}

fn parse_private_key(pem: &str) -> Result<PrivateKeyDer<'static>, String> {
    let mut reader = BufReader::new(pem.as_bytes());
    rustls_pemfile::private_key(&mut reader)
        .map_err(|e| format!("Invalid key PEM: {e}"))?
        .ok_or_else(|| "No private key found in PEM".to_string())
}

pub fn build_local_tls_bundle(
    cert_dir: Option<&PathBuf>,
    lan_ips: &[String],
) -> Result<LocalTlsBundle, String> {
    let _ = rustls::crypto::ring::default_provider().install_default();

    let fallback_dir = std::env::temp_dir().join("lumina-certs");
    let dir = cert_dir.map(PathBuf::as_path).unwrap_or(&fallback_dir);
    let (ca_cert_pem, ca_key) = load_or_create_ca(dir)?;

    let ca_params = build_ca_params();
    let ca_cert = ca_params
        .self_signed(&ca_key)
        .map_err(|e| format!("Failed reconstructing CA: {e}"))?;

    let mut leaf_params = CertificateParams::default();
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, "Lumina Phone Camera");
    leaf_params.distinguished_name = dn;
    leaf_params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyEncipherment,
    ];
    leaf_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];

    let mut sans = vec![
        SanType::DnsName("localhost".try_into().map_err(|e| format!("SAN DNS error: {e}"))?),
        SanType::IpAddress(IpAddr::from([127, 0, 0, 1])),
    ];
    for ip_str in lan_ips {
        if let Ok(ip) = ip_str.parse::<IpAddr>() {
            let san = SanType::IpAddress(ip);
            if !sans.contains(&san) {
                sans.push(san);
            }
        }
    }
    leaf_params.subject_alt_names = sans;

    let leaf_key = KeyPair::generate().map_err(|e| format!("Leaf keygen failed: {e}"))?;
    let leaf_cert = leaf_params
        .signed_by(&leaf_key, &ca_cert, &ca_key)
        .map_err(|e| format!("Leaf cert sign failed: {e}"))?;

    let mut chain = parse_certs(&leaf_cert.pem())?;
    chain.extend(parse_certs(&ca_cert_pem)?);
    let key_der = parse_private_key(&leaf_key.serialize_pem())?;

    let server_config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(chain, key_der)
        .map_err(|e| format!("TLS ServerConfig error: {e}"))?;

    Ok(LocalTlsBundle {
        ca_cert_pem,
        server_config: Arc::new(server_config),
    })
}
