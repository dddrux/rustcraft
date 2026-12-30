use rc_game::{menu, net::UI, Game};
#[test]
fn convidado_recebe_blocos() {
    let (mut h, mut c) = (Game::new(&[]), Game::new(&[]));
    h.seed = 99;   // o convidado tem de receber a semente
    h.menu_click(menu::LAN);
    c.menu_click(menu::MULTI);
    for _ in 0..50 { std::thread::sleep(std::time::Duration::from_millis(10)); h.net_tick(); c.net_tick() }
    assert!(!UI.lock().unwrap().found.is_empty(), "descoberta");
    let root = std::env::temp_dir().join(format!("rc_convidado_{}", std::process::id()));
    c.root = Some(root.clone());
    c.menu_click(menu::WORLD);
    c.menu_click(menu::JOIN);
    let p = rc_core::BlockPos::new(3, 90, 3);
    h.world.set(p, 1);
    for _ in 0..50 { std::thread::sleep(std::time::Duration::from_millis(10)); h.net_tick(); c.net_tick() }
    assert_eq!((c.seed, c.world.get(p)), (99, 1));
    // clima e desastres chegam ao convidado
    h.weather.natural = false;
    assert!(h.weather_command("weather", "rain"));
    for _ in 0..12 { std::thread::sleep(std::time::Duration::from_millis(10)); h.tick(); c.tick(); h.net_tick(); c.net_tick() }
    assert_eq!(c.weather.sky, rc_game::weather::Sky::Rain);
    h.weather_command("weather", "clear");
    // drops: o convidado pede, o anfitrião cria e entrega
    let run = |h: &mut Game, c: &mut Game, n: u32| for _ in 0..n { std::thread::sleep(std::time::Duration::from_millis(10)); h.tick(); c.tick(); h.net_tick(); c.net_tick() };
    h.player.pos = [100.0, 200.0, 100.0];
    c.spawn_drop(4, [3.5, 92.0, 3.5]);   // baixo: de 120 o convidado morria da queda e largava o item
    run(&mut h, &mut c, 5);
    assert_eq!((h.drops.len(), c.drops.len()), (1, 1), "drop nos dois");
    for _ in 0..40 {
        c.player.pos = h.drops.first().map_or(c.player.pos, |d| d.pos); c.player.prev = c.player.pos;
        run(&mut h, &mut c, 1);
    }
    assert!(h.drops.is_empty() && c.drops.is_empty(), "coletado");
    assert!(c.player.hotbar.slots.contains(&4), "convidado recebeu");
    // sai e entra de novo: o inventário volta
    c.save();
    drop(c);
    let mut d = Game::new(&[]);
    d.root = Some(root.clone());
    d.menu_click(menu::WORLD);
    d.menu_click(menu::JOIN);
    for _ in 0..50 { std::thread::sleep(std::time::Duration::from_millis(10)); h.net_tick(); d.net_tick() }
    assert!(d.player.hotbar.slots.contains(&4), "inventário do convidado voltou");
    let _ = std::fs::remove_dir_all(root);
}
