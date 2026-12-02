# Homebrew Cask template for Kube-Kats Field Manual (k8sec.dev).
#
# To publish via your own Homebrew tap:
#   1. Create a GitHub repo named `ethanolivertroy/homebrew-tap`
#   2. Copy this file to `Casks/kube-kats.rb` in that repo
#   3. After cutting a release (e.g. `kube-kats/v0.2.0`), update `version` and `sha256` from CHECKSUMS.txt
#   4. Users can install with:
#        brew tap ethanolivertroy/tap
#        brew install --cask kube-kats

cask "kube-kats" do
  arch arm: "arm64", intel: "x64"

  version "0.1.0"
  sha256 arm:   "REPLACE_WITH_ARM64_DMG_SHA256_FROM_CHECKSUMS_TXT",
         intel: "REPLACE_WITH_X64_DMG_SHA256_FROM_CHECKSUMS_TXT"

  url "https://github.com/ethanolivertroy/k8sec/releases/download/kube-kats%2Fv#{version}/Kube-Kats-Field-Manual-#{version}-macos-#{arch}.dmg"
  name "Kube-Kats Field Manual"
  desc "Visual Kubernetes security study workbench with GPU diagrams & Kube-Kat comics"
  homepage "https://kats.k8sec.dev"

  depends_on macos: ">= :ventura"

  app "Kube-Kats Field Manual.app"

  zap trash: [
    "~/Library/Application Support/kube-kats",
    "~/Library/Application Support/kcsa-workbench", # pre-rename data directory
  ]
end
