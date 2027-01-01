# Rusty Settings Add-ons - architecture

Status: registry + placeholder page shipped in v4.4. No add-on code is
loaded yet, and the UI says so. This document is the design the first
real add-ons (Rusty Taskbar, Dynamic Island) will be built against.

## Principles

- An add-on never gets raw registry, process, or filesystem access.
  It talks to Rusty Settings through a small, allowlisted API.
- Every permission is declared up front and shown before enabling.
- Disabling an add-on stops it and undoes nothing silently: settings
  it changed stay in History with normal undo.
- Add-ons are signed packages; unsigned or modified packages refuse
  to load. (Same lesson as the updater: never run unverified code.)

## Manifest (`addon.toml` inside the package)

```toml
id = "dynamic-island"
title = "Dynamic Island"
version = "0.1.0"
author = "Anuj-j96"
description = "Music, mic/camera, battery and notifications in a pill."
permissions = ["overlay", "media-session", "notifications", "battery"]
# Catalog setting ids the add-on may read/write (allowlist, may be empty):
settings = ["appearance.dark_mode"]
```

## Host API (planned)

- `settings.get(id)` / `settings.set(id, value)` - catalog ids from
  the manifest allowlist only; writes go through the engine
  (snapshot, verify, history, undo) exactly like a user click.
- `events.subscribe(kind)` - theme change, battery, media session,
  mic/camera in use, notification posted. Read-only.
- `overlay.show(html-free native surface)` - the host renders; the
  add-on supplies state, not arbitrary window code.
- No network by default; `network` is a separate, loud permission.

## Lifecycle

1. Install: verify signature + manifest, show permissions, user confirms.
2. Enable: host starts the add-on in its own process (crash isolation;
   a broken add-on can never take Settings down or hold it hostage).
3. Disable: host stops the process; saved preference stays.
4. Update: same signature rules as the app updater - open the release
   page, never silently run a downloaded binary.

## Planned first add-ons

- **Rusty Taskbar** - taskbar/dock replacement, labels, per-monitor
  bars, battery percent in the tray.
- **Dynamic Island** - top-of-screen pill for music, mic/camera,
  battery, notifications, timers.

Both are listed as "coming soon" in the app today; their enable
toggles only save the preference until they ship.
