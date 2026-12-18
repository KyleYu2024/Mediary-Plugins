# 日志异常门铃（mediary-doorbell）

纯 Webhook 型官方插件，不申请任何 Mediary API 权限，也不启动常驻进程。通过带 `HMAC-SHA256` 签名的 HTTP/HTTPS Webhook 将 Mediary 的以下事件推送到自建门铃或外部 Agent：

- `logs.anomaly`：日志异常告警
- `subscriptions.schedule_missing`：剧集缺少排播时间
- `subscriptions.total_unverified`：剧集总集数未验证

## 配置说明

1. 在 Mediary「插件中心」→「插件商店」安装 **日志异常门铃**。
2. 点击「配置」，填写接收端 `Webhook 地址` 与 `Webhook 签名密钥`（与接收端 `DOORBELL_SECRET` 保持一致）。
3. 按需勾选要订阅的事件（默认全选），开启「启用门铃」并保存。

## 兼容性

- 最低 Mediary 版本：`3.6.9`
- 协议与接收端参考示例见 [Mediary 第三方插件开发文档](https://github.com/KyleYu2024/Mediary/blob/main/docs/THIRD_PARTY_PLUGIN_DEVELOPMENT.md#9-webhook-%E4%BA%8B%E4%BB%B6)。
