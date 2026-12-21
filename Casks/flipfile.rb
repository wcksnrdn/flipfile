cask "flipfile" do
  arch arm: "aarch64", intel: "x64"

  version "0.17.0"
  sha256 arm:   "3a33c91655e9455fa44b649cb7e205abd043bdae5b73787ffee9e26423300c4d",
         intel: "170a6f48dde32790bd3d2651d16315db53e1fa5976fbd4ad8d4c8b0155dface2"

  url "https://github.com/wcksnrdn/flipfile/releases/download/v#{version}/flipfile_#{version}_#{arch}.dmg"
  name "flipfile"
  desc "Tiny offline radial desktop file converter for photos, PDFs, Office, video and audio"
  homepage "https://github.com/wcksnrdn/flipfile"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: ">= :ventura"

  app "flipfile.app"

  postflight do
    system_command "/usr/bin/xattr",
                   args: ["-cr", "#{appdir}/flipfile.app"],
                   sudo: false
  end

  caveats <<~EOS
    flipfile is not notarized by Apple yet, so this cask removes the
    quarantine flag from flipfile.app after install. Without that, macOS
    blocks the first launch until you approve it in System Settings.
    Homebrew has already checked the download against the sha256 pinned
    in this cask.

    To have Gatekeeper check the app on first launch instead, run:
      xattr -w com.apple.quarantine "0081;$(printf %x $(date +%s));Homebrew Cask;" #{appdir}/flipfile.app
    then approve it under System Settings > Privacy & Security.
  EOS

  zap trash: [
    "~/Library/Application Support/com.satria.flipfile",
    "~/Library/Caches/com.satria.flipfile",
    "~/Library/Preferences/com.satria.flipfile.plist",
    "~/Library/Saved Application State/com.satria.flipfile.savedState",
  ]
end
