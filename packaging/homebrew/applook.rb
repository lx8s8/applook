cask "applook" do
  version "0.4.2"
  sha256 :no_check

  url "https://github.com/lx8s8/applook/releases/download/v#{version}/AppLook-macOS-universal.dmg"
  name "AppLook"
  desc "Cross-platform Quick Look previewer & deep inspector for APK, IPA, HAP, MSIX, and console game packages"
  homepage "https://github.com/lx8s8/applook"

  depends_on macos: ">= :ventura"

  app "AppLook.app"

  postflight do
    system_command "/usr/bin/xattr",
                   args: ["-dr", "com.apple.quarantine", "#{appdir}/AppLook.app"],
                   must_succeed: false
    system_command "/usr/bin/pluginkit",
                   args: ["-a", "#{appdir}/AppLook.app/Contents/PlugIns/AppLookPreview.appex"],
                   must_succeed: false
    system_command "/usr/bin/pluginkit",
                   args: ["-a", "#{appdir}/AppLook.app/Contents/PlugIns/AppLookThumbnail.appex"],
                   must_succeed: false
    system_command "/usr/bin/pluginkit",
                   args: ["-e", "use", "-i", "com.applook.AppLook.QLPreview"],
                   must_succeed: false
    system_command "/usr/bin/pluginkit",
                   args: ["-e", "use", "-i", "com.applook.AppLook.QLThumbnail"],
                   must_succeed: false
    system_command "/usr/bin/qlmanage", args: ["-r"], must_succeed: false
    system_command "/usr/bin/qlmanage", args: ["-r", "cache"], must_succeed: false
  end

  uninstall quit: "com.applook.AppLook",
            script: {
              executable: "/usr/bin/pluginkit",
              args: ["-r", "#{appdir}/AppLook.app/Contents/PlugIns/AppLookPreview.appex"],
              must_succeed: false,
            }

  zap trash: [
    "~/Library/Preferences/com.applook.AppLook.plist",
    "~/Library/Containers/com.applook.AppLook",
    "~/Library/Containers/com.applook.AppLook.QLPreview",
    "~/Library/Containers/com.applook.AppLook.QLThumbnail",
  ]
end
