use game_core::race::{Phase, Race, RaceConfig, RaceError};

fn new_race() -> Race {
    Race::new("Cat", RaceConfig::default()).unwrap()
}

fn small_race(capacity: usize) -> Race {
    let config = RaceConfig {
        capacity,
        ..RaceConfig::default()
    };
    Race::new("Cat", config).unwrap()
}

#[test]
fn new_race_starts_in_lobby() {
    assert_eq!(new_race().phase(), Phase::Lobby);
}

#[test]
fn new_race_has_no_players() {
    assert_eq!(new_race().player_count(), 0);
}

#[test]
fn empty_passage_is_rejected() {
    let result = Race::new("", RaceConfig::default());
    assert_eq!(result.err(), Some(RaceError::EmptyPassage));
}

#[test]
fn add_player_works() {
    let mut race = new_race();
    assert_eq!(race.add_player(1), Ok(()));
    assert_eq!(race.player_count(), 1);
}

#[test]
fn duplicate_player_is_rejected() {
    let mut race = new_race();
    race.add_player(1).unwrap();
    assert_eq!(race.add_player(1), Err(RaceError::DuplicatePlayer));
    assert_eq!(race.player_count(), 1);
}

#[test]
fn room_full_is_rejected() {
    let mut race = small_race(2);
    race.add_player(1).unwrap();
    race.add_player(2).unwrap();
    assert_eq!(race.add_player(3), Err(RaceError::RoomFull));
    assert_eq!(race.player_count(), 2);
}

#[test]
fn failed_join_leaves_race_unchanged() {
    let mut race = small_race(2);
    race.add_player(1).unwrap();
    race.add_player(2).unwrap();
    let _ = race.add_player(3);
    assert_eq!(race.add_player(2), Err(RaceError::DuplicatePlayer));
    assert_eq!(race.player_count(), 2);
}

#[test]
fn duplicate_is_reported_before_full() {
    let mut race = small_race(1);
    race.add_player(1).unwrap();
    assert_eq!(race.add_player(1), Err(RaceError::DuplicatePlayer));
}

#[test]
fn set_ready_unknown_player_is_rejected() {
    let mut race = new_race();
    assert_eq!(race.set_ready(100, true), Err(RaceError::UnknownPlayer));
}

#[test]
fn ready_then_unready_works() {
    let mut race = new_race();
    race.add_player(1).unwrap();
    assert_eq!(race.set_ready(1, true), Ok(()));
    assert_eq!(race.set_ready(1, false), Ok(()))
}

#[test]
fn passage_can_contain_unicode() {
    assert!(Race::new("e\u{301}x", RaceConfig::default()).is_ok());
}

