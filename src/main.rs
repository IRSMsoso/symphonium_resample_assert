use std::num::NonZeroU32;

fn main() {
    let probed = symphonium::probe_from_file("assets/arcadia.mp3", None).unwrap();

    let sample = symphonium::decode(
        probed,
        &symphonium::DecodeConfig::default(),
        Some(NonZeroU32::new(48000).unwrap()), // 44100 succeeds, probably because file is 441000
        None,
        None,
    )
    .unwrap();
}
