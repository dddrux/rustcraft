use rc_platform::Event;

#[test]
fn phone_camera() {
    let mut g = rc_game::Game::new(&[]);
    let mut gfx = rc_gfx::create(640, 360, None);
    g.handle(Event::Resize { w: 640, h: 360 });
    let key = |g: &mut rc_game::Game, c| { g.handle(Event::Key { code: c, down: true }); g.handle(Event::Key { code: c, down: false }); };
    for _ in 0..40 { g.tick(); g.frame(gfx.as_mut()); }
    g.player.pos[1] += 6.0; g.player.prev = g.player.pos; g.player.flying = true; g.player.creative = true;
    key(&mut g, 38);
    assert!(g.phone.on && g.phone.selfie);
    let dir = std::path::Path::new("fotos");
    let _ = std::fs::remove_dir_all(dir);
    // (pose, frontal)
    for (pose, selfie) in [(0, true), (1, true), (2, true), (3, true), (4, true), (5, true), (0, false)] {
        (g.phone.pose, g.phone.selfie) = (pose, selfie);
        for _ in 0..12 { g.tick(); }
        g.frame(gfx.as_mut());
        g.handle(Event::Button { btn: 0, down: true });
        g.frame(gfx.as_mut());
        assert!(!g.phone.shot);
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    assert_eq!(std::fs::read_dir(dir).unwrap().count(), 7);
    key(&mut g, 38);
    for _ in 0..12 { g.tick(); g.frame(gfx.as_mut()); }
    assert!(!g.phone.on);
    let _ = std::fs::remove_dir_all(dir);
}
