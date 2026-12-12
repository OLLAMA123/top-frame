const select = (selector, root = document) => root.querySelector(selector);
const selectAll = (selector, root = document) => [...root.querySelectorAll(selector)];

const primary = select('#primary-dl');
const platform = navigator.userAgent;
if (/Windows/i.test(platform)) {
  primary.href = primary.dataset.win;
  select('#primary-label').textContent = 'Download for Windows';
} else if (/Linux|X11/i.test(platform) && !/Android/i.test(platform)) {
  primary.href = primary.dataset.linux;
  select('#primary-label').textContent = 'Download for Linux';
} else if (/Android|iPhone|iPad|iPod/i.test(platform) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1)) {
  primary.href = '#download';
  select('#primary-label').textContent = 'See download options';
}

const copy = select('.copy');
copy.hidden = false;
let copyTimer;
copy.addEventListener('click', async () => {
  const command = document.getElementById(copy.dataset.copy);
  try {
    await navigator.clipboard.writeText(command.textContent);
    copy.textContent = 'Copied';
  } catch {
    const selection = getSelection();
    selection.selectAllChildren(command);
    copy.textContent = 'Selected';
  }
  clearTimeout(copyTimer);
  copyTimer = setTimeout(() => { copy.textContent = 'Copy'; }, 1800);
});

const chevron = select('#mb-chev');
const menuIcons = select('#mb-hidden');
chevron.hidden = false;
chevron.addEventListener('click', () => {
  const reveal = menuIcons.hidden;
  menuIcons.hidden = !reveal;
  chevron.setAttribute('aria-expanded', String(reveal));
  chevron.setAttribute('aria-label', reveal ? 'Hide menu bar icons' : 'Reveal hidden menu bar icons');
});

const drawer = select('#feature-drawer');
if (typeof drawer.showModal === 'function') {
  const title = select('#drawer-title');
  const shot = select('#drawer-shot');
  const more = select('#drawer-more');
  const number = select('#drawer-number');
  const description = select('#drawer-desc');
  const explorer = select('#explorer');
  const spots = selectAll('.hotspot');
  let opener;

  const openFeature = (link) => {
    const id = link.dataset.zone;
    const article = document.getElementById('zone-' + id);
    title.textContent = select('h3', article).textContent;
    description.textContent = select('p', article).textContent;
    number.textContent = 'Feature ' + id.padStart(2, '0') + ' / ' + spots.length;
    shot.alt = 'Top Frame app screenshot for ' + title.textContent;
    shot.src = select('a', article).href;
    more.hash = article.dataset.module;
    opener = link;
    drawer.showModal();
  };

  selectAll('[data-zone]', explorer).forEach(link => {
    link.setAttribute('aria-haspopup', 'dialog');
    const spot = spots[Number(link.dataset.zone) - 1];
    link.addEventListener('click', event => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      openFeature(link);
    });
    for (const type of ['pointerenter', 'focus']) link.addEventListener(type, () => spot.classList.add('highlighted'));
    for (const type of ['pointerleave', 'blur']) link.addEventListener(type, () => spot.classList.remove('highlighted'));
  });

  drawer.addEventListener('click', event => {
    if (event.target === drawer && event.clientX < drawer.getBoundingClientRect().left) drawer.close();
  });
  drawer.addEventListener('close', () => {
    shot.removeAttribute('src');
    opener?.focus({ preventScroll: true });
  });
  more.addEventListener('click', event => {
    const item = document.getElementById(more.hash.slice(1));
    if (!item) return;
    event.preventDefault();
    drawer.close();
    opener = null;
    item.open = true;
    item.scrollIntoView();
    select('summary', item).focus({ preventScroll: true });
  });
  document.documentElement.classList.add('js');
}

const galleryShot = select('#gallery-shot');
const galleryCaption = select('#gallery-caption');
const galleryLinks = selectAll('.gallery-list a');
galleryLinks.forEach(link => link.addEventListener('click', event => {
  if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
  event.preventDefault();
  if (link.hasAttribute('aria-current')) return;
  select('.gallery-list [aria-current]')?.removeAttribute('aria-current');
  link.setAttribute('aria-current', 'true');
  const label = link.textContent.trim();
  galleryShot.classList.remove('swap');
  galleryShot.src = link.href;
  galleryShot.alt = 'Top Frame screenshot: ' + label;
  galleryCaption.textContent = label;
}));
galleryShot.addEventListener('load', () => galleryShot.classList.add('swap'));

// Demo: a command palette with the app's real commands; running one only describes what it does.
(() => {
  const cmds = [
    ["Keep awake for 1 hour", "Power", "Your Mac stays awake for 60 minutes, then sleeps as usual."],
    ["Run a speed test", "Network", "Measures download, upload and latency under load, then grades bufferbloat."],
    ["Copy IP address", "Network", "Copies your local IP address to the clipboard."],
    ["Switch DNS to Cloudflare", "Network", "Points DNS at 1.1.1.1 through macOS's own administrator prompt."],
    ["Flush DNS cache", "Network", "Clears the macOS resolver cache."],
    ["Reveal all menu bar icons", "Menu bar", "Shows every hidden icon until you hide them again."],
    ["Open Processes", "Dashboard", "Jumps to the process list, sorted by CPU."],
    ["Start Focus mode", "Modes", "Applies the Focus preset: fewer modules, quieter alerts."],
    ["Charge to 100% once", "Power", "Lifts the charge limit for one full charge before a trip."],
    ["Pause menu bar updates", "Menu bar", "Freezes every value and marks it as paused."],
  ];
  const q = document.getElementById("pal-q"), list = document.getElementById("pal-list"), out = document.getElementById("pal-out");
  q.closest('.pal').hidden = false;
  let sel = 0, shown = cmds;
  const render = () => {
    const t = q.value.trim().toLowerCase();
    shown = cmds.filter(c => (c[0] + " " + c[1]).toLowerCase().includes(t)).slice(0, 6);
    sel = Math.min(sel, Math.max(0, shown.length - 1));
    list.replaceChildren(...(shown.length ? shown.map((c, i) => {
      const li = document.createElement("li"), b = document.createElement("button");
      b.type = "button"; b.innerHTML = `<span></span><small></small>`; b.firstChild.textContent = c[0]; b.lastChild.textContent = c[1];
      b.addEventListener("click", () => run(c)); if (i === sel) li.className = "sel"; li.append(b); return li;
    }) : [Object.assign(document.createElement("li"), { className: "empty", textContent: "No command matches. Try “dns” or “awake”." })]));
  };
  const run = c => { out.textContent = `Demo: ${c[2]}`; };
  q.addEventListener("input", () => { sel = 0; render(); });
  q.addEventListener("keydown", e => {
    if (e.key === "ArrowDown" && shown.length) { sel = Math.min(sel + 1, shown.length - 1); render(); e.preventDefault(); }
    else if (e.key === "ArrowUp") { sel = Math.max(sel - 1, 0); render(); e.preventDefault(); }
    else if (e.key === "Enter" && shown[sel]) run(shown[sel]);
  });
  addEventListener("keydown", e => { if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") { e.preventDefault(); q.focus(); q.scrollIntoView({ block: "center", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "instant" : "smooth" }); } });
  render();
})();

const motion = matchMedia('(min-width: 54rem) and (min-height: 36rem) and (prefers-reduced-motion: no-preference)');
const ring = select('.hero-ring');
const heroVisibility = new IntersectionObserver(([entry]) => {
  ring.classList.toggle('sway', entry.isIntersecting);
});
const approach = new IntersectionObserver(entries => {
  if (!motion.matches || !entries.some(entry => entry.isIntersecting)) return;
  approach.disconnect();
  import('./motion.js').then(module => module.startMotion(motion)).catch(() => {});
}, { rootMargin: '0px 0px -55% 0px' });

function watchScenes() {
  approach.disconnect();
  heroVisibility.disconnect();
  ring.classList.remove('sway');
  if (motion.matches && !navigator.connection?.saveData) {
    heroVisibility.observe(ring);
    approach.observe(select('#movement'));
    approach.observe(select('#assembly'));
    approach.observe(select('.portal'));
  }
}
watchScenes();
motion.addEventListener('change', watchScenes);
