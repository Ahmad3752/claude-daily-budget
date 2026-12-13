"""Simulate a week of usage to sanity-check the daily budget math.

Mirrors the logic in daily-budget.ps1:
  - the first time the bar is drawn each day, the weekly % is saved as "start of today"
  - today's budget = (100 - start of today) / days left until the weekly reset
  - "then X%/day" = what each remaining day gets if you stop now

Run:  python tests/simulate_week.py
"""

DAY = 86400
RESET = 7 * DAY + 9 * 3600  # weekly reset next Monday 09:00, counted from this Monday 00:00

state = None


def tick(day: int, week: float) -> dict:
    """One status line refresh on `day` (0 = Monday) with the weekly % at `week`."""
    global state
    midnight = day * DAY
    start = week
    if state and abs(state["reset"] - RESET) < 3600:
        if state["date"] == day and week >= state["start"]:
            start = state["start"]
        elif state["date"] == day - 1 and week >= state["last"]:
            start = state["last"]  # usage before the first check still counts today
    days_left = max(1.0, (RESET - midnight) / DAY)
    allow = max(0.0, 100 - start) / days_left
    used = max(0.0, week - start)
    after = max(0.0, 100 - week) / max(1.0, days_left - 1)
    state = {"date": day, "reset": RESET, "start": start, "last": week}
    ratio = used / allow if allow else 1.0
    print(
        f"day {day}  week {week:5.1f}%  today {used:4.1f}/{allow:4.1f}%  "
        f"ratio {ratio:4.2f}  then {after:4.1f}%/day"
    )
    return {"allow": allow, "used": used, "ratio": ratio, "after": after}


if __name__ == "__main__":
    tick(0, 0)
    heavy = tick(0, 50)   # Monday: half the week gone
    assert heavy["ratio"] > 1, "using 50% on day one should be over budget"
    tue = tick(1, 50)     # Tuesday morning: budget has shrunk
    assert tue["allow"] < 100 / 7, "a heavy day should shrink later budgets"
    tick(1, 57)
    tick(2, 57)
    tick(2, 60)           # light Wednesday
    tick(3, 60)
    thu = tick(4, 60)     # nothing used Thursday -> Friday's budget grows
    assert thu["allow"] > tue["allow"], "an unused day should grow later budgets"
    tick(4, 70)
    tick(6, 80)
    tick(7, 90)           # reset day: everything left is for today
    print("ok")
