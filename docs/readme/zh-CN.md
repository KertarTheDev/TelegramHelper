# TelegramHelper

[English](../../README.md) · [其他语言](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

TelegramHelper 是一个用 Rust 编写、可自行托管的 Telegram 机器人。它可以帮助所有者查资料、识别照片中的物品、将语音消息整理成笔记，并安排提醒。

## 主要功能

- **所有者的私聊。** 可以提问、发送照片或录制语音消息。需要最新信息时，机器人可以搜索网页并注明来源。机器人会立即安排明确的提醒，如有遗漏会询问详情。
- **公开讨论。** 机器人为频道关联的讨论群组起草简短回复，语言与评论一致。每条公开回复都需要所有者批准。内容审核提醒会通过私聊发给所有者。

## 快速开始

将仓库克隆到一台装有 Docker Compose、持续运行的 Linux 服务器。按指南通过 BotFather 注册机器人，创建 OpenAI API 项目密钥，并配置这两项凭据。请将凭据保存在 Git 仓库之外。

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

先在私聊中发送 `/help`，确认机器人能够回复。公开讨论功能可以稍后启用。机器人通过长轮询获取 Telegram 更新，无需开放入站端口。

[设置指南](../setup/zh-CN.md) · [项目文档](../README.md)
