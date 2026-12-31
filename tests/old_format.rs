#![cfg(feature = "bincode")]

use postflop_solver::*;

/// A river solved and saved before `TreeConfig` had a jackpot fee: AA and QQ
/// against KK, 100 in the middle, 200 behind, 5% rake capped at 4.
#[test]
fn reads_a_game_saved_without_a_jackpot_fee() {
    let bytes: &[u8] = include_bytes!("fixtures/river-2023-03-19.bin");
    let (mut game, _): (PostFlopGame, String) =
        load_data_from_std_read(&mut std::io::Cursor::new(bytes), None).unwrap();

    let config = game.tree_config();
    assert_eq!((config.rake_rate, config.rake_cap), (0.05, 4.0));
    assert_eq!((config.jackpot_fee, config.jackpot_min_pot), (0.0, 0));
    assert_eq!(config.merging_threshold, 0.1);

    // The values the build that saved it computed.
    game.cache_normalized_weights();
    let oop = game.expected_values(0);
    let ip = game.expected_values(1);
    assert!((oop[0] - 0.0534).abs() < 1e-3, "{oop:?}");
    assert!((oop[11] - 138.0508).abs() < 1e-3, "{oop:?}");
    assert!((ip[0] - 26.9479).abs() < 1e-3, "{ip:?}");
}
