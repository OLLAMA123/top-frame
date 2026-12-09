cask "top-frame" do
  version "0.16.0"
  sha256 :no_check

  url "https://github.com/OLLAMA123/top-frame/releases/download/v#{version}/Top-Frame-#{version}-macOS.dmg"
  name "Top Frame"
  desc "Menu bar app to hide icons, monitor your Mac and watch your network"
  homepage "https://github.com/OLLAMA123/top-frame"

  livecheck do
    url :url
    strategy :github_latest
  end

  auto_updates true
  depends_on macos: ">= :monterey"

  app "Top Frame.app"

  zap trash: [
    "~/Library/Application Support/io.github.ollama123.barwatch",
    "~/Library/Preferences/io.github.ollama123.barwatch.plist",
    "~/Library/Caches/io.github.ollama123.barwatch",
    "~/Library/WebKit/io.github.ollama123.barwatch",
  ]
end
