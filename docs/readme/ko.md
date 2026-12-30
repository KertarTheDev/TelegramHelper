# TelegramHelper

[English](../../README.md) · [다른 언어](../../README.md#languages) · [Ubuntu](../upgrade.md)

TelegramHelper는 Rust로 작성된 자체 호스팅 Telegram 봇입니다. 정보를 조사하고, 사진 속 물체를 식별하고, 음성 메시지를 메모로 만들고, 알림을 예약하도록 돕습니다.

## 주요 기능

- **소유자와의 개인 채팅.** 질문하거나 사진 또는 음성 메시지를 보내세요. 최신 정보가 필요하면 봇이 웹을 검색하고 출처를 표시합니다. 요청이 명확하면 알림을 바로 예약하고 필요한 정보가 빠져 있으면 질문합니다.

## 시작하기

Docker Compose가 설치된 상시 가동 Linux 서버에 저장소를 복제하세요. 가이드를 따라 BotFather로 봇을 등록하고, OpenAI API 프로젝트 키를 만든 후 두 자격 증명을 설정하세요. 자격 증명은 Git 저장소 밖에 보관하세요.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

먼저 개인 채팅에서 `/help`를 보내 응답을 확인하세요.

[설정 가이드](../setup/ko.md) · [프로젝트 문서](../README.md)
