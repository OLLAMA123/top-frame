const { test, expect } = require("@playwright/test");

test("system history renders byte memory, event scrubber and charts", async ({ page }) => {
  await page.goto("/index.html#mock-settings");
  await page.getByRole("button", { name: "System history" }).click();
  await expect(page.getByRole("slider", { name: "History time" })).toBeVisible();
  await expect(page.getByText("Memory", { exact: true }).last()).toBeVisible();
  await expect(page.getByText("45.0 GB")).toBeVisible();
  await expect(page.getByText("System power · 24 hours")).toBeVisible();
  await page.getByRole("combobox", { name: "Incident report format" }).selectOption("json");
  await page.getByRole("button", { name: "Export incident report" }).click();
  await expect(page.getByText("Incident report exported")).toBeVisible();
});

test("an app code writes a bridge locally", async ({ page }) => {
  await page.goto("/index.html#mock-settings");
  await page.getByRole("button", { name: "Plugins" }).click();
  await page.getByRole("textbox", { name: "Plugin source" }).fill("kiosk");
  await page.getByRole("button", { name: "Install", exact: true }).click();
  await expect(page.getByText("Kiosk installed disabled")).toBeVisible();
});

test("settings points at the developer guide", async ({ page }) => {
  await page.goto("/index.html#mock-settings");
  await page.getByRole("button", { name: "Plugins" }).click();
  await expect(page.getByRole("button", { name: "App guide" })).toBeVisible();
});

test("a plugin can be pasted as JSON", async ({ page }) => {
  await page.goto("/index.html#mock-settings");
  await page.getByRole("button", { name: "Plugins" }).click();
  const area = page.getByRole("textbox", { name: "Plugin JSON to paste" });
  await expect(area).toBeHidden();
  await page.getByRole("button", { name: "Paste plugin" }).click();
  await expect(area).toBeVisible();
  await area.fill('{"id":"kiosk","name":"Kiosk","entry":"kiosk.sh","script":"kiosk state"}');
  await page.getByRole("button", { name: "Install pasted plugin" }).click();
  await expect(page.getByText("Kiosk installed disabled")).toBeVisible();
});

test("network tools rank DNS and show configured TLS target", async ({ page }) => {
  await page.goto("/index.html#mock-net");
  await page.getByRole("button", { name: "Benchmark DNS" }).click();
  await expect(page.getByText("Ranked 3 resolvers")).toBeVisible();
  await expect(page.getByText("Cloudflare · 1.1.1.1 · fastest", { exact: true })).toBeVisible();
  await expect(page.getByRole("textbox", { name: "Configured HTTPS target" })).toHaveValue("https://1.1.1.1/");
  await page.getByRole("button", { name: "Show active connections" }).click();
  await expect(page.getByText(/Xcode · 9921 · TCP/)).toBeVisible();
});

test("process controls offer guarded signal and priority actions", async ({ page }) => {
  await page.goto("/index.html#mock-proc");
  await page.getByRole("button", { name: /More actions for/ }).first().click();
  await expect(page.locator("#p-proc").getByRole("button", { name: "Pause" }).first()).toBeVisible();
  await expect(page.getByRole("button", { name: "TERM" }).first()).toBeVisible();
  await expect(page.getByRole("button", { name: "KILL" }).first()).toBeVisible();
  await expect(page.getByRole("button", { name: "Set priority" }).first()).toBeVisible();
});

test("theme gallery install selects installed theme", async ({ page }) => {
  await page.goto("/index.html?theme-test=1#mock-settings");
  await page.getByRole("button", { name: "Appearance" }).click();
  await page.getByRole("button", { name: "Browse themes" }).click();
  await page.getByRole("button", { name: "Install" }).first().click();
  await expect.poll(() => page.evaluate(() => document.documentElement.dataset.theme)).toBe("nord-light");
});

test("keyboard tabs remain reachable with large text and reduced motion", async ({ page }) => {
  await page.setViewportSize({ width: 440, height: 700 });
  await page.emulateMedia({ colorScheme: "dark", reducedMotion: "reduce", contrast: "more" });
  await page.addInitScript(() => localStorage.setItem("bw-textsize", "200"));
  await page.goto("/index.html#mock");
  await expect(page.locator("html")).toHaveClass(/large-text/);
  await expect(page.locator(".app")).toHaveCSS("animation-name", "none");
  const overview = page.getByRole("tab", { name: "Overview" });
  await overview.focus();
  await overview.press("ArrowRight");
  await expect(page.getByRole("tab", { name: "Network" })).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("button", { name: "Benchmark DNS" })).toBeVisible();
});

test("command palette finds a running menu bar app", async ({ page }) => {
  await page.goto("/index.html#mock");
  await page.keyboard.press("Meta+k");
  await page.getByRole("textbox", { name: "Search commands" }).fill("Xcode");
  await expect(page.getByRole("option", { name: /Xcode/ })).toBeVisible();
});

for (const value of ["{}", "[{}]", '[{"t":1,"d":null,"u":3}]', '"null"']) {
  test(`malformed speed history cannot break Tools: ${value}`, async ({ page }) => {
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.addInitScript((v) => localStorage.setItem("bw-speed", v), value);
    await page.goto("/index.html#mock-net");
    await expect(page.getByRole("button", { name: "Run speed test" })).toBeVisible();
    await expect(page.getByText("Recent results")).toHaveCount(0);
    expect(errors).toEqual([]);
  });
}

test("network tools start with a host and apply the fastest DNS preset", async ({ page }) => {
  await page.goto("/index.html#mock-net");
  await expect(page.getByRole("textbox", { name: "Host", exact: true })).toHaveValue("example.com");
  await page.getByRole("button", { name: "Benchmark DNS" }).click();
  await page.getByRole("button", { name: "Use fastest" }).click();
  await expect(page.getByText("Fastest resolver selected")).toBeVisible();
});

test("flushing DNS reports success when the command answers null", async ({ page }) => {
  await page.goto("/index.html#mock-net");
  await page.getByRole("button", { name: "Flush DNS cache" }).click();
  await expect(page.getByText("DNS cache flushed")).toBeVisible();
});

test("process actions sit behind More and priority rejects raising", async ({ page }) => {
  await page.goto("/index.html#mock-proc");
  const proc = page.locator("#p-proc");
  await expect(proc.getByRole("button", { name: "Pause" }).first()).toBeHidden();
  await proc.getByRole("button", { name: /More actions for/ }).first().click();
  await expect(proc.getByRole("button", { name: "Pause" }).first()).toBeVisible();
  const input = page.getByRole("spinbutton", { name: /Priority for/ }).first();
  await expect(input).toHaveAttribute("min", "0");
  await input.fill("-5");
  await page.getByRole("button", { name: "Set priority" }).first().click();
  await expect(page.getByText(/Enter a priority from 0 to 20/)).toBeVisible();
});

test("system history power card has an icon", async ({ page }) => {
  await page.goto("/index.html#mock-settings");
  await page.getByRole("button", { name: "System history" }).click();
  await expect(page.locator("#tf-icon-bolt")).toHaveCount(1);
});

test("quiet hours can end at midnight", async ({ page }) => {
  await page.goto("/index.html#mock-settings");
  await page.getByRole("button", { name: "Alerts" }).click();
  await expect(page.locator("select option", { hasText: "24:00 (midnight)" })).toHaveCount(1);
});

test("settings search does not build live sections per keystroke", async ({ page }) => {
  await page.goto("/index.html#mock-settings");
  const find = page.getByRole("searchbox", { name: "Search settings" });
  await find.fill("ping");
  await expect(page.getByRole("heading", { name: "Search" })).toBeVisible();
  await find.fill("plugins");
  await expect(page.getByRole("button", { name: "Plugins ›" })).toBeVisible();
});

test("network history updates missed replies in a single reusable SVG path", async ({ page }) => {
  await page.route("**/mock.js", async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, body: `${await response.text()}
      const invoke = window.__TAURI__.core.invoke;
      window.__TAURI__.core.invoke = async (name, args) => {
        const result = await invoke(name, args);
        if (args?.cmd === "dash") result.ping.targets[0].hist = window.testPingHistory || [null, 20, null];
        return result;
      };` });
  });
  await page.goto("/index.html#mock-net");
  const marks = page.locator("#p-net .spark path.marks").first();
  await expect(marks).toHaveAttribute("d", "M176.0 29V40M180.0 29V40");
  const original = await marks.elementHandle();
  await page.evaluate(() => { window.testPingHistory = [10, 20, 30]; return window.__reopen(); });
  await expect(marks).toHaveAttribute("d", "");
  expect(await original.evaluate((node) => node.isConnected)).toBe(true);
});

test("filtering processes reuses the most recent sample", async ({ page }) => {
  await page.goto("/index.html#mock-proc");
  const filter = page.getByRole("searchbox", { name: "Filter processes by name" });
  await expect(filter).toBeVisible();
  await page.evaluate(() => {
    window.__procCalls = 0;
    const invoke = window.__TAURI__.core.invoke;
    window.__TAURI__.core.invoke = (name, args) => {
      if (args && args.cmd === "procs") window.__procCalls++;
      return invoke(name, args);
    };
  });
  await filter.fill("Xcode");
  await expect(page.locator("#proc-live").getByText("Xcode").first()).toBeVisible();
  await expect(page.locator("#proc-live").getByText("WindowServer")).toHaveCount(0);
  expect(await page.evaluate(() => window.__procCalls)).toBe(0);
});

test("slow process samples do not overlap", async ({ page }) => {
  await page.goto("/index.html#mock");
  await page.evaluate(() => {
    window.__procCalls = 0;
    const invoke = window.__TAURI__.core.invoke;
    window.__TAURI__.core.invoke = (name, args) => {
      if (args && args.cmd === "procs") {
        window.__procCalls++;
        return new Promise((resolve) => setTimeout(() => resolve(invoke(name, args)), 3500));
      }
      return invoke(name, args);
    };
  });
  await page.getByRole("tab", { name: "Processes" }).click();
  await page.waitForTimeout(2600);
  expect(await page.evaluate(() => window.__procCalls)).toBe(1);
  await expect(page.getByRole("searchbox", { name: "Filter processes by name" })).toBeVisible();
});

test("simple view offers swap, thermal, disk I/O and VPN tiles", async ({ page }) => {
  await page.addInitScript(() => { localStorage.setItem("bw-view", "simple"); localStorage.setItem("bw-tiles", "swap,thermal,diskio,vpn"); });
  await page.goto("/index.html#mock");
  for (const label of ["Swap", "Thermal", "Disk I/O", "VPN"]) await expect(page.locator(".tile small", { hasText: label })).toBeVisible();
  await expect(page.locator(".tile", { hasText: "Thermal" })).toContainText("Fair");
});

test("DNS latency rows switch to a public resolver in one click", async ({ page }) => {
  await page.goto("/index.html#mock-net");
  await page.getByRole("button", { name: "Use 1.1.1.1 as DNS" }).click();
  await expect(page.getByText("DNS: cloudflare")).toBeVisible();
});

test("hide icons keeps unsorted apps visible and hides only the picked ones", async ({ page }) => {
  await page.goto("/index.html#mock-settings");
  await page.getByRole("button", { name: "Hide icons" }).click();
  const lanes = page.locator(".lanes .lane");
  await expect(lanes.nth(0).getByText("Tailscale")).toBeVisible(); // unsorted: Visible while "Keep other apps visible" is on
  await expect(lanes.nth(2).getByText("Spotify")).toBeVisible();
  await lanes.nth(0).locator(".achip", { hasText: "Tailscale" }).getByRole("button", { name: /^Move to / }).click();
  await expect(lanes.nth(1).getByText("Tailscale")).toBeVisible();
});
