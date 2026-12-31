//! Tela dividida: o 2º jogador é OUTRO processo do jogo, que entra pela rede como qualquer convidado.
//! Metade esquerda = jogador 1; direita = jogador 2. Env do filho: `RC_DIVIDIR` (ip:porta), `RC_PAD`, `RC_NICK`.
use crate::{menu, net::Net, Game};
use rc_platform::Platform;
use std::{path::Path, process::{Child, Command}};

#[derive(Default)]
pub struct Split { child: Option<Child>, pub(crate) ask: bool, /// este processo é o do jogador 2
    pub(crate) second: bool }

impl Split {
    pub(crate) fn on(&self) -> bool { self.second || self.child.is_some() }
    pub(crate) fn close(&mut self) -> bool {
        let Some(mut c) = self.child.take() else { return false };
        let _ = c.kill(); let _ = c.wait();
        true
    }
}
/// (controle do jogador 1, do jogador 2): com um só, ele vai para o 2 e o 1 fica no teclado e mouse.
fn pads(second_pad: bool) -> (&'static str, &'static str) {
    if second_pad { ("/dev/input/js0", "/dev/input/js1") } else { ("none", "/dev/input/js0") }
}

impl Game {
    /// Chamado em `start`: no processo do jogador 2, posiciona a janela e entra direto no servidor.
    pub(crate) fn split_boot(&mut self, p: &mut dyn Platform) {
        let Ok(addr) = std::env::var("RC_DIVIDIR") else { return };
        self.split.second = true;
        (self.os_cursor, self.music, self.sounds) = (false, None, None);   // ponteiro do controle; som só na 1ª janela
        self.fs = false; p.fullscreen(false);
        p.split(Some(1), &std::env::var("RC_PAD").unwrap_or_else(|_| "none".into()));
        match addr.parse() {
            Ok(a) => self.join(Net::join(a)),
            Err(_) => eprintln!("RC_DIVIDIR inválido: {addr}"),
        }
    }
    /// Uma vez por quadro: atende o botão e percebe se a 2ª janela foi fechada.
    pub(crate) fn split_tick(&mut self, p: &mut dyn Platform) {
        let gone = self.split.child.as_mut().is_some_and(|c| !matches!(c.try_wait(), Ok(None)));
        if gone { self.split.child = None; p.split(None, "/dev/input/js0") }
        if !std::mem::take(&mut self.split.ask) || self.split.second { return }
        if self.split.close() { p.split(None, "/dev/input/js0"); return }
        if self.net.is_none() { self.menu_click(menu::LAN); }
        let Some(net) = &self.net else { self.print(0xFF5555FF, "Tela dividida: não deu para abrir a LAN.".into()); return };
        let Some(mut addr) = net.addr() else { return };
        if net.is_host() { addr.set_ip(std::net::Ipv4Addr::LOCALHOST.into()) }   // convidado: mesmo anfitrião
        let (one, two) = pads(Path::new("/dev/input/js1").exists());
        let nick = format!("{}2", crate::social::my_nick());
        let child = std::env::current_exe().and_then(|e| Command::new(e).env("RC_DIVIDIR", addr.to_string()).env("RC_PAD", two).env("RC_NICK", nick).spawn());
        match child {
            Ok(c) => {
                self.split.child = Some(c);
                self.fs = false; p.fullscreen(false);
                p.split(Some(0), one);
                self.menu = 0;
            }
            Err(e) => self.print(0xFF5555FF, format!("Tela dividida: {e}")),
        }
    }
}

#[cfg(test)]
mod testes {
    #[test] fn um_controle_vai_para_o_jogador_2() {
        assert_eq!(super::pads(false), ("none", "/dev/input/js0"));
        assert_eq!(super::pads(true), ("/dev/input/js0", "/dev/input/js1"));
    }
}
