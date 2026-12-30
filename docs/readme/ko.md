# TelegramHelper

[English](../../README.md) · [다른 언어](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

TelegramHelper는 Rust로 작성된 자체 호스팅 Telegram 봇입니다. 정보를 조사하고, 사진 속 물체를 식별하고, 음성 메시지를 메모로 만들고, 알림을 예약하도록 돕습니다.

## 주요 기능

- **소유자와의 개인 채팅.** 질문하거나 사진 또는 음성 메시지를 보내세요. 최신 정보가 필요하면 봇이 웹을 검색하고 출처를 표시합니다. 요청이 명확하면 알림을 바로 예약하고 필요한 정보가 빠져 있으면 질문합니다.
- **공개 토론.** 채널에 연결된 토론 그룹에서 댓글의 언어로 짧은 답변의 초안을 작성합니다. 소유자가 승인한 답변만 게시되며, 운영 알림은 소유자에게 개인 메시지로 전송됩니다.

## 시작하기

Docker Compose가 설치된 상시 가동 Linux 서버에 저장소를 복제하세요. 가이드를 따라 BotFather로 봇을 등록하고, OpenAI API 프로젝트 키를 만든 후 두 자격 증명을 설정하세요. 자격 증명은 Git 저장소 밖에 보관하세요.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

먼저 개인 채팅에서 `/help`를 보내 응답을 확인하세요. 공개 토론 기능은 나중에 활성화할 수 있습니다. 봇은 Telegram 롱 폴링을 사용하므로 인바운드 포트를 열 필요가 없습니다.

[설정 가이드](../setup/ko.md) · [프로젝트 문서](../README.md)
