# Rusted Calendar — Design Spec

A graphical desktop calendar and task management application built with Tauri + Svelte, syncing with CalDAV servers. Offline-first with event-sourced storage designed for future CRDT migration.

## Phase Scope

**Phase 1 (this spec):** Calendar views (month/week/day), moderate task management (priorities, tags, subtasks, recurrence), CalDAV sync (Nextcloud, Google, generic), persistent notifications with snooze, theming with system detection.

**Phase 2 (future):** Full GTD task management (projects, contexts, inbox/review, kanban board), dedicated full-width Tasks page, CRDT-based sync engine, visual theme editor.

---

## Architecture

### Approach: Thin Backend with Event-Sourced Foundation

Rust (Tauri) handles: CalDAV protocol, SQLite storage, sync engine, system notifications, file I/O, theme/system detection.

Svelte handles: All UI rendering, view state, user interactions.

Communication: Tauri `invoke` commands for CRUD and sync. Tauri events for push notifications, sync status, and conflict alerts.

All domain logic (recurrence expansion, conflict resolution, reminder scheduling) lives in Rust. The frontend only renders and captures input.

### Event-Sourced Storage

All mutations are appended to an event log in SQLite, then projected into materialized tables for fast reads. This is the groundwork for Phase 2's CRDT sync — the log entries become the operations to merge.

- **Event log:** Append-only. Each entry records entity type, entity ID, operation (create/update/delete), JSON payload of changes, origin (local/sync), and sync status.
- **Materialized tables:** Current state of events, tasks, calendars, accounts. Rebuilt from the log if needed.
- **Sync metadata:** ETags per entity, ctags/sync-tokens per calendar.

### Rust Backend Modules

- **Command layer** — Tauri IPC handlers. Thin wrappers that validate input, call domain logic, return results.
- **Domain logic** — Calendar/event/task operations, recurrence expansion, reminder scheduling. Pure functions where possible.
- **Event store** — Append to log, project to materialized state. Transaction-safe via SQLite.
- **CalDAV client** — HTTP client for CalDAV protocol. Abstracted behind a provider trait for server-specific quirks.
- **Sync engine** — Orchestrates inbound/outbound sync per calendar. Handles conflicts and offline queue.
- **Notifier** — Background thread for reminder checking, system notification dispatch via Tauri APIs, D-Bus for system tray.

---

## Data Model

### Account
- `id`, `name`, `server_url`, `auth` (encrypted credentials), `sync_token`, `color`

### Calendar
- `id`, `account_id`, `name`, `color`, `ctag`, `is_local_only`

### Event (VEVENT)
- `id`, `calendar_id`, `uid` (iCal UID), `etag`
- `summary`, `description`, `location`
- `dtstart`, `dtend`, `all_day`
- `rrule` (recurrence rule string), `recurrence_id` (for exceptions)
- `reminders` (list of alarm offsets)
- `raw_ical` (original iCal blob for round-trip fidelity)

### Task (VTODO)
- `id`, `calendar_id`, `uid`, `etag`
- `summary`, `description`
- `priority` (1–9 per RFC 5545), `status` (needs-action / in-process / completed)
- `due`, `completed_at`
- `tags` (categories), `parent_id` (subtasks)
- `rrule` (recurring tasks)
- `raw_ical`

### Reminder
- `id`, `entity_type` (event/task), `entity_id`
- `trigger_at`, `snoozed_until`, `dismissed`

### Event Log
- `sequence_id` (monotonic), `timestamp`
- `entity_type`, `entity_id`
- `operation` (create/update/delete)
- `payload` (JSON diff of changes)
- `origin` (local/sync), `synced` (bool)

---

## Sync Engine

### Strategy
Per-calendar sync using CalDAV `sync-token` (WebDAV sync report) with fallback to `ctag` + `etag` comparison for servers that don't support sync reports.

### Flow

**Outbound:** On local change → write to event log → update materialized state → mark `synced: false`. When online → push pending changes via PUT/DELETE → update `etag` on success.

**Inbound:** On sync trigger → request changes since last `sync-token` → for each changed resource, compare `etag`, fetch updated iCal → apply to local state via event log entry with `origin: sync`.

### Conflict Resolution (Phase 1)
- Both local and remote changed same entity since last sync: **last-write-wins** based on `LAST-MODIFIED` timestamp.
- Losing version preserved in event log.
- User notified of conflict with option to review.
- Phase 2 upgrades to CRDT-aware merge using the event log as operation history.

### Google Calendar Specifics
Google's CalDAV endpoint requires OAuth2 and has quirks (rate limiting, partial sync-token support). The sync engine abstracts server differences behind a provider trait.

### Sync Triggers
- Periodic background poll (configurable, default 5 min)
- Manual "Sync Now" button
- On app launch
- On network reconnect

### Offline Queue
When offline, mutations accumulate in the event log. On reconnect, outbound sync drains the queue in order. Push failures due to conflict (412 Precondition Failed) trigger conflict resolution.

---

## UI Layout

### Main Window Structure

Three-column layout with collapsible sidebars:

**Top bar:** App menu (hamburger), view switcher (Month/Week/Day), date navigation with Today button, notification bell with badge count, settings gear.

**Left sidebar (collapsible):**
- Mini calendar for quick date navigation
- Calendar list with color indicators and visibility toggles
- Account list with sync status indicators
- "Add account" action

**Center:** Main calendar view, changes with view switcher.
- **Month view:** Grid with day cells showing event snippets, color-coded by calendar.
- **Week view:** Time-slot grid with event blocks, drag to create/resize.
- **Day view:** Detailed time-slot view for a single day.

**Right sidebar (collapsible):** Task panel.
- Task list for selected day or all upcoming, with checkboxes.
- Priority indicators (High/Med/Low), due dates, tags.
- Completed tasks shown dimmed with strikethrough.
- "Add task" action, tag filter chips.
- Phase 2 adds "Open full view" link to dedicated Tasks page.

**Status bar:** Connection indicator (online/offline), last sync timestamp, pending changes count.

### Phase 2: Dedicated Tasks Page

Top-level navigation toggle (Calendar / Tasks) switches to a full-width task workspace:
- **Inbox** — unsorted quick capture
- **Next Actions** — filtered by context (@home, @work, @computer)
- **Projects** — grouped task trees with progress indicators
- **Kanban board** — drag-and-drop columns (Backlog → In Progress → Done)
- **Review** — weekly review workflow surfacing stale/overdue items

The right sidebar in calendar view becomes a pinned quick-glance panel.

---

## Notification System

### Three Layers

**1. System notifications (OS-level):**
- Rust background thread checks `reminders` table every 30 seconds.
- Fires native notifications via Tauri notification API.
- Clicking a notification focuses the app and opens the relevant event/task.
- Works when window is minimized (Tauri process in system tray).

**2. In-app notification center:**
- Dropdown panel from the bell icon.
- Lists upcoming reminders, sync conflicts, account errors.
- Badge count for unread items.
- Per-notification actions: Open, Dismiss, Snooze.

**3. Persistent reminders with snooze:**
- Unfired/undismissed reminders persist in the notification center and re-fire.
- Snooze options: 5 min, 15 min, 30 min, 1 hour, custom time, tomorrow.
- `snoozed_until` stored in database — survives app restarts.
- "Don't let me forget" mode: re-fires every N minutes until dismissed, with escalating system notifications.

### System Tray
- App minimizes to tray instead of quitting.
- Tray icon badge for pending notifications.
- Tray menu: New Event, New Task, Sync Now, Quit.

---

## Theme Engine

### System Detection
- Read GTK theme via `gsettings get org.gnome.desktop.interface gtk-theme` and `color-scheme` (prefer-dark/prefer-light).
- Omarchy detected via standard GTK path (Omarchy uses custom GTK themes).
- Subscribe to D-Bus setting changes for live theme switching.

### CSS Variable Layer
All visual properties are CSS custom properties on `:root`. A theme is a JSON file:

```json
{
  "name": "Omarchy Dark",
  "colors": {
    "--bg-primary": "#1a1a2e",
    "--bg-secondary": "#16213e",
    "--accent": "#e94560",
    "--text-primary": "#eee",
    "--border": "#2a2a4a"
  },
  "fonts": {
    "--font-family": "Inter, sans-serif",
    "--font-size-base": "14px"
  },
  "spacing": {
    "--radius": "6px",
    "--density": "comfortable"
  }
}
```

### Built-in Themes (Phase 1)
- System Auto (detected from OS)
- Light
- Dark
- Omarchy (matched to distribution palette)

### Custom Themes
- Stored in `~/.config/rusted-calendar/themes/`
- Users create/edit JSON files, app discovers them automatically.
- Settings UI: theme preview grid + selector.
- Live reload: changing theme applies instantly via reactive CSS variable update.
- Phase 2: visual theme editor in settings.

---

## Technology Stack

| Layer | Technology |
|-------|-----------|
| Window / system | Tauri v2 |
| Frontend framework | Svelte |
| Backend language | Rust (edition 2024) |
| Database | SQLite (via rusqlite or sqlx) |
| CalDAV HTTP | reqwest |
| iCal parsing | ical-rs or custom parser |
| Notifications | Tauri notification plugin + D-Bus |
| System tray | Tauri tray plugin |
| Theme detection | D-Bus / gsettings |
| Auth (Google) | OAuth2 via oauth2 crate |
| Auth (Nextcloud) | HTTP Basic / App Passwords |
