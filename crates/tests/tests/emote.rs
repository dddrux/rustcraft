//! Roda de emotes: apontar com o mouse e clicar aplica a pose.
use rc_game::Game;
use rc_platform::Event;

#[test]
fn roda_de_emotes_escolhe_pela_direcao() {
    let mut g = Game::new(&[]);
    g.handle(Event::Resize { w: 640, h: 480 });
    g.player.ground = true;
    g.handle(Event::Key { code: 66, down: true });
    g.handle(Event::MouseMove { dx: 47.0, dy: -37.0 }); // 2ª fatia: rastejar
    g.handle(Event::Button { btn: 0, down: true });
    assert_eq!(g.player.pose, 2);
}
