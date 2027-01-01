//! Navegador não abre TCP/UDP: os mesmos métodos, por cima de um WebSocket (JS) até o `webserve`, que repassa entre os celulares.
use std::io::{self, ErrorKind, Read, Write};
use std::net::{SocketAddr, ToSocketAddrs};
use std::{cell::Cell, time::Duration};

#[link(wasm_import_module = "env")]
extern "C" {
    fn js_net_host();
    fn js_net_join() -> i32;
    fn js_net_accept() -> i32;
    fn js_net_recv(id: i32, p: *mut u8, n: usize) -> i32;
    fn js_net_send(id: i32, p: *const u8, n: usize);
    fn js_net_found() -> i32;
    fn js_net_close(id: i32);
}
/// Id do lado convidado (a conexão com o anfitrião) e da porta do anfitrião.
const UP: i32 = 0;
const HOST: i32 = -1;
fn busy() -> io::Error { ErrorKind::WouldBlock.into() }
fn local() -> SocketAddr { SocketAddr::from(([127, 0, 0, 1], 25565)) }

pub struct TcpStream(i32);
impl TcpStream {
    pub fn connect_timeout(_: &SocketAddr, _: Duration) -> io::Result<Self> {
        if unsafe { js_net_join() } != 0 { Ok(Self(UP)) } else { Err(ErrorKind::ConnectionRefused.into()) }
    }
    pub fn set_nonblocking(&self, _: bool) -> io::Result<()> { Ok(()) }
    pub fn set_nodelay(&self, _: bool) -> io::Result<()> { Ok(()) }
    pub fn peer_addr(&self) -> io::Result<SocketAddr> { Ok(local()) }
}
impl Read for TcpStream {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        match unsafe { js_net_recv(self.0, b.as_mut_ptr(), b.len()) } { 0 => Err(busy()), n if n > 0 => Ok(n as usize), _ => Ok(0) }
    }
}
impl Write for TcpStream {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> { unsafe { js_net_send(self.0, b.as_ptr(), b.len()) } Ok(b.len()) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}
impl Drop for TcpStream { fn drop(&mut self) { unsafe { js_net_close(self.0) } } }

pub struct TcpListener;
impl TcpListener {
    pub fn bind(_: (&str, u16)) -> io::Result<Self> {
        if unsafe { js_net_found() } != 0 { return Err(io::Error::new(ErrorKind::AddrInUse, "já há um mundo aberto na rede")) }
        unsafe { js_net_host() } Ok(Self)
    }
    pub fn set_nonblocking(&self, _: bool) -> io::Result<()> { Ok(()) }
    pub fn accept(&self) -> io::Result<(TcpStream, SocketAddr)> {
        match unsafe { js_net_accept() } { id if id > 0 => Ok((TcpStream(id), local())), _ => Err(busy()) }
    }
}
impl Drop for TcpListener { fn drop(&mut self) { unsafe { js_net_close(HOST) } } }

/// Só a descoberta: o `Finder` (porta 0) "pergunta" e recebe uma resposta se o servidor tiver um anfitrião.
pub struct UdpSocket { finder: bool, asked: Cell<bool> }
impl UdpSocket {
    pub fn bind<A: ToSocketAddrs>(a: A) -> io::Result<Self> {
        let finder = a.to_socket_addrs().ok().and_then(|mut i| i.next()).is_some_and(|a| a.port() == 0);
        Ok(Self { finder, asked: Cell::new(false) })
    }
    pub fn set_broadcast(&self, _: bool) -> io::Result<()> { Ok(()) }
    pub fn set_nonblocking(&self, _: bool) -> io::Result<()> { Ok(()) }
    pub fn send_to<A>(&self, _: &[u8], _: A) -> io::Result<usize> { self.asked.set(true); Ok(0) }
    pub fn recv_from(&self, b: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        const R: &[u8] = b"RC!Mundo na rede";
        if !self.finder || !self.asked.get() || unsafe { js_net_found() } == 0 { return Err(busy()) }
        self.asked.set(false);
        let n = R.len().min(b.len()); b[..n].copy_from_slice(&R[..n]);
        Ok((n, local()))
    }
}
