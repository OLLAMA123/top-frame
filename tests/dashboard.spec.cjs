const { test, expect } = require("@playwright/test");

test("DVR renders byte memory, event scrubber and history charts", async ({ page }) => {
  await page.goto("/index.html#mock-dvr");
  await expect(page.getByRole("tab", { name: "DVR" })).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("slider", { name: "History time" })).toBeVisible();
  await expect(page.getByText("Memory", { exact: true }).last()).toBeVisible();
  await expect(page.getByText("45.0 GB")).toBeVisible();
  await expect(page.getByText("System power · 24 hours")).toBeVisible();
  await page.getByRole("combobox", { name: "Incident report format" }).selectOption("json");
  await page.getByRole("button", { name: "Export incident report" }).click();
  await expect(page.getByText("Incident report exported")).toBeVisible();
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
