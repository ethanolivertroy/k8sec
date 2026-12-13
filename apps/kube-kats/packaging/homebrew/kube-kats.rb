# Homebrew Cask template for Kube-Kats Field Manual (k8sec.dev).
#
# Automated publishing:
#   `.github/workflows/release-kube-kats.yml` renders this cask from CHECKSUMS.txt
#   using `apps/kube-kats/scripts/render-homebrew-cask.sh` on every `kube-kats/v*`
#   release and pushes `Casks/kube-kats.rb` to `ethanolivertroy/homebrew-tap`
#   when the `HOMEBREW_TAP_TOKEN` repository secret is configured.
#
# Users install and upgrade with:
#   brew tap ethanolivertroy/tap
#   brew install --cask kube-kats
#   brew upgrade --cask kube-kats

cask "kube-kats" do
  arch arm: "arm64", intel: "x64"

  version "0.1.0"
  sha256 arm:   "REPLACE_WITH_ARM64_DMG_SHA256_FROM_CHECKSUMS_TXT",
         intel: "REPLACE_WITH_X64_DMG_SHA256_FROM_CHECKSUMS_TXT"

  url "https://github.com/ethanolivertroy/k8sec/releases/download/kube-kats%2Fv#{version}/Kube-Kats-Field-Manual-#{version}-macos-#{arch}.dmg"
  name "Kube-Kats Field Manual"
  desc "Visual Kubernetes security study workbench with GPU diagrams & Kube-Kat comics"
  homepage "https://kats.k8sec.dev"

  livecheck do
    url :url
    regex(%r{^kube-kats/v(\d+(?:\.\d+)+)$}i)
    strategy :github_releases
  end

  auto_updates true
  depends_on macos: ">= :ventura"

  app "Kube-Kats Field Manual.app"

  zap trash: [
    "~/Library/Application Support/kube-kats",
    "~/Library/Application Support/kcsa-workbench", # pre-rename data directory
  ]

  caveats <<~EOS
    Kube-Kats Field Manual is distributed as an unsigned community build.
    If macOS Gatekeeper blocks launch, run:
      xattr -dr com.apple.quarantine "/Applications/Kube-Kats Field Manual.app"
    Or install with:
      brew install --cask --no-quarantine ethanolivertroy/tap/kube-kats
  EOS
end
