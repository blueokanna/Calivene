# Calivene · `flutter_package_native_assets/example` 的 iOS 启动图

[English](README.md)

iOS 启动应用时，[LaunchScreen.storyboard](../../Base.lproj/LaunchScreen.storyboard) 会显示 `LaunchImage` 资源。[Contents.json](Contents.json) 将 1×、2×、3× 分别映射到 [LaunchImage.png](LaunchImage.png)、[LaunchImage@2x.png](LaunchImage@2x.png) 和 [LaunchImage@3x.png](LaunchImage@3x.png)。

如需更换启动图，请在 macOS 上进入包含 `ios/` 的 Flutter 应用目录，打开工作区。

```sh
open ios/Runner.xcworkspace
```

在 Xcode 中选择 **Runner → Assets.xcassets → LaunchImage**，用同一图案对应的三种分辨率替换图片。确保文件名与资源目录中的记录一致。重新构建应用后，在 iOS 设备上冷启动应用以检查效果。
