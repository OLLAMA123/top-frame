cask "top-frame" do
  version "2.5.5"
  sha256 "75eed0ba5168d8dc2b62065a28702ca1749fa80ec084a05b0227ba7217dff0ce"

  url "https://github.com/OLLAMA123/top-frame/releases/download/v#{version}/Top-Frame-#{version}-macOS.dmg"
  name "Top Frame"
  desc "Hides menu bar icons and monitors system stats, network and ping"
  homepage "https://github.com/OLLAMA123/top-frame"

  livecheck do
    url :url
    strategy :github_latest
  end

  auto_updates true
  depends_on macos: :monterey

  app "Top Frame.app"

  # The app is ad-hoc signed, not notarized. Clear the download quarantine so Gatekeeper does not
  # block the first launch ("Top Frame is damaged" / "cannot be opened").
  # Homebrew 7 uses the postflight_steps DSL for install steps; `run` is the same command as
  # `system_command`.
  postflight_steps do
    run "/usr/bin/xattr",
        args: ["-dr", "com.apple.quarantine", "{{appdir}}/Top Frame.app"],
        sudo: false
  end

  zap trash: [
    "~/Library/Application Support/io.github.ollama123.topframe",
    "~/Library/Caches/io.github.ollama123.topframe",
    "~/Library/Preferences/io.github.ollama123.topframe.plist",
    "~/Library/WebKit/io.github.ollama123.topframe",
  ]
end
