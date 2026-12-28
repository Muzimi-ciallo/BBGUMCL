<div align="center">

<img src="public/images/icons/Logo_128x128.png" width="92" alt="BBGUMCL">

# BBGUMCL

为 Minecraft Java 版打造的第三方启动器，专注多实例管理和整合包下载。

[下载 Windows 便携版](https://github.com/Muzimi-ciallo/BBGUMCL/releases/latest) · [使用指南](docs/README.zh-Hans.md) · [更新日志](CHANGELOG.md) · [反馈问题](https://github.com/Muzimi-ciallo/BBGUMCL/issues) · [English](docs/README.en.md)

</div>

> **登录状态**　Microsoft 设备授权接口已通过测试。Minecraft 服务访问权限尚未确认，现阶段可能无法完成登录或进入游戏。无需登录即可管理实例、下载资源和导入整合包。

## 用 BBGUMCL 管理整合包

- **让不同版本各用一套配置。** 为原版、生存服和大型整合包分别选择 Java、内存和模组加载器，单独管理模组、资源包、光影和存档。
- **减少重复下载。** 导入整合包时，启动器会在同一游戏目录的其他实例中查找可复用文件。只有同名且 SHA-1 一致的文件才会被复制，各实例保留独立副本。
- **接着上次的进度下载。** 支持自动选源、并发下载、暂停和断点续传，可在下载列表查看进度。
- **补齐缺失的模组。** 在实例概览中选择原始 ZIP 或 MRPACK，查看完整性检查结果，勾选需要修复的文件。

## 第一次使用

1. 在 [Releases](https://github.com/Muzimi-ciallo/BBGUMCL/releases) 下载文件名以 `windows_x86_64_portable.exe` 结尾的程序，放到单独的可写文件夹运行。
2. 选择游戏目录，创建实例或导入整合包。便携版默认把游戏文件放在程序旁的 `.bbgumcl/.minecraft` 中。
3. 进入账户页，选择添加 Microsoft 账户。只在微软官方网页输入此次登录显示的代码，不要把代码发给其他人。
4. 返回启动器，选择实例并启动。每次游玩都需要联网验证 Java 版权益和玩家档案。重启启动器后需要重新登录。

[账户与隐私](docs/privacy.md) · [从源码构建](docs/build.md) · [安全反馈](SECURITY.md)

## 项目与许可

BBGUMCL 由 [Muzimi-ciallo](https://github.com/Muzimi-ciallo) 维护，基于 [SJMCL](https://github.com/UNIkeEN/SJMCL) 和 [BGUMCL](https://github.com/Muzimi-ciallo/BGUMCL) 开发。感谢上游项目的贡献者。源码采用 [GPLv3](LICENSE) 及[附加条款](LICENSE.EXTRA)。

**本项目并非 Minecraft 官方产品，未经 Mojang 或 Microsoft 批准，也与其没有隶属关系。**
