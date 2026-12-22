# Iago Academy

A standalone, offline strategy game for PicoWare on the Clockwork PicoCalc. Play against the computer or a friend, explore five computer strategies and learn standard Reversi rules. Version 0.1.0. Free MIT software from Honey Badger Universe LLC.

## Install and start

Copy Iago_Academy.py into picoware/apps on the PicoWare SD card, safely eject, insert the card and launch from Library > Applications > Custom. No firmware change or Internet connection is required. Target display: 320 x 320; displays below 240 x 240 are rejected.

## Play a game

Black moves first. The opening contains two black and two white pieces. Yellow dots mark legal moves; the red border marks the selection. Use arrows to move the selection, then Enter to place a disc. A legal move must capture at least one uninterrupted line of opposing discs bounded by one of your discs. All valid directions are captured. When a player has no move, they pass automatically. The game ends when neither player can move; the larger disc count wins.

The initial selection is D3, a legal opening. Press Enter, then the computer replies automatically in solo mode. The top score and turn indicator update. The hint key moves your selection to a recommended legal square without making the move.

## Controls

| Key | Action |
|---|---|
| Arrow keys | Move board selection |
| Enter / Center | Place disc or confirm new game |
| H | Highlight suggested move |
| U | Undo last move (in solo mode, return to your turn when possible) |
| D | Cycle five difficulty strategies |
| M | Switch solo / two-player mode |
| S / L | Save / load the latest saved game |
| N | Ask before starting a new game |
| G | Open help |
| Back / Esc | Return from help; exit from game |
| Q | Exit from game |

## Computer strategies

| Level | Strategy |
|---|---|
| Scout | Deterministic simple legal-move choice |
| Learner | Favors immediate captures |
| Tactician | Values corners and other board positions |
| Strategist | Also reduces opponent mobility |
| Master | Penalizes the opponent's strongest immediate reply |

These are bounded heuristics, not a tournament-grade search engine. In two-player mode both players share the keyboard.

## Save and recovery

S saves the board, turn, mode and difficulty to alternating checksummed files picoware/iago-a.txt and picoware/iago-b.txt. L or a fresh launch reloads the newest valid slot. Save status appears on screen. Undo history is session-only and is not saved. If both existing save files are invalid, the app preserves them and disables saving; back them up and remove them manually before starting a fresh save. If one slot is corrupt, the last valid slot is used. No external file is touched.

## Troubleshooting

- Illegal move: select a yellow dot and press Enter.
- No move available: passing is automatic.
- Save failed: check SD card availability and free space; do not erase a known-good slot.
- Help: Back or Enter returns to the board; Q exits from the board.

## Hardware test checklist

- Launch and play a full solo and a local two-player game.
- Test all difficulty strategies, hint, undo and illegal moves.
- Verify arrow keys, Enter, Back, G, and visible selection.
- Save, exit, relaunch, load, and verify the score and turn.
- Confirm readable board and controls, repeated launch/exit and offline use.
- Verify actual hardware results before Store submission.

## License and support

MIT; the complete license accompanies the application source. Support: james@honeybadgeruniverse.com. This application is an independent port of the HBU Iago concept, not the complete desktop edition.
