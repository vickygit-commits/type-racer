use crate::scoring::graphemes_character;
use crate::typing::Typing;
use std::collections::BTreeMap;

pub type PlayerId = u64;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Lobby,
    Countdown,
    Racing,
    Finished
}

#[derive(Debug, Clone)]
struct Player {
    typing: Typing,
    ready: bool,
    connected: bool,
    finish_ms: Option<u64>,
    finish_seq: Option<u64>
}

#[derive(Debug, Clone)]
pub struct RaceConfig {
    pub capacity: usize,
    pub min_player: usize,
    pub max_duration_ms: u64
}

impl Default for RaceConfig {
    fn default() -> Self {
        Self {
            capacity: 8,
            min_player: 2,
            max_duration_ms: 120000,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Race {
    config: RaceConfig,
    passage: Vec<String>,
    phase: Phase,
    players: BTreeMap<PlayerId, Player>,
    start_ms: Option<u64>,
    ended_ms: Option<u64>,
    next_finish_seq: u64
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RaceError {
    WrongPhase(Phase),
    RoomLocked,
    RoomFull,
    DuplicatePlayer,
    UnknownPlayer,
    EmptyPassage,
    NotEnoughPlayers,
    NotAllReady
}


impl Race {
    pub fn new(passage: &str, config: RaceConfig) -> Result<Race, RaceError> {
        let passage = graphemes_character(passage);
        if passage.is_empty() {
            return Err(RaceError::EmptyPassage)
        }
        Ok(
            Race{
                config,
                passage,
                phase: Phase::Lobby,
                players: BTreeMap::new(),
                start_ms: None,
                ended_ms: None,
                next_finish_seq: 0
            }
        )
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    pub fn add_player(&mut self, id: PlayerId) -> Result<(), RaceError> {
        if self.phase != Phase::Lobby {
            return Err(RaceError::RoomLocked);
        }
        if self.players.contains_key(&id) {
            return Err(RaceError::DuplicatePlayer);
        }
        if self.players.len() >= self.config.capacity {
            return Err(RaceError::RoomFull);
        }
        self.players.insert(
            id,
            Player {
                typing: Typing::new(),
                ready: false,
                connected: true,
                finish_ms: None,
                finish_seq: None,
            },
        );
        Ok(())
    }
    pub fn set_ready(&mut self, id: PlayerId, ready: bool) -> Result<(), RaceError> {
        if self.phase != Phase::Lobby {
            return Err(RaceError::WrongPhase(self.phase));
        }
        let player = self.players.get_mut(&id).ok_or(RaceError::UnknownPlayer)?;
        player.ready = ready;
        Ok(())
    }

    pub fn start_countdown(&mut self) -> Result<(), RaceError> {
        if self.phase != Phase::Lobby {
            return Err(RaceError::WrongPhase(self.phase));
        }
        let mut connected= 0;
        let mut all_ready= true;
        for player in self.players.values() {
            if player.connected {
                connected += 1;
                if !player.ready {
                    all_ready = false;
                }
            }
        }

        if connected < self.config.min_player {
            return Err(RaceError::NotEnoughPlayers);
        }
        if !all_ready {
        return Err(RaceError::NotAllReady);
        }

        self.phase = Phase::Countdown;
        Ok(())
    }

    pub fn begin_race(&mut self, now_ms: u64) -> Result<(), RaceError> {
        if self.phase !=  Phase::Countdown {
            return Err(RaceError::WrongPhase(self.phase))
        }
        self.start_ms = Some(now_ms);
        self.phase = Phase::Racing;
        Ok(())
    }

}