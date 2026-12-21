use rc_game::{menu, net::UI, Game};
#[test]
fn convidado_recebe_blocos() {
    let (mut h, mut c) = (Game::new(&[]), Game::new(&[]));
    h.menu_click(menu::HOST);
    c.menu_click(menu::MULTI);
    for _ in 0..50 { std::thread::sleep(std::time::Duration::from_millis(10)); h.net_tick(); c.net_tick() }
    assert!(!UI.lock().unwrap().found.is_empty(), "descoberta");
    c.menu_click(menu::WORLD);
    let p = rc_core::BlockPos::new(3, 90, 3);
    h.world.set(p, 1);
    for _ in 0..50 { std::thread::sleep(std::time::Duration::from_millis(10)); h.net_tick(); c.net_tick() }
    assert_eq!(c.world.get(p), 1);
}
