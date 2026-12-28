# BBGUMCL 使用指南

[返回首页](../README.md) · [下载 Windows x64 便携版](https://github.com/Muzimi-ciallo/BBGUMCL/releases/latest) · [常见问题反馈](https://github.com/Muzimi-ciallo/BBGUMCL/issues)

## 安装与更新

将 EXE 保存到一个独立、允许写入的文件夹。首次运行会在程序旁创建配置和游戏目录。Windows 需要 WebView2 运行环境。手动更新时，先退出启动器，再把新版 EXE 放入原目录。保留配置文件和游戏目录。

可在 PowerShell 中运行 `Get-FileHash .\BBGUMCL_1.5.0_windows_x86_64_portable.exe`，与发布页的 SHA256SUMS.txt 对照。

## 导入和修复整合包

1. 在启动器中选择目标游戏目录，进入实例管理，选择导入整合包。
2. 选择 ZIP 或 MRPACK，在下载列表中查看进度。重复导入时可复用同一目录下其他实例中经校验的相同文件。
3. 如果模组缺失，打开实例概览中的完整性检查，选择原整合包并勾选需要补齐的文件。修复前建议备份存档。

## 登录与启动

添加 Microsoft 账户，按提示在浏览器完成授权。登录需要能访问 Microsoft、Xbox 和 Minecraft 服务。设备代码可用不代表 Minecraft 服务已开放。若登录失败，可先管理实例和资源。请勿将验证码、账户文件或未检查的日志发到公开讨论区。

从 BGUMCL 切换时，BBGUMCL 不会迁移旧账户。默认便携游戏目录为 `.bbgumcl/.minecraft`。如果手动选择已有的游戏目录，两个启动器将共享其中的游戏文件，请勿同时修改同一实例。

[账户与隐私](privacy.md) · [构建指南](build.md)

BBGUMCL 基于 [SJMCL](https://github.com/UNIkeEN/SJMCL) 和 BGUMCL 开发。本项目并非 Minecraft 官方产品，未经 Mojang 或 Microsoft 批准，也与其没有隶属关系。
