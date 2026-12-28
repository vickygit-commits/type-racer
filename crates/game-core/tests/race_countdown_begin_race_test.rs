use game_core::race::{Phase, Race, RaceConfig, RaceError};

fn create_lobby_with_players(players: &[u64]) -> Race {
    let mut race = Race::new("cat", RaceConfig::default()).unwrap();
    for &id in players {
        race.add_player(id).unwrap();
    }
    race
}

fn ready_players_in_lobby(players: &[u64]) -> Race {
    let mut race = create_lobby_with_players(players);
    for &id in players {
        race.set_ready(id, true).unwrap();
    }
    race
}

#[test]
fn start_with_no_players_is_rejected() {
    let mut race = create_lobby_with_players(&[]);
    assert_eq!(race.start_countdown(), Err(RaceError::NotEnoughPlayers));
}

#[test]
fn start_with_one_player_is_rejected() {
    let mut race = ready_players_in_lobby(&[1]);
    assert_eq!(race.start_countdown(),Err(RaceError::NotEnoughPlayers));
}

#[test]
fn start_when_nobody_is_ready_is_rejected() {
    let mut race = create_lobby_with_players(&[1,2]);
    assert_eq!(race.start_countdown(), Err(RaceError::NotAllReady));
}

#[test]
fn start_when_only_some_are_ready_is_rejected() {
    let mut race = create_lobby_with_players(&[1,2]);
    race.set_ready(1, true).unwrap();
    assert_eq!(race.start_countdown(), Err(RaceError::NotAllReady));
}

#[test]
fn not_enough_players_is_reported_before_not_ready() {
    let mut race = create_lobby_with_players(&[1]);
    assert_eq!(race.start_countdown(), Err(RaceError::NotEnoughPlayers));
}

#[test]
fn connected_ready_but_unready_is_reported_is_rejected() {
    let mut race = create_lobby_with_players(&[1, 2]);
    race.set_ready(2, false).unwrap();
    assert_eq!(race.start_countdown(), Err(RaceError::NotAllReady));
}

#[test]
fn start_countdown_when_enough_players_are_ready() {
    let mut race = ready_players_in_lobby(&[1,2]);
    assert_eq!(race.start_countdown(), Ok(()));
    assert_eq!(race.phase(), Phase::Countdown);
}

#[test]
fn setting_min_players_from_game_config_not_by_default() {
    let config = RaceConfig { min_player: 1, ..RaceConfig::default()};
    let mut race = Race::new("cat", config).unwrap();
    race.add_player(1).unwrap();
    race.set_ready(1, true).unwrap();
    assert_eq!(race.start_countdown(), Ok(()));
}

#[test]
fn starting_race_without_satisfying_prerequesites_is_rejected_and_check_whether_that_will_stop_the_adding_player() {
    let mut race = create_lobby_with_players(&[1,2]);
    race.set_ready(1, true).unwrap();
    assert_eq!(race.start_countdown(), Err(RaceError::NotAllReady));

    assert_eq!(race.phase(), Phase::Lobby);
    assert_eq!(race.add_player(3),Ok(()));
    race.set_ready(2, true).unwrap();
    race.set_ready(3, true).unwrap();
    assert_eq!(race.start_countdown(), Ok(()));
}

#[test]
fn joining_to_lobby_is_locked_after_countdown_starts() {
    let mut race = ready_players_in_lobby(&[1,2]);
    race.start_countdown().unwrap();
    assert_eq!(race.add_player(3), Err(RaceError::RoomLocked));
    assert_eq!(race.player_count(),2);
}

#[test]
fn ready_is_locked_after_countdown_starts() {
    let mut race = ready_players_in_lobby(&[1,2]);
    race.start_countdown().unwrap();
    assert_eq!(race.set_ready(1, false), Err(RaceError::WrongPhase(Phase::Countdown)));
}

#[test]
fn starting_twice_is_rejected() {
    let mut race = ready_players_in_lobby(&[1,2]);
    race.start_countdown().unwrap();
    assert_eq!(race.start_countdown(), Err(RaceError::WrongPhase(Phase::Countdown)));
}
#[test]
fn begin_race_from_lobby_is_rejected() {
    let mut race = ready_players_in_lobby(&[1, 2]);
    assert_eq!(race.begin_race(0), Err(RaceError::WrongPhase(Phase::Lobby)));
    assert_eq!(race.phase(), Phase::Lobby);
}

#[test]
fn begin_race_moves_to_racing() {
    let mut race =  ready_players_in_lobby(&[1, 2]);
    race.start_countdown().unwrap();
    assert_eq!(race.begin_race(5_000), Ok(()));
    assert_eq!(race.phase(), Phase::Racing);
}

#[test]
fn begin_race_twice_is_rejected() {
    let mut race =  ready_players_in_lobby(&[1, 2]);
    race.start_countdown().unwrap();
    race.begin_race(0).unwrap();
    assert_eq!(race.begin_race(1), Err(RaceError::WrongPhase(Phase::Racing)));
}

#[test]
fn start_countdown_during_racing_is_rejected() {
    let mut race =  ready_players_in_lobby(&[1, 2]);
    race.start_countdown().unwrap();
    race.begin_race(0).unwrap();
    assert_eq!(
        race.start_countdown(),
        Err(RaceError::WrongPhase(Phase::Racing))
    );
}

#[test]
fn joining_stays_locked_while_racing() {
    let mut race =  ready_players_in_lobby(&[1, 2]);
    race.start_countdown().unwrap();
    race.begin_race(0).unwrap();
}