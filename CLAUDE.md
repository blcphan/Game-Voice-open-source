# Game Voice

## About the user
Complete beginner in programming. Reply in Arabic (Gulf dialect), explain simply, one small step at a time.

## Product
Windows voice chat app for gamers, written in Rust. Priority: lightweight, minimal CPU/RAM.
- Detects the running game (online or offline) and shows voice rooms for that game, even between strangers in different worlds.
- Users browse, join, or create rooms. Rooms have categories (PvP, Chill & Farm, Just Chatting; may differ per game).
- Long-term goal for online games: rooms for players in the same match, only where the game offers an official way to know the match, and without enabling cheating between opponents.
- Overlay toggled with F8, for borderless/windowed games. Do NOT inject into game processes (anti-cheat risk).
- Safety is required before strangers can use it: accounts, mute, per-user volume, block, report.

## Approved UI design (English only)
One connected shape from mid-screen up; the rest of the screen stays for the game.
- Left (260px wide, ~520px tall): Voice Rooms, search / room code, category filters with counts, current room (members, speaking ring, "..." menu for volume/block/report, Mic/Sound/Leave), other rooms with Join, Create Room.
- Top bar (48px): game name, region and ping, "Hold V to talk".
- Right (228px wide, ~400px tall): game info, users online on the app, friends with Join, "Press F8 to hide".
- Style: modern gamer. Background #0b0d14, cards #141826, neon edge gradient cyan #22e4ff to purple #b14bff, chamfered corners, Chakra Petch for headings and names.

## Current state
`Cargo.toml` and `src/main.rs` are a first prototype (eframe/egui, global-hotkey, sysinfo). It has NEVER been compiled or run.
- Has: overlay shape, F8 toggle, game detection, sample rooms, search, filters, Join.
- Missing: voice, server, friends, server info, Create Room, design polish.
- Known limits: any javaw.exe is shown as Minecraft; the full-screen window blocks clicks to the game while visible.

## Next steps
1. `cargo run`, fix compile errors, check transparency and F8 on the user's PC.
2. Match the approved design.
3. Rooms server.
4. Voice (suggestion: LiveKit, which has a Rust SDK).
