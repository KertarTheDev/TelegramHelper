# TelegramHelper

[English](../../README.md) · [Bahasa lain](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

TelegramHelper adalah bot Telegram yang ditulis dalam Rust dan dapat dijalankan di server sendiri. Bot membantu pemilik mencari informasi, mengidentifikasi objek dalam foto, mengubah pesan suara menjadi catatan, dan menjadwalkan pengingat.

## Kemampuan bot

- **Percakapan pribadi pemilik.** Ajukan pertanyaan atau kirim foto maupun pesan suara. Saat perlu informasi terbaru, bot bisa menelusuri web dan menyertakan sumber. Bot langsung menjadwalkan pengingat yang jelas dan menanyakan detail yang kurang.
- **Diskusi publik.** Bot menyiapkan draf jawaban singkat dalam bahasa komentar untuk grup diskusi yang tertaut ke kanal. Pemilik harus menyetujui setiap jawaban sebelum dipublikasikan. Pemberitahuan moderasi dikirim secara pribadi kepada pemilik.

## Memulai

Klon repositori di server Linux yang terus menyala dan dilengkapi Docker Compose. Ikuti panduan untuk mendaftarkan bot melalui BotFather, membuat kunci proyek API OpenAI, dan memasang kedua kredensial. Simpan kredensial di luar repositori Git.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Mulai dari percakapan pribadi dan kirim `/help` untuk memastikan bot merespons. Diskusi publik dapat diaktifkan nanti. Bot menggunakan long polling Telegram dan tidak memerlukan port masuk.

[Panduan penyiapan](../setup/id.md) · [Dokumentasi proyek](../README.md)
