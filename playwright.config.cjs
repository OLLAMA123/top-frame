const { defineConfig } = require("@playwright/test");

module.exports = defineConfig({
  testDir: "tests",
  use: {
    baseURL: "http://127.0.0.1:8791",
    channel: process.env.TOPFRAME_TEST_BROWSER || undefined,
  },
  webServer: {
    command: "python3 -m http.server --bind 127.0.0.1 --directory ui 8791",
    url: "http://127.0.0.1:8791",
  },
});
