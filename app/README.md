# Budget Buddy (desktop app)

A small pet that sits in the corner of your screen while you're working in Claude. It starts each day full of energy and gets more tired as you use up today's share of your weekly limit. When today's budget is gone it faints, and it wakes up full again after midnight.

Works with the Claude desktop app, Claude Code in the terminal, and Claude in VS Code.

## Install

1. Go to the repo's [Releases](https://github.com/Ahmad3752/claude-daily-budget/releases) page.
2. Download the newest `Budget.Buddy_x.y.z_x64-setup.exe` and run it. Installing a new version over an old one is fine.
   Windows may say the app is from an unknown publisher, because it isn't code-signed: click **More info**, then **Run anyway**.
3. Sign in to Claude Code once (run `claude` in a terminal) if you haven't already. The app reads your usage through that login.

## Using it

- **What you see:** a small pet with one thin bar under it: how much of today's budget is left. The bar turns dark on a light screen and light on a dark one so you can always read it.
- **Where it shows:** only while a Claude window is the one you're using: the Claude desktop app, or a terminal or VS Code while Claude Code is running. You can change this in the tray menu.
- **Move your mouse toward it:** it turns to look at you, and up close it hops and waves.
- **Poke it** (click): it reacts like Talking Tom. Cat: head says "Ow!", belly giggles, tail jumps. Plant: the flower loses petals, the pot wobbles. Candle: the flame flares up. Poke it a lot and it gets cross, then dizzy. Sounds can be turned off in the tray menu.
- **The first poke opens your usage**, like typing `/usage`: today's budget, the 5-hour session and the week, each with when it resets. Switch between cat, plant and candle there. The card closes when you move away or click elsewhere.
- **Drag** it anywhere. It remembers the spot.
- **Hide today** (in the usage card) hides it for the rest of the day. The app keeps running and counting in the background.
- **To bring it back:** click the cat face in the tray (near the clock; it may be under the **^** arrow), or open **Budget Buddy** from the Start menu.
- **Tray menu** (right-click the tray icon): pet, where it shows, sounds, Start with Windows, Refresh now, Quit.

Clicks on the empty space around the pet go straight through to the window behind it.

## It never forgets today's usage

Your usage comes from Claude's own servers, and the app saves where today started. Hiding it, quitting it or restarting your PC doesn't reset anything. If you close it in the morning and open it in the evening, it shows everything you used that day, not 100%.

## How the numbers work

- **Energy** is how much of today's budget is left.
- **Today's budget** = (100% − weekly % used before today) ÷ days left until your weekly reset.
- Today's starting point is shared with the status line (`~/.claude/daily-budget-state.json`), so the cat and the status line always agree.

## Good to know

- To read usage when Claude Code isn't running, the app calls the same usage address that Claude Code's `/usage` uses. Anthropic doesn't document it, so it could change. If it stops working, the app falls back to the numbers the status line last saved.
- The app only reads your Claude Code login file (`~/.claude/.credentials.json`) to make that one usage request. It never changes or refreshes your login. If the login has expired, opening Claude Code once refreshes it.
- "Claude windows only" looks at which app is in front: `claude.exe` (the desktop app), or a terminal or VS Code while a `claude.exe` is running. If the pet doesn't appear with one of your Claude apps, pick "Show while Claude is running" or "Always show" in the tray menu.

## Uninstall

Use **Settings > Apps > Budget Buddy > Uninstall**. If Windows blocks that with "Error launching installer" (Smart App Control blocks unsigned uninstallers), run this in PowerShell instead:

```powershell
irm https://raw.githubusercontent.com/Ahmad3752/claude-daily-budget/main/app/uninstall.ps1 | iex
```

It quits the app and removes its files, its Apps entry, its start-with-Windows entry, its shortcuts and its settings. Your status line is left alone.

You don't need to uninstall before updating: a new installer replaces the old version.

## Build it yourself

You need [Node.js](https://nodejs.org) and [Rust](https://rustup.rs).

```
cd app
npm ci
npm run tauri build
```

The installer ends up in `app/src-tauri/target/release/bundle/nsis/`. GitHub Actions builds it automatically on every push and publishes it as a release.

Run the budget math tests with `cargo test` in `app/src-tauri`.
