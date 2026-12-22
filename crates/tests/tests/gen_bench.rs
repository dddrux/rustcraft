#[test] #[ignore] fn gen_bench() {
    use rc_world::World; use rc_core::ChunkPos; use std::time::Instant;
    let t = Instant::now(); for x in -8..=8 { for z in -8..=8 { std::hint::black_box(World::gen_chunk(1337, ChunkPos { x, z })); } } let s = t.elapsed();
    let t = Instant::now(); let w = World::terrain(8, 1337); let p = t.elapsed();
    println!("289 chunks: serial {:?} | paralelo {:?} | threads {}", s, p, rc_world::gen::workers()); drop(w);
}
