const { test, expect } = require("@playwright/test");

test("system history renders byte memory, event scrubber and charts", async ({ page }) => {
  await page.goto("/index.html#mock-settings");
  await page.getByRole("button", { name: "System history" }).click();
  await expect(page.getByRole("slider", { name: "History time" })).toBeVisible();
  await expect(page.getByText("Memory", { exact: true }).last()).toBeVisible();
  await expect(page.getByText("45.0 GB")).toBeVisible();
  await expect(page.getByText("System power · 24 hours")).toBeVisible();
  await expect.poll(() => page.locator(".history-mark").first().evaluate((e) => e.offsetHeight)).toBeGreaterThan(0);
  await expect(page.locator("#tf-icon-bolt path")).toHaveCount(1);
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
  await page.getByRole("button", { name: "Use fastest" }).click();
  await expect(page.getByText("Fastest resolver selected")).toBeVisible();
  await expect(page.getByRole("textbox", { name: "Host", exact: true })).toHaveValue("example.com");
  await expect(page.getByRole("textbox", { name: "Configured HTTPS target" })).toHaveValue("https://1.1.1.1/");
  await page.getByRole("button", { name: "Show active connections" }).click();
  await expect(page.getByText(/Xcode · 9921 · TCP/)).toBeVisible();
});

test("process controls offer guarded signal and priority actions", async ({ page }) => {
  await page.goto("/index.html#mock-proc");
  await expect(page.getByRole("button", { name: "Pause" }).first()).toBeVisible();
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


test("invalid speed history does not break tools and valid results survive", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("bw-speed", JSON.stringify([null, {}, { t: 1, d: "bad", u: 4 }, { t: 1, d: 120, u: 30 }])));
  await page.goto("/index.html#mock-tools");
  await expect(page.getByText("Recent results")).toBeVisible();
  await expect(page.getByText(/↓ 120 · ↑ 30 Mbit\/s/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Check for updates" })).toBeVisible();
});

test("clocks update after settings change and recover from a failed read", async ({ page }) => {
  await page.goto("/index.html#mock");
  const clocks = page.locator(".card").filter({ has: page.locator(".ct", { hasText: /^Clocks$/ }) });
  await expect(clocks.getByText("Tokyo")).toBeVisible();
  await page.evaluate(async () => {
    const invoke = window.__TAURI__.core.invoke;
    const settings = await invoke("rpc", { cmd: "settings_get" });
    settings.clocks = ["Pacific/Honolulu"];
    await invoke("rpc", { cmd: "settings_set", args: { settings } });
  });
  await expect(clocks.getByText("Honolulu")).toBeVisible({ timeout: 8000 });
  await expect(clocks.getByText("Tokyo")).toHaveCount(0);
  await page.evaluate(() => {
    const original = window.__TAURI__.core.invoke; let fail = true;
    window.__TAURI__.core.invoke = async (name, args) => {
      if (args?.cmd === "settings_get" && fail) { fail = false; throw new Error("offline"); }
      return original(name, args);
    };
  });
  await expect(clocks).toBeHidden({ timeout: 8000 });
  await expect(clocks.getByText("Honolulu")).toBeVisible({ timeout: 4000 });
});

test("dashboard uses the backend selected ping target", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("bw-view", "simple"));
  await page.goto("/index.html#mock");
  await page.evaluate(() => {
    const original = window.__TAURI__.core.invoke;
    window.__TAURI__.core.invoke = async (name, args) => {
      const result = await original(name, args);
      if (args?.cmd === "dash") { result.best_ping_target = result.ping.targets[1].host; result.ping.targets[1].last = 42; }
      return result;
    };
  });
  await expect(page.locator("#status-txt")).toHaveText("42 ms");
  await expect(page.getByText(/8\.8\.8\.8 · .*% loss/)).toBeVisible();
});
