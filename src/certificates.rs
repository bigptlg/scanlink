use rcgen::{CertificateParams, KeyPair, IsCa, BasicConstraints, KeyUsagePurpose, ExtendedKeyUsagePurpose};
use std::{fs, path::Path, net::IpAddr};
pub fn prepare() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut ips: Vec<IpAddr> = if_addrs::get_if_addrs()?.into_iter().map(|i|i.ip()).filter(|i|i.is_ipv4() && !i.is_loopback() && !i.is_unspecified()).collect();
    ips.sort(); ips.dedup();
    // UDP connect selects the OS route without sending any packets.
    let preferred = std::net::UdpSocket::bind("0.0.0.0:0").ok()
        .and_then(|socket| { socket.connect("192.0.2.1:9").ok()?; socket.local_addr().ok().map(|a| a.ip()) });
    ips.sort_by_key(|ip| (Some(*ip) != preferred, !matches!(ip, IpAddr::V4(v) if v.octets()[0]==192 && v.octets()[1]==168)));
    tracing::info!(?preferred, ?ips, "Local IP candidates ordered by route");
    let dir=Path::new("certificates"); fs::create_dir_all(dir)?;
    let ca_path=dir.join("ca.pem"); let key_path=dir.join("ca-key.pem");
    let (ca,key)=match (ca_path.exists(),key_path.exists()) {
        (true,true)=>{let key=KeyPair::from_pem(&fs::read_to_string(&key_path)?)?; let params=CertificateParams::from_ca_cert_pem(&fs::read_to_string(&ca_path)?)?; (params.self_signed(&key)?,key)},
        (false,false)=>{let key=KeyPair::generate()?; let mut p=CertificateParams::default(); p.distinguished_name.push(rcgen::DnType::CommonName,"ScanLink Local CA"); p.is_ca=IsCa::Ca(BasicConstraints::Constrained(0)); p.key_usages=vec![KeyUsagePurpose::KeyCertSign,KeyUsagePurpose::CrlSign]; let ca=p.self_signed(&key)?; fs::write(&key_path,key.serialize_pem())?; fs::write(&ca_path,ca.pem())?; tracing::info!("Local CA created"); (ca,key)},
        _=>return Err("Incomplete CA files; restore the missing file from backup".into())
    };
    let mut names:Vec<String>=ips.iter().map(ToString::to_string).collect();
    names.extend(["localhost".into(),"127.0.0.1".into()]);
    let mut p=CertificateParams::new(names)?; p.distinguished_name.push(rcgen::DnType::CommonName,"ScanLink"); p.extended_key_usages=vec![ExtendedKeyUsagePurpose::ServerAuth];
    p.not_before=time::OffsetDateTime::now_utc()-time::Duration::days(1); p.not_after=time::OffsetDateTime::now_utc()+time::Duration::days(90);
    let leaf_key=KeyPair::generate()?; let leaf=p.signed_by(&leaf_key,&ca,&key)?;
    fs::write(dir.join("cert.pem"),format!("{}{}",leaf.pem(),fs::read_to_string(&ca_path)?))?; fs::write(dir.join("key.pem"),leaf_key.serialize_pem())?;
    tracing::info!(?ips,"TLS certificate issued for local addresses");
    Ok(ips.into_iter().map(|i|i.to_string()).collect())
}
