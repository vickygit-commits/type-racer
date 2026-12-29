use game_core::race::{Phase, Progress, Race, RaceConfig, RaceError};
use game_core::typing::{Key, TypingError};
fn racing(passage:&str, players: &[u64]) -> Race {
    let mut race = Race::new(passage, RaceConfig::default()).unwrap();
    for &id in players {
        race.add_player(id).unwrap();
        race.set_ready(id, true).unwrap();
    }
    race.start_countdown().unwrap();
    race.begin_race(0).unwrap();
    race
}
fn ch(s: &str) -> Key {
    Key::Char(s.to_string())
}

#[test]
fn keys_are_rejected_in_the_lobby() {
    let mut race = Race::new("cat", RaceConfig::default()).unwrap();
    race.add_player(1).unwrap();
    assert_eq!(race.apply_key(1, ch("c"), 0),
Err(RaceError::WrongPhase(Phase::Lobby)))
}