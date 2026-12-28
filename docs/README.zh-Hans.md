# BBGUMCL

BBGUMCL 是基于 [SJMCL](https://github.com/UNIkeEN/SJMCL) 和 [BGUMCL 1.4.11](https://github.com/Muzimi-ciallo/BGUMCL/tree/v1.4.11) 开发的独立第三方启动器。它并非 Minecraft 官方产品，未经 Mojang 或 Microsoft 批准，也与其没有隶属关系。

## 当前状态

1.5.0 为源码预览版，未内置 Microsoft 应用 ID，默认禁止登录和游戏启动。可管理实例、Java、存档和模组，导入整合包，使用下载管理及文件完整性检查。下载源的可用性取决于网络和服务授权。

## 账户与启动

配置专用且获准的应用 ID 后，用户通过系统浏览器访问 Microsoft 授权页面。请只在官方页面输入本人发起登录时显示的代码，不要与他人共享。启动器不接收密码。后台通过 Xbox Live、XSTS 和 Minecraft 服务取得登录信息，检查 Java 版权益和官方玩家档案。

每次启动都需联网核对有效权益及 UUID，快捷启动同样适用。无法确认时阻止启动。部分未返回可识别权益的订阅账户也可能被拒绝。已移除离线账户、第三方认证、外部账户导入和认证注入器。仅展示官方档案中的皮肤与披风。

## 数据与隔离

本机保存档案、皮肤、配置与日志。会话令牌仅保留在内存中，游戏进程会收到启动令牌。重启后需重新登录。启动器向 SJMCL 统计服务发送带 BBGUMCL 前缀的版本、操作系统和程序 SHA-256。下载、更新、区域检测与可选集成功能会访问相应网络服务。

便携版默认使用程序旁的 `.bbgumcl/.minecraft`，同时可列出系统官方游戏目录。手动选择同一个游戏目录时，实例文件仍会共享。默认 MCP 端口为 18980。更新指向本仓库，原项目不会被自动升级到 BBGUMCL。

[构建与配置](../README.md#development) · [问题反馈](https://github.com/Muzimi-ciallo/BBGUMCL/issues) · [GPLv3](../LICENSE) · [附加许可](../LICENSE.EXTRA)
