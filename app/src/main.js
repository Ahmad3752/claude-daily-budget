// Widget logic: draws the pet, reacts to the mouse and to pokes, and shows the usage card.
{
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const buddy = $('buddy'), petEl = $('pet'), card = $('card');

  const PET_NAMES = { cat: 'Cat', plant: 'Plant', candle: 'Candle' };
  const LINES = {
    cat: { ow: 'Ow!', hehe: 'Hehe, that tickles!', hey: 'Hey, my tail!' },
    plant: { ow: 'My petals!', hehe: 'Wobble wobble', hey: 'Watch the leaves!' },
    candle: { hot: 'Hot hot hot!', hehe: 'Careful, I drip!', hey: 'Easy!' },
    any: { mad: 'Stop poking me!', dizzy: 'Whoa… stars…', zzz: '…zzz… too tired…' },
  };
  const ZONE_REACT = { head: 'ow', belly: 'hehe', tail: 'hey', flower: 'ow', leaves: 'hehe', pot: 'hey', flame: 'hot', wax: 'hehe' };

  const st = { s: null, pet: 'cat', e: 1, react: null, hits: [], open: false, sound: true };

  const energyColor = (e) => (e > 0.5 ? mix('#ffc247', '#3dd6b5', (e - 0.5) * 2) : mix('#ff5a5a', '#ffc247', e * 2));
  const usedColor = (u) => (u < 50 ? mix('#8a7dff', '#ffc247', u / 50) : mix('#ffc247', '#ff5a5a', Math.min(1, (u - 50) / 50)));
  const setBar = (el, pct, col) => { el.style.width = Math.max(pct, 3) + '%'; el.style.background = col; };
  const fmtLeft = (secs) => {
    if (secs <= 0) return 'now';
    const d = Math.floor(secs / 86400), h = Math.floor((secs % 86400) / 3600), m = Math.floor((secs % 3600) / 60);
    return d >= 1 ? `${d}d ${h}h` : h >= 1 ? `${h}h ${m}m` : `${m}m`;
  };
  const fmtTime = (unix) => new Date(unix * 1000).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
  const nowSecs = () => Date.now() / 1000;

  function drawPet() {
    ['cat', 'plant', 'candle'].forEach((p) => petEl.classList.toggle(p, p === st.pet));
    petEl.innerHTML = PETS[st.pet](st.e, st.react);
  }

  function render(s) {
    if (s) st.s = s;
    s = st.s || { ok: false };
    st.pet = PETS[s.pet] ? s.pet : 'cat';
    st.sound = s.sound !== false;
    st.e = s.ok ? s.energy : 0.6;
    if (!st.react) drawPet();

    $('chips').innerHTML = Object.keys(PETS)
      .map((p) => `<button data-p="${p}" aria-pressed="${p === st.pet}">${PET_NAMES[p]}</button>`)
      .join('');

    if (!s.ok) {
      setBar($('mbar'), 0, '#777');
      $('mood').textContent = 'No usage yet';
      $('pct').textContent = '';
      ['today', 'sess', 'week'].forEach((id) => ($(id).textContent = '–'));
      ['cbar', 'csbar', 'cwbar'].forEach((id) => setBar($(id), 0, '#555'));
      $('note').textContent = s.message || 'Looking for your Claude usage…';
      return;
    }
    const e = s.energy, m = moodOf(e), over = s.used_today > s.allow + 1e-9;
    setBar($('mbar'), e * 100, energyColor(e));
    setBar($('cbar'), e * 100, energyColor(e));
    $('mood').textContent = MOODS[m];
    $('pct').textContent = Math.round(e * 100) + '%';
    $('today').textContent = `${f1(s.used_today)} / ${f1(s.allow)}%`;
    $('today').className = over ? 'over' : '';
    if (s.five != null) {
      $('sess').textContent = `${Math.round(s.five)}%` + (s.five_reset ? ` · resets ${fmtLeft(s.five_reset - nowSecs())}` : '');
      setBar($('csbar'), s.five, usedColor(s.five));
    } else {
      $('sess').textContent = '–';
      setBar($('csbar'), 0, '#555');
    }
    $('week').textContent = `${Math.round(s.week)}% · resets ${fmtLeft(s.reset_at - nowSecs())}`;
    setBar($('cwbar'), s.week, usedColor(s.week));
    let note = '';
    if (s.stale) note = `From Claude Code at ${fmtTime(s.updated)}. ${s.message || ''}`.trim();
    else if (over) note = `Over by ${f1(s.used_today - s.allow)}%. Later days get less.`;
    else if (e < 0.25 && s.days_left > 1) note = `Stop now and later days get ${f1(s.after)}% each.`;
    $('note').textContent = note;
  }

  // ---- speech bubble and sounds ----
  let sayT = 0;
  function say(txt, ms) {
    const el = $('say');
    el.textContent = txt;
    el.classList.add('on');
    clearTimeout(sayT);
    sayT = setTimeout(() => el.classList.remove('on'), ms);
  }

  let ac = null;
  function tone(f0, f1, dur, type, vol, delay) {
    if (!st.sound) return;
    try {
      ac = ac || new (window.AudioContext || window.webkitAudioContext)();
      const t0 = ac.currentTime + (delay || 0), o = ac.createOscillator(), g = ac.createGain();
      o.type = type || 'triangle';
      o.frequency.setValueAtTime(f0, t0);
      o.frequency.exponentialRampToValueAtTime(f1, t0 + dur);
      g.gain.setValueAtTime(vol || 0.08, t0);
      g.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
      o.connect(g); g.connect(ac.destination);
      o.start(t0); o.stop(t0 + dur + 0.02);
    } catch (_) {}
  }
  const SOUNDS = {
    ow: () => tone(820, 260, 0.22, 'square', 0.05),
    hehe: () => { tone(900, 1000, 0.08); tone(1100, 1250, 0.08, 'triangle', 0.08, 0.11); tone(950, 1050, 0.08, 'triangle', 0.08, 0.22); },
    hey: () => tone(380, 980, 0.18, 'triangle', 0.08),
    hot: () => { tone(1200, 1700, 0.12, 'sawtooth', 0.03); tone(1500, 900, 0.15, 'triangle', 0.05, 0.12); },
    mad: () => tone(190, 150, 0.3, 'sawtooth', 0.04),
    dizzy: () => { for (let i = 0; i < 4; i++) tone(700 - i * 90, 600 - i * 90, 0.12, 'sine', 0.07, i * 0.13); },
    zzz: () => tone(240, 200, 0.35, 'sine', 0.06),
  };

  // ---- pokes ----
  function zoneOf(ev) {
    const r = petEl.getBoundingClientRect();
    const x = 28 + ((ev.clientX - r.left) / r.width) * 170, y = 16 + ((ev.clientY - r.top) / r.height) * 186;
    if (st.pet === 'cat') return x > 138 && y > 96 ? 'tail' : y < 128 ? 'head' : 'belly';
    if (st.pet === 'plant') return y < 140 ? (y < 100 ? 'flower' : 'leaves') : 'pot';
    const top = 182 - (moodOf(st.e) === 4 ? 24 : Math.round(28 + st.e * 84));
    return y < top ? 'flame' : 'wax';
  }

  let reactT = 0;
  function poke(ev) {
    const now = Date.now();
    st.hits = st.hits.filter((t) => now - t < 2600);
    st.hits.push(now);
    const m = moodOf(st.e);
    let r;
    if (m === 4) r = 'zzz';
    else if (st.hits.length >= 7) { r = 'dizzy'; st.hits = []; }
    else if (st.hits.length >= 4) r = 'mad';
    else r = ZONE_REACT[ev ? zoneOf(ev) : 'belly'];
    if (m === 3 && !['zzz', 'dizzy', 'mad'].includes(r)) r = 'hehe';
    st.react = r;
    petEl.classList.remove('r-ow', 'r-hehe', 'r-hey', 'r-mad', 'r-dizzy', 'r-hot', 'r-zzz');
    void petEl.offsetWidth;
    petEl.classList.add('reacting', 'r-' + r);
    drawPet();
    say(LINES[st.pet][r] || LINES.any[r] || 'Hey!', 1400);
    (SOUNDS[r] || SOUNDS.hey)();
    clearTimeout(reactT);
    reactT = setTimeout(() => {
      st.react = null;
      petEl.classList.remove('reacting', 'r-' + r);
      drawPet();
    }, r === 'dizzy' ? 1650 : 800);
    if (!st.open) openCard(true);
  }

  function flash(cls, ms) {
    petEl.classList.remove(cls);
    void petEl.offsetWidth;
    petEl.classList.add(cls);
    setTimeout(() => petEl.classList.remove(cls), ms);
  }

  let farSince = 0;
  function openCard(v) {
    if (v && !st.open) T.core.invoke('refresh_now');
    st.open = v;
    card.classList.toggle('open', v);
    farSince = 0;
  }

  // ---- mouse: poke vs drag ----
  let down = null;
  document.addEventListener('mousedown', (ev) => {
    if (ev.button !== 0 || ev.target.closest('button') || ev.target.closest('.card')) return;
    down = { x: ev.screenX, y: ev.screenY, onPet: !!ev.target.closest('#pet svg') };
  });
  document.addEventListener('mousemove', (ev) => {
    if (down && Math.abs(ev.screenX - down.x) + Math.abs(ev.screenY - down.y) > 4) {
      down = null;
      openCard(false);
      T.window.getCurrentWindow().startDragging();
    }
  });
  document.addEventListener('mouseup', (ev) => {
    if (down && down.onPet) poke(ev);
    down = null;
  });
  document.addEventListener('keydown', (ev) => { if (ev.key === 'Escape') openCard(false); });
  window.addEventListener('blur', () => openCard(false));

  $('chips').addEventListener('click', (ev) => {
    const b = ev.target.closest('button');
    if (!b || b.dataset.p === st.pet) return;
    const pet = b.dataset.p;
    buddy.classList.add('swapping');
    setTimeout(() => {
      st.react = null;
      if (st.s) st.s = Object.assign({}, st.s, { pet });
      render();
      T.core.invoke('set_pet', { pet });
    }, 165);
    setTimeout(() => buddy.classList.remove('swapping'), 380);
  });

  $('hide').addEventListener('click', () => {
    openCard(false);
    say('See you tomorrow! Click me in the tray anytime.', 2600);
    setTimeout(() => T.core.invoke('hide_widget'), 2300);
  });

  // ---- the mouse anywhere on screen (sent by the app) ----
  let clickThrough = null, wasHover = false;
  T.event.listen('cursor', (ev) => {
    const [x, y] = ev.payload;
    const r = petEl.getBoundingClientRect();
    const cx = r.left + r.width / 2, cy = r.top + r.height * 0.42;
    const dx = x - cx, dy = y - cy, d = Math.hypot(dx, dy) || 1;
    const near = d < 170, hover = d < 52;
    petEl.classList.toggle('near', near);
    petEl.classList.toggle('hover', hover);
    if (hover && !wasHover && moodOf(st.e) < 3 && !st.react) flash('hop', 520);
    wasHover = hover;
    const k = near ? Math.min(1, d / 70) * 5 : 0;
    petEl.style.setProperty('--lx', ((dx / d) * k).toFixed(2) + 'px');
    petEl.style.setProperty('--ly', ((dy / d) * k * 0.75).toFixed(2) + 'px');
    petEl.style.setProperty('--tilt', near ? (Math.max(-1, Math.min(1, dx / 120)) * 9).toFixed(1) + 'deg' : '0deg');

    // Only the pet, its bar and the open card catch clicks; the rest falls through to the app below.
    const inside = x >= 0 && y >= 0 && x < innerWidth && y < innerHeight;
    const el = inside ? document.elementFromPoint(x, y) : null;
    const solid = !!(el && (el.closest('#pet svg') || el.closest('.mini') || el.closest('.card.open')));
    if (clickThrough === null || clickThrough === solid) {
      clickThrough = !solid;
      T.core.invoke('set_click_through', { on: !solid });
    }

    // Close the card once the mouse has been far away for a few seconds.
    if (st.open) {
      if (d > 300) {
        farSince = farSince || Date.now();
        if (Date.now() - farSince > 4000) openCard(false);
      } else farSince = 0;
    }
  });

  // Dark bar on a light screen, light bar on a dark one.
  T.event.listen('backdrop', (ev) => {
    buddy.style.setProperty('--track', ev.payload ? 'rgba(24,20,34,.78)' : 'rgba(255,255,255,.34)');
  });

  T.event.listen('status', (ev) => render(ev.payload));
  T.core.invoke('get_status').then(render);
  setInterval(() => T.core.invoke('get_status').then(render), 30000);
}
