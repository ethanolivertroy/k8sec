# Homebrew Cask template for KCSA Field Manual (k8sec.dev).
#
# To publish via your own Homebrew tap:
#   1. Create a GitHub repo named `ethanolivertroy/homebrew-tap`
#   2. Copy this file to `Casks/kcsa-field-manual.rb` in that repo
#   3. After cutting a release (e.g. `kcsa-field-manual/v0.2.0`), update `version` and `sha256` from CHECKSUMS.txt
#   4. Users can install with:
#        brew tap ethanolivertroy/tap
#        brew install --cask kcsa-field-manual

cask "kcsa-field-manual" do
  arch arm: "arm64", intel: "x64"

  version "0.1.0"
  sha256 arm:   "REPLACE_WITH_ARM64_DMG_SHA256_FROM_CHECKSUMS_TXT",
         intel: "REPLACE_WITH_X64_DMG_SHA256_FROM_CHECKSUMS_TXT"

  url "https://github.com/ethanolivertroy/k8sec/releases/download/kcsa-field-manual%2Fv#{version}/KCSA-Field-Manual-#{version}-macos-#{arch}.dmg"
  name "KCSA Field Manual"
  desc "Visual Kubernetes KCSA security study workbench with GPU diagrams & Kube-Cat comics"
  homepage "https://kcsa.k8sec.dev"

  depends_on macos: ">= :ventura"

  app "KCSA Field Manual.app"

  zap trash: [
    "~/Library/Application Support/kcsa-workbench",
  ]
end
