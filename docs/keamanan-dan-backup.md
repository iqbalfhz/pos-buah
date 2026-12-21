# Keamanan dan backup

## Backup

| Hal | Aturan |
|---|---|
| Isi | Seluruh database, dienkripsi dengan `APP_KEY` |
| Jadwal | Setiap hari 23.30 WIB, disimpan 30 hari |
| Tempat | `storage/app/private/backups` selama `FILESYSTEM_DISK=local`, atau penyimpanan cloud kalau `FILESYSTEM_DISK=s3` |

**Simpan `APP_KEY` di tempat lain, misalnya di aplikasi password.** Tanpa kunci itu, backup tidak bisa dibuka oleh siapa pun, termasuk Anda.

Perintah backup memakai program `mysqldump` dan `mysql`. Di komputer Anda keduanya sudah siap dipakai.

### Membuat backup

```shell
laravel backup:run
```

### Memulihkan

1. Tutup kasir dulu, supaya tidak ada transaksi yang masuk saat data diganti.
2. Kalau servernya baru: buat database kosong, lalu isi `DATABASE_URL`, `APP_KEY` lama, dan pengaturan penyimpanan cloud.
3. Jalankan `laravel backup:restore`, pilih backup, lalu jawab Yes. Isi database sebelumnya disimpan dulu sebagai backup baru, jadi masih bisa dikembalikan.
4. Jalankan `laravel migrate`, untuk berjaga-jaga kalau aplikasinya lebih baru dari backup.
5. Login, lalu cocokkan Laporan hari terakhir.

Latihan memulihkan ke database lain setiap beberapa bulan. Backup yang tidak pernah dicoba belum tentu bisa dipakai. Di PowerShell:

```shell
mysql -u root -p -e "create database pos_buah_latihan"
$env:DATABASE_URL = 'mysql://root:PASSWORD@127.0.0.1:3306/pos_buah_latihan'
laravel backup:restore
Remove-Item Env:DATABASE_URL
```

### Penyimpanan cloud (contoh Cloudflare R2)

Buat bucket yang tidak publik dan kunci API yang hanya boleh membaca dan menulis bucket itu, lalu isi:

```ini
FILESYSTEM_DISK=s3
AWS_ENDPOINT=https://ID_AKUN.r2.cloudflarestorage.com
AWS_DEFAULT_REGION=auto
AWS_BUCKET=nama-bucket
AWS_ACCESS_KEY_ID=
AWS_SECRET_ACCESS_KEY=
```

Setelah itu jalankan `backup:run` sekali, lalu pastikan filenya muncul di bucket.

## Daftar sebelum online di Coolify

FrankenPHP tidak dipakai. Itu server untuk PHP, sedangkan aplikasi ini sudah punya server sendiri.

| Pengaturan | Nilai | Alasan |
|---|---|---|
| `APP_ENV`, `APP_DEBUG` | `production`, `false` | Halaman error tidak menampilkan isi program, dan alamat selain domain toko ditolak |
| `APP_URL` | `https://domain-toko` | Cookie hanya dikirim lewat HTTPS. Mode offline juga butuh HTTPS |
| `APP_KEY` | Kunci baru dari `key:generate --show` | Jangan pakai kunci dari komputer sendiri |
| `SERVER_HOST` | `0.0.0.0` | Supaya proxy Coolify bisa menjangkau aplikasi |
| Port aplikasi | Tidak dibuka ke internet, hanya lewat proxy Coolify | Kalau dibuka, batas percobaan login bisa diakali |
| MySQL | Versi 9.7 (LTS), tidak dibuka ke internet, akun khusus aplikasi (bukan root) | Kalau aplikasi bocor, kerusakannya terbatas di satu database |
| Program di container | `mysqldump` dan `mysql` dari MySQL 9.7 | Paket `default-mysql-client` di Debian berisi versi MariaDB, yang menolak pilihan backup kita |
| Scheduled Task | `./pos-buah backup:run`, jadwal `30 23 * * *` | Memakai zona waktu server. Kalau servernya UTC, tulis `30 16 * * *`. Coolify memberi notifikasi kalau gagal |
| Akun pertama | `./pos-buah user:create` | Jangan jalankan `db:seed`. Itu membuat akun contoh yang password-nya diketahui umum |
| Akun Coolify, Cloudflare, dan GitHub | Verifikasi dua langkah aktif | Siapa pun yang masuk ke sana bisa mengambil semua data |

Kalau domainnya lewat proxy Cloudflare (awan oranye), semua pengunjung terlihat datang dari alamat Cloudflare. Tambahkan jaringan Cloudflare di `PRIVATE_NETWORKS` pada `src/app.rs` lebih dulu.

## Yang tidak bisa dicegah aplikasi

- Transaksi offline yang belum terkirim tersimpan di PC kasir bersama kartu login kasirnya. Orang yang paham komputer dan memegang PC itu bisa menyalahgunakannya. Kunci layar PC, dan beri setiap kasir PIN yang tidak mudah ditebak.
- Jam transaksi offline mengikuti jam PC. Jam yang terlalu cepat dikoreksi server, tapi jam yang terlambat hanya bisa ditandai untuk dicek.
