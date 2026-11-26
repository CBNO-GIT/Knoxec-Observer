//! Delen met klasgenoten op hetzelfde netwerk, zonder cloud en versleuteld.
//!
//! Hoe het werkt (zoals "magic wormhole"):
//! 1. De verzender krijgt een code als `47-382915` en zegt die tegen de ontvanger.
//! 2. De verzender roept op het netwerk alleen "kanaal 47, poort X" om. Geen titel, geen naam, geen inhoud.
//! 3. De ontvanger maakt verbinding en beide doen SPAKE2 met de code als wachtwoord. Wie de code
//!    niet kent, kan niets: een afluisteraar ziet alleen willekeurige bytes en kan de code achteraf
//!    ook niet uitproberen (dat is het voordeel van SPAKE2 boven "sleutel = hash van de code").
//! 4. Uit de gedeelde sleutel komen twee sleutels (één per richting). De ontvanger bewijst eerst dat
//!    hij de code kent; pas dan stuurt de verzender de les, versleuteld met ChaCha20-Poly1305.
//! 5. Na 3 foute pogingen of 10 minuten stopt het delen. Eén geslaagde ontvanger = klaar.
use crate::error::*;
use chacha20poly1305::{aead::Aead, ChaCha20Poly1305, KeyInit};
use sha2::{Digest, Sha256};
use spake2::{Ed25519Group, Identity, Password, Spake2};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const BEACON_PORT: u16 = 47_321;
const MAGIC: &[u8; 6] = b"OBSV1\n";
const IDENTITY: &[u8] = b"observer-share-v1";
const MAX_PAYLOAD: usize = 64 * 1024 * 1024;
const MAX_HANDSHAKE: usize = 1024;
pub const MAX_ATTEMPTS: u32 = 3;
pub const SHARE_TIMEOUT: Duration = Duration::from_secs(10 * 60);
const IO_TIMEOUT: Duration = Duration::from_secs(20);

/// Code zoals de gebruiker hem ziet, bv. "47-382915": kanaal (2 cijfers) + geheim (6 cijfers).
#[derive(Debug, Clone, PartialEq)]
pub struct ShareCode {
    pub channel: u8,
    pub secret: u32,
}

impl ShareCode {
    pub fn random() -> Self {
        let mut b = [0u8; 8];
        rand::fill(&mut b[..]);
        let n = u64::from_le_bytes(b);
        Self { channel: 10 + (n % 90) as u8, secret: ((n >> 8) % 1_000_000) as u32 }
    }
    /// Leest "47-382915", "47 382915" of "47382915".
    pub fn parse(s: &str) -> Option<Self> {
        let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() != 8 || s.chars().any(|c| !(c.is_ascii_digit() || c == '-' || c.is_whitespace())) {
            return None;
        }
        let channel: u8 = digits[..2].parse().ok()?;
        (channel >= 10).then_some(())?;
        Some(Self { channel, secret: digits[2..].parse().ok()? })
    }
    pub fn display(&self) -> String {
        format!("{:02}-{:06}", self.channel, self.secret)
    }
    fn password(&self) -> Password {
        Password::new(self.display().as_bytes())
    }
}

fn subkey(shared: &[u8], label: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"observer-share-v1 ");
    h.update(label.as_bytes());
    h.update(shared);
    h.finalize().into()
}

fn seal(key: &[u8; 32], plain: &[u8]) -> Result<Vec<u8>> {
    let cipher = ChaCha20Poly1305::new_from_slice(key).map_err(|e| Error::Msg(e.to_string()))?;
    let mut nonce = [0u8; 12];
    rand::fill(&mut nonce[..]);
    let ct = cipher.encrypt((&nonce).into(), plain).map_err(|_| Error::Msg("Versleutelen mislukt".into()))?;
    Ok([nonce.to_vec(), ct].concat())
}

fn open(key: &[u8; 32], data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 12 + 16 {
        return None;
    }
    let cipher = ChaCha20Poly1305::new_from_slice(key).ok()?;
    let nonce: [u8; 12] = data[..12].try_into().ok()?;
    cipher.decrypt((&nonce).into(), &data[12..]).ok()
}

fn write_frame(s: &mut TcpStream, data: &[u8]) -> std::io::Result<()> {
    s.write_all(&(data.len() as u32).to_be_bytes())?;
    s.write_all(data)?;
    s.flush()
}

fn read_frame(s: &mut TcpStream, max: usize) -> std::io::Result<Vec<u8>> {
    let mut len = [0u8; 4];
    s.read_exact(&mut len)?;
    let n = u32::from_be_bytes(len) as usize;
    if n > max {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "te groot"));
    }
    let mut buf = vec![0u8; n];
    s.read_exact(&mut buf)?;
    Ok(buf)
}

const CONFIRM: &[u8] = b"observer-ik-ken-de-code";

#[derive(Debug, Clone, PartialEq)]
pub enum ServeEvent {
    /// Iemand probeerde te verbinden met een foute code. `left` = pogingen over.
    WrongCode { left: u32 },
    Sent { to: String },
}

/// Eén verbinding afhandelen. `Ok(true)` = verstuurd, `Ok(false)` = foute code.
fn serve_one(mut s: TcpStream, code: &ShareCode, payload: &[u8]) -> Result<bool> {
    s.set_read_timeout(Some(IO_TIMEOUT))?;
    s.set_write_timeout(Some(IO_TIMEOUT))?;
    let mut magic = [0u8; 6];
    s.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Ok(false);
    }
    let their = read_frame(&mut s, MAX_HANDSHAKE)?;
    let (state, mine) = Spake2::<Ed25519Group>::start_symmetric(&code.password(), &Identity::new(IDENTITY));
    write_frame(&mut s, &mine)?;
    let Ok(shared) = state.finish(&their) else { return Ok(false) };
    let confirm = read_frame(&mut s, MAX_HANDSHAKE)?;
    if open(&subkey(&shared, "r2s"), &confirm).as_deref() != Some(CONFIRM) {
        return Ok(false);
    }
    write_frame(&mut s, &seal(&subkey(&shared, "s2r"), payload)?)?;
    // Wachten op "ontvangen", zodat de verzender zeker weet dat het aankwam.
    let ack = read_frame(&mut s, MAX_HANDSHAKE)?;
    Ok(open(&subkey(&shared, "r2s"), &ack).as_deref() == Some(b"ok"))
}

/// Wacht op een ontvanger met de juiste code en stuurt `payload`. Blokkerend.
/// Stopt na succes, na `MAX_ATTEMPTS` foute pogingen, na `SHARE_TIMEOUT` of als `stop` gezet wordt.
pub fn serve(listener: TcpListener, code: &ShareCode, payload: &[u8], stop: Arc<AtomicBool>, mut on_event: impl FnMut(ServeEvent)) -> Result<()> {
    if payload.len() > MAX_PAYLOAD {
        return Err(Error::Msg("Dit is te groot om te delen.".into()));
    }
    listener.set_nonblocking(true)?;
    let start = Instant::now();
    let mut left = MAX_ATTEMPTS;
    loop {
        if stop.load(Ordering::SeqCst) {
            return Err(Error::Msg("Delen gestopt.".into()));
        }
        if start.elapsed() > SHARE_TIMEOUT {
            return Err(Error::Msg("Niemand heeft de les opgehaald binnen 10 minuten.".into()));
        }
        match listener.accept() {
            Ok((s, addr)) => {
                s.set_nonblocking(false)?;
                match serve_one(s, code, payload) {
                    Ok(true) => {
                        on_event(ServeEvent::Sent { to: addr.ip().to_string() });
                        return Ok(());
                    }
                    Ok(false) | Err(_) => {
                        left -= 1;
                        on_event(ServeEvent::WrongCode { left });
                        if left == 0 {
                            return Err(Error::Msg("Drie keer een foute code: delen gestopt voor de veiligheid.".into()));
                        }
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(e.into()),
        }
    }
}

/// Haalt de les op bij `addr` met `code`.
pub fn receive(addr: SocketAddr, code: &ShareCode) -> Result<Vec<u8>> {
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .map_err(|_| Error::Msg("Kan de andere computer niet bereiken. Zitten jullie op hetzelfde netwerk?".into()))?;
    s.set_read_timeout(Some(IO_TIMEOUT))?;
    s.set_write_timeout(Some(IO_TIMEOUT))?;
    s.write_all(MAGIC)?;
    let (state, mine) = Spake2::<Ed25519Group>::start_symmetric(&code.password(), &Identity::new(IDENTITY));
    write_frame(&mut s, &mine)?;
    let their = read_frame(&mut s, MAX_HANDSHAKE)?;
    let shared = state.finish(&their).map_err(|_| Error::Msg("Verbinden mislukt.".into()))?;
    write_frame(&mut s, &seal(&subkey(&shared, "r2s"), CONFIRM)?)?;
    let data = read_frame(&mut s, MAX_PAYLOAD + 64).map_err(|_| Error::Msg("Verkeerde code, of het delen is gestopt.".into()))?;
    let plain = open(&subkey(&shared, "s2r"), &data).ok_or_else(|| Error::Msg("De ontvangen gegevens zijn beschadigd of gewijzigd.".into()))?;
    let _ = write_frame(&mut s, &seal(&subkey(&shared, "r2s"), b"ok")?);
    Ok(plain)
}

/// Bericht dat de verzender omroept. Bevat bewust niets over de inhoud.
pub fn beacon_message(channel: u8, port: u16) -> String {
    format!("OBSERVER1 {channel} {port}")
}

pub fn parse_beacon(msg: &str) -> Option<(u8, u16)> {
    let mut it = msg.trim().split(' ');
    (it.next()? == "OBSERVER1").then_some(())?;
    let channel = it.next()?.parse().ok()?;
    let port = it.next()?.parse().ok()?;
    it.next().is_none().then_some((channel, port))
}

/// Roept elke seconde het kanaal en de poort om, tot `stop`.
pub fn run_beacon(channel: u8, port: u16, stop: Arc<AtomicBool>) {
    let Ok(sock) = UdpSocket::bind(("0.0.0.0", 0)) else { return };
    let _ = sock.set_broadcast(true);
    let msg = beacon_message(channel, port);
    while !stop.load(Ordering::SeqCst) {
        let _ = sock.send_to(msg.as_bytes(), ("255.255.255.255", BEACON_PORT));
        std::thread::sleep(Duration::from_millis(800));
    }
}

/// Zoekt de verzender met dit kanaal. Geeft het adres om mee te verbinden.
pub fn find(channel: u8, timeout: Duration) -> Result<SocketAddr> {
    let sock = UdpSocket::bind(("0.0.0.0", BEACON_PORT))
        .map_err(|_| Error::Msg("Zoeken op het netwerk lukt niet (poort bezet). Vul het IP-adres van de verzender in.".into()))?;
    sock.set_read_timeout(Some(Duration::from_millis(300)))?;
    let start = Instant::now();
    let mut buf = [0u8; 128];
    while start.elapsed() < timeout {
        if let Ok((n, from)) = sock.recv_from(&mut buf) {
            if let Some((ch, port)) = std::str::from_utf8(&buf[..n]).ok().and_then(parse_beacon) {
                if ch == channel {
                    return Ok(SocketAddr::new(from.ip(), port));
                }
            }
        }
    }
    Err(Error::Msg(
        "Geen verzender gevonden met deze code. Controleer de code, of het netwerk blokkeert toestellen onderling (vaak op school-wifi): gebruik dan een hotspot of vul het IP-adres in.".into(),
    ))
}

/// IP-adressen van deze computer op het lokale netwerk (om te tonen bij de code).
pub fn local_ips() -> Vec<String> {
    // Truc zonder extra bibliotheek: een UDP-"verbinding" stuurt niets, maar kiest wel het juiste adres.
    let mut out = Vec::new();
    for target in ["192.168.0.1:9", "10.0.0.1:9", "172.16.0.1:9"] {
        if let Ok(s) = UdpSocket::bind(("0.0.0.0", 0)) {
            if s.connect(target).is_ok() {
                if let Ok(a) = s.local_addr() {
                    let ip = a.ip().to_string();
                    if !a.ip().is_loopback() && !a.ip().is_unspecified() && !out.contains(&ip) {
                        out.push(ip);
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start_server(code: ShareCode, payload: Vec<u8>) -> (SocketAddr, std::thread::JoinHandle<(Result<()>, Vec<ServeEvent>)>, Arc<AtomicBool>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        let h = std::thread::spawn(move || {
            let mut ev = vec![];
            let r = serve(l, &code, &payload, stop2, |e| ev.push(e));
            (r, ev)
        });
        (addr, h, stop)
    }

    #[test]
    fn codes_parse_and_display() {
        let c = ShareCode::parse("47-382915").unwrap();
        assert_eq!((c.channel, c.secret), (47, 382_915));
        assert_eq!(ShareCode::parse(" 47 382915 ").unwrap(), c);
        assert_eq!(ShareCode { channel: 10, secret: 42 }.display(), "10-000042");
        for bad in ["4-382915", "07-382915", "47-38291", "47-38291x", "abcdefgh"] {
            assert!(ShareCode::parse(bad).is_none(), "{bad}");
        }
        for _ in 0..200 {
            let r = ShareCode::random();
            assert!((10..=99).contains(&r.channel) && r.secret < 1_000_000);
            assert_eq!(ShareCode::parse(&r.display()), Some(r));
        }
    }

    #[test]
    fn right_code_transfers_and_wrong_codes_are_limited() {
        let code = ShareCode { channel: 47, secret: 382_915 };
        let payload = b"{\"title\":\"Netwerken\"}".repeat(1000);
        let (addr, h, _stop) = start_server(code.clone(), payload.clone());

        // Twee foute pogingen: niets ontvangen.
        for s in [111_111, 222_222] {
            assert!(receive(addr, &ShareCode { channel: 47, secret: s }).is_err());
        }
        // Juiste code: alles komt aan.
        assert_eq!(receive(addr, &code).unwrap(), payload);
        let (r, ev) = h.join().unwrap();
        assert!(r.is_ok());
        assert_eq!(ev[..2], [ServeEvent::WrongCode { left: 2 }, ServeEvent::WrongCode { left: 1 }]);
        assert!(matches!(ev[2], ServeEvent::Sent { .. }));
    }

    #[test]
    fn three_wrong_codes_stop_sharing() {
        let code = ShareCode { channel: 12, secret: 1 };
        let (addr, h, _stop) = start_server(code.clone(), b"geheim".to_vec());
        for s in [2, 3, 4] {
            assert!(receive(addr, &ShareCode { channel: 12, secret: s }).is_err());
        }
        let (r, _) = h.join().unwrap();
        assert!(r.is_err());
        assert!(receive(addr, &code).is_err(), "na 3 fouten luistert niemand meer");
    }

    #[test]
    fn garbage_and_stop_are_handled() {
        let code = ShareCode { channel: 33, secret: 5 };
        let (addr, h, stop) = start_server(code.clone(), b"x".to_vec());
        // Iemand stuurt rommel: telt als poging, server blijft heel.
        let mut s = TcpStream::connect(addr).unwrap();
        s.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
        drop(s);
        std::thread::sleep(Duration::from_millis(300));
        stop.store(true, Ordering::SeqCst);
        let (r, ev) = h.join().unwrap();
        assert!(r.is_err());
        assert_eq!(ev, [ServeEvent::WrongCode { left: 2 }]);
    }

    #[test]
    fn tampered_ciphertext_is_rejected() {
        let k = [7u8; 32];
        let mut c = seal(&k, b"les").unwrap();
        assert_eq!(open(&k, &c).as_deref(), Some(&b"les"[..]));
        let last = c.len() - 1;
        c[last] ^= 1;
        assert!(open(&k, &c).is_none());
        assert!(open(&[8u8; 32], &seal(&k, b"les").unwrap()).is_none());
    }

    #[test]
    fn beacon_reveals_nothing_but_channel_and_port() {
        let m = beacon_message(47, 50_000);
        assert_eq!(m, "OBSERVER1 47 50000");
        assert_eq!(parse_beacon(&m), Some((47, 50_000)));
        assert!(parse_beacon("OBSERVER1 47 50000 extra").is_none());
        assert!(parse_beacon("HELLO 1 2").is_none());
    }
}
