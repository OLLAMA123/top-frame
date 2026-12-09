cask "top-frame" do
  version "0.19.1"
  sha256 "0811e3d765e4b1ee1bf5fbaaa0741ba82c15e78e2e1730da63534d7a4bcc3168"

  url "https://github.com/OLLAMA123/top-frame/releases/download/v#{version}/Top-Frame-#{version}-macOS.dmg"
  name "Top Frame"
  desc "One tiny menu bar app: hide icons, monitor every stat, watch your network"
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
    "~/Library/Application Support/io.github.ollama123.barwatch",
    "~/Library/Caches/io.github.ollama123.barwatch",
    "~/Library/Preferences/io.github.ollama123.barwatch.plist",
    "~/Library/WebKit/io.github.ollama123.barwatch",
  ]
end
