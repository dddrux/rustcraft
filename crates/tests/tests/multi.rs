use rc_game::{menu, net::UI, Game};
#[test]
fn convidado_recebe_blocos() {
    let (mut h, mut c) = (Game::new(&[]), Game::new(&[]));
    h.seed = 99;   // o convidado tem de receber a semente
    h.menu_click(menu::LAN);
    c.menu_click(menu::MULTI);
    for _ in 0..50 { std::thread::sleep(std::time::Duration::from_millis(10)); h.net_tick(); c.net_tick() }
    assert!(!UI.lock().unwrap().found.is_empty(), "descoberta");
    c.menu_click(menu::WORLD);
    c.menu_click(menu::JOIN);
    let p = rc_core::BlockPos::new(3, 90, 3);
    h.world.set(p, 1);
    for _ in 0..50 { std::thread::sleep(std::time::Duration::from_millis(10)); h.net_tick(); c.net_tick() }
    assert_eq!((c.seed, c.world.get(p)), (99, 1));
}
