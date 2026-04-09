# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Rusted Calendar — a graphical desktop calendar and task management application. Tauri v2 backend (Rust) with Svelte 5 frontend (TypeScript). Offline-first with event-sourced SQLite storage, designed for future CalDAV sync and CRDT migration.

## Build & Run Commands

- **Dev mode:** `npm run tauri dev`
- **Production build:** `npm run tauri build`
- **Rust tests:** `cd src-tauri && cargo test`
- **Rust single test:** `cd src-tauri && cargo test <test_name>`
- **Rust check:** `cd src-tauri && cargo check`
- **Rust lint:** `cd src-tauri && cargo clippy`
- **Rust format:** `cd src-tauri && cargo fmt`
- **Frontend dev server only:** `npm run dev`
- **Frontend build only:** `npm run build`

## Architecture

**Backend (src-tauri/src/):**
- `db/` — SQLite database layer. `init.rs` for schema, `event_store.rs` for the append-only event log, `calendars.rs`/`events.rs`/`tasks.rs` for entity CRUD. All mutations go through the event store first, then project to materialized tables.
- `models/` — Data structures (Calendar, CalendarEvent, Task) with serde Serialize/Deserialize. Input types (Create*/Update*) live alongside their model.
- `commands/` — Tauri IPC command handlers. Thin wrappers that acquire the DB lock from AppState and call into `db/` functions.
- `lib.rs` — App entry point: initializes database, registers Tauri commands.

**Frontend (src/):**
- `lib/types.ts` — TypeScript interfaces mirroring Rust models.
- `lib/components/` — Svelte 5 components. Layout.svelte is the shell (three-column with collapsible sidebars). MonthView for calendar grid, MiniCalendar for sidebar navigation, CalendarList and TaskPanel for CRUD.
- `app.css` — Global CSS with CSS custom properties for theming.

**IPC pattern:** Frontend calls `invoke('command_name', { args })` from `@tauri-apps/api/core`. Backend commands acquire `State<AppState>` (Mutex-wrapped SQLite connection), call db functions, return `Result<T, String>`.

**Event-sourced storage:** Every mutation appends to `event_log` table before updating materialized tables. This log is the foundation for future sync/CRDT.
