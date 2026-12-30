# Menyiapkan Helper

[English](../setup.md) · [Bahasa lain](../../README.md#languages) · [Ubuntu](../upgrade.md)

Helper berjalan dengan Docker Compose di server Linux yang terus menyala. Gunakan akun non-root yang dapat mengakses daemon Docker tanpa pemetaan ulang UID. Izinkan HTTPS keluar ke Telegram dan OpenAI. Aturan jaringan masuk tidak diperlukan.

## Mendaftarkan bot Telegram

1. Buka BotFather dan kirim `/newbot`. Pilih nama tampilan dan nama pengguna yang masih tersedia serta berakhiran bot. Mulai dengan bot uji terpisah. Simpan token di pengelola kata sandi, buka chat pribadi bot, lalu kirim `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## Mendapatkan kunci OpenAI

1. Pilih organisasi API dan periksa anggaran serta periode tagihannya. Jika memakai kredit langganan, klaim manfaat melalui ChatGPT **Pengaturan → Penagihan** lalu periksa saldo dan masa berlaku di penagihan API. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. Buat proyek **Helper** dan akun layanan `helper-bot` di **Anggota**. Simpan kunci proyek saat ditampilkan. Izinkan Responses, Audio Transcriptions dan pembacaan model untuk `doctor`. Jika tersedia, terapkan batas proyek sebesar US$100. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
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

Kontainer memasang kredensial hanya-baca di `/run/secrets`. Kirim kode verifikasi melalui chat pribadi bot lalu isi ID numerik pemilik dalam konfigurasi. Untuk pembaruan bulanan, gunakan `period_start = 0` dan `period_end = 0`. Gunakan waktu Unix hanya untuk periode tetap. [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Kirim pertanyaan teks, foto, dan pesan suara. Jadwalkan pengingat uji, mulai ulang Helper, dan periksa pengirimannya. Gunakan `/remind task and date/time` untuk melengkapi rincian dan `/reminders` untuk menampilkan atau membatalkan pengingat.

## Mengaktifkan topik dan riwayat pribadi

Aktifkan topik chat pribadi bot di BotFather. Kirim pertanyaan, foto, atau pesan suara di chat utama bot untuk membuka topik secara otomatis. Gunakan tombol untuk membuka topik dan kirim pesan lanjutan di sana agar riwayat topik tersebut digunakan. Perintah seperti `/help` membalas di chat atau topik saat ini. ID pemilik diperiksa di setiap topik. Saat topik dinonaktifkan, bot menggunakan chat utama. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · Batas token berlaku untuk riwayat tujuh hari per topik. Nilai 0 menonaktifkan memori. Lihat perkiraan dengan `/status`.
Di chat pribadi pemilik, kirim `/image <description>` untuk membuat satu JPEG 1024×1024 berkualitas tinggi. Untuk mengedit foto, kirim foto dengan caption `/edit <changes>` atau balas foto di topik yang sama dengan perintah itu. Aktifkan pembuatan gambar di proyek API dan izinkan endpoint pembuatan serta pengeditan gambar jika kunci dibatasi. Setiap balasan menampilkan perkiraan biaya OpenAI. Pesan tersemat di chat pribadi utama menampilkan sisa anggaran pribadi Helper.

Untuk membuat gambar dari referensi atau mengedit foto, tulis instruksi di caption atau kirim foto lalu instruksi di topik yang sama. Gunakan `/image` untuk membuat dan `/edit` untuk mengedit. Untuk mempertahankan deskripsi dan koreksi, minta gambar baru dari awal di topik yang sama.
Gunakan `/new`, tombol topik, atau permintaan teks maupun suara. Helper mencari informasi terkini dan menjawab dengan tautan. Izinkan Decisions dan Chat Completions pada kunci terbatas. Tanyakan foto tanpa keterangan di topik yang sama. Audio terusan dihapus setelah transkrip terkirim. Pengingat yang jelas langsung dijadwalkan.

## Pemulihan dan pemeliharaan

- Periksa pengiriman yang tidak pasti di Telegram sebelum bertindak manual. Helper tidak mengirim ulang secara otomatis. Pengingat yang tertunda bertahan setelah mulai ulang. Gangguan polling selama 24 jam dapat menyebabkan pembaruan yang tidak bisa dipulihkan melalui Bot API.
- Hentikan kontainer, salin database SQLite beserta file `-wal` dan `-shm` yang cocok ke penyimpanan terlindungi, lalu mulai ulang. Pulihkan kumpulan file yang cocok saat layanan berhenti, jalankan `doctor` dan uji chat pribadi. Terapkan aturan retensi setempat untuk cadangan.
- Ganti file kredensial dengan izin 0600 dan buat ulang kontainer memakai `docker compose up -d --force-recreate helper`. Cabut kunci OpenAI lama sesudah menguji kunci baru. BotFather dapat mengganti token bot yang bocor.
- Verifikasi build Rust dengan `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` dan `cargo test --locked`.
