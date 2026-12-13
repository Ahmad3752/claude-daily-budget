# claude-daily-budget

Daily usage budget for Claude Code. It splits what's left of your weekly limit across the days until it resets, and shows a status bar that turns red when you go over today's share.

```
Today ███████░░░ 6.1/8.3%  ·  Week 56% resets 5d 3h  ·  5h 22%
```

## Why

Claude plans come with a 5-hour limit and a weekly limit. You can check both with `/usage`, but neither tells you how much you can use *today* without running out before the week resets. Some days you use a lot, some days barely anything, and it's hard to tell whether you're on track.

This adds a third limit: a **daily budget** that adjusts as you go.

## How it works

- The first time the bar is drawn each day, it saves your weekly % as **the start of today**.
- **Today's budget** = (100% − start of today) ÷ days left until your weekly reset.
- **Used today** = current weekly % − start of today.

Example: you use 50% of the week on Monday. From Tuesday on, the remaining 50% is shared across the days left, about 8% a day. If you then skip a day, the days after it get more.

The bar is green until you've used 75% of today's budget, then yellow, then red with **OVER**. From 75% on it also shows what each remaining day will get if you stop now, for example `(then 7.8%/day)`.

The numbers are the same ones `/usage` shows. They come from the `rate_limits` data Claude Code passes to [status line scripts](https://code.claude.com/docs/en/statusline), which is available on Pro and Max plans after the first reply in a session.

## Two ways to see it

- **Budget Buddy, a desktop cat** that sits on top of your screen while the Claude desktop app, Claude Code or Claude in VS Code is open. Its energy drops as you use today's budget. See [app/README.md](app/README.md) to download it.
- **A status line** at the bottom of Claude Code in the terminal. Install steps below.

Both use the same numbers and the same "start of today", so they always agree.

## Install the status line (Windows)

```powershell
git clone https://github.com/Ahmad3752/claude-daily-budget.git
cd claude-daily-budget
powershell -ExecutionPolicy Bypass -File install.ps1
```

The installer:
1. copies `daily-budget.ps1` to `%USERPROFILE%\.claude\`
2. backs up your `settings.json` to `settings.json.bak-daily-budget`
3. sets the `statusLine` setting to run the script
4. prints a test bar with sample numbers

Then open Claude Code and send a message.

### Manual install

Copy `daily-budget.ps1` to `C:\Users\<you>\.claude\` and add this to `C:\Users\<you>\.claude\settings.json`:

```json
"statusLine": {
  "type": "command",
  "command": "powershell -NoProfile -ExecutionPolicy Bypass -File \"C:/Users/<you>/.claude/daily-budget.ps1\""
}
```

## Good to know

- The bar only refreshes while Claude Code is running. Usage from the Claude app shows up on the next refresh.
- "Start of today" is saved the first time Claude Code draws the bar that day. If you used only the Claude app earlier that day, that usage counts toward earlier days, but it still reduces what's left for the week.
- State lives in `%USERPROFILE%\.claude\daily-budget-state.json`. Delete it to reset today's starting point.
- To uninstall, remove the `statusLine` block from `settings.json` or restore the backup.

## Checking the math

```bash
python tests/simulate_week.py
```

This runs a simulated week through the same logic and checks that a heavy day shrinks later budgets and an unused day grows them.

## License

MIT
