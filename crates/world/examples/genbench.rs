fn main() {
    let t = std::time::Instant::now();
    let mut n = 0u64;
    for x in -12..12 { for z in -12..12 { n += rc_world::World::gen_chunk(1337, rc_core::ChunkPos { x, z }).top() as u64 } }
    println!("576 chunks em {:?} ({n})", t.elapsed());
}
