# Budget Buddy (desktop app)

A small cat that sits on top of your screen while Claude is open. It starts each day full of energy and gets more tired as you use up today's share of your weekly limit. When today's budget is gone it faints, and it wakes up full again after midnight.

Works with the Claude desktop app, Claude Code in the terminal, and Claude in VS Code.

## Install

1. Go to the repo's [Releases](https://github.com/Ahmad3752/claude-daily-budget/releases) page.
2. Download `Budget.Buddy_x.y.z_x64-setup.exe` and run it.
   Windows may say the app is from an unknown publisher, because it isn't code-signed: click **More info**, then **Run anyway**.
3. Sign in to Claude Code once (run `claude` in a terminal) if you haven't already. The app reads your usage through that login.

The cat appears in the bottom-right corner whenever a Claude app is running. Drag it anywhere and it remembers the spot.

## Using it

- **Hover** to see what the cat is saying, and the **×** to hide it until Claude opens again.
- **Double-click** to refresh the numbers right away. Otherwise they update every minute.
- **Tray icon** (the cat face near the clock):
  - left-click to show or hide the cat
  - right-click for settings: Cat or Plant, Only show while Claude is open, Start with Windows, Refresh now, Quit

## How the numbers work

- **Energy** is how much of today's budget is left.
- **Today's budget** = (100% − weekly % used before today) ÷ days left until your weekly reset.
- Today's starting point is shared with the status line (`~/.claude/daily-budget-state.json`), so the cat and the status line always agree.

## Good to know

- To read usage when Claude Code isn't running, the app calls the same usage address that Claude Code's `/usage` uses. Anthropic doesn't document it, so it could change. If it stops working, the app falls back to the numbers the status line last saved.
- The app only reads your Claude Code login file (`~/.claude/.credentials.json`) to make that one usage request. It never changes or refreshes your login. If the login has expired, opening Claude Code once refreshes it.
- "Only show while Claude is open" looks for a running `claude.exe`. If the cat doesn't appear with one of your Claude apps, turn that setting off in the tray menu so the cat always shows.

## Build it yourself

You need [Node.js](https://nodejs.org) and [Rust](https://rustup.rs).

```
cd app
npm ci
npm run tauri build
```

The installer ends up in `app/src-tauri/target/release/bundle/nsis/`. GitHub Actions builds it automatically on every push and publishes it as a release.

Run the budget math tests with `cargo test` in `app/src-tauri`.
