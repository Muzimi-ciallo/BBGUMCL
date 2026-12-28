# 账户与隐私 · Accounts and privacy

BBGUMCL 是基于 [SJMCL](https://github.com/UNIkeEN/SJMCL) 和 BGUMCL 的独立项目。它不代表 Mojang 或 Microsoft。

## 登录和游戏权益

启动器通过系统浏览器打开 Microsoft 官方授权页，无需在启动器中输入密码。后台用设备授权结果依次访问 Xbox Live、XSTS 和 Minecraft 服务。启动前会检查 Java 版权益和玩家 UUID。网络故障、权益缺失或档案不匹配时无法游玩。部分未返回可识别权益的订阅账户也可能无法通过检查。

账户档案、头像和设置保存在本机。访问令牌与刷新令牌只保存在进程内存中，游戏启动时会收到必要的访问令牌。仅使用可信的 Java、模组、扩展和启动包装程序。账户页可以移除本机档案。

## 日志和联网

- 诊断 ZIP 只收录游戏日志和版本摘要。启动器会过滤当前访问令牌、常见凭据和用户目录名，导出时会跳过带有标准聊天标记的行。模组可能输出其他个人信息，分享前请自行检查。
- 继承的 [SJMCL 统计请求](../src-tauri/src/utils/sys_info.rs)会发送带 BBGUMCL 前缀的版本、操作系统和可执行文件 SHA-256。更新检查、区域检测、资源下载和扩展也会连接相应的服务。
- 本机 MCP 服务默认监听 127.0.0.1 的 18980 端口，可在智能设置中关闭。不使用时建议关闭。

## Sign-in and storage

[Microsoft device authorization](../src-tauri/src/account/helpers/microsoft/oauth.rs) opens a Microsoft page in the browser. BBGUMCL does not request the account password. The backend uses Xbox Live, XSTS and Minecraft Services. It verifies Java entitlements and a matching official profile [before launching](../src-tauri/src/launch/commands.rs), including quick play. Local usernames, alternate authentication and imported sessions are unsupported. Missing entitlements or an unavailable service block gameplay. Subscription accounts without a recognized entitlement may be rejected.

The launcher saves profile metadata and textures locally. Access and refresh tokens stay in memory. The game receives an access token, so only use trusted mods and wrappers. Diagnostic exports contain a filtered game log and version summary. Review logs before sharing. The inherited statistics request sends a prefixed version, OS and executable SHA-256 to SJMCL. Downloads, regional network detection and update checks contact their respective services. The local MCP service listens on loopback port 18980 by default and can be disabled in settings.

[Contact the maintainer](https://github.com/Muzimi-ciallo/BBGUMCL/issues) · [Security reports](../SECURITY.md)
