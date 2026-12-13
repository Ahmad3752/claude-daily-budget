// Widget logic: draws the pet and the numbers from the status the app sends.
{
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  let lastMood = -1;
  let current = 'cat';
  let last = null;
  let sayTimer = 0;

  const fmtLeft = (secs) => {
    if (secs <= 0) return 'now';
    const d = Math.floor(secs / 86400), h = Math.floor((secs % 86400) / 3600), m = Math.floor((secs % 3600) / 60);
    return d >= 1 ? `${d}d ${h}h` : h >= 1 ? `${h}h ${m}m` : `${m}m`;
  };
  const fmtTime = (unix) => new Date(unix * 1000).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });

  function say(text, ms) {
    const el = $('say');
    el.textContent = text;
    el.classList.add('on');
    clearTimeout(sayTimer);
    sayTimer = setTimeout(() => el.classList.remove('on'), ms);
  }

  function render(s) {
    if (s) last = s;
    current = (s && PETS[s.pet]) ? s.pet : 'cat';
    const pet = PETS[current];
    if (!s || !s.ok) {
      $('pet').innerHTML = pet(0.6);
      $('say').textContent = '';
      $('mood').textContent = 'No usage yet';
      $('pct').textContent = '';
      $('bar').style.width = '0';
      $('today').textContent = '–';
      $('week').textContent = '–';
      $('note').textContent = (s && s.message) || 'Looking for your Claude usage…';
      return;
    }
    const e = s.energy, m = moodOf(e), over = s.used_today > s.allow + 1e-9;
    $('pet').innerHTML = pet(e);
    $('mood').textContent = MOODS[m].name;
    $('say').textContent = MOODS[m].say;
    $('pct').textContent = Math.round(e * 100) + '%';
    const col = e > 0.5 ? mix('#ffc247', '#3dd6b5', (e - 0.5) * 2) : mix('#ff5a5a', '#ffc247', e * 2);
    $('bar').style.width = Math.max(e * 100, 2) + '%';
    $('bar').style.background = col;
    $('today').textContent = `${f1(s.used_today)} / ${f1(s.allow)}%`;
    $('today').className = over ? 'over' : '';
    $('week').textContent = `${Math.round(s.week)}% · resets ${fmtLeft(s.reset_at - Date.now() / 1000)}`;
    let note = '';
    if (s.stale) note = `From Claude Code at ${fmtTime(s.updated)}. ${s.message || ''}`.trim();
    else if (over) note = `Over by ${f1(s.used_today - s.allow)}%. Later days get less.`;
    else if (e < 0.25 && s.days_left > 1) note = `Stop now and later days get ${f1(s.after)}% each.`;
    $('note').textContent = note;
    if (m !== lastMood) {
      if (lastMood !== -1) say(MOODS[m].say, 6000);
      lastMood = m;
    }
  }

  // x: hide for today. The app keeps running and counting in the background.
  $('x').addEventListener('click', (ev) => {
    ev.stopPropagation();
    say('Hiding for today. Click my face in the tray to bring me back.', 3000);
    setTimeout(() => T.core.invoke('hide_widget'), 2600);
  });

  // Click the pet to switch: cat -> plant -> candle -> cat. Drag anywhere to move.
  const NEXT = { cat: 'plant', plant: 'candle', candle: 'cat' };
  let down = null;
  document.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0 || ev.target.closest('button')) return;
    down = { x: ev.screenX, y: ev.screenY, onPet: !!ev.target.closest('#pet svg') };
  });
  document.addEventListener('mousemove', (ev) => {
    if (down && Math.abs(ev.screenX - down.x) + Math.abs(ev.screenY - down.y) > 4) {
      down = null;
      T.window.getCurrentWindow().startDragging();
    }
  });
  document.addEventListener('mouseup', () => {
    if (down && down.onPet) {
      const pet = NEXT[current] || 'cat';
      if (last) render(Object.assign({}, last, { pet }));
      T.core.invoke('set_pet', { pet });
    }
    down = null;
  });

  // Eyes follow the mouse anywhere on screen (the app sends its position).
  const petEl = $('pet');
  T.event.listen('cursor', (ev) => {
    const [cx, cy] = ev.payload;
    const r = petEl.getBoundingClientRect();
    const ex = r.left + r.width / 2, ey = r.top + r.height * 0.45;
    const dx = cx - ex, dy = cy - ey, d = Math.hypot(dx, dy) || 1;
    const k = Math.min(1, d / 90) * 4.6;
    petEl.style.setProperty('--lx', ((dx / d) * k).toFixed(2) + 'px');
    petEl.style.setProperty('--ly', ((dy / d) * k * 0.7).toFixed(2) + 'px');
  });

  T.event.listen('status', (ev) => render(ev.payload));
  T.core.invoke('get_status').then(render);
  // Keep the reset countdown fresh between usage checks.
  setInterval(() => T.core.invoke('get_status').then(render), 30000);
}
