//! Wi-Fi sync between two of my devices, without any server.
//!
//! One device waits, only while its sync screen is open, and shows a code (also as a QR code). The
//! other one connects with that code. The code is made new each time, has 100 random bits, and
//! never goes over the network: both sides make their keys from it, so a device without the code
//! can neither read nor send anything. Everything is encrypted with AES-256-GCM.
//!
//!   caller -> host   "MYSHELF1" + 32 random bytes
//!   host -> caller   32 random bytes
//!   caller -> host   its message, encrypted
//!   host -> caller   its answer, encrypted

use crate::db::{text, Result};
use aes_gcm::aead::{Aead, KeyInit, OsRng, Payload};
use aes_gcm::{aead::rand_core::RngCore, Aes256Gcm, Key, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};

const HELLO: &[u8; 8] = b"MYSHELF1";
const PIECE: usize = 1 << 20;
/// Far more than the notes of 10,000 books, and little enough for a phone.
const LARGEST: usize = 128 << 20;
/// After this many callers with a wrong code the host stops. 100 bits cannot be guessed anyway.
const WRONG_CODES: u32 = 20;
const PATIENCE: Duration = Duration::from_secs(20);

/// Without letters that look like others: no I, L, O and U.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn random<const N: usize>() -> [u8; N] { let mut bytes = [0; N]; OsRng.fill_bytes(&mut bytes); bytes }

/// "ABCDE-FGHJK-MNPQR-STVWX"
fn new_code() -> String {
    let letters: Vec<char> = random::<20>().iter().map(|b| LETTERS[(b & 31) as usize] as char).collect();
    letters.chunks(5).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-")
}

/// Accepts what a person types: small letters, spaces, O for 0, I or L for 1.
fn clean_code(code: &str) -> Result<String> {
    let letters: String = code.chars().filter(|c| c.is_alphanumeric()).map(|c| match c.to_ascii_uppercase() { 'O' => '0', 'I' | 'L' => '1', c => c }).collect();
    if letters.len() == 20 && letters.bytes().all(|b| LETTERS.contains(&b)) { Ok(letters) } else { Err("This code is not complete. It has 20 letters and digits.".into()) }
}

/// One direction of a connection. Every piece has its own number, so none can be left out, repeated or swapped.
struct Lock { cipher: Aes256Gcm, count: u64 }
impl Lock {
    fn number(&mut self) -> Result<[u8; 12]> {
        let mut nonce = [0; 12];
        nonce[4..].copy_from_slice(&self.count.to_be_bytes());
        self.count = self.count.checked_add(1).ok_or("Too much data")?;
        Ok(nonce)
    }
    fn close(&mut self, plain: &[u8], last: bool) -> Result<Vec<u8>> {
        let n = self.number()?;
        self.cipher.encrypt(Nonce::from_slice(&n), Payload { msg: plain, aad: &[last as u8] }).map_err(|_| "The data could not be encrypted".into())
    }
    fn open(&mut self, secret: &[u8], last: bool) -> Result<Vec<u8>> {
        let n = self.number()?;
        self.cipher.decrypt(Nonce::from_slice(&n), Payload { msg: secret, aad: &[last as u8] }).map_err(|_| WRONG.into())
    }
}
const WRONG: &str = "The code is wrong";

/// (caller to host, host to caller)
fn keys(code: &str, caller: &[u8; 32], host: &[u8; 32]) -> Result<(Lock, Lock)> {
    let made = Hkdf::<Sha256>::new(Some(&[&caller[..], &host[..]].concat()), code.as_bytes());
    let key = |name: &str| -> Result<Lock> {
        let mut key = [0u8; 32];
        made.expand(name.as_bytes(), &mut key).map_err(text)?;
        Ok(Lock { cipher: Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key)), count: 0 })
    };
    Ok((key("caller to host")?, key("host to caller")?))
}

fn net(e: std::io::Error) -> String {
    match e.kind() {
        ErrorKind::WouldBlock | ErrorKind::TimedOut => "The other device does not answer".into(),
        ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted | ErrorKind::BrokenPipe => "The connection ended early. Check the code, then try again.".into(),
        ErrorKind::ConnectionRefused => "The other device is not waiting. Open its sync screen first.".into(),
        _ => format!("The connection failed: {e}"),
    }
}

fn send(to: &mut TcpStream, lock: &mut Lock, message: &[u8]) -> Result<()> {
    if message.len() > LARGEST { return Err("There is too much data for one sync".into()) }
    let mut pieces = message.chunks(PIECE).peekable();
    if message.is_empty() { return Err("There is nothing to send".into()) }
    while let Some(piece) = pieces.next() {
        let last = pieces.peek().is_none();
        let secret = lock.close(piece, last)?;
        to.write_all(&[last as u8]).and_then(|_| to.write_all(&(secret.len() as u32).to_be_bytes())).and_then(|_| to.write_all(&secret)).map_err(net)?;
    }
    to.flush().map_err(net)
}

fn receive(from: &mut TcpStream, lock: &mut Lock) -> Result<Vec<u8>> {
    let mut message = Vec::new();
    loop {
        let mut head = [0; 5];
        from.read_exact(&mut head).map_err(net)?;
        let size = u32::from_be_bytes([head[1], head[2], head[3], head[4]]) as usize;
        if head[0] > 1 || size > PIECE + 16 || message.len() + size > LARGEST + 16 { return Err(WRONG.into()) }
        let mut secret = vec![0; size];
        from.read_exact(&mut secret).map_err(net)?;
        message.extend(lock.open(&secret, head[0] == 1)?);
        if head[0] == 1 { return Ok(message) }
    }
}

fn patient(stream: &TcpStream) -> Result<()> {
    stream.set_nonblocking(false).and_then(|_| stream.set_read_timeout(Some(PATIENCE))).and_then(|_| stream.set_write_timeout(Some(PATIENCE))).and_then(|_| stream.set_nodelay(true)).map_err(net)
}

/// Only addresses of a home network. Nothing from the internet gets an answer.
pub fn is_near(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
        IpAddr::V6(ip) => ip.is_loopback() || (ip.segments()[0] & 0xffc0) == 0xfe80 || (ip.segments()[0] & 0xfe00) == 0xfc00,
    }
}

/// The device that waits. It stops when it is dropped.
pub struct Host { pub code: String, pub addresses: Vec<String>, stop: Arc<AtomicBool> }
impl Drop for Host { fn drop(&mut self) { self.stop.store(true, SeqCst) } }

impl Host {
    /// `answer` gets the message of the other device and returns mine. One caller at a time.
    pub fn open(answer: impl Fn(Vec<u8>) -> Result<Vec<u8>> + Send + 'static) -> Result<Host> {
        Host::open_on("0.0.0.0", answer)
    }

    /// Tests use 127.0.0.1: Windows then has no reason to ask me about its firewall.
    pub fn open_on(ip: &str, answer: impl Fn(Vec<u8>) -> Result<Vec<u8>> + Send + 'static) -> Result<Host> {
        let listener = TcpListener::bind((ip, 0)).map_err(net)?;
        listener.set_nonblocking(true).map_err(net)?;
        let port = listener.local_addr().map_err(net)?.port();
        let mut near: Vec<IpAddr> = if_addrs::get_if_addrs().map_err(net)?.into_iter().map(|i| i.ip()).filter(|ip| ip.is_ipv4() && !ip.is_loopback() && is_near(*ip)).collect();
        // Home networks are mostly 192.168.x.x. Addresses of virtual machines come later.
        near.sort_by_key(|ip| (!ip.to_string().starts_with("192.168."), ip.to_string().starts_with("169.254.")));
        near.dedup();
        if ip != "0.0.0.0" { near = vec![ip.parse().map_err(text)?] }
        let (code, stop) = (new_code(), Arc::new(AtomicBool::new(false)));
        let host = Host { code: code.clone(), addresses: near.iter().map(|ip| format!("{ip}:{port}")).collect(), stop: stop.clone() };
        let secret = clean_code(&code)?;
        std::thread::spawn(move || {
            let wrong = AtomicU32::new(0);
            while !stop.load(SeqCst) && wrong.load(SeqCst) < WRONG_CODES {
                match listener.accept() {
                    Ok((stream, from)) if is_near(from.ip()) => if serve(stream, &secret, &answer).is_err_and(|e| e == WRONG) { wrong.fetch_add(1, SeqCst); },
                    Ok(_) => {}
                    Err(_) => std::thread::sleep(Duration::from_millis(60)),
                }
            }
        });
        Ok(host)
    }
}

fn serve(mut stream: TcpStream, code: &str, answer: &impl Fn(Vec<u8>) -> Result<Vec<u8>>) -> Result<()> {
    patient(&stream)?;
    let (mut hello, mut caller) = ([0; 8], [0; 32]);
    stream.read_exact(&mut hello).and_then(|_| stream.read_exact(&mut caller)).map_err(net)?;
    if &hello != HELLO { return Err(WRONG.into()) }
    let mine = random::<32>();
    stream.write_all(&mine).map_err(net)?;
    let (mut from, mut to) = keys(code, &caller, &mine)?;
    let message = receive(&mut stream, &mut from)?;
    // The first letter says if it worked: the other side then shows my error instead of a guess.
    let reply = match answer(message) { Ok(data) => [b"+", &data[..]].concat(), Err(e) => [b"-", e.as_bytes()].concat() };
    send(&mut stream, &mut to, &reply)
}

/// Connects to a waiting device, sends `message` and returns its answer.
pub fn call(addresses: &[String], code: &str, message: &[u8]) -> Result<Vec<u8>> {
    let code = clean_code(code)?;
    let mut problem = "Type the address that the other device shows".to_string();
    for address in addresses.iter().take(8) {
        let Some(to) = address.trim().to_socket_addrs().ok().and_then(|mut a| a.next()).filter(|a: &SocketAddr| is_near(a.ip())) else { problem = format!("\"{address}\" is not an address in this network"); continue };
        let started = Instant::now();
        let mut stream = match TcpStream::connect_timeout(&to, Duration::from_secs(4)) {
            Ok(s) => s,
            Err(e) => { problem = if started.elapsed() > Duration::from_secs(3) { "The other device cannot be reached. Both devices must be in the same Wi-Fi, and a firewall may ask for permission.".into() } else { net(e) }; continue }
        };
        patient(&stream)?;
        let mine = random::<32>();
        let mut host = [0; 32];
        stream.write_all(HELLO).and_then(|_| stream.write_all(&mine)).and_then(|_| stream.read_exact(&mut host)).map_err(net)?;
        let (mut out, mut back) = keys(&code, &mine, &host)?;
        send(&mut stream, &mut out, message)?;
        // The other device may need a while to merge a large library.
        stream.set_read_timeout(Some(Duration::from_secs(180))).map_err(net)?;
        let mut reply = receive(&mut stream, &mut back)?;
        if reply.is_empty() { return Err("The other device sent nothing".into()) }
        let good = reply.remove(0) == b'+';
        return if good { Ok(reply) } else { Err(String::from_utf8_lossy(&reply).into_owned()) };
    }
    Err(problem)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here(host: &Host) -> Vec<String> { host.addresses.clone() }

    #[test]
    fn two_devices_talk_and_large_messages_arrive_whole() {
        let host = Host::open_on("127.0.0.1", |m| { let mut back = m; back.reverse(); Ok(back) }).unwrap();
        let message: Vec<u8> = (0..3_500_000u32).map(|i| (i % 251) as u8).collect();
        let answer = call(&here(&host), &host.code.to_lowercase().replace('-', " "), &message).unwrap();
        assert!(answer.iter().rev().eq(message.iter()), "every byte, in order");
        // A PIECE that fits exactly has no empty piece after it.
        assert_eq!(call(&here(&host), &host.code, &vec![7; PIECE]).unwrap().len(), PIECE);
    }

    #[test]
    fn a_wrong_code_gets_nothing_and_the_host_gives_up_after_many() {
        let host = Host::open_on("127.0.0.1", |_| panic!("a wrong code must never get here")).unwrap();
        for _ in 0..WRONG_CODES { assert!(call(&here(&host), &new_code(), b"hello").is_err()) }
        std::thread::sleep(Duration::from_millis(300));
        assert!(TcpStream::connect_timeout(&here(&host)[0].parse().unwrap(), Duration::from_millis(500)).is_err(), "the door is closed");
    }

    #[test]
    fn nothing_readable_goes_over_the_network() {
        // A listener between the two devices writes down everything.
        let host = Host::open_on("127.0.0.1", |_| Ok(b"the secret answer".to_vec())).unwrap();
        let (tap, target) = (TcpListener::bind("127.0.0.1:0").unwrap(), here(&host)[0].clone());
        let address = tap.local_addr().unwrap().to_string();
        let heard = std::thread::spawn(move || {
            let (mut a, _) = tap.accept().unwrap();
            let mut b = TcpStream::connect(target).unwrap();
            let (mut a2, mut b2) = (a.try_clone().unwrap(), b.try_clone().unwrap());
            let copy = |from: &mut TcpStream, to: &mut TcpStream| { let (mut all, mut buffer) = (Vec::<u8>::new(), [0u8; 4096]); while let Ok(n) = from.read(&mut buffer) { if n == 0 { break } all.extend(&buffer[..n]); if to.write_all(&buffer[..n]).is_err() { break } } let _ = to.shutdown(std::net::Shutdown::Write); all };
            let up = std::thread::spawn(move || copy(&mut a, &mut b));
            let mut all = copy(&mut b2, &mut a2);
            all.extend(up.join().unwrap());
            all
        });
        assert_eq!(call(&[address], &host.code, b"my secret message").unwrap(), b"the secret answer");
        let heard = heard.join().unwrap();
        let has = |words: &[u8]| heard.windows(words.len()).any(|w| w == words);
        assert!(heard.len() > 100 && !has(b"secret") && !has(clean_code(&host.code).unwrap().as_bytes()));
    }

    #[test]
    fn changed_or_repeated_pieces_are_refused() {
        let pair = || keys("CODE", &[1; 32], &[2; 32]).unwrap();
        let ((mut a, _), (mut b, _)) = (pair(), pair());
        let (one, two) = (a.close(b"one", false).unwrap(), a.close(b"two", true).unwrap());
        assert_eq!(b.open(&one, false).unwrap(), b"one");
        assert!(b.open(&one, false).is_err(), "the same piece again");
        assert!(pair().0.open(&two, true).is_err(), "a missing piece");
        assert!(pair().0.open(&one, true).is_err(), "cut off after the first piece");
        let mut bent = one.clone();
        bent[0] ^= 1;
        assert!(pair().0.open(&bent, false).is_err());
    }

    #[test]
    fn the_host_stops_when_the_screen_closes_and_errors_are_told() {
        let host = Host::open_on("127.0.0.1", |_| Err("My library is busy".into())).unwrap();
        assert_eq!(call(&here(&host), &host.code, b"x").unwrap_err(), "My library is busy");
        let address = here(&host);
        drop(host);
        std::thread::sleep(Duration::from_millis(300));
        assert!(call(&address, "00000-00000-00000-00000", b"x").is_err());
    }

    #[test]
    fn only_the_home_network() {
        for near in ["192.168.1.5", "10.0.0.2", "172.16.3.4", "127.0.0.1", "169.254.1.1", "fe80::1", "fd00::1", "::ffff:192.168.0.9"] { assert!(is_near(near.parse().unwrap()), "{near}") }
        for far in ["8.8.8.8", "172.32.0.1", "2001:4860:4860::8888", "::ffff:8.8.8.8"] { assert!(!is_near(far.parse().unwrap()), "{far}") }
        assert!(call(&["8.8.8.8:80".into()], "00000-00000-00000-00000", b"x").unwrap_err().contains("not an address in this network"));
        assert!(call(&["192.168.1.1:80".into()], "123", b"x").unwrap_err().contains("not complete"));
    }
}
