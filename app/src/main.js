// Widget logic: draws the pet and the numbers from the status the app sends.
{
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  let lastMood = -1;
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
    const pet = s && s.pet === 'plant' ? plant : cat;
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

  $('x').addEventListener('click', (ev) => {
    ev.stopPropagation();
    T.core.invoke('hide_widget');
  });

  // Drag the whole widget around.
  document.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0 || ev.target.closest('button')) return;
    T.window.getCurrentWindow().startDragging();
  });

  document.addEventListener('dblclick', () => T.core.invoke('refresh_now'));

  T.event.listen('status', (ev) => render(ev.payload));
  T.core.invoke('get_status').then(render);
  // Keep the reset countdown fresh between usage checks.
  setInterval(() => T.core.invoke('get_status').then(render), 30000);
}
