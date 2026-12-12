// Dial ticks, simulated live values, OS-aware download button, copy button.
(() => {
  const NS = "http://www.w3.org/2000/svg";
  const el = (n, a) => { const e = document.createElementNS(NS, n); for (const k in a) e.setAttribute(k, a[k]); return e; };
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

  // Main dial: 60 minute ticks, numerals at the quarters.
  const ticks = document.getElementById("ticks");
  if (ticks) {
    for (let i = 0; i < 60; i++) {
      const a = (i * 6 * Math.PI) / 180, major = i % 5 === 0, r1 = 176, r2 = major ? 160 : 168;
      ticks.append(el("line", { x1: 200 + r1 * Math.sin(a), y1: 200 - r1 * Math.cos(a), x2: 200 + r2 * Math.sin(a), y2: 200 - r2 * Math.cos(a), class: major ? "major" : "" }));
    }
    [["XII", 0], ["III", 90], ["VI", 180], ["IX", 270]].forEach(([t, d]) => {
      const a = (d * Math.PI) / 180, txt = el("text", { x: 200 + 146 * Math.sin(a), y: 200 - 146 * Math.cos(a) });
      txt.textContent = t; ticks.append(txt);
    });
  }
  // Subdials: a 270° arc of ticks from -135° to +135°.
  document.querySelectorAll(".sub-ticks").forEach(g => {
    for (let i = 0; i <= 10; i++) {
      const a = ((-135 + i * 27) * Math.PI) / 180, r2 = i % 5 ? 37 : 34;
      g.append(el("line", { x1: 41 * Math.sin(a), y1: -41 * Math.cos(a), x2: r2 * Math.sin(a), y2: -r2 * Math.cos(a) }));
    }
  });

  // Simulated readings: a gentle random walk, clearly labeled as simulated in the caption.
  const state = { cpu: 12, mem: 61, ping: 14, bat: 87, net: 1.2 };
  const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
  const fmt = { cpu: v => `${Math.round(v)}%`, mem: v => `${Math.round(v)}%`, ping: v => `${Math.round(v)} ms`, bat: v => `${Math.round(v)}%` };
  const frac = { cpu: v => v / 100, mem: v => v / 100, ping: v => clamp(v / 80, 0, 1), bat: v => v / 100 };
  const paint = () => {
    document.querySelectorAll(".sub").forEach(g => {
      const k = g.dataset.k, v = state[k];
      g.querySelector(".sub-v").textContent = fmt[k](v);
      g.querySelector(".hand").style.transform = `rotate(${-135 + 270 * frac[k](v)}deg)`;
    });
    const set = (k, t) => document.querySelectorAll(`[data-live="${k}"]`).forEach(n => (n.textContent = t));
    set("cpu", fmt.cpu(state.cpu)); set("mem", fmt.mem(state.mem)); set("ping", fmt.ping(state.ping));
    set("net", `${state.net.toFixed(1)}M`);
    set("clock", new Date().toLocaleTimeString([], { weekday: "short", hour: "numeric", minute: "2-digit" }));
  };
  const step = () => {
    state.cpu = clamp(state.cpu + (Math.random() - .45) * 9, 3, 78);
    state.mem = clamp(state.mem + (Math.random() - .5) * 2, 52, 74);
    state.ping = clamp(state.ping + (Math.random() - .5) * 6, 9, 42);
    state.bat = clamp(state.bat - .05, 20, 100);
    state.net = clamp(state.net + (Math.random() - .5) * .8, .1, 9.8);
    paint();
  };
  paint();
  if (!still) setInterval(step, 1600);

  // Seconds hand: real time, smooth sweep like an automatic movement.
  const sec = document.getElementById("seconds");
  if (sec) {
    const tick = () => {
      const d = new Date(), s = d.getSeconds() + (still ? 0 : d.getMilliseconds() / 1000);
      sec.style.transform = `rotate(${s * 6}deg)`;
      requestAnimationFrame(tick);
    };
    still ? setInterval(tick, 1000) : requestAnimationFrame(tick);
  }

  // Primary download follows the visitor's OS.
  const ua = navigator.userAgent, os = /Windows/i.test(ua) ? "win" : /Linux|X11/i.test(ua) && !/Android/i.test(ua) ? "linux" : "mac";
  const btn = document.getElementById("primary-dl");
  if (btn && os !== "mac") {
    btn.href = btn.dataset[os];
    document.getElementById("primary-label").textContent = os === "win" ? "Download for Windows" : "Download for Linux";
  }
  document.querySelector(`.plat[data-os="${os}"]`)?.classList.add("mine");

  document.querySelectorAll(".copy").forEach(b => b.addEventListener("click", async () => {
    try { await navigator.clipboard.writeText(document.getElementById(b.dataset.copy).textContent); b.textContent = "Copied"; }
    catch { b.textContent = "Select and copy"; }
    setTimeout(() => (b.textContent = "Copy"), 1800);
  }));
})();

// Demo: chevron reveals hidden menu bar icons.
(() => {
  const bar = document.querySelector(".menubar"), chev = document.getElementById("mb-chev");
  chev?.addEventListener("click", () => { const o = bar.classList.toggle("open"); chev.setAttribute("aria-expanded", o); chev.setAttribute("aria-label", o ? "Hide menu bar icons" : "Reveal hidden menu bar icons"); });
})();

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
  if (!q) return;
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
    if (e.key === "ArrowDown") { sel = Math.min(sel + 1, shown.length - 1); render(); e.preventDefault(); }
    else if (e.key === "ArrowUp") { sel = Math.max(sel - 1, 0); render(); e.preventDefault(); }
    else if (e.key === "Enter" && shown[sel]) run(shown[sel]);
  });
  addEventListener("keydown", e => { if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") { e.preventDefault(); q.focus(); q.scrollIntoView({ block: "center", behavior: "smooth" }); } });
  render();
})();
