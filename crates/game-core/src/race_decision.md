# Race Design Decisions (`game-core`)

Decisions to lock before building the `Race` state machine. Keep these as comments at the top of `race.rs` so they stay with the code.

## Decisions

| # | Question | Decision |
|---|---|---|
| 1 | Do disconnected players count toward "min players" and "all ready"? | No. Only connected players count |
| 2 | When does a race end? | All connected players finished, or `now_ms >= start + max_duration` |
| 3 | What time is recorded when the limit hits? | Exactly `start + max_duration`, so results don't depend on when `tick` happened to run |
| 4 | Is the host special in the core? | No. Host permissions belong to the server layer |
| 5 | What elapsed time does a DNF player's WPM use? | Time from race start to race end |
| 6 | Can a player who disconnected mid-race still be ranked? | Yes, as DNF, using whatever they had typed |

## Core rules (carried over from earlier design)

- **Time is a parameter.** The core never reads a clock; every time-dependent method takes `now_ms`.
- **Finishing is decided in `Race`.** After each key, `apply_key` calls `typing.is_complete(&passage)`. The first time it is true, the finish time and arrival number are recorded, and further keys from that player are rejected.
- **Errors leave no trace.** If a call returns `Err`, the race is exactly as it was before the call.
- **Empty passages are rejected** in `new` and `reset`.
- **"Ready" applies to all connected players**, including the host.

## Legal transitions

```
Lobby --start_countdown--> Countdown --begin_race--> Racing --(all done or time up)--> Finished --reset--> Lobby
```

| Action | Allowed in | Otherwise |
|---|---|---|
| `add_player` | Lobby only | `RoomLocked` |
| `set_ready` | Lobby only | `WrongPhase` |
| `start_countdown` | Lobby, with enough connected players all ready | `NotEnoughPlayers` or `NotAllReady` |
| `begin_race(now_ms)` | Countdown | `WrongPhase` |
| `apply_key` | Racing only | `WrongPhase` |
| `reset(new_passage)` | Finished | `WrongPhase` |

## Ranking order

1. Finishers before non-finishers.
2. Finishers: finish time, then WPM, then accuracy, then arrival number (`finish_seq`).
3. Non-finishers (DNF): correct characters on screen, then accuracy, then player ID.

## Build order

| Step | Scope | Methods |
|---|---|---|
| R1 | Construction and lobby | `new`, `phase`, `add_player`, `set_ready` |
| R2 | Starting | `start_countdown`, `begin_race` |
| R3 | Typing during the race | `apply_key` |
| R4 | Ending the race | `tick`, `set_connected`, private `end_race` |
| R5 | Standings | `standings`, `results` |
| R6 | Next race | `reset` |

Finish with one full-flow test: two players, one race, lobby to results, using only public methods.

## `apply_key` order of operations

1. Call `tick(now_ms)` in case time just ran out.
2. Check the phase is Racing, else `WrongPhase`.
3. Find the player, else `UnknownPlayer`.
4. Reject if disconnected or already finished.
5. Call `typing.apply(key, &passage)`, mapping its error to `RaceError::Typing`.
6. If now complete, record `finish_ms` and `finish_seq`.
7. Build and return a `Progress`.
8. After the borrow ends, check whether the race is over.

## Pitfalls

- Access `self.players` and `self.passage` as direct fields inside `apply_key`, not through `&self` helper methods, or the borrow checker will complain.
- Do the wrong-phase check before anything else, so bad calls never change state.
- Test every error path, and assert that state is unchanged afterwards.