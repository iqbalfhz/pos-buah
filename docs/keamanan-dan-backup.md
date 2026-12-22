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

## Online di Coolify

Coolify membuat aplikasinya dari `Dockerfile`. FrankenPHP tidak dipakai. Itu server untuk PHP, sedangkan aplikasi ini sudah punya server sendiri.

### Langkah

1. Aktifkan verifikasi dua langkah di akun Coolify, Cloudflare, dan GitHub. Siapa pun yang masuk ke sana bisa mengambil semua data.
2. Buat database: **+ New**, lalu MySQL dengan image `mysql:9.7`. Jangan aktifkan akses publik. Salin alamat internalnya (akun `mysql`, bukan `root`).
3. Buat aplikasi: **+ New**, pilih repositorinya, lalu Build pack **Dockerfile**. Isi **Ports Exposes** `8000` dan domain `https://domain-toko`. Jangan buka port ke server, karena batas percobaan login bisa diakali lewat situ.
4. Buat kunci baru di komputer sendiri dengan `laravel key:generate --show`, lalu simpan di aplikasi password. Jangan pakai kunci dari `.env` komputer.
5. Isi Environment Variables lewat **Developer view**:

   ```dotenv
   # coolify: literal buildtime=false
   APP_KEY=
   # coolify: literal buildtime=false
   APP_URL=https://domain-toko
   # coolify: literal buildtime=false
   DATABASE_URL=
   # coolify: literal buildtime=false
   FILESYSTEM_DISK=s3
   # coolify: literal buildtime=false
   AWS_ENDPOINT=https://ID_AKUN.r2.cloudflarestorage.com
   # coolify: literal buildtime=false
   AWS_DEFAULT_REGION=auto
   # coolify: literal buildtime=false
   AWS_BUCKET=
   # coolify: literal buildtime=false
   AWS_ACCESS_KEY_ID=
   # coolify: literal buildtime=false
   AWS_SECRET_ACCESS_KEY=
   ```

6. Deploy, lalu buka Terminal aplikasi dan jalankan `./pos-buah user:create` untuk akun pemilik. Jangan jalankan `db:seed`. Itu membuat akun contoh yang password-nya diketahui umum.
7. Jalankan `./pos-buah backup:run` di Terminal yang sama, lalu pastikan filenya muncul di bucket.
8. Buat Scheduled Task `./pos-buah backup:run` dengan jadwal `30 23 * * *`. Jadwalnya mengikuti zona waktu server. Kalau servernya UTC, tulis `30 16 * * *`. Coolify memberi notifikasi kalau gagal.

### Yang perlu diketahui

- Baris `buildtime=false` wajib ada. Tanpa itu, Coolify ikut memberikan password dan `APP_KEY` saat image dibuat, dan isinya bisa terbaca dari image.
- `FILESYSTEM_DISK=s3` wajib ada. Berkas di dalam container hilang setiap kali deploy, termasuk backup.
- Migrasi berjalan sendiri setiap kali aplikasi menyala. Kalau gagal, versi baru tidak jadi dipakai dan versi lama tetap online.
- Pemeriksaan kesehatan sudah ada di `Dockerfile`, jadi Healthcheck di Coolify dibiarkan mati. Kalau dinyalakan, isi path `/up` dan port `8000`.
- Build pertama paling lama dan paling berat, karena semua pustaka Rust dikompilasi. Kalau server kehabisan memori, pakai Build Server di Coolify.

Kalau domainnya lewat proxy Cloudflare (awan oranye), semua pengunjung terlihat datang dari alamat Cloudflare. Tambahkan jaringan Cloudflare di `PRIVATE_NETWORKS` pada `src/app.rs` lebih dulu.

## Yang tidak bisa dicegah aplikasi

- Transaksi offline yang belum terkirim tersimpan di PC kasir bersama kartu login kasirnya. Orang yang paham komputer dan memegang PC itu bisa menyalahgunakannya. Kunci layar PC, dan beri setiap kasir PIN yang tidak mudah ditebak.
- Jam transaksi offline mengikuti jam PC. Jam yang terlalu cepat dikoreksi server, tapi jam yang terlambat hanya bisa ditandai untuk dicek.
- Jam shift offline juga mengikuti jam PC, dan server tidak bisa memastikan shift itu benar terjadi. Karyawan yang paham komputer bisa mengirim shift offline buatan supaya gajinya bertambah. Karena itu shift offline karyawan baru ikut dibayar setelah pemilik menandainya "Sudah dicek" di Rincian shift. Periksa jam dan lemburnya dulu, dan pilih "Jangan dibayar" kalau shift itu tidak benar terjadi. Lemburnya, online maupun offline, juga baru dibayar setelah pemilik menyetujuinya.
