# Game Voice

A lightweight, open-source Windows voice chat overlay for gamers, built with **Rust** (`eframe/egui`, `global-hotkey`, `sysinfo`).

## Features (Prototype)
- **Lightweight & Safe:** Designed for minimal CPU/RAM usage without injecting into game processes (anti-cheat friendly).
- **Auto Game Detection:** Automatically detects running online and offline games.
- **Quick Overlay Toggle:** Press `F8` to show or hide the edge-aligned overlay in borderless/windowed games.
- **Voice Rooms:** Browse, search, filter by category (`PvP`, `Chill & Farm`, `Just Chatting`), and join rooms.

## Roadmap
- Match the approved modern gamer UI design.
- Add rooms server & real-time voice chat (via LiveKit Rust SDK).
- Add accounts, mute, per-user volume, block, and report features.
