(() => {
  'use strict';
  const $ = (selector, parent = document) => parent.querySelector(selector);
  const all = (selector, parent = document) => [...parent.querySelectorAll(selector)];
  const root = document.documentElement;
  const icon = (name) => '<svg class="icon" aria-hidden="true"><use href="#i-' + name + '"/></svg>';
  const press = (items, selected) => items.forEach((b) => b.setAttribute('aria-pressed', b === selected));
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');

  function menu(open) {
    $('header').classList.toggle('open', open);
    $('#menu').setAttribute('aria-expanded', open);
    $('#menu').innerHTML = icon(open ? 'close' : 'menu');
  }
  $('#menu').onclick = () => menu(!$('header').classList.contains('open'));
  document.addEventListener('click', (e) => {
    if (!e.composedPath().includes($('#menu')) && $('header').classList.contains('open')) menu(false);
    if (!e.target.closest('.dock')) hideTip();
  });
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      if ($('header').classList.contains('open')) {
        menu(false);
        $('#menu').focus();
      }
      hideTip();
    }
  });
  const nav = all('nav a');
  const sections = all('main > section');
  function markSection() {
    $('header').classList.toggle('scrolled', scrollY > 35);
    const active = sections.filter((el) => el.getBoundingClientRect().top <= 130).pop();
    nav.forEach((a) => {
      if (a.hash === '#' + active?.id) a.setAttribute('aria-current', 'location');
      else a.removeAttribute('aria-current');
    });
  }
  addEventListener('scroll', markSection, { passive: true });
  addEventListener('resize', markSection);
  markSection();

  function read(key) {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  }
  function save(key, value) {
    try {
      localStorage.setItem(key, value);
    } catch {}
  }
  const colors = all('button[data-color]');
  function palette(name) {
    const button = colors.find((b) => b.dataset.color === name) || colors[0];
    root.dataset.color = button.dataset.color;
    press(colors, button);
  }
  palette(read('mizu-site-theme'));
  colors.forEach(
    (b) =>
      (b.onclick = () => {
        palette(b.dataset.color);
        save('mizu-site-theme', b.dataset.color);
      }),
  );
  function motion(paused) {
    root.toggleAttribute('data-paused', paused);
    $('.motion').innerHTML = icon(paused ? 'play' : 'pause');
    $('.motion').setAttribute('aria-label', paused ? 'Play animation' : 'Pause animation');
  }
  motion(reduced.matches || read('mizu-paused') === 'true');
  $('.motion').onclick = () => {
    motion(!root.hasAttribute('data-paused'));
    save('mizu-paused', root.hasAttribute('data-paused'));
  };
  reduced.addEventListener('change', () => motion(reduced.matches || read('mizu-paused') === 'true'));

  const tips = {
    themes: ['Mizu Start', 'Press Win to search apps, files, tools, and games.'],
    files: ['File Explorer', 'Drop a file on an app to open it, or hold to bring its window forward.'],
    windows: ['Window switcher', 'Press Alt + Tab and type to find an open window.'],
    focus: ['Pin your tools', 'Press Win + 1 through 9 to focus a pinned app. Add Shift for a new window.'],
    music: ['Now playing · Midnight Drift', 'The Dynamic Pill follows your music. Scroll over it to adjust volume.'],
    code: ['Notifications', 'Press Win + N to catch up. Right-click a notification to quiet that app.'],
    settings: ['Mizu Settings', 'Open Appearance to preview themes and adjust blur, tint, and motion.'],
    status: ['Quick settings', 'Press Win + A for Wi-Fi, brightness, and Bluetooth battery levels.'],
  };
  const tip = $('#tip');
  let activeButton, timeout;
  function hideTip() {
    clearTimeout(timeout);
    tip.hidden = true;
    activeButton = null;
  }
  tip.setAttribute('role', 'status');
  all('[data-demo]').forEach(
    (button) =>
      (button.onclick = () => {
        const close = activeButton === button;
        hideTip();
        if (close) return;
        activeButton = button;
        const [title, text] = tips[button.dataset.demo];
        tip.hidden = false;
        $('strong', tip).textContent = title;
        $('p', tip).textContent = text;
        timeout = setTimeout(hideTip, 5200);
      }),
  );
  function clock() {
    $('time').textContent = new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false });
  }
  clock();
  setInterval(clock, 30000);

  const features = all('[data-feature]');
  const controls = $('.options');
  const sample = $('.sample');
  const pill = $('.sample-pill');
  const music = pill.innerHTML;
  const cat = $('.cat');
  const modes = [['Music', 'Focus timer', 'Login code'], [], ['Patrol', 'Dance', 'Nap'], ['Home panel', 'Theme Studio']];
  const pillContent = [
    music,
    icon('motion') + '<div><b>24:38</b><small>Focus session</small></div>',
    icon('clipboard') + '<div><b>482 913</b><small>Sample login code</small></div>',
  ];
  function feature(index) {
    features.forEach((b, n) => b.setAttribute('aria-expanded', n === index));
    sample.dataset.mode = index;
    pill.hidden = index !== 0;
    cat.hidden = index !== 2;
    $('.sample-shelf').hidden = index !== 3;
    controls.replaceChildren();
    if (index === 1) {
      controls.innerHTML = '<label>Wave depth <input type="range" min="0" max="100" value="65"><output></output></label>';
      const slider = $('input', controls);
      slider.oninput = () => {
        $('output', controls).textContent = slider.value + '%';
        sample.style.setProperty('--light', slider.value / 100);
        sample.style.setProperty('--zoom', 1 + slider.value / 350);
      };
      slider.oninput();
      return;
    }
    modes[index].forEach((label, n) => {
      const button = document.createElement('button');
      button.textContent = label;
      button.onclick = () => {
        press(all('button', controls), button);
        if (index === 0) pill.innerHTML = pillContent[n];
        if (index === 2) cat.dataset.pose = label.toLowerCase();
        if (index === 3) $('.sample-shelf').style.backgroundImage = 'url(./assets/shot-' + (n ? 'themes' : 'home') + '.jpg)';
      };
      controls.append(button);
    });
    controls.firstElementChild.click();
  }
  features.forEach((button, n) => (button.onclick = () => feature(n)));
  feature(0);

  const themes = [
    ['Black Hole', '#ffb364', '#221636'],
    ['Aurora Frost', '#9dc5ff', '#24366b'],
    ['Liquid Light', '#fff', '#b9bde4'],
    ['Liquid Dark', '#7692d1', '#161d31'],
    ['Frameless Air', '#e1faff', '#abb9cc'],
    ['Sage Spine', '#a7d8bb', '#244337'],
    ['Sunset Ribbons', '#ffcf9e', '#df759f'],
    ['Aurora Pills', '#90feed', '#3c50b2'],
    ['Velvet Cards', '#b5b3ec', '#251c47'],
    ['Sakura Dew', '#ffdbed', '#bd6795'],
    ['Ghibli Sky', '#c2ebff', '#8f97ca'],
    ['Matcha Milk', '#deedc0', '#7fa784'],
    ['Starlight Chibi', '#a090ff', '#101637'],
    ['Dewdrop Moss', '#bdfff1', '#38a684'],
    ['Honeycomb Sun', '#fff8c0', '#ffbf50'],
    ['Firefly Hollow', '#f9f99a', '#273f35'],
    ['Petal Canopy', '#ffbdc6', '#643461'],
  ].map(([title, a, b]) => ({
    title,
    palette: 'linear-gradient(140deg,' + a + ',' + b + ')',
    src: './assets/themes/' + title.toLowerCase().replaceAll(' ', '-') + '.jpg',
  }));
  const tour = [
    [
      'Welcome to Mizu',
      'shot-welcome0.webp',
      'Start in trial mode to keep the Windows taskbar and shortcuts while you explore.',
    ],
    ['Start & search', 'shot-start.webp', 'Press Win to search apps and files, run a calculation, or set a timer.'],
    ['Now playing', 'shot-player.webp', 'Expand the center pill to control playback without leaving your desktop.'],
    ['Theme Studio', 'shot-themes.jpg', 'Hover over a theme to preview it. Click to keep it.'],
    ['Home panel', 'shot-home.jpg', 'Press Win + N for your calendar, notifications, and focus timer.'],
    [
      'Black Hole desktop',
      'themes/black-hole.jpg',
      'Pair the moving accretion disk with Eclipse glass or choose a different dock theme.',
    ],
    ['Floating dock', 'shot-bar.png', 'Group your apps and system controls into islands, then move them to any edge.'],
    ['Original 16 themes', 'themes-all-16.jpg', 'Find all 17 presets, including Black Hole, in Settings → Appearance.'],
  ].map(([title, file, caption]) => ({ title, caption, src: './assets/' + file }));
  const dialog = $('dialog');
  let current = 0,
    selected = 0,
    collection = themes,
    slide = 0,
    hoverTimer;
  const number = (n) => String(n).padStart(2, '0');
  const count = (n, items) => number(n + 1) + ' / ' + items.length;
  function showTheme(n, keep = true) {
    clearTimeout(hoverTimer);
    if (keep) selected = n;
    current = n;
    const theme = themes[n];
    $('#scene-name').textContent = theme.title;
    $('#count').textContent = count(n, themes);
    $('#preview').src = theme.src;
    $('#preview').alt = theme.title + ' desktop with the Mizu dock';
    press(themeButtons, themeButtons[n]);
  }
  const themeButtons = themes.map((theme, n) => {
    const button = document.createElement('button');
    button.textContent = theme.title;
    button.style.setProperty('--palette', theme.palette);
    button.onpointerenter = (e) => {
      if (e.pointerType !== 'mouse') return;
      clearTimeout(hoverTimer);
      hoverTimer = setTimeout(() => showTheme(n, false), 80);
    };
    button.onpointerleave = () => clearTimeout(hoverTimer);
    button.onclick = () => showTheme(n);
    $('#theme-list').append(button);
    return button;
  });
  $('#theme-list').onpointerleave = () => showTheme(selected);
  showTheme(0);

  function view(items, n) {
    collection = items;
    slide = n;
    const item = items[n];
    $('.full-image').src = item.src;
    $('.full-image').alt = item.title + ' in Mizu';
    $('#viewer-title').textContent = item.title;
    $('#caption').textContent = item.caption || '';
    $('#viewer-count').textContent = count(n, items);
    if (!dialog.open) dialog.showModal();
  }
  function step(delta) {
    if (dialog.open) {
      const n = (slide + delta + collection.length) % collection.length;
      view(collection, n);
      if (collection === themes) showTheme(n);
    } else showTheme((current + delta + themes.length) % themes.length);
  }
  let touch;
  $('.full-image').addEventListener('touchstart', (e) => {
    touch = e.touches.length === 1 ? e.touches[0] : null;
  });
  $('.full-image').addEventListener('touchend', (e) => {
    if (!touch || e.touches.length) return;
    const end = e.changedTouches[0];
    const dx = touch.clientX - end.clientX;
    if (Math.abs(dx) > 50 && Math.abs(dx) > 2 * Math.abs(touch.clientY - end.clientY)) step(Math.sign(dx));
    touch = null;
  });
  all('[data-tour]').forEach((b) => (b.onclick = () => view(tour, 0)));
  $('.open-image').onclick = () => view(themes, current);
  all('[data-step]').forEach((b) => (b.onclick = () => step(Number(b.dataset.step))));
  $('.close').onclick = () => dialog.close();
  dialog.onclick = (e) => {
    if (e.target === dialog) dialog.close();
  };
  [dialog, $('.screen')].forEach(
    (el) =>
      (el.onkeydown = (e) => {
        if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
          e.preventDefault();
          step(e.key === 'ArrowLeft' ? -1 : 1);
        }
      }),
  );
  const reference = {
    keyboard: [
      ['Open Start & instant search', 'Win / Ctrl+Esc'],
      ['Encrypted clipboard history (OCR + QR)', 'Win+V'],
      ['Live window switcher', 'Alt+Tab'],
      ['Quick settings (Wi-Fi, Bluetooth, mixer)', 'Win+A'],
      ['Notifications & home panel', 'Win+N'],
      ['Per-app volume mixer', 'Win+Ctrl+V'],
      ['Jump to app 1-9 on bar (+Shift = new window)', 'Win + 1–9'],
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
  const tabs = all('[data-ref]');
  function referenceTab(button) {
    press(tabs, button);
    $('#commands').replaceChildren(
      ...reference[button.dataset.ref].map(([label, value]) => {
        const row = document.createElement('div');
        row.className = 'sc-row';
        row.innerHTML = '<span></span><kbd></kbd>';
        row.firstChild.textContent = label;
        row.lastChild.textContent = value;
        return row;
      }),
    );
  }
  tabs.forEach((button) => (button.onclick = () => referenceTab(button)));
  referenceTab(tabs[0]);
  all('#theme-list, .tabs, .options, .swatches').forEach(
    (group) =>
      (group.onkeydown = (e) => {
        if (e.target.tagName !== 'BUTTON') return;
        const buttons = all('button', group);
        const i = buttons.indexOf(e.target);
        const next = { ArrowLeft: i - 1, ArrowRight: i + 1, Home: 0, End: buttons.length - 1 }[e.key];
        if (next === undefined) return;
        e.preventDefault();
        const button = buttons[(next + buttons.length) % buttons.length];
        button.focus();
        button.click();
      }),
  );
  if (location.hash === '#compare') $('#compare').open = true;

  // Keep the pinned fallback intact unless both verified release files are present.
  async function latest() {
    const repo = 'theshubzworld/Mizu';
    try {
      const response = await fetch('https://api.github.com/repos/' + repo + '/releases/latest');
      if (!response.ok) return;
      const { tag_name: tag, assets } = await response.json();
      if (!/^v\d+\.\d+\.\d+$/.test(tag)) return;
      const files = { setup: 'Mizu-Setup-' + tag.slice(1) + '.exe', portable: 'mizu.exe' };
      const results = Object.entries(files).map(([key, name]) => {
        const asset = assets.find((a) => a.name === name);
        if (!asset || !/^sha256:[a-f0-9]{64}$/.test(asset.digest) || !(asset.size > 0)) throw Error('Incomplete release');
        return { key, name, size: (asset.size / 1048576).toFixed(2), hash: asset.digest.slice(7) };
      });
      results.forEach(({ key, name, size, hash }) => {
        all('[data-download=' + key + ']').forEach(
          (a) => (a.href = 'https://github.com/' + repo + '/releases/download/' + tag + '/' + name),
        );
        $('[data-size=' + key + ']').textContent = size + ' MB';
        $('[data-hash=' + key + ']').textContent = hash;
        $('[data-name=' + key + ']').textContent = name;
      });
      all('[data-version]').forEach((el) => (el.textContent = tag));
    } catch {
      /* The HTML contains a complete offline fallback. */
    }
  }
  latest();
})();
