# Menyiapkan Helper

[English](../setup.md) · [Bahasa lain](../../README.md#languages)

Helper berjalan dengan Docker Compose di server Linux yang terus menyala. Gunakan akun non-root yang dapat mengakses daemon Docker tanpa pemetaan ulang UID. Izinkan HTTPS keluar ke Telegram dan OpenAI. Aturan jaringan masuk tidak diperlukan.

## Mendaftarkan bot Telegram

1. Buka BotFather dan kirim `/newbot`. Pilih nama tampilan dan nama pengguna yang masih tersedia serta berakhiran bot. Mulai dengan bot uji terpisah. Simpan token di pengelola kata sandi, buka chat pribadi bot, lalu kirim `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. Tautkan grup melalui pengaturan Diskusi kanal uji. Di BotFather, matikan Mode Privasi Grup dengan `/setprivacy`. Tambahkan bot sebagai anggota biasa yang boleh mengirim pesan. Jika sudah menjadi anggota saat pengaturan berubah, keluarkan lalu tambahkan kembali. Biarkan Mode Tamu dan komunikasi antarbot nonaktif. [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## Mendapatkan kunci OpenAI

1. Pilih organisasi API dan periksa anggaran serta periode tagihannya. Jika memakai kredit langganan, klaim manfaat melalui ChatGPT **Pengaturan → Penagihan** lalu periksa saldo dan masa berlaku di penagihan API. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. Buat proyek **Helper** dan akun layanan `helper-bot` di **Anggota**. Simpan kunci proyek saat ditampilkan. Izinkan Responses, Moderation, Audio Transcriptions dan pembacaan model untuk `doctor`. Jika tersedia, terapkan batas proyek sebesar US$25. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. Periksa apakah organisasi memiliki kredit yang dibeli terpisah atau pengisian otomatis. Helper mencatat perkiraan biayanya terhadap bagian kredit yang dialokasikan.

## Memasukkan kredensial dan memulai secara privat

Jalankan perintah di Bash dari direktori proyek. Ekspor ketiga pengaturan pada setiap sesi deployment baru. Simpan data dan kredensial di luar konteks build.

```bash
export HELPER_HOME="$HOME/.config/helper"
export HELPER_UID="$(id -u)"
export HELPER_GID="$(id -g)"
(
  set -eu
  set -o noclobber
  umask 077
  install -d -m 700 "$HELPER_HOME/secrets" "$HELPER_HOME/data"
  read -rs -p 'Telegram bot token: ' helper_tg
  printf '\n'
  test -n "$helper_tg"
  printf '%s\n' "$helper_tg" > "$HELPER_HOME/secrets/telegram_bot_token"
  read -rs -p 'OpenAI project key: ' helper_oa
  printf '\n'
  test -n "$helper_oa"
  printf '%s\n' "$helper_oa" > "$HELPER_HOME/secrets/openai_api_key"
)
cp -n config.example.toml "$HELPER_HOME/config.toml"
docker compose build helper
docker compose run --rm --no-deps helper discover owner
```

Kontainer memasang kredensial hanya-baca di `/run/secrets`. Kirim kode verifikasi melalui chat pribadi bot lalu isi ID numerik pemilik dalam konfigurasi. Gunakan detik Unix untuk `period_start` dan `period_end` sesuai periode kredit yang dikonfirmasi. Atur zona IANA (bawaan UTC) dan biarkan `public_enabled = false`. Ketiga alokasi dinyatakan dalam sen dolar AS dan totalnya maksimal 2.500. Kurangi jika saldo lebih kecil. Nama kolom opsional untuk model ada di contoh konfigurasi. [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Kirim pertanyaan teks, foto, dan pesan suara. Konfirmasi pengingat uji, mulai ulang Helper, dan periksa pengirimannya. Gunakan `/remind task and date/time` untuk melengkapi rincian dan `/reminders` untuk menampilkan atau membatalkan pengingat.

## Mengaktifkan diskusi publik

1. Hentikan Helper lalu jalankan `docker compose run --rm --no-deps helper discover public`. Terbitkan kode verifikasi di kanal uji. Perintah ini mengonsumsi pembaruan saat mencari kode. Jalankan sebelum pemantauan rutin dan persingkat jedanya.
2. Periksa serta masukkan ID kanal dan grup. Atur `public_enabled = true`, jalankan ulang `doctor` dan mulai layanan. Periksa komentar umum, balasan bertingkat, persetujuan khusus pemilik, rujukan dan tanda privat di grup uji.
3. Beri tahu peserta uji tentang pemrosesan otomatis. Gunakan `/pause` dan `/resume` untuk publikasi, `/review` untuk draf dan laporan, dan `/status` untuk masalah pemrosesan atau pengiriman. Moderasi tetap berlangsung saat dijeda.

## Pemulihan dan pemeliharaan

- Periksa pengiriman yang tidak pasti di Telegram sebelum bertindak manual. Helper tidak mengirim ulang secara otomatis. Pengingat yang tertunda bertahan setelah mulai ulang. Gangguan polling selama 24 jam dapat menyebabkan pembaruan yang tidak bisa dipulihkan melalui Bot API.
- Hentikan kontainer, salin database SQLite beserta file `-wal` dan `-shm` yang cocok ke penyimpanan terlindungi, lalu mulai ulang. Pulihkan kumpulan file yang cocok saat layanan berhenti, jalankan `doctor` dan uji chat pribadi. Terapkan aturan retensi setempat untuk cadangan.
- Ganti file kredensial dengan izin 0600 dan buat ulang kontainer memakai `docker compose up -d --force-recreate helper`. Cabut kunci OpenAI lama sesudah menguji kunci baru. BotFather dapat mengganti token bot yang bocor.
- Verifikasi build Rust dengan `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` dan `cargo test --locked`.
