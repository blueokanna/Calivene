# Calivene · iOS launch image for `flutter_package_native_assets/example`

[简体中文](README.zh-CN.md)

[LaunchScreen.storyboard](../../Base.lproj/LaunchScreen.storyboard) displays the `LaunchImage` asset while iOS starts the app. [Contents.json](Contents.json) maps the 1×, 2× and 3× scales to [LaunchImage.png](LaunchImage.png), [LaunchImage@2x.png](LaunchImage@2x.png) and [LaunchImage@3x.png](LaunchImage@3x.png).

To change the image, open the workspace on macOS from the Flutter app directory containing `ios/`.

```sh
open ios/Runner.xcworkspace
```

In Xcode, select **Runner → Assets.xcassets → LaunchImage**. Replace all three sizes with the same artwork at the corresponding resolutions. Keep the filenames consistent with the catalog, then rebuild and check a cold launch on iOS.
