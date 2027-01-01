(() => {
  const REPO = 'theshubzworld/Mizu';
  const FALLBACK_VERSION = 'v1.0.9';
  const THEME_KEY = 'mizu-site-theme';

  // 1. 4-Theme Light & Dark Website Switcher (paper, matcha, dark, espresso)
  const SITE_THEMES = ['paper', 'matcha', 'dark', 'espresso'];
  const root = document.documentElement;
  let savedTheme = root.dataset.theme || 'paper';
  if (savedTheme === 'light') savedTheme = 'paper';

  function syncThemeUI(activeId) {
    root.dataset.theme = activeId;
    document.querySelectorAll('[data-set-theme]').forEach((el) => {
      const on = el.dataset.setTheme === activeId;
      el.classList.toggle('active', on);
      el.setAttribute('aria-pressed', String(on));
    });
    document.querySelectorAll('[data-swatch-theme]').forEach((el) => {
      const on = el.dataset.swatchTheme === activeId;
      el.classList.toggle('active', on);
      el.setAttribute('aria-pressed', String(on));
    });
  }

  function applyTheme(id) {
    if (!SITE_THEMES.includes(id)) id = 'paper';
    savedTheme = id;
    try {
      localStorage.setItem(THEME_KEY, id);
    } catch { /* ignore storage errors */ }
    syncThemeUI(id);
  }

  document.querySelectorAll('[data-set-theme], [data-swatch-theme]').forEach((btn) => {
    const id = btn.dataset.setTheme || btn.dataset.swatchTheme;
    btn.addEventListener('pointerenter', e => { if (e.pointerType === 'mouse') syncThemeUI(id); });
    btn.addEventListener('pointerleave', e => { if (e.pointerType === 'mouse') syncThemeUI(savedTheme); });
    btn.addEventListener('click', () => applyTheme(id));
  });
  syncThemeUI(savedTheme);

  // Mobile nav drawer
  const menuBtn = document.querySelector('.menu-toggle');
  const nav = document.getElementById('site-nav');
  if (menuBtn && nav) {
    const close = () => {
      nav.classList.remove('open');
      menuBtn.setAttribute('aria-expanded', 'false');
    };
    menuBtn.addEventListener('click', () => {
      const open = nav.classList.toggle('open');
      menuBtn.setAttribute('aria-expanded', String(open));
    });
    document.addEventListener('click', (e) => {
      if (!menuBtn.contains(e.target) && (!nav.contains(e.target) || e.target.closest('a'))) close();
    });
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') close();
    });
  }

  // Keep interaction feedback instant when motion is disabled.
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const monitor = document.querySelector('.studio-monitor');
  const stage = document.getElementById('mizu-stage');
  const pause = monitor.querySelector('.motion-control');
  let paused = false;
  function motionState() {
    monitor.classList.toggle('paused', paused);
    pause.hidden = reduced.matches;
    pause.title = paused ? 'Resume preview motion' : 'Pause preview motion';
    pause.setAttribute('aria-label', pause.title);
    if (paused || reduced.matches) {
      monitor.getAnimations({ subtree: true }).forEach(a => {
        if (!a.animationName) a.cancel();
      });
    }
  }
  pause.addEventListener('click', () => {
    paused = !paused;
    motionState();
  });
  reduced.addEventListener('change', motionState);
  motionState();

  const ease = 'cubic-bezier(.2,.78,.2,1)';
  function reveal(el, frames, duration = 270, delay = 0) {
    if (!el.animate || reduced.matches || (paused && monitor.contains(el))) return;
    el.animate(frames, { duration, delay, easing: ease, fill: 'backwards' });
  }
  function select(el, on) {
    el.classList.toggle('active', on);
    el.setAttribute('aria-pressed', String(on));
  }
  function options(selector, key, update) {
    const buttons = [...monitor.querySelectorAll(selector)];
    const choose = button => {
      buttons.forEach(b => select(b, b === button));
      update(button.dataset[key], button);
    };
    buttons.forEach(b => b.addEventListener('click', () => choose(b)));
    choose(buttons.find(b => b.classList.contains('active')) || buttons[0]);
    return choose;
  }

  const presets = {
    ghibli: ['#58baf5', '#fef0b5', '#3176b6', 'Sky Lanterns'],
    aurora: ['#407fee', '#14c9ba', '#0c1834', 'Northern Pulse'],
    sunset: ['#ffa24b', '#fd4b84', '#501338', 'Golden Hour'],
    velvet: ['#854dff', '#ef68d9', '#1c1144', 'Midnight Synth'],
  };
  const pill = stage.querySelector('.stage-pill');
  const pillLabel = document.getElementById('stage-pill-label');
  let preset = 'aurora';
  let activity = 'music';
  let activeApp;
  function updatePill() {
    const kind = activeApp ? 'app' : stage.dataset.mode === 'pill' ? activity : 'music';
    const title = { music: presets[preset][3], timer: 'Focus · 24:10 remaining', code: 'Login code · 482 913', app: activeApp }[kind];
    if (pillLabel.textContent === title && pill.dataset.kind === kind) return;
    const width = pill.getBoundingClientRect().width;
    pill.getAnimations().forEach(a => a.cancel());
    pill.dataset.kind = kind;
    pillLabel.textContent = title;
    // Only this small, isolated flex item changes width. Keep glyphs undistorted.
    const target = pill.getBoundingClientRect().width;
    if (Math.abs(width - target) > 1) {
      reveal(pill, [{width: width + 'px'}, {width: target + 'px'}], 280);
    }
    reveal(pillLabel, [{opacity: 0, transform: 'translateY(4px)'}, {opacity: 1, transform: 'none'}], 220);
  }
  const apps = [...stage.querySelectorAll('.sim-app')];
  function clearApp() {
    activeApp = null;
    apps.forEach(a => select(a, false));
  }
  apps.forEach(app => app.addEventListener('click', () => {
    const wasActive = app.classList.contains('active');
    clearApp();
    if (!wasActive) {
      select(app, true);
      activeApp = app.getAttribute('aria-label');
      pill.style.setProperty('--app-icon', 'url("' + app.firstElementChild.src + '")');
      reveal(app, [{transform:'translateY(0)'}, {transform:'translateY(-11px)', offset:.38}, {transform:'translateY(0)'}], 410);
    }
    updatePill();
  }));

  let sky = stage.querySelector('.stage-sky');
  const setPreset = options('.mini-preset', 'preset', key => {
    if (key === preset && sky.style.background) {
      clearApp();
      updatePill();
      return;
    }
    const [left, right, base] = presets[key];
    const next = sky.cloneNode(false);
    next.style.background = 'radial-gradient(ellipse at 15% 35%, ' + left + ', transparent 66%),' +
      'radial-gradient(ellipse at 90% 43%, ' + right + ', transparent 62%),' + base;
    // One outgoing sky at most, even when sweeping across the presets.
    stage.querySelector('.outgoing')?.remove();
    sky.before(next);
    const old = sky;
    sky = next;
    if (old.style.background && !reduced.matches && !paused && old.animate) {
      old.classList.add('outgoing');
      const fade = old.animate({ opacity: [1, 0] }, {duration: 320, easing: ease});
      fade.onfinish = fade.oncancel = () => old.remove();
    } else old.remove();
    preset = key;
    stage.classList.toggle('daylight', key === 'ghibli');
    clearApp();
    updatePill();
  });
  stage.querySelectorAll('.mini-preset').forEach(b => {
    b.addEventListener('pointerenter', e => {
      if (e.pointerType === 'mouse' && preset !== b.dataset.preset) setPreset(b);
    });
  });

  options('[data-activity]', 'activity', key => {
    activity = key;
    clearApp();
    updatePill();
  });
  const pet = document.querySelector('.companion-sprite');
  options('button[data-pose]', 'pose', pose => { pet.dataset.pose = pose; });
  const depth = document.getElementById('wave-depth');
  const waves = stage.querySelector('.stage-waves');
  function updateDepth() {
    const value = depth.valueAsNumber;
    stage.querySelector('output').value = value + '%';
    waves.style.setProperty('--depth', .32 + value / 100);
    waves.style.opacity = .24 + value * .0076;
  }
  depth.addEventListener('input', updateDepth);
  updateDepth();
  stage.addEventListener('pointermove', e => {
    if (paused || reduced.matches || stage.dataset.mode !== 'wall' || e.pointerType !== 'mouse') return;
    const r = stage.getBoundingClientRect();
    waves.style.setProperty('--pan', ((e.clientX - r.left) / r.width - .5) * 42 + 'px');
  });
  stage.addEventListener('pointerleave', () => waves.style.removeProperty('--pan'));

  options('.dock-tab', 'mode', (mode, button) => {
    stage.dataset.mode = mode;
    document.getElementById('monitor-title').textContent = 'Mizu · ' + button.textContent;
    monitor.style.setProperty('--tab', [...button.parentElement.children].indexOf(button));
    stage.querySelectorAll('[data-panel]').forEach(panel => {
      const wasHidden = panel.hidden;
      panel.hidden = panel.dataset.panel !== mode;
      if (wasHidden && !panel.hidden) reveal(panel, [{ opacity: 0, transform: 'translateY(8px) scale(.97)' }, { opacity: 1, transform: 'none' }]);
    });
    pet.hidden = mode !== 'companion';
    clearApp();
    updatePill();
  });

  // Only animate visible regions. Content remains readable without JS or IntersectionObserver.
  if ('IntersectionObserver' in window) {
    const visibility = new IntersectionObserver(([entry]) => {
      monitor.classList.toggle('offscreen', !entry.isIntersecting);
    });
    visibility.observe(monitor);
    const entrance = new IntersectionObserver(entries => {
      entries.forEach(({target, isIntersecting}) => {
        if (!isIntersecting) return;
        entrance.unobserve(target);
        if (target.matches(':focus-within')) return;
        const index = [...target.parentElement.children].indexOf(target);
        reveal(target, [{ opacity: .15, transform: 'translateY(14px)' }, { opacity: 1, transform: 'none' }], 440, Math.min(index, 3) * 42);
      });
    }, {rootMargin: '0px 0px 30px'});
    document.querySelectorAll('.section-head, .feature-card, .metric-card, .panel-card, .shortcut-panel, .more-app-card, .cta-banner').forEach(el => {
      if (el.getBoundingClientRect().top >= innerHeight) entrance.observe(el);
    });
  }

  // 3. Real Rendered Mizu Screenshot & Theme Showcase Switcher
  const SHOTS = {
    themes: {
      src: './assets/shot-themes.jpg',
      alt: 'Mizu Theme Studio — all 17 themes in Black Hole Eclipse glass',
      caption: 'Real Direct2D render: Settings → Appearance showing all 17 themes and the new glass M mark in Black Hole Eclipse glass.',
    },
    home: {
      src: './assets/shot-home.jpg',
      alt: 'Mizu Aurora Frost Home panel with living silk waves and liquid-glass dock',
      caption: 'Real Direct2D render: Aurora Frost Home panel with music, focus timer, stash/OTP, calendar, agenda, and living silk waves.',
    },
    'black-hole': {
      src: './assets/themes/black-hole.jpg',
      alt: 'The Mizu dock below a black hole surrounded by luminous golden gas and violet stars',
      caption: 'Black Hole pairs the Eclipse glass gradient with an orbiting accretion disk and a star field that responds to the pointer.',
    },
    grid16: {
      src: './assets/themes-all-16.jpg',
      alt: 'The original 16 Mizu themes rendered with their Smart Living Wallpapers',
      caption: 'The original 16 Mizu themes with their matched Smart Living Wallpapers — select a theme or open the image to zoom in.',
    },
    bar: {
      src: './assets/shot-bar.png',
      alt: 'Mizu Black Hole floating liquid-glass dock with the new glass M Start button',
      caption: 'Real Direct2D render: Floating Eclipse glass islands with the new glass M Start button, CPU/RAM/disk meters, weather, and login-code pill.',
    },
    welcome: {
      src: './assets/shot-welcome.png',
      alt: 'Mizu first-launch welcome screen',
      caption: 'Real Direct2D render: Clean first-run onboarding — zero accounts, zero telemetry, taskbar always restored on quit.',
    },
  };

  const frame = document.querySelector('.shot-frame');
  const caption = document.getElementById('showcase-caption');
  const dialog = document.querySelector('.preview-dialog');
  const preview = dialog.querySelector('.preview-image');
  const gallery = [...document.querySelectorAll('[data-mizu-theme], .shot-tab')];
  let current = gallery.find(b => b.classList.contains('active'));
  let pending = null;
  function displayPreview() {
    const image = frame.querySelector('#showcase-shot').cloneNode();
    image.removeAttribute('id');
    image.loading = 'eager';
    preview.replaceChildren(image);
    dialog.querySelector('strong').textContent = current.textContent.trim();
  }
  async function showShot(button) {
    if (button === pending) return;
    pending = button;
    if (button === current) {
      pending = null;
      caption.textContent = caption.dataset.last || caption.textContent;
      return;
    }
    const slug = button.dataset.mizuTheme;
    const label = button.textContent.trim();
    const shot = SHOTS[button.dataset.shot || slug] || {
      src: './assets/themes/' + slug + '.jpg',
      alt: label + ' with its matching Mizu wallpaper, dock and Quick Settings',
      caption: label + ' · Smart Living Wallpaper, floating dock and glass Quick Settings.',
    };
    const image = new Image();
    image.src = shot.src;
    image.alt = shot.alt;
    image.id = 'showcase-shot';
    // Decode before swapping. A slow request must never replace a newer selection.
    try {
      await image.decode();
    } catch {
      if (button === pending) {
        pending = null;
        caption.textContent = 'Preview unavailable. Choose another image or try again.';
      }
      return;
    }
    if (button !== pending) return;
    pending = null;
    current = button;
    gallery.forEach(b => select(b, b === button));
    frame.querySelector('.outgoing')?.remove();
    const old = frame.querySelector('#showcase-shot');
    old.removeAttribute('id');
    old.className = 'outgoing';
    old.alt = '';
    old.before(image);
    if (old.animate && !reduced.matches && !dialog.open) {
      const fade = old.animate({opacity: [1, 0]}, {duration: 260, easing: ease});
      fade.onfinish = fade.oncancel = () => old.remove();
    } else old.remove();
    caption.textContent = caption.dataset.last = shot.caption;
    if (dialog.open) {
      displayPreview();
      reveal(preview, [{opacity: .55}, {opacity: 1}], 190);
    }
  }
  caption.dataset.last = caption.textContent;
  gallery.forEach(button => {
    select(button, button === current);
    if (button.dataset.mizuTheme) {
      button.addEventListener('pointerenter', e => {
        if (e.pointerType === 'mouse' && !dialog.open) showShot(button);
      });
    }
    button.addEventListener('click', () => showShot(button));
  });
  frame.addEventListener('click', () => {
    displayPreview();
    dialog.showModal();
    reveal(dialog, [{opacity: 0, transform: 'scale(.97)'}, {opacity: 1, transform: 'none'}]);
  });
  function step(direction) {
    const index = gallery.indexOf(pending || current);
    showShot(gallery[(index + direction + gallery.length) % gallery.length]);
  }
  dialog.querySelectorAll('[data-step]').forEach(b => b.addEventListener('click', () => step(Number(b.dataset.step))));
  dialog.querySelector('.close-preview').addEventListener('click', () => dialog.close());
  dialog.addEventListener('click', e => {
    if (e.target === dialog) dialog.close();
  });
  dialog.addEventListener('keydown', e => {
    if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault();
      step(e.key === 'ArrowLeft' ? -1 : 1);
    }
  });
  dialog.addEventListener('close', () => preview.replaceChildren());

  // The groups use native buttons. Left/right and Home/End offer direct navigation.
  document.querySelectorAll('.monitor-dock, .stage-swatches, .demo-options, .mizu-themes-list, .shot-tabs, .shortcut-tabs').forEach(group => {
    group.addEventListener('keydown', e => {
      if (e.altKey || e.ctrlKey || e.metaKey) return;
      const items = [...group.querySelectorAll('button')];
      const i = items.indexOf(e.target);
      const target = {ArrowLeft: i - 1, ArrowRight: i + 1, Home: 0, End: items.length - 1}[e.key];
      if (target === undefined || i < 0) return;
      e.preventDefault();
      const button = items[(target + items.length) % items.length];
      button.focus();
      button.click();
    });
  });

  // 4. Tabbed Shortcuts / Mouse / CLI / Backup Reference
  const REFERENCE = {
    keyboard: [
      ['Open Start & instant search', 'Win / Ctrl+Esc'],
      ['Encrypted clipboard history (OCR + QR)', 'Win+V'],
      ['Live window switcher', 'Alt+Tab'],
      ['Quick settings (Wi-Fi, Bluetooth, mixer)', 'Win+A'],
      ['Notifications & home panel', 'Win+N'],
      ['Per-app volume mixer', 'Win+Ctrl+V'],
      ['Jump to app 1–9 on bar (+Shift = new window)', 'Win+1…9'],
      ['Windows tools & power menu', 'Win+X'],
    ],
    mouse: [
      ['Hover any Theme Studio card', 'Live Desktop Preview'],
      ['Scroll over pill or status island', 'Adjust Volume / Desktops'],
      ['Drag window preview card', 'Move Window Across Screens'],
      ['Drop file onto app icon (or hold)', 'Open / Bring Window Forward'],
      ['Right-click any notification', 'Quiet App Permanently'],
      ['Drag pinned Start icons together', 'Create Start Folder'],
      ['Middle-click app icon', 'New Window / Close All'],
      ['Shift + Click Restart', 'Windows Recovery Options'],
    ],
    cli: [
      ['Run beside Windows taskbar (safe trial)', 'mizu.exe --try'],
      ['Start Mizu or open Settings', 'mizu.exe'],
      ['Install to %LOCALAPPDATA%\\Programs\\Mizu', 'mizu.exe --install'],
      ['Quit cleanly & restore Windows taskbar', 'mizu.exe --quit'],
      ['Emergency taskbar & desktop icon restore', 'mizu.exe --restore'],
      ['Uninstall app & shortcuts cleanly', 'mizu.exe --uninstall'],
      ['Print installed Mizu version', 'mizu.exe --version'],
      ['Render offscreen UI screenshot', 'mizu.exe --render bar out.png'],
    ],
    backup: [
      ['Export visual PNG Setup Card', 'Backup & Share → Card'],
      ['Copy compact share code', 'MIZU1:...'],
      ['Import legacy Smooth share codes', 'SMOOTH1:... (Supported)'],
      ['Full settings export & restore', 'config.toml Backup'],
      ['Automatic Smooth → Mizu migration', '%LOCALAPPDATA%\\Mizu'],
      ['Toggle per-app outbound firewall block', 'Privacy → Firewall'],
    ],
  };

  const scBody = document.getElementById('shortcut-body');
  function renderRef(tabId) {
    if (!scBody) return;
    const rows = REFERENCE[tabId] || REFERENCE.keyboard;
    scBody.innerHTML = rows
      .map(([desc, kbd]) => `<div class="sc-row"><span class="sc-desc">${desc}</span><span class="kbd-pill">${kbd}</span></div>`)
      .join('');
    document.querySelectorAll('.sc-tab').forEach((t) => select(t, t.dataset.refTab === tabId));
  }
  document.querySelectorAll('.sc-tab').forEach((t) => {
    t.addEventListener('click', () => {
      if (t.classList.contains('active')) return;
      renderRef(t.dataset.refTab);
      reveal(scBody, [{opacity: .3, transform: 'translateY(5px)'}, {opacity: 1, transform: 'none'}], 210);
    });
  });
  renderRef('keyboard');

  // 5. Live GitHub Release Hydration
  async function hydrateRelease() {
    try {
      const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
        headers: { Accept: 'application/vnd.github+json' },
      });
      if (!res.ok) return;
      const rel = await res.json();
      const tag = rel.tag_name || FALLBACK_VERSION;
      const assets = Array.isArray(rel.assets) ? rel.assets : [];
      const setup = assets.find((a) => /Mizu-Setup-.*\.exe$/i.test(a.name));
      const portable = assets.find((a) => /^mizu\.exe$/i.test(a.name));

      document.querySelectorAll('[data-latest-version]').forEach((el) => {
        el.textContent = tag;
      });
      if (setup) {
        document.querySelectorAll('[data-download-setup]').forEach((a) => {
          a.href = setup.browser_download_url;
        });
        const sz = document.getElementById('setup-size');
        if (sz && setup.size) sz.textContent = `${(setup.size / (1024 * 1024)).toFixed(2)} MB`;
      }
      if (portable) {
        document.querySelectorAll('[data-download-portable]').forEach((a) => {
          a.href = portable.browser_download_url;
        });
        const sz = document.getElementById('portable-size');
        if (sz && portable.size) sz.textContent = `${(portable.size / (1024 * 1024)).toFixed(2)} MB`;
      }
    } catch { /* fallback links remain active */ }
  }
  hydrateRelease();
})();
