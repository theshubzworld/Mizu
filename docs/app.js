(() => {
  const REPO = 'theshubzworld/Mizu';
  const FALLBACK_VERSION = 'v1.0.2';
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
    btn.addEventListener('mouseenter', () => syncThemeUI(id));
    btn.addEventListener('mouseleave', () => syncThemeUI(savedTheme));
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

  // 2. Interactive Hero Mizu Desktop Simulator
  const PRESETS = {
    ghibli: {
      name: 'Ghibli Sky',
      wall: 'radial-gradient(circle at 22% 20%, rgba(125, 211, 252, 0.72), transparent 50%), radial-gradient(circle at 80% 30%, rgba(254, 240, 138, 0.55), transparent 52%), linear-gradient(155deg, #0c4a6e 0%, #0284c7 52%, #38bdf8 100%)',
      lightDock: true,
      pillText: 'Spirited Horizon · Live Lyrics',
    },
    aurora: {
      name: 'Aurora Frost',
      wall: 'radial-gradient(circle at 20% 24%, rgba(56, 189, 248, 0.52), transparent 48%), radial-gradient(circle at 82% 26%, rgba(16, 185, 129, 0.45), transparent 48%), linear-gradient(155deg, #081220 0%, #0f293a 56%, #0b2c2a 100%)',
      lightDock: false,
      pillText: 'Northern Pulse · 5-Band Audio',
    },
    sunset: {
      name: 'Sunset Ribbons',
      wall: 'radial-gradient(circle at 18% 22%, rgba(251, 146, 60, 0.65), transparent 48%), radial-gradient(circle at 84% 28%, rgba(244, 63, 94, 0.58), transparent 50%), linear-gradient(155deg, #2b1222 0%, #6b1d3a 54%, #c2410c 100%)',
      lightDock: false,
      pillText: 'Golden Hour · Timer 24:10',
    },
    velvet: {
      name: 'Velvet Cards',
      wall: 'radial-gradient(circle at 24% 20%, rgba(167, 139, 250, 0.55), transparent 48%), radial-gradient(circle at 80% 72%, rgba(236, 72, 153, 0.42), transparent 52%), linear-gradient(155deg, #0f0d1f 0%, #1e1b4b 54%, #311042 100%)',
      lightDock: false,
      pillText: 'Midnight Synth · Focus Mode',
    },
  };

  const MODES = {
    themes: { badge: 'THEME STUDIO · 16 PRESETS', title: 'Mizu 1.0 · DirectComposition · Theme Studio', companion: 'Patrolling dock rim · 60fps' },
    pill: { badge: 'LIVE PILL · MUSIC & ALERTS', title: 'Mizu 1.0 · Dynamic Pill · Lyrics & Login Codes', companion: 'Bouncing to 5-band audio beat' },
    wall: { badge: 'LIVING WALLPAPER · GPU', title: 'Mizu 1.0 · Audio-Reactive Desktop Canvas', companion: 'Ambient parallax & time-of-day glow' },
    companion: { badge: 'COMPANION · DOCK PET', title: 'Mizu 1.0 · Interactive Desktop Companion', companion: 'Dancing · Ready for notifications!' },
  };

  const stage = document.getElementById('mizu-stage');
  const monTitle = document.getElementById('monitor-title');
  const modeBadge = document.getElementById('stage-mode-badge');
  const pillLabel = document.getElementById('stage-pill-label');
  const companionEl = document.getElementById('companion-sprite');
  const dockIslands = document.querySelectorAll('#mizu-stage .sim-island');

  let activePreset = 'aurora';
  function applyStagePreset(key) {
    const p = PRESETS[key] || PRESETS.aurora;
    activePreset = key;
    if (stage) stage.style.background = p.wall;
    if (pillLabel) pillLabel.textContent = p.pillText;
    dockIslands.forEach((el) => el.classList.toggle('light-glass', p.lightDock));
    document.querySelectorAll('.mini-preset').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.preset === key);
    });
  }

  document.querySelectorAll('.mini-preset').forEach((btn) => {
    btn.addEventListener('mouseenter', () => applyStagePreset(btn.dataset.preset));
    btn.addEventListener('click', () => applyStagePreset(btn.dataset.preset));
  });

  document.querySelectorAll('.dock-tab').forEach((tab) => {
    tab.addEventListener('click', () => {
      const m = MODES[tab.dataset.mode] || MODES.themes;
      document.querySelectorAll('.dock-tab').forEach((t) => t.classList.toggle('active', t === tab));
      if (modeBadge) modeBadge.textContent = m.badge;
      if (monTitle) monTitle.textContent = m.title;
      if (companionEl) companionEl.textContent = `✦ ${m.companion}`;
    });
  });
  applyStagePreset(activePreset);

  // 3. Real Rendered Mizu Screenshot & All-16-Themes Showcase Switcher
  const SHOTS = {
    themes: {
      src: './assets/shot-themes.png',
      alt: 'Mizu Theme Studio in Liquid Light showing all 16 presets',
      caption: 'Real Direct2D render: Settings → Appearance in Liquid Light over its volumetric living wallpaper.',
    },
    grid16: {
      src: './assets/themes-all-16.jpg',
      alt: 'All 16 Mizu themes rendered with their Smart Living Wallpapers',
      caption: 'All 16 Mizu themes with their matched Smart Living Wallpapers — click or hover any theme chip on the left to zoom in.',
    },
    bar: {
      src: './assets/shot-bar.png',
      alt: 'Mizu floating liquid-glass bar with islands and Origami Wave Wing Start button',
      caption: 'Real Direct2D render: Floating liquid-glass islands with Origami Wave Wing Start icon, CPU/RAM/disk meters, weather, and login-code pill.',
    },
    about: {
      src: './assets/shot-about.png',
      alt: 'Mizu dark glass About page with version and updater',
      caption: 'Real Direct2D render: Dark frosted glass Settings → About with built-in GitHub updater and GPL-3.0 Smooth attribution.',
    },
    welcome: {
      src: './assets/shot-welcome.png',
      alt: 'Mizu first-launch welcome screen',
      caption: 'Real Direct2D render: Clean first-run onboarding — zero accounts, zero telemetry, taskbar always restored on quit.',
    },
  };

  const shotImg = document.getElementById('showcase-shot');
  const shotCap = document.getElementById('showcase-caption');
  const shotTabs = document.querySelectorAll('.shot-tab');
  const themeChips = document.querySelectorAll('[data-mizu-theme]');

  function showShot(key) {
    const s = SHOTS[key];
    if (!s || !shotImg) return;
    shotTabs.forEach((b) => b.classList.toggle('active', b.dataset.shot === key));
    themeChips.forEach((c) => c.classList.remove('active'));
    shotImg.src = s.src;
    shotImg.alt = s.alt;
    if (shotCap) shotCap.textContent = s.caption;
  }

  function showMizuTheme(slug, label) {
    if (!shotImg) return;
    shotTabs.forEach((b) => b.classList.remove('active'));
    themeChips.forEach((c) => c.classList.toggle('active', c.dataset.mizuTheme === slug));
    shotImg.src = `./assets/themes/${slug}.jpg`;
    shotImg.alt = `${label} — Mizu theme with Smart Living Wallpaper`;
    if (shotCap) shotCap.textContent = `${label} — Real 1440×810 Direct2D render showing its matched Smart Living Wallpaper, floating dock, and glass Quick Settings.`;
  }

  shotTabs.forEach((btn) => {
    btn.addEventListener('click', () => showShot(btn.dataset.shot));
  });

  themeChips.forEach((chip) => {
    const slug = chip.dataset.mizuTheme;
    const label = chip.textContent.trim();
    chip.addEventListener('mouseenter', () => showMizuTheme(slug, label));
    chip.addEventListener('click', () => showMizuTheme(slug, label));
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
    document.querySelectorAll('.sc-tab').forEach((t) => t.classList.toggle('active', t.dataset.refTab === tabId));
  }
  document.querySelectorAll('.sc-tab').forEach((t) => {
    t.addEventListener('click', () => renderRef(t.dataset.refTab));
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
