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
      const id = { features: 'desktop', personal: 'customize' }[active?.id] || active?.id;
      if (a.hash === '#' + id) a.setAttribute('aria-current', 'location');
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
        resetLandscape();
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
    const now = new Date();
    const time = now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false });
    all('time,.timestamp').forEach((el) => (el.textContent = time));
    all('.date').forEach(
      (el) => (el.textContent = now.toLocaleDateString('en-US', { weekday: 'short', month: 'short', day: 'numeric' })),
    );
  }
  clock();
  setInterval(clock, 30000);

  const asset = (name) => './assets/studio/' + name;
  const clamp = (n) => Math.min(1, Math.max(0, n));
  const paused = () => root.hasAttribute('data-paused');
  const control = (id, names, action, initial = 0) => {
    const group = $('#' + id);
    const buttons = names.map((name, i) => {
      const b = document.createElement('button');
      b.textContent = name;
      b.onclick = () => {
        press(buttons, b);
        action(i, name);
      };
      group.append(b);
      return b;
    });
    if (initial >= 0) buttons[initial].click();
    return buttons;
  };

  // ThemeSpec fields from crates/core/src/themes.rs, in gallery order.
  // prettier-ignore
  const specs = [
    ['Black Hole', '#080812', '#1d1e42', '#ffbc79', 'dark', 'gradient', 'eclipse', 0.66, 0.4, '#ffbc79', 'liquid', 0.34, 'event-horizon'],
    ['Aurora Frost', '#1e2952', '#134e4a', '#2dd4bf', 'dark', 'gradient', 'aurora', 0.65, 0.34, '#2dd4bf', 'frosted', 0.34, 'aurora-glass'],
    ['Liquid Light', '#eaf5ff', '#fdf2ff', '#38bdf8', 'light', 'live', 'accent', 0.45, 0.18, '', 'liquid', 0.18, 'water-droplets'],
    ['Liquid Dark', '#1b2234', '#10131d', '#60a5fa', 'dark', 'live', 'midnight', 0.55, 0.24, '', 'liquid', 0.22, 'neon-blade'],
    ['Frameless Air', '#dcfce7', '#e0f2fe', '#22c55e', 'auto', 'live', 'accent', 0.35, 0.22, '', 'clear', 0.0, 'edge-notch'],
    ['Sage Spine', '#28363c', '#4b5c58', '#60a5fa', 'dark', 'gradient', 'forest', 0.62, 0.32, '#60a5fa', 'frosted', 0.36, 'spine'],
    ['Sunset Ribbons', '#fde6c4', '#e5c39c', '#ea580c', 'light', 'gradient', 'sunset', 0.56, 0.28, '#ea580c', 'frosted', 0.38, 'ribbons'],
    ['Aurora Pills', '#131733', '#1c3a5e', '#38bdf8', 'dark', 'gradient', 'aurora', 0.68, 0.28, '#38bdf8', 'liquid', 0.26, 'pills'],
    ['Velvet Cards', '#1f2235', '#312e52', '#a78bfa', 'dark', 'gradient', 'slate', 0.58, 0.36, '#a78bfa', 'frosted', 0.38, 'halo-rings'],
    ['Sakura Dew', '#ffdce9', '#fff1f5', '#f472b6', 'light', 'gradient', 'sakura', 0.58, 0.24, '#f472b6', 'liquid', 0.22, 'koi-glow'],
    ['Ghibli Sky', '#c8ecff', '#dff9ec', '#0ea5e9', 'light', 'gradient', 'sky', 0.52, 0.22, '#0ea5e9', 'liquid', 0.22, 'liquid-wave'],
    ['Matcha Milk', '#dcf2de', '#f9f6e8', '#52b788', 'light', 'gradient', 'matcha', 0.48, 0.3, '#52b788', 'frosted', 0.3, 'paper-lantern'],
    ['Starlight Chibi', '#2d1b4e', '#1b2447', '#c084fc', 'dark', 'gradient', 'starlight', 0.65, 0.3, '#c084fc', 'liquid', 0.28, 'angle-glow'],
    ['Dewdrop Moss', '#c6f6d5', '#e6fffa', '#22c55e', 'light', 'gradient', 'moss', 0.45, 0.2, '#22c55e', 'liquid', 0.18, 'bento-grid'],
    ['Honeycomb Sun', '#fef0c7', '#fde68a', '#f59e0b', 'light', 'gradient', 'honey', 0.48, 0.24, '#f59e0b', 'liquid', 0.22, 'bracket'],
    ['Firefly Hollow', '#10291e', '#1a2614', '#a3e635', 'dark', 'gradient', 'firefly', 0.58, 0.28, '#a3e635', 'liquid', 0.26, 'origami-fold'],
    ['Petal Canopy', '#f5d0fe', '#e0f2fe', '#d946ef', 'light', 'gradient', 'petal', 0.5, 0.2, '#d946ef', 'liquid', 0.2, 'docked'],
  ];
  const themes = specs.map(
    ([title, a, b, color, theme, glass, gradient, blur, tint, accent, glass_style, glass_fill, shelf_style]) => {
      const slug = title.toLowerCase().replaceAll(' ', '-');
      return {
        title,
        slug,
        color,
        palette: 'linear-gradient(140deg,' + a + ',' + b + ')',
        src: './assets/themes/' + slug + '.jpg',
        wall: asset('wall-' + slug + '.webp'),
        look: { theme, glass, gradient, blur, tint, accent },
        desktop: { glass_style, glass_fill, shelf_style },
      };
    },
  );
  const names = ['Owl', 'Cat', 'Dog', 'Fox', 'Sprite', 'Panda', 'Penguin', 'Raccoon', 'Bunny', 'Astro'];
  const designs = [
    'Liquid Drop',
    'Core Ring',
    'Flow Curve',
    'Edge Fold',
    'Infinity Flow',
    'Light Halo',
    'Spiral Core',
    'Beam Circle',
    'Orbit Dot',
    'Fluid X',
    'Wave Motion',
  ];
  const motionNames = ['Instant', 'Calm', 'Fluid', 'Playful'];
  let character = 3,
    design = 0,
    preset = 2,
    behavior = 0,
    delivery = 'push';
  const scene = $('.main-scene'),
    workspace = $('.workspace'),
    lab = $('.motion-lab');
  const climate = $('.climate'),
    stage = $('.stage'),
    hero = $('.hero');
  const slider = (id) => Number($('#' + id).value) / 100;
  const adjust = (id, value) => {
    const input = $('#' + id);
    if (value !== undefined) input.value = Math.round(value * 100);
    input.nextElementSibling.value = input.value + '%';
  };
  function glassValues(t) {
    return {
      tint: 1 - slider('transparency'),
      blur: slider('blur'),
      glass_fill: slider('fill'),
      contrast: slider('contrast'),
      color: t.color,
    };
  }
  function glass(el, t, custom = false) {
    const v = custom ? glassValues(t) : { ...t.look, ...t.desktop, contrast: 0.5 };
    const light = t.look.theme !== 'dark';
    el.style.setProperty('--ink', light ? '#112139' : '#fff');
    el.style.setProperty('--base', light ? '247 250 255' : '9 15 35');
    el.style.setProperty('--glow', t.color);
    el.style.setProperty('--tint', v.tint);
    el.style.setProperty('--frost', v.blur * 30 + 'px');
    el.style.setProperty('--fill', v.glass_fill * 80 + '%');
    el.style.setProperty('--strength', 0.65 + v.contrast * 0.9);
  }
  function resetGlass(t) {
    adjust('transparency', 1 - t.look.tint);
    adjust('blur', t.look.blur);
    adjust('fill', t.desktop.glass_fill);
    adjust('contrast', 0.5);
  }

  // Fade only decoded backgrounds into view. Ignore slow loads after a new hover.
  async function wallpaper(el, src) {
    const wall = $('.wall', el);
    if (wall.dataset.src === src) return;
    wall.dataset.src = src;
    const img = new Image();
    img.src = src;
    try {
      await img.decode();
    } catch {
      delete wall.dataset.src;
      return;
    }
    if (wall.dataset.src !== src) return;
    const old = wall.lastElementChild;
    wall.replaceChildren(...(old ? [old] : []), img);
    img.alt = '';
    if (old && !paused() && preset !== 0) {
      const animation = img.animate([{ opacity: 0 }, { opacity: 1 }], [0, 188, 280, 368][preset]);
      animation.onfinish = () => old.remove();
    } else old?.remove();
  }
  function placeRail(el, t) {
    const rail = $('.rail', el);
    for (const i of [0, 1]) {
      const img = rail.children[i] || new Image();
      img.alt = '';
      img.src = asset('rail-' + t.slug + '-' + i + '.webp');
      if (!img.parentNode) rail.append(img);
    }
    rail.title = t.title + ' sidebar';
  }
  const heroPicker = $('#hero-theme');
  themes.forEach((t, i) => heroPicker.add(new Option(t.title, i)));
  function resetLandscape() {
    delete hero.dataset.themed;
    heroPicker.value = '';
    $('.scenery').style.backgroundImage = '';
  }
  heroPicker.onchange = () => {
    if (!heroPicker.value) resetLandscape();
    else showTheme(Number(heroPicker.value));
  };
  const railPicker = $('#rail-design');
  themes.forEach((t, i) => railPicker.add(new Option(t.title, i)));
  let customRail;
  railPicker.onchange = () => {
    customRail = themes[railPicker.selectedIndex].desktop.shelf_style;
    renderWorkspace();
    drawCard();
  };
  function renderWorkspace() {
    const t = themes[railPicker.selectedIndex];
    placeRail(workspace, t);
    glass(workspace, t);
    wallpaper(workspace, t.wall);
  }

  const shelf = $('.shelf');
  const shelfNames = ['Apps', 'Folders', 'Files', 'Recent'];
  const contents = [
    ['Explorer', 'Code', 'Music', 'Settings'],
    ['Pictures', 'Projects', 'Downloads', 'Music'],
    ['Brief.pdf', 'Notes.txt', 'Cover.png', 'Draft.docx'],
    ['Cover.png', 'Music', 'Brief.pdf', 'Projects'],
  ];
  let shelfOpen = -1;
  const shelfButtons = control('shelves', shelfNames, (i) => openShelf(i === shelfOpen ? -1 : i), -1);
  function openShelf(i) {
    shelfOpen = i;
    press(shelfButtons, shelfButtons[i]);
    shelf.inert = i < 0;
    if (i < 0) return;
    $('h3', shelf).textContent = shelfNames[i];
    $('div', shelf).replaceChildren(
      ...contents[i].map((name, j) => {
        const item = document.createElement('span');
        const idx = i === 0 ? [1, 3, 4, 6][j] : i === 1 ? 1 : 2;
        item.append(art(idx), name);
        return item;
      }),
    );
  }
  all('.rail').forEach((rail) => {
    const expand = (open) => {
      rail.setAttribute('aria-expanded', open);
      rail.setAttribute('aria-label', open ? 'Collapse sidebar' : 'Expand sidebar');
    };
    rail.onpointerenter = (e) => {
      if (e.pointerType === 'mouse') expand(true);
    };
    rail.onpointerleave = (e) => {
      if (e.pointerType === 'mouse') expand(false);
    };
    rail.onblur = () => expand(false);
    rail.onclick = (e) => {
      if (rail.getAttribute('aria-expanded') === 'false') return expand(true);
      if (rail.parentNode === workspace && e.detail) {
        const r = rail.getBoundingClientRect();
        const row = (e.clientY - r.top) / r.height;
        const col = (e.clientX - r.left) / r.width;
        const index =
          railPicker.selectedOptions[0].text === 'Dewdrop Moss'
            ? (row >= 0.5 ? 2 : 0) + Number(col >= 0.5)
            : Math.min(3, Math.floor(row * 4));
        openShelf(index === shelfOpen ? -1 : index);
      }
      expand(false);
    };
  });
  workspace.onpointerdown = (e) => {
    if (!e.target.closest('.shelf,.rail')) openShelf(-1);
  };
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') openShelf(-1);
  });

  const widgets = all('.widget');
  const homes = [
    [0.91, 0.08],
    [0.13, 0.14],
    [0.84, 0.47],
    [0.14, 0.85],
    [0.87, 0.93],
  ];
  function positionWidget(w, x, y) {
    w.style.left = clamp(x) * 100 + '%';
    w.style.top = clamp(y) * 100 + '%';
    w.style.transform = 'translate(-' + clamp(x) * 100 + '%, -' + clamp(y) * 100 + '%)';
  }
  widgets.forEach((w) => {
    let offset;
    w.onpointerdown = (e) => {
      if (!e.isPrimary || e.button !== 0) return;
      const box = w.getBoundingClientRect();
      offset = [e.clientX - box.left, e.clientY - box.top];
      w.setPointerCapture(e.pointerId);
      w.focus({ preventScroll: true });
    };
    function move(x, y) {
      positionWidget(w, x / (workspace.clientWidth - w.offsetWidth), y / (workspace.clientHeight - w.offsetHeight));
    }
    w.onpointermove = (e) => {
      if (!w.hasPointerCapture(e.pointerId)) return;
      const box = workspace.getBoundingClientRect();
      move(e.clientX - box.left - offset[0], e.clientY - box.top - offset[1]);
    };
    w.onkeydown = (e) => {
      const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
      if (!d) return;
      e.preventDefault();
      const a = w.getBoundingClientRect(),
        b = workspace.getBoundingClientRect();
      move(a.left - b.left + d[0] * 5, a.top - b.top + d[1] * 5);
    };
  });
  $('#reset-layout').onclick = () => {
    openShelf(-1);
    widgets.forEach((w, i) => positionWidget(w, ...homes[i]));
  };
  $('#reset-layout').click();

  // Reuse the hero's vector icons, assigning unique paint IDs to each copy.
  let artId = 0;
  function art(i) {
    const tile = all('.strip .art')[i].cloneNode(true);
    const prefix = 'tile' + ++artId + '-';
    tile.innerHTML = tile.innerHTML.replaceAll('id="', 'id="' + prefix).replaceAll('url(#', 'url(#' + prefix);
    return tile;
  }
  function mark(n) {
    const symbol = document.createElement('i');
    symbol.className = 'mark';
    symbol.style.setProperty('--column', n * 10 + '%');
    return symbol;
  }
  // Sample Motion::panel, retreat and follow from crates/motion/src/lib.rs.
  // CSS linear() accepts a sampled easing, including underdamped overshoot.
  function setSprings() {
    if (!CSS.supports('transition-timing-function', 'linear(0, 1)')) return;
    const speed = [1, 1.25, 1, 0.87][preset];
    const elasticity = [0, 0, 1, 1.35][preset];
    function spring(name, omega, damping) {
      const w = omega * speed,
        z = 1 - (1 - damping) * elasticity;
      const duration = (z === 1 ? 7 : 5) / (z * w);
      const freq = w * Math.sqrt(1 - z * z);
      const samples = Array.from({ length: 51 }, (_, i) => {
        const t = (duration * i) / 50;
        if (i === 50) return 1;
        const displacement = freq ? Math.cos(freq * t) + (z * w * Math.sin(freq * t)) / freq : 1 + w * t;
        return (1 - Math.exp(-z * w * t) * displacement).toFixed(5);
      });
      root.style.setProperty('--' + name, (preset ? duration : 0) + 's linear(' + samples.join(',') + ')');
    }
    spring('panel', 15, 0.78);
    spring('retreat', 19, 1);
    spring('follow', 22, 0.82);
  }
  setSprings();
  function togglePanel() {
    const open = !lab.classList.toggle('closed');
    $('.toggle-panel').setAttribute('aria-expanded', open);
    $('.toggle-panel').textContent = open ? 'Close panel' : 'Open panel';
  }
  $('.toggle-panel').onclick = togglePanel;
  for (const dock of all('.mini-dock')) {
    all('.strip .app').forEach((app, i) => {
      const b = document.createElement('button');
      b.setAttribute('aria-label', i ? app.getAttribute('aria-label') : 'Start');
      b.append(i ? art(i) : mark(design));
      b.onclick = () => {
        if (dock.parentNode === lab) togglePanel();
        else view(themes, current);
      };
      dock.append(b);
      if (i && dock.parentNode === lab) $('.launcher-icons').append(art(i));
    });
  }
  control('marks', designs, (i, name) => {
    design = i;
    $('.strip .app .art').replaceChildren(mark(i));
    all('.mini-dock button:first-child').forEach((b) => b.replaceChildren(mark(i)));
    $('.strip .app').title = name;
  }).forEach((b, i) => b.prepend(mark(i)));
  control(
    'presets',
    motionNames,
    (i, name) => {
      preset = i;
      root.dataset.motion = name.toLowerCase();
      setSprings();
      togglePanel();
      drawCard();
    },
    -1,
  );
  press(all('#presets button'), all('#presets button')[preset]);
  root.dataset.motion = 'fluid';

  // The native sheets contain 20 frames in five columns of 160 by 180 pixels.
  const sprites = all('.buddy');
  const dockPet = $('.dock .buddy'),
    pet = $('.stage .buddy'),
    dancer = $('.climate .buddy');
  const timers = new WeakMap();
  function pose(b, i) {
    b.dataset.pose = i;
    b.style.backgroundImage = 'url(' + asset('buddy-' + character + '-' + i + '.webp') + ')';
  }
  function rest(b) {
    clearTimeout(timers.get(b));
    b.style.left = '';
    const lane = b.closest('.runway');
    if (lane) {
      lane.removeAttribute('data-action');
      $('.notice', lane).hidden = true;
    }
    pose(b, b === pet ? behavior : b === dancer ? (slider('beat') ? 1 : 4) : 0);
  }
  function moment(b, n, duration) {
    const x = b.offsetLeft / b.offsetParent.clientWidth;
    rest(b);
    b.style.left = x * 100 + '%';
    pose(b, n);
    timers.set(
      b,
      setTimeout(() => rest(b), duration),
    );
  }
  function deliver(b, kind) {
    if (b === pet) delivery = kind;
    rest(b);
    const lane = b.closest('.runway');
    const notice = $('.notice', lane);
    void lane.offsetWidth;
    lane.dataset.action = kind;
    notice.hidden = false;
    pose(b, kind === 'push' ? 9 : 10);
    timers.set(
      b,
      setTimeout(
        () => {
          pose(b, 13);
          timers.set(
            b,
            setTimeout(() => rest(b), 2400),
          );
        },
        kind === 'push' ? 850 : 660,
      ),
    );
    if (b === pet) drawCard();
  }
  sprites.forEach((b) => {
    let last = -Infinity;
    b.onclick = () => {
      const now = performance.now();
      if (now - last < 420) moment(b, 1, 4000);
      else moment(b, 8, 950);
      last = now;
    };
  });
  const friends = control(
    'friends',
    names,
    (i, name) => {
      character = i;
      sprites.forEach((b) => {
        b.setAttribute('aria-label', 'Pet ' + name + ' or double-click for Bhangra');
        rest(b);
      });
      drawCard();
    },
    -1,
  );
  friends.forEach((b, i) => {
    const portrait = document.createElement('i');
    portrait.style.backgroundPositionX = (i * 100) / 9 + '%';
    b.prepend(portrait);
  });
  const poses = [
    'Patrol',
    'Bhangra',
    'Moonwalk',
    'Breakdance',
    'Chai Break',
    'Crazy Zoomies',
    'Sleepy Nap',
    'Sneaky Tiptoe',
    'Movie Time',
    'Chill Groove',
  ];
  control('poses', poses, (i) => {
    behavior = [0, 1, 2, 3, 4, 5, 6, 7, 11, 12][i];
    rest(pet);
  });
  all('[data-delivery]').forEach((b) => (b.onclick = () => deliver(pet, b.dataset.delivery)));
  $('#hero-message').onclick = () => {
    hideTip();
    deliver(dockPet, 'push');
  };
  $('[data-demo="code"]').onclick = $('#hero-message').onclick;
  setTimeout(() => {
    if (
      !paused() &&
      hero.getBoundingClientRect().bottom > innerHeight / 2 &&
      tip.hidden &&
      dockPet.dataset.pose === '0'
    )
      deliver(dockPet, 'push');
  }, 4200);

  // Stop advancing the sprites when their sections leave the viewport.
  const visible = new Set();
  let frameId = 0,
    lastTick = 0;
  function tick(time) {
    frameId = 0;
    if (paused() || !visible.size) return;
    if (time - lastTick > 40) {
      lastTick = time;
      visible.forEach((b) => {
        const dancing = ['1', '2', '3'].includes(b.dataset.pose);
        const fps = dancing ? 11 + slider('beat') * 12 : 15;
        const frame = Math.floor((time * fps) / 1000) % 20;
        b.style.backgroundPosition = (frame % 5) * 25 + '% ' + (Math.floor(frame / 5) * 100) / 3 + '%';
      });
    }
    frameId = requestAnimationFrame(tick);
  }
  function resume() {
    if (!frameId && !paused() && visible.size) frameId = requestAnimationFrame(tick);
  }
  const observer = new IntersectionObserver((entries) => {
    for (const e of entries) e.isIntersecting ? visible.add(e.target) : visible.delete(e.target);
    resume();
  });
  sprites.forEach((b) => observer.observe(b));
  new MutationObserver(resume).observe(root, { attributes: true, attributeFilter: ['data-paused'] });

  control('time-mode', ['Day', 'Night'], (i) => (climate.dataset.time = i ? 'night' : 'day'));
  control('weather', ['Sunlight', 'Rain', 'Snow'], (i, name) => (climate.dataset.weather = name.toLowerCase()));
  const albums = ['#ff9e76', '#8a96ff', '#32e8be'];
  control('albums', ['Amber', 'Iris', 'Mint'], (i) => climate.style.setProperty('--album', albums[i]), 1).forEach(
    (b, i) => b.style.setProperty('--chip', albums[i]),
  );
  for (let i = 0; i < 56; i++) {
    const flake = document.createElement('i');
    flake.style.left = ((i * 37) % 110) + '%';
    flake.style.animationDelay = -(i * 0.71) + 's';
    flake.style.setProperty('--rate', 0.75 + (i % 9) / 15);
    $('.particles').append(flake);
  }
  for (let i = 0; i < 12; i++) {
    const bar = document.createElement('i');
    bar.style.animationDelay = -(i * 0.13) + 's';
    $('.meter').append(bar);
  }
  function react() {
    const speed = slider('speed'),
      beat = slider('beat');
    climate.style.setProperty('--pace', 10 / (speed || 1) + 's');
    climate.style.setProperty('--playing', speed ? 'running' : 'paused');
    climate.style.setProperty('--beat', beat);
    climate.style.setProperty('--pulse', 1.2 - beat * 0.85 + 's');
    stage.style.setProperty('--pulse', 1.2 - beat * 0.85 + 's');
    rest(dancer);
  }
  for (const el of [hero, climate, lab]) {
    function point(x, y) {
      const depth = paused() ? 0 : el === climate ? slider('depth') * 42 : 17;
      el.style.setProperty('--dx', x * depth + 'px');
      el.style.setProperty('--dy', y * depth + 'px');
      el.style.setProperty('--light-x', (x + 0.5) * 100 + '%');
    }
    el.onpointermove = (e) => {
      const box = el.getBoundingClientRect();
      point((e.clientX - box.left) / box.width - 0.5, (e.clientY - box.top) / box.height - 0.5);
    };
    el.onpointerleave = () => point(0, 0);
  }
  for (const input of all('.range input')) {
    adjust(input.id);
    input.oninput = () => {
      adjust(input.id);
      if (lab.parentNode.contains(input)) {
        for (const el of [lab, scene]) glass(el, themes[selected], true);
      } else react();
      drawCard();
    };
  }
  react();
  $('#reset-glass').onclick = () => {
    resetGlass(themes[selected]);
    $('#fill').oninput();
  };
  function renderTheme(n, keep) {
    const t = themes[n];
    if (keep && scene.dataset.selection !== t.slug) {
      resetGlass(t);
      scene.dataset.selection = t.slug;
    }
    const custom = t.slug === scene.dataset.selection;
    glass(scene, t, custom);
    wallpaper(scene, t.wall);
    placeRail(scene, t);
    if (!keep) return;
    // Show several presets on the first visit. A selection synchronizes all demos.
    const chosen = hero.dataset.themed;
    for (const [el, initial] of [
      [stage, 11],
      [climate, 5],
      [lab, 0],
    ]) {
      const preview = chosen ? t : themes[initial];
      wallpaper(el, preview.wall);
      glass(el, preview, el === lab);
    }
    railPicker.selectedIndex = chosen ? n : 1;
    customRail = undefined;
    renderWorkspace();
    if (hero.dataset.themed) {
      heroPicker.value = String(n);
      $('.scenery').style.backgroundImage = 'linear-gradient(#03091cdd,#03091c80),url(' + t.wall + ')';
      glass(hero, t, custom);
    }
    drawCard();
  }
  // SharePreset v1 excludes local paths, app pins and widget coordinates.
  // Use native defaults for the fields that aren't exposed by this playground.
  const defaults = {
    look: {
      theme: 'dark',
      glass: 'gradient',
      blur: 0.66,
      tint: 0.4,
      gradient: 'eclipse',
      shadows: 100.0,
      corners: 100.0,
      border: 'normal',
      accent: '#ffbc79',
      font: '',
      animations: 'windows',
      style: 'fluid',
      spring_strength: 0.65,
      speed: 'normal',
      marquee: true,
      saving: 'windows',
      album_colour: true,
    },
    bar: {
      edge: 'bottom',
      backing: 'off',
      distance: 8.0,
      order: ['disk', 'memory', 'cpu', 'status', 'pill', 'apps', 'ai'],
      left: [],
      right: [],
      floating_panels: false,
      hide: 'never',
      icon_size: 26.0,
      magnify: true,
      labels: true,
      disk: 'free',
    },
    desktop: {
      shelves: true,
      shelf_style: 'event-horizon',
      wall_kind: 'auto',
      wall_color: 'theme',
      wall_speed: 0.65,
      wall_density: 0.65,
      wall_music: 'subtle',
      wall_weather: true,
      wall_parallax: true,
      widgets: true,
      system_widget: true,
      todo_widget: true,
      recycle_bin: true,
      dim_idle: false,
      opacity: 1.0,
      glass_style: 'liquid',
      glass_fill: 0.34,
      compact_widgets: false,
      sort: 'name',
    },
    companion: {
      enabled: true,
      kind: 'astro',
      size: 1.0,
      dance_speed: 0.75,
      walk: 'auto',
      react_music: true,
      on_music: 'bhangra',
      on_video: 'watch',
      on_work: 'slow',
      on_focus: 'nap',
      delivery: 'push-right',
    },
  };
  const canvas = $('.setup canvas'),
    ctx = canvas.getContext('2d');
  let drawVersion = 0;
  function shareSettings() {
    const t = themes[selected],
      v = glassValues(t);
    return {
      version: 1,
      name: t.title,
      look: {
        ...defaults.look,
        ...t.look,
        blur: v.blur,
        tint: Math.round(v.tint * 100) / 100,
        style: motionNames[preset].toLowerCase(),
      },
      bar: defaults.bar,
      desktop: {
        ...defaults.desktop,
        ...t.desktop,
        shelf_style: customRail ?? t.desktop.shelf_style,
        glass_fill: v.glass_fill,
        wall_speed: slider('speed'),
        wall_music: slider('beat') === 0 ? 'off' : slider('beat') > 0.65 ? 'vivid' : 'subtle',
        wall_parallax: slider('depth') > 0,
      },
      companion: {
        ...defaults.companion,
        kind: names[character].toLowerCase(),
        delivery: delivery === 'push' ? 'push-right' : 'toss-up',
      },
    };
  }
  function feedback(text) {
    $('#feedback').textContent = text;
  }
  async function drawCard() {
    const revision = ++drawVersion;
    const save = $('#save-card');
    save.disabled = true;
    $('textarea').hidden = true;
    feedback('');
    const t = themes[selected],
      cfg = shareSettings();
    const wall = new Image(),
      portrait = new Image();
    wall.src = t.wall;
    portrait.src = asset('portraits.webp');
    try {
      await Promise.all([wall.decode(), portrait.decode()]);
    } catch {
      if (revision === drawVersion) feedback('Card unavailable. You can still copy the code.');
      return;
    }
    if (revision !== drawVersion) return;
    ctx.drawImage(wall, 0, 0, 960, 540);
    const shade = ctx.createLinearGradient(0, 0, 0, 540);
    shade.addColorStop(0, '#050918a0');
    shade.addColorStop(0.4, '#05091830');
    shade.addColorStop(1, '#050918fa');
    ctx.fillStyle = shade;
    ctx.fillRect(0, 0, 960, 540);
    ctx.fillStyle = '#ffffff';
    ctx.font = '600 23px Jakarta, sans-serif';
    ctx.fillText('Mizu   /   Setup Card', 54, 75);
    ctx.font = '700 62px Jakarta, sans-serif';
    ctx.fillText(t.title, 52, 390);
    ctx.font = '500 24px Jakarta, sans-serif';
    ctx.fillText(
      names[character] +
        '    ·    ' +
        motionNames[preset] +
        ' motion    ·    ' +
        Math.round(cfg.look.blur * 100) +
        '% frost    ·    ' +
        Math.round(cfg.desktop.glass_fill * 100) +
        '% fill',
      54,
      458,
    );
    ctx.drawImage(portrait, character * 100, 0, 100, 112, 755, 276, 150, 168);
    save.disabled = false;
  }
  // Match the smooth_setup tEXt chunk read by crates/core/src/preset.rs.
  function embed(png, json) {
    const bytes = new TextEncoder().encode('tEXtsmooth_setup\0' + json);
    const chunk = new Uint8Array(bytes.length + 8);
    const data = new DataView(chunk.buffer);
    data.setUint32(0, bytes.length - 4);
    chunk.set(bytes, 4);
    let crc = 0xffffffff;
    for (const byte of bytes) {
      crc ^= byte;
      for (let i = 0; i < 8; i++) crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
    }
    data.setUint32(bytes.length + 4, ~crc);
    return new Blob([png.slice(0, -12), chunk, png.slice(-12)], { type: 'image/png' });
  }
  $('#save-card').onclick = () => {
    const json = JSON.stringify(shareSettings());
    const filename = 'Mizu-' + themes[selected].slug + '.png';
    try {
      canvas.toBlob((blob) => {
        if (!blob) return feedback('Unable to create PNG. Copy the setup code instead.');
        const a = document.createElement('a');
        a.download = filename;
        const url = URL.createObjectURL(embed(blob, json));
        a.href = url;
        a.click();
        setTimeout(() => URL.revokeObjectURL(url), 30000);
        feedback('Keep the original PNG to preserve its settings.');
      });
    } catch {
      feedback('Open the hosted website to save the PNG, or copy the setup code.');
    }
  };
  $('#copy-code').onclick = async () => {
    const value =
      'MIZU1:' + btoa(JSON.stringify(shareSettings())).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '');
    try {
      await navigator.clipboard.writeText(value);
      feedback('Setup code copied.');
    } catch {
      const field = $('.setup textarea');
      field.hidden = false;
      field.value = value;
      field.select();
      feedback('Copy the selected setup code.');
    }
  };
  for (const i of [0, 1, 9]) {
    const t = themes[i],
      link = document.createElement('a');
    link.href = asset('card-' + t.slug + '.png');
    link.download = 'Mizu-' + t.slug + '-sample.png';
    const img = new Image();
    img.alt = '';
    img.loading = 'lazy';
    img.src = link.href;
    link.append(img, t.title);
    const pair = document.createElement('div');
    const code = document.createElement('a');
    code.href = asset('card-' + t.slug + '.txt');
    code.download = 'Mizu-' + t.slug + '.txt';
    code.textContent = 'Code ↓';
    pair.append(link, code);
    $('#samples').append(pair);
  }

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
    if (keep && scene.dataset.selection) hero.dataset.themed = 'true';
    clearTimeout(hoverTimer);
    if (keep) selected = n;
    current = n;
    const theme = themes[n];
    $('#scene-name').textContent = theme.title;
    $('#count').textContent = count(n, themes);
    renderTheme(n, keep);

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
    button.onclick = () => {
      showTheme(n);
    };
    $('#theme-list').append(button);
    return button;
  });
  $('#theme-list').onpointerleave = () => showTheme(selected, false);
  showTheme(0);
  friends[character].click();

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
  all('#theme-list, .tabs, .choices[role], .swatches').forEach(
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
  function expandTarget() {
    if (location.hash === '#compare') $('#compare').open = true;
    if (location.hash === '#shortcuts') $('#shortcuts details').open = true;
  }
  expandTarget();
  addEventListener('hashchange', expandTarget);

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
        if (!asset || !/^sha256:[a-f0-9]{64}$/.test(asset.digest) || !(asset.size > 0))
          throw Error('Incomplete release');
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
