# Rancangan POS Usaha Buah (Laravel Rust)

Status: rancangan disetujui, 18 Desember 2026. Belum ada kode.
Nama usaha: POS Buah Bang Iqbal (sementara, bisa diubah dari halaman admin).

## 1. Tujuan

Aplikasi kasir untuk usaha buah, sekaligus proyek pertama untuk belajar Rust.

## 2. Sudah diputuskan

| Hal | Keputusan |
|---|---|
| Jenis usaha | Buah-buahan |
| Framework | Laravel Rust (masih beta 0.x) |
| Lingkungan kerja | Windows 11, VS Code, Laravel Herd 2.4 ke atas |
| Nama usaha | POS Buah Bang Iqbal untuk sementara. Bisa diubah dari halaman admin |
| Cabang | Satu toko dulu. Dukungan cabang ditunda sampai ada rencana pasti |
| Server | Server online, dengan mode offline di browser kasir |

## 3. Pertanyaan yang harus dijawab dulu (semua terjawab)

1. ~~Apa nama usahanya?~~ Terjawab: POS Buah Bang Iqbal, bisa diubah dari admin.
2. ~~Siapa yang memakai kasir: pemilik saja, atau ada karyawan? Kalau ada karyawan, apakah perlu hak akses dan shift?~~ Terjawab:
   - Kasir lebih sering dipakai karyawan. Pemilik juga bisa jadi kasir saat karyawan libur.
   - Pemilik mengecek semua transaksi per hari, minggu, dan bulan.
   - Shift wajib ada: Reguler (penuh dari buka sampai tutup), Shift 1, dan Shift 2. Jam operasional 08.00 s/d 22.00, dibagi dua untuk Shift 1 dan Shift 2.
   - Jam kerja Shift 1: 08.00–16.00. Jam kerja Shift 2: 14.00–22.00 (direvisi supaya 8 jam). Ada jam bersamaan 14.00–16.00.
   - Pergantian kasir: jam 15.00, tanpa keringanan. Mulai 15.00 transaksi masuk Shift 2.
   - Jam 15.00 akun kasir Shift 1 otomatis logout. Kalau lembur, harus login ulang.
   - Shift tidak melekat ke karyawan. Karyawan memilih shift setiap kali login.
   - Karyawan Shift 1 yang lembur dan login ulang: transaksinya masuk Shift 2.
   - Pilihan shift saat login dibatasi jam: sebelum 15.00 hanya Shift 1, mulai 15.00 hanya Shift 2. Transaksi 14.00–15.00 masuk Shift 1.
   - Reguler: dipakai pemilik saat menjaga toko sendiri (awal buka, sebelum punya karyawan). Hanya akun pemilik yang bisa memilih Reguler. Berlaku 08.00–22.00, tidak ikut logout otomatis jam 15.00. Pemilik boleh memilih Reguler, Shift 1, atau Shift 2.
   - Jam kerja 8 jam sehari dengan 1 jam istirahat. Istirahat diatur karyawan sendiri, tidak masuk sistem.
   - Hak akses. Pemilik bisa semua. Karyawan tidak boleh: menambah/mengubah data buah dan harga, mengubah nama usaha, menambah/mengubah akun karyawan. Karyawan boleh: transaksi, membatalkan transaksi, mencatat stok masuk, mencatat buah busuk/rusak/susut, dan melihat laporan harian saja.
   - Laporan: pemilik melihat laporan per hari, minggu, dan bulan.
   - Catatan shift: ada buka dan tutup shift. Saat login, karyawan mengisi uang awal di laci. Saat ganti shift, karyawan menghitung uang di laci, lalu sistem menampilkan selisih dibanding penjualan tunai.
   - Tutup Shift 1: mulai 14.45 aplikasi meminta karyawan menutup shift (hitung laci). Kalau sampai 15.00 belum ditutup, akun tetap logout dan shift ditandai "belum dihitung" untuk dicek pemilik.
   - Laporan harian karyawan: hanya transaksi di shift-nya sendiri hari itu.
   - Jam 22.00: Shift 2 dan Reguler tidak logout otomatis dan tidak dipaksa tutup, karena mungkin masih ramai. Kasir menutup shift sendiri setelah transaksi terakhir.
   - Transaksi lewat 22.00 dihitung lembur. Laporan shift menampilkan jam tutup shift dan lama lembur (disetujui).
   - Pemilik ingin ada perhitungan gaji karyawan di halaman admin. Selesai di versi 2, aturannya di tabel `payrolls` pada bagian 5.
3. ~~Bagaimana cara jualnya: per kg, per buah, per paket, atau campuran?~~ Terjawab:
   - Dua cara jual: ditimbang (berat dalam gram) untuk buah eceran, dan per paket untuk buah yang sudah dipacking. Tidak ada jual per buah.
   - Harga buah timbang ditulis per kg. Berat disimpan dalam gram. Subtotal = harga per kg x gram / 1000, lalu dibulatkan (aturan pembulatan: pertanyaan 7).
   - Paket: saat packing, stok buah timbang (gram) dikurangi dan stok paket (jumlah) ditambah. Contoh: 5 paket @1,2 kg. Saat paket terjual, yang berkurang hanya stok paket.
   - Cara packing: setiap kali packing, isi total gram tiap buah yang dipakai dan jumlah paket yang jadi (contoh: jeruk 3.000 g + apel 3.000 g = 5 paket). Tidak ada resep tetap.
   - Packing hanya boleh dicatat pemilik.
4. ~~Eceran saja, atau juga grosir dengan harga berbeda?~~ Terjawab:
   - Ada harga eceran dan harga grosir.
   - Patokan grosir: berat minimal. Setiap buah timbang punya harga grosir per kg dan berat minimal sendiri. Server otomatis memakai harga grosir kalau berat yang dibeli mencapai batas.
   - Paket: harga normal saja untuk sementara, tanpa grosir.
   - Harga grosir boleh kosong. Kalau kosong, buah selalu dijual dengan harga eceran.
   - Buah yang sama dimasukkan lebih dari sekali dalam satu transaksi: beratnya dijumlahkan untuk menentukan harga grosir.
5. ~~Apakah ada pelanggan yang boleh bayar belakangan (bon)?~~ Terjawab:
   - Boleh, tapi opsional dan hanya untuk pelanggan langganan yang sudah dikenal.
   - Dikerjakan di versi 2. Versi 1: semua transaksi lunas saat itu. Aturan bon diputuskan 22 Desember 2026, lihat bagian 7.
6. ~~Berat diketik manual, atau timbangan tersambung ke komputer? Saran: manual dulu.~~ Terjawab:
   - Berat diketik manual. Timbangan tidak disambung ke komputer.
   - Timbangan diatur ke gram. Kasir mengetik gram tanpa koma (contoh 1250). Layar kasir menampilkan juga dalam kg (1,25 kg) untuk pengecekan.
7. ~~Subtotal dibulatkan ke berapa: Rp1, Rp100, atau Rp500? Ke atas, ke bawah, atau terdekat?~~ Terjawab:
   - Dibulatkan ke kelipatan Rp500 terdekat. Contoh: Rp24.375 menjadi Rp24.500, Rp24.200 menjadi Rp24.000.
   - Angka tepat di tengah (contoh Rp24.250) dibulatkan ke bawah (Rp24.000).
   - Setiap baris dihitung sampai rupiah. Yang dibulatkan ke Rp500 hanya total akhir transaksi. Contoh: Rp24.375 + Rp18.200 = Rp42.575, dibulatkan menjadi Rp42.500.
   - Pecahan rupiah di baris (contoh Rp10.822,5) dibuang (dibulatkan ke bawah ke rupiah).
8. ~~Pembayaran apa saja: cash, QRIS, transfer, debit?~~ Terjawab:
   - Cash, QRIS, dan transfer bank. Tidak ada kartu debit.
   - Aplikasi tidak disambung ke bank/QRIS. Kasir memilih metode dan mengecek sendiri uang sudah masuk.
   - Satu transaksi satu metode pembayaran.
   - Metode pembayaran bisa diganti tanpa membatalkan transaksi, kalau pembeli berubah pikiran, tapi hanya sebelum transaksi disimpan. Setelah tersimpan, metode tidak bisa diubah.
   - Uang laci saat tutup shift dibandingkan dengan penjualan cash saja.
9. ~~Apakah struk perlu dicetak? Kalau ya, printer merek dan ukuran apa?~~ Terjawab:
   - Struk selalu dicetak di setiap transaksi.
   - Printer belum ada. Disarankan printer thermal USB dengan driver Windows, dicetak lewat fitur cetak browser (tetap jalan saat offline).
   - Ukuran kertas (58 mm atau 80 mm) bisa dipilih nanti di halaman Pengaturan.
   - Kirim struk lewat WhatsApp: versi 2. Caranya tombol yang membuka WhatsApp berisi teks struk, kasir menekan kirim sendiri. Tanpa API, gratis.
10. ~~Apakah harga modal dan pembelian dari pemasok perlu dicatat untuk menghitung laba?~~ Terjawab:
   - Ya. Setiap stok masuk dicatat harga belinya dan nama pemasoknya. Laporan menampilkan laba.
   - Modal dihitung rata-rata, diperbarui setiap stok masuk. Modal paket dihitung dari modal buah yang dipakai saat packing. Buah terbuang dihitung sebagai kerugian.
   - Karyawan boleh mengisi dan melihat harga beli saat mencatat stok masuk.
11. ~~Berapa komputer atau HP yang dipakai untuk kasir? Apakah harus tetap jalan tanpa internet?~~ Terjawab:
   - Satu PC/laptop di meja kasir. HP pemilik untuk melihat laporan dari rumah.
   - Kasir harus tetap bisa berjualan saat internet bermasalah.
   - Dipilih: aplikasi di server online. Saat internet mati, browser kasir menyimpan transaksi sementara, lalu menyinkronkan ke server saat online lagi.
   - Total saat offline: lihat bagian 6 aturan 1 (disetujui).
   - Login offline dengan PIN 6 angka. PIN tidak disimpan di PC kasir, dipakai sebagai kunci kartu login (lihat aturan bagian B di bagian 7). Hanya karyawan yang pernah login online di PC itu yang bisa login offline. Siapa yang berjualan terlihat dari nama kasir di transaksinya. Aturan shift tetap berlaku saat offline.
   - Stok tidak cukup (online maupun offline): penjualan tetap boleh, stok boleh minus, pemilik mendapat peringatan untuk memeriksa.
   - Nomor struk: DD-MM-YY-JamMenit-Urutan harian. Online: `18-12-26-1030-0003`. Offline: `18-12-26-1030-OFF-0003`. Urutan harian satu rangkaian untuk online dan offline, dihitung di PC kasir (hanya ada satu kasir). Server menolak nomor ganda. Nomor tidak berubah setelah sinkron. Kolom is_offline tetap disimpan di database. Urutan mulai dari 0001 setiap hari dan berlanjut walaupun online/offline berganti. Saat online, PC kasir mengambil nomor urut terakhir dari server supaya tidak mengulang.

## 4. Usulan fitur versi pertama

Diperbarui 18 Desember 2026 sesuai jawaban bagian 3. Disetujui.

1. Login dengan password saat online, PIN 6 angka saat offline. Pendaftaran publik ditutup. Akun karyawan dibuat pemilik.
2. Buka dan tutup shift: pilih shift saat login (dibatasi jam), isi uang awal laci, hitung laci saat tutup, tampilkan selisih dengan penjualan cash. Peringatan 14.45, logout otomatis Shift 1 jam 15.00.
3. Daftar produk (buah timbang dan paket): tambah, ubah, cari, nonaktifkan. Pemilik saja.
4. Ubah harga harian dengan cepat dari satu halaman: harga eceran, harga grosir, berat minimal grosir. Pemilik saja.
5. Layar kasir: pilih produk, isi gram atau jumlah paket, total, pilih metode bayar, kembalian, cetak struk.
6. Mode offline: transaksi disimpan di browser, lalu disinkronkan saat online.
7. Stok masuk dengan harga beli dan nama pemasok.
8. Catat buah busuk, rusak, atau susut.
9. Packing (pemilik saja): isi gram tiap buah yang dipakai dan jumlah paket yang jadi.
10. Riwayat dan pembatalan transaksi.
11. Laporan: penjualan, laba, buah terbuang, dan shift (selisih laci, lembur). Pemilik per hari, minggu, bulan. Karyawan hanya shift-nya sendiri hari itu. Peringatan untuk stok minus, shift "belum dihitung", dan transaksi offline yang hitungannya berbeda.
12. Pengaturan: nama usaha, alamat, telepon, media sosial, kalimat di bawah struk, ukuran kertas struk, pajak, batas diskon karyawan, serta pengingat bon dan stok. Pemilik saja.

### Rencana versi 2

1. Perhitungan gaji karyawan di halaman admin, memakai data shift dan lembur. Selesai 21 Desember 2026.
2. Bon untuk pelanggan langganan yang dikenal: daftar pelanggan, sisa utang, pelunasan. Aturannya di bagian 7. Selesai 22 Desember 2026.
3. Tombol kirim struk lewat WhatsApp (membuka WhatsApp berisi teks struk, tanpa API). Selesai 22 Desember 2026.
4. Stok opname: pemilik menimbang buah di toko, lalu stok disamakan dengan hasil timbang. Aturannya di bagian 7. Selesai 22 Desember 2026.
5. Kartu stok: riwayat perubahan stok satu produk, dari stok awal sampai stok akhir. Aturannya di bagian 7. Selesai 22 Desember 2026.
6. Tagih bon lewat WhatsApp: pesan berisi sisa utang dan bon yang belum lunas, dikirim pemilik sendiri dari WhatsApp. Aturannya di bagian 7. Selesai 22 Desember 2026.
7. Umur utang: berapa hari bon tertua pelanggan belum lunas, dan pengingat di Perlu dicek untuk yang terlalu lama. Aturannya di bagian 7. Selesai 22 Desember 2026.
8. Laporan per produk: terjual, penjualan, modal, buah terbuang, dan laba setiap produk dalam periode laporan. Aturannya di bagian 7. Selesai 22 Desember 2026.
9. Perkiraan stok habis: stok cukup untuk berapa hari menurut pemakaian 7 hari terakhir, dan pengingat di Perlu dicek untuk yang hampir habis. Aturannya di bagian 7. Selesai 23 Desember 2026.
10. Kas keluar: uang yang diambil dari laci saat shift (biaya toko atau diambil pemilik), supaya hitungan laci pas dan biaya toko mengurangi laba. Aturannya di bagian 7. Selesai 23 Desember 2026.
11. Modal di halaman Harga: modal rata-rata, harga beli terakhir, dan untung setiap harga eceran dan grosir saat pemilik mengetik, supaya harga tidak terpasang di bawah modal tanpa sadar. Aturannya di bagian 7. Selesai 23 Desember 2026.
12. Utang ke pemasok: daftar pemasok, stok masuk yang belum dibayar (tempo), sisa dan umur utang per pemasok, serta pembayaran dari laci atau di luar laci. Aturannya di bagian 7. Selesai 23 Desember 2026.
13. Batalkan stok masuk: daftar stok masuk hari ini di halaman Stok masuk, lalu pembatalan dengan alasan yang menarik lagi stok, utang tempo, dan modalnya. Aturannya di bagian 7. Selesai 23 Desember 2026.
14. Batalkan buah terbuang: daftar buah terbuang hari ini di halaman Buah terbuang, lalu pembatalan dengan alasan yang mengembalikan stoknya dan mengeluarkannya dari laba. Aturannya di bagian 7. Selesai 24 Desember 2026.
15. Batalkan packing: daftar packing hari ini di halaman Packing, lalu pembatalan dengan alasan oleh pemilik yang mengembalikan buahnya dan menarik paketnya. Aturannya di bagian 7. Selesai 24 Desember 2026.
16. Laba setelah gaji: Rincian laba di Laporan menampilkan gaji yang dibayar di periode itu dan laba setelah gaji. Aturannya di bagian 7. Selesai 24 Desember 2026.
17. Cari struk di Riwayat: pemilik mencari transaksi dari sebagian nomor struk atau nama pelanggan bon, di semua tanggal, misalnya untuk membatalkan atau mencetak ulang struk lama. Aturannya di bagian 7. Selesai 24 Desember 2026.
18. Batalkan gaji: rincian setiap gaji di halaman Gaji, lalu pembatalan dengan alasan oleh pemilik yang mengembalikan shift-nya menjadi belum dibayar dan mengeluarkan gajinya dari Laporan. Aturannya di bagian 7. Selesai 24 Desember 2026.
19. Riwayat harga: setiap perubahan harga eceran dan grosir dicatat bersama modal saat itu, lalu tampil per produk, dibuka dari halaman Harga dan kartu stok. Aturannya di bagian 7. Selesai 24 Desember 2026.
20. Daftar belanja: buah yang stoknya tidak cukup untuk 1 sampai 7 hari ke depan, dengan saran jumlah kg dari pemakaian 7 hari terakhir, dikelompokkan per pemasok untuk dikirim lewat WhatsApp atau dicetak. Aturannya di bagian 7. Selesai 26 Desember 2026.
21. Penjualan per jam: bagian Per jam di Laporan pemilik, berisi transaksi dan penjualan setiap jam toko, supaya jam ramai kelihatan untuk mengatur shift dan stok segar. Aturannya di bagian 7. Selesai 26 Desember 2026.
22. Label harga: label harga eceran dan grosir yang dicetak di kertas struk dari halaman Harga, dengan produk yang harganya berubah hari ini sudah terpilih. Aturannya di bagian 7. Selesai 26 Desember 2026.
23. Pesanan parsel dengan DP: parsel atau buah yang dipesan untuk diambil nanti, dengan DP dari 0 sampai lunas. Bukti pesanan bisa dicetak dan dikirim lewat WhatsApp. Saat diambil, pesanan menjadi penjualan biasa. Pemilik bisa membatalkannya, dengan DP dikembalikan atau hangus. Aturannya di bagian 7. Selesai 26 Desember 2026.
24. Retur sebagian: pembeli mengembalikan sebagian berat atau jumlah barang dari struk. Sisa totalnya dihitung ulang, uangnya kembali lewat cara bayar yang sama, dan buahnya kembali ke stok atau dibuang. Bukti retur tercetak, dan struk aslinya ditandai RETUR. Aturannya di bagian 7. Selesai 28 Desember 2026.
25. Umur stok buah: berapa hari buah yang masih ada di toko sudah menunggu sejak stok masuk atau packing, dengan anggapan buah yang lama terjual duluan. Tampil di daftar Produk dan kartu stok, dan masuk Perlu dicek kalau sudah selama batas tahan produknya. Aturannya di bagian 7. Selesai 28 Desember 2026.
26. Retur ke pemasok: buah yang rusak dari satu stok masuk dikembalikan ke pemasoknya dengan harga beli stok itu, seperti tidak jadi dibeli. Stok tempo memotong utang, stok lunas mengembalikan uang ke laci atau di luar laci. Retur bisa dibatalkan pemilik. Aturannya di bagian 7. Selesai 28 Desember 2026.
27. Biaya di luar laci: sewa, listrik, air, atau bensin yang dibayar pemilik dari rekening atau dompet, bukan dari laci, dicatat di halaman Biaya dengan tanggal bayarnya. Biayanya mengurangi laba bersih di Laporan. Aturannya di bagian 7. Selesai 28 Desember 2026.
28. Unduh laporan: Laporan yang sedang dilihat pemilik bisa diunduh sebagai CSV per hari, CSV per transaksi, atau satu file Excel, dan dicetak atau disimpan sebagai PDF ukuran A4. Aturannya di bagian 7. Selesai 28 Desember 2026.
29. Banding periode lalu: Penjualan, Transaksi, dan Laba di Laporan pemilik dibandingkan dengan periode sebelumnya, misalnya "Naik 12% dari 1–28 Nov 2026". Minggu dan bulan yang masih berjalan dibandingkan dengan hari yang sama di periode sebelumnya. Aturannya di bagian 7. Selesai 28 Desember 2026.
30. Catatan aktivitas: Halaman Aktivitas untuk pemilik menampilkan siapa melakukan apa di toko pada satu hari, selain penjualan biasa, misalnya batal struk, kas keluar, stok masuk, ubah harga, dan perubahan pengaturan atau akun dengan isi sebelum dan sesudahnya. Aturannya di bagian 7. Selesai 29 Desember 2026.
31. Rekap ke WhatsApp: tombol di Laporan pemilik yang membuka WhatsApp berisi ringkasan periode yang sedang dilihat, lalu pemilik memilih sendiri chat tujuannya. Aturannya di bagian 7. Selesai 29 Desember 2026.
32. Banding harga pemasok: halaman Harga menampilkan harga beli terakhir dari setiap pemasok dalam 30 hari terakhir untuk setiap buah, dengan yang termurah ditandai. Aturannya di bagian 7. Selesai 29 Desember 2026.
33. Penjualan per kasir: bagian Per kasir di Laporan pemilik dan ringkasan PDF berisi transaksi, penjualan, struk batal, retur, dan selisih laci setiap orang yang berjualan. Aturannya di bagian 7. Selesai 29 Desember 2026.
34. Struk tutup shift: ringkasan satu shift yang sudah ditutup, dicetak di kertas struk dari halaman shift, berisi penjualan per cara bayar, struk batal, retur, rincian laci sampai selisih, dan tempat tanda tangan untuk serah terima laci. Aturannya di bagian 7. Selesai 29 Desember 2026.
35. Pembelian per pemasok: bagian Per pemasok di Laporan pemilik, ringkasan PDF, dan sheet Pemasok di Excel, berisi stok masuk, dibeli, retur, bersih, dan sisa tempo setiap pemasok di periode itu. Aturannya di bagian 7. Selesai 29 Desember 2026.
36. Laporan tahunan: periode Tahun di Laporan pemilik, dengan tabel Per bulan, banding dengan tahun lalu, dan sheet Per bulan di Excel. Aturannya di bagian 7. Selesai 29 Desember 2026.
37. Kasbon karyawan: pemilik mencatat uang yang diambil karyawan lebih dulu, dari laci atau di luar laci. Sisa kasbon otomatis dipotong saat gajinya dibayar dan bisa dicicil. Kasbon bisa dibatalkan pemilik. Aturannya di bagian 7. Selesai 29 Desember 2026.
38. Harga obral: pemilik memasang harga lebih murah untuk satu produk sampai hari itu selesai, atau mengakhirinya lebih cepat. Kasir memakai yang lebih murah antara obral dan harga biasanya. Obral tertulis di layar kasir, struk, label harga, dan Laporan per produk. Aturannya di bagian 7. Selesai 29 Desember 2026.
39. Layar pelanggan: jendela kedua dari layar kasir yang menghadap pembeli, berisi belanjaan dan totalnya, lalu uang yang dibayar dan kembalian sebentar setelah bayar. Saat kosong berisi nama toko dan kalimat penutup struk. Aturannya di bagian 7. Selesai 29 Desember 2026.
40. Hitung laci per pecahan: saat menutup shift, online maupun offline, kasir mengisi berapa lembar atau keping setiap pecahan, dan totalnya terhitung sendiri. Rinciannya tampil di halaman shift dan struk tutup shift. Aturannya di bagian 7. Selesai 30 Desember 2026.
41. Cek QRIS dan transfer: pemilik mencentang setiap QRIS dan transfer yang sudah terlihat di rekening toko, dari halaman Cek pembayaran. Yang belum dicentang 2 hari kemudian masuk Perlu dicek. Aturannya di bagian 7. Selesai 30 Desember 2026.
42. Kode cepat produk: pemilik memberi produk kode 1 sampai 4 angka. Kasir mengetik kodenya lalu Enter untuk menambah produk itu, online maupun offline. Kode tertulis di kotak produk kasir, label harga, dan daftar Produk. Aturannya di bagian 7. Selesai 30 Desember 2026.
43. Tahan keranjang: kasir menyimpan belanjaan pembeli yang masih memilih, dengan nama atau ciri pembeli kalau perlu, lalu melayani pembeli lain dan melanjutkannya nanti. Disimpan di browser PC kasir, jadi jalan juga saat offline. Aturannya di bagian 7. Selesai 30 Desember 2026.
44. Bayar campuran: satu struk dibayar sebagian cash dan sisanya QRIS atau transfer, online maupun offline. Laci, laporan per cara bayar, halaman shift, struk tutup shift, dan Cek pembayaran memisahkan kedua bagiannya. Aturannya di bagian 7. Selesai 30 Desember 2026.
45. Faktur bon A4: pemilik mencetak faktur untuk pelanggan bon dari halaman pelanggan, berisi setiap bon yang belum lunas dengan rincian buahnya, retur, bagian yang sudah dibayar, dan total sisa utang. Bisa disimpan sebagai PDF. Aturannya di bagian 7. Selesai 30 Desember 2026.
46. Ongkos angkut stok masuk: ongkir atau upah kuli untuk buah yang masuk dicatat bersama harga beli. Ongkosnya masuk ke modal rata-rata, tapi tidak jadi utang ke pemasok. Aturannya di bagian 7. Selesai 30 Desember 2026.
47. Pesanan diantar: pesanan bisa diambil atau diantar kurir toko, dengan alamat, nomor WhatsApp, jam antar, dan ongkir. Ongkirnya tidak kena pajak, masuk laba, dan bukan penjualan buah. Aturannya di bagian 7. Selesai 30 Desember 2026.
48. Potongan per struk: kasir memotong sekian rupiah dari seluruh belanjaan sebelum pajak, online maupun offline, dan potongannya ikut batas diskon karyawan. Aturannya di bagian 7. Selesai 30 Desember 2026.

## 5. Usulan struktur database

Diperbarui 18 Desember 2026. Disetujui. Uang disimpan sebagai bilangan bulat rupiah. Berat disimpan dalam gram (1,25 kg = 1250).

### users (bawaan framework, ditambah)

| Kolom | Keterangan |
|---|---|
| role | `pemilik` atau `karyawan` |
| pin_hash | PIN 6 angka yang sudah diacak, untuk login offline |
| pin_set_at | Kapan PIN terakhir dibuat atau diganti. PC kasir memakainya untuk tahu PIN mana yang sudah lama |
| is_active | Akun tidak dihapus, hanya dinonaktifkan |
| shift_wage | Upah per shift. 0 berarti belum diisi |
| overtime_wage | Upah lembur per jam |

Diputuskan 21 Desember 2026: akun diatur pemilik di halaman Karyawan (tambah akun, ganti password dan PIN, nonaktifkan). Akun nonaktif tidak bisa login, dan kalau sedang login langsung dikeluarkan. Password baru mengakhiri semua sesi akun itu. Pemilik mengubah akunnya sendiri di halaman yang sama, tapi tidak bisa mengubah akun pemilik lain. Akun pemilik dibuat lewat perintah `user:create`.

### products

| Kolom | Keterangan |
|---|---|
| id | |
| name | Nama buah atau paket |
| code | Kode cepat yang diketik di kasir, 1 sampai 9999, unik termasuk produk nonaktif. Kosong kalau tidak ada |
| sell_by | `berat` atau `paket` |
| price | Harga eceran: per kg untuk `berat`, per paket untuk `paket` |
| wholesale_price | Harga grosir per kg. Kosong kalau tidak ada grosir. Paket selalu kosong |
| wholesale_min_gram | Berat minimal untuk harga grosir. Kosong kalau tidak ada grosir |
| stock | Gram untuk `berat`, jumlah untuk `paket`. Boleh minus |
| avg_cost | Modal rata-rata: per kg untuk `berat`, per paket untuk `paket` |
| is_active | Produk tidak dihapus, hanya dinonaktifkan |
| shelf_life_days | Berapa hari buahnya tahan di toko, 1 sampai 90. Kosong berarti tidak diingatkan |

### shifts

| Kolom | Keterangan |
|---|---|
| id | |
| uuid | Tanda unik shift. PC kasir memakainya untuk mengirim shift dan transaksi offline |
| user_id | Kasir yang membuka shift |
| type | `reguler`, `shift_1`, atau `shift_2` |
| opening_cash | Uang awal di laci |
| opened_at | |
| closed_at | Kosong kalau shift masih berjalan |
| counted_cash | Uang laci saat tutup. Kosong kalau "belum dihitung" |
| cash_count | Berapa lembar atau keping setiap pecahan saat laci dihitung, mulai 30 Desember 2026. Kosong untuk shift yang dihitung sebagai satu jumlah |
| is_offline | Ya kalau dibuka atau ditutup saat offline, jadi jamnya dari PC kasir |
| payroll_id | Pembayaran gaji yang mencakup shift ini. Kosong kalau belum dibayar |
| needs_review | Ya kalau shift offline karyawan ini belum dicek pemilik, jadi belum ikut dibayar |
| pay_refused | Ya kalau pemilik memutuskan shift ini tidak dibayar |
| overtime_approved | Keputusan pemilik soal lemburnya. Kosong kalau belum diputuskan |

Selisih laci dan lama lembur dihitung saat laporan dibuat, tidak disimpan.

Diputuskan 21 Desember 2026: lembur dihitung dari 22.00 sampai shift ditutup. Kasir Shift 1 yang lanjut ke Shift 2 tidak dihitung lembur. Shift yang belum dihitung tidak punya lama lembur, karena jam tutupnya mengikuti shift berikutnya.

Diputuskan 20 Desember 2026:
- Semua jam shift memakai WIB (Asia/Jakarta).
- Karyawan wajib membuka shift setelah login. Pemilik hanya membuka shift saat menjadi kasir.
- Hanya satu shift boleh terbuka, karena lacinya satu. Kasir yang login lagi melanjutkan shift-nya sendiri. Membuka shift baru menutup shift yang tertinggal sebagai "belum dihitung".

### payrolls

Satu baris untuk setiap gaji yang dibayar. Angkanya disalin saat dibayar dan tidak berubah lagi.

| Kolom | Keterangan |
|---|---|
| id | |
| user_id | Karyawan yang dibayar |
| first_day, last_day | Tanggal shift pertama dan terakhir yang dibayar |
| shift_count | Jumlah shift |
| shift_wage | Salinan upah per shift |
| overtime_minutes | Jumlah menit lembur |
| overtime_wage | Salinan upah lembur per jam |
| bonus, deduction | Tambahan dan potongan dari pemilik |
| advance_deduction | Potongan kasbon, di luar deduction. 0 kalau tidak ada |
| note | Alasan bonus atau potongan. Wajib kalau salah satunya diisi |
| total | Uang yang dibayar, setelah potongan kasbon |
| paid_by | Pemilik yang membayar. Kosong untuk gaji yang dibayar sebelum 29 Desember 2026 |
| created_at | Kapan dibayar |
| cancelled_at, cancelled_by, cancel_reason | Waktu, yang membatalkan, dan alasannya. Kosong kalau gaji sah |

Diputuskan 21 Desember 2026, untuk gaji karyawan (versi 2):
- Gaji = jumlah shift x upah per shift + lembur yang disetujui + bonus - potongan. Lembur dihitung per menit dari upah per jam, dan pecahan rupiah dibuang.
- Shift 1 dan Shift 2 di hari yang sama dibayar dua shift. Shift yang sama, kalau ditutup lalu dibuka lagi di hari itu, tetap dibayar satu.
- Yang dibayar adalah semua shift selesai yang belum dibayar sampai tanggal yang dipilih. Shift offline ikut dibayar setelah dicek pemilik, di gaji berikutnya kalau terlambat terkirim.
- Upah yang diganti berlaku untuk semua shift yang belum dibayar.
- Gaji yang sudah dibayar tidak bisa diubah. Kekeliruan diperbaiki lewat bonus atau potongan di gaji berikutnya, atau dengan membatalkan gaji di hari itu juga (lihat keputusan 24 Desember 2026 di bagian 7).
- Hanya pemilik yang bisa melihat upah dan gaji. Pemilik sendiri tidak digaji.
- Laba di Laporan belum dikurangi gaji. Di bawahnya tampil gaji yang dibayar dan laba bersih, lihat keputusan 24 Desember 2026 dan biaya di luar laci 28 Desember 2026 di bagian 7.

### sales

| Kolom | Keterangan |
|---|---|
| id | |
| uuid | Tanda unik dari browser kasir. Transaksi yang terkirim dua kali hanya disimpan sekali. Kosong untuk transaksi sebelum mode offline |
| number | Nomor struk, unik. Online: 18-12-26-1030-0003. Offline: 18-12-26-1030-OFF-0003 |
| shift_id | Shift saat transaksi dicatat |
| user_id | Yang mencatat |
| tax_percent | Salinan persen pajak saat dijual. 0 berarti tanpa pajak |
| tax | Pajak dalam rupiah, sudah termasuk di total |
| total | Jumlah subtotal + pajak, dibulatkan ke Rp500 terdekat (tepat di tengah ke bawah) |
| payment_method | `cash`, `qris`, `transfer`, atau `bon` |
| paid_amount | Uang diterima |
| change_amount | Kembalian |
| cash_part | Bagian yang dibayar cash saat sisanya lewat QRIS atau transfer (bayar campuran), dengan `payment_method` untuk sisanya. 0 untuk pembayaran biasa |
| customer_id | Pelanggan yang berutang untuk transaksi bon. Kosong untuk metode lain |
| customer_debt | Sisa utang pelanggan setelah transaksi bon ini, seperti tercetak di struk |
| is_offline | Ya kalau dicatat saat offline |
| needs_review | Ya kalau hitungan server berbeda dengan hitungan browser, jam transaksinya di luar jam shift, atau diskonnya lewat batas karyawan. Jadi tidak setelah pemilik menekan "Sudah dicek" |
| recalculated_total | Total transaksi offline menurut harga dan pajak di server saat terkirim |
| order_id | Pesanan yang diambil lewat transaksi ini. Kosong untuk penjualan biasa |
| deposit | DP pesanan yang sudah dibayar sebelumnya, bagian dari total. 0 untuk penjualan biasa |
| shipping_fee | Ongkir pesanan yang diantar, bagian dari total. Tidak kena pajak, masuk laba, dan bukan penjualan buah. 0 untuk penjualan biasa |
| voided_at | Kosong kalau transaksi sah |
| created_at | Waktu transaksi |

Diputuskan 20 Desember 2026: saat online, nomor struk dibuat server (urutan harian per hari WIB, transaksi batal tetap dihitung). Saat offline (langkah 10), PC kasir melanjutkan dari nomor terakhir server.

Diputuskan 21 Desember 2026: karyawan hanya bisa membatalkan transaksinya sendiri selama shift-nya masih terbuka. Pemilik bisa membatalkan semua transaksi, dan selisih laci shift yang sudah ditutup ikut berubah. Alasan pembatalan wajib diisi, lalu tampil di struk bersama nama yang membatalkan dan waktunya.

### sale_items

| Kolom | Keterangan |
|---|---|
| id | |
| sale_id | |
| product_id | |
| product_name | Salinan nama saat dijual |
| sell_by | Salinan cara jual saat dijual |
| price | Harga yang dipakai saat dijual (eceran, grosir, atau obral) |
| cost | Salinan modal rata-rata saat dijual, untuk menghitung laba |
| quantity | Gram atau jumlah paket |
| discount | Diskon dalam rupiah untuk seluruh baris. 0 kalau tanpa diskon |
| cart_discount | Bagian baris ini dari potongan per struk, dibagi sebanding nilai baris setelah diskonnya. 0 kalau tanpa potongan |
| subtotal | Berat: price x gram / 1000, pecahan rupiah dibuang. Paket: price x jumlah. Lalu dikurangi discount dan cart_discount |
| is_markdown | Ya kalau dijual dengan harga obral |

Diputuskan 21 Desember 2026, untuk diskon, pajak, dan isi struk:
- Diskon diberikan per barang dalam rupiah, dan tidak boleh melebihi harga barang itu.
- Semua diskon dari karyawan dalam satu transaksi paling banyak sekian persen dari belanjaan sebelum diskon. Pemilik tidak dibatasi.
- Pajak dihitung dari belanjaan setelah diskon, dan pecahan rupiahnya dibuang. Kalau 0, baris pajak tidak dicetak.
- Diskon offline yang lewat batas tetap disimpan, karena pembeli sudah pergi, tapi ditandai untuk dicek pemilik.
- Mencetak ulang struk lama memakai alamat dan kalimat struk yang sekarang, tapi pajak dan diskonnya tetap yang lama.

### stock_movements

| Kolom | Keterangan |
|---|---|
| id | |
| product_id | |
| user_id | Yang mencatat |
| sale_id | Diisi kalau terkait transaksi |
| type | `masuk`, `terjual`, `terbuang`, `batal`, `packing`, `opname`, `batal_masuk`, `batal_terbuang`, `batal_packing`, `retur`, `retur_pemasok`, `batal_retur_pemasok` |
| quantity | Gram atau jumlah, plus atau minus |
| cost | Total nilai modal baris ini, tandanya sama dengan quantity. `masuk`: harga beli, tanpa ongkos angkut. `terbuang`: nilai yang hilang. `packing`: nilai yang pindah. `opname`: nilai selisih hitungan stok. `batal_masuk`: harga beli yang ditarik lagi. `batal_terbuang`: nilai yang kembali. `batal_packing`: nilai yang pindah balik. `retur`: nilai saat terjual yang kembali. `retur_pemasok`: harga beli yang dipotong dari utang atau dikembalikan pemasok. `batal_retur_pemasok`: harga beli yang kembali |
| transport_cost | Ongkos angkut stok masuk (ongkir atau upah kuli). Masuk ke modal rata-rata, tapi bukan utang ke pemasok dan tidak ikut dikembalikan saat retur ke pemasok. Hanya untuk `masuk`, 0 kalau tidak ada |
| supplier_id | Pemasok. Hanya untuk `masuk` dan `retur_pemasok` |
| supplier_name | Nama pemasok saat stok masuk, seperti yang tampil di kartu stok. Hanya untuk `masuk` dan `retur_pemasok` |
| on_credit | `masuk` yang belum dibayar (tempo): harga belinya jadi utang ke pemasok. Bawaannya tidak. Di `retur_pemasok` disalin dari stok masuknya: harga belinya mengurangi utang |
| previous_avg_cost | Modal rata-rata produk tepat sebelum baris ini, untuk dikembalikan saat dibatalkan. Hanya untuk `masuk`, `retur_pemasok`, dan baris paket dari `packing`. Kosong untuk stok masuk yang dicatat sebelum 23 Desember 2026 dan packing sebelum 24 Desember 2026 |
| packing_id | Hanya untuk baris buah dari `packing`: baris paket dari packing yang sama. Kosong untuk packing yang dicatat sebelum 24 Desember 2026 |
| stock_entry_id | Hanya untuk `retur_pemasok`: baris `masuk` asal buahnya |
| shift_id | Hanya untuk `retur_pemasok` lunas yang uangnya masuk laci: shift yang lacinya menerima uang itu |
| cancelled_at | Kapan stok masuk, buah terbuang, packing, atau retur ke pemasok ini dibatalkan. Hanya untuk `masuk`, `terbuang`, `packing`, dan `retur_pemasok` |
| cancelled_by | Yang membatalkan |
| cancel_reason | Alasan pembatalan |
| note | `terbuang`: busuk, rusak, atau susut. `batal`, `batal_masuk`, `batal_terbuang`, `batal_packing`, dan `batal_retur_pemasok`: alasan pembatalan. `retur` dan `retur_pemasok`: alasan retur |
| created_at | |

Packing dicatat sebagai beberapa baris `packing`: minus untuk tiap buah yang dipakai, plus untuk paket yang jadi. Setiap baris buah menunjuk ke baris paketnya lewat `packing_id`.
Stok opname dicatat sebagai satu baris `opname` per produk yang berubah: minus kalau buahnya kurang, plus kalau lebih.
Stok masuk yang dibatalkan tetap ada dan diberi `cancelled_at`, lalu satu baris `batal_masuk` menarik lagi jumlah dan harga belinya.
Buah terbuang yang dibatalkan juga tetap ada dan diberi `cancelled_at`, lalu satu baris `batal_terbuang` mengembalikan jumlah dan nilainya.
Packing yang dibatalkan juga tetap ada. Semua barisnya diberi `cancelled_at`, lalu satu baris `batal_packing` untuk setiap baris itu mengembalikan buahnya dan menarik paketnya.
Setiap baris yang diretur dicatat sebagai satu baris `retur` (plus) dengan sale_id-nya. Kalau buahnya dibuang, ada juga satu baris `terbuang` (minus, tanpa sale_id) dengan nilai yang sama dan catatan "Retur nomor-struk: alasan".
Buah yang dikembalikan ke pemasok dicatat sebagai satu baris `retur_pemasok` (minus) yang menunjuk ke stok masuknya lewat `stock_entry_id`. Retur yang dibatalkan tetap ada dan diberi `cancelled_at`, lalu satu baris `batal_retur_pemasok` mengembalikan jumlah dan harga belinya.

### settings

Hanya satu baris, dibuat oleh migration dengan nama dari `APP_NAME` dan kertas 58 mm.

| Kolom | Keterangan |
|---|---|
| id | |
| business_name | Nama usaha, tampil di aplikasi dan struk |
| address, phone, social_media | Dicetak di bagian atas struk. Boleh kosong |
| receipt_footer | Kalimat di bawah struk. Bawaannya "Terima kasih", boleh kosong |
| receipt_paper_width | Lebar kertas struk: 58 atau 80 (mm) |
| tax_percent | Pajak yang ditambahkan di atas harga barang, 0 sampai 100. Bawaannya 0 |
| max_discount_percent | Batas diskon karyawan, dalam persen dari belanjaan. Bawaannya 0 (tidak boleh memberi diskon) |
| debt_reminder_days | Bon yang belum lunas lebih dari sekian hari masuk Perlu dicek, 0 sampai 365. Bawaannya 14, kosong berarti tidak diingatkan |
| stock_reminder_days | Produk yang stoknya cukup untuk kurang dari sekian hari masuk Perlu dicek, 1 sampai 30. Bawaannya 2, kosong berarti tidak diingatkan |
| payment_checks_from | Sejak kapan QRIS dan transfer perlu dicentang. Diisi saat fitur cek pembayaran dipasang di toko yang sudah berjalan, kosong kalau sejak awal |
| updated_at | |

### customers

Pelanggan langganan yang boleh bon. Diisi pemilik.

| Kolom | Keterangan |
|---|---|
| id | |
| name | Nama, tidak boleh kembar. Contoh "Bu Siti (warung)" |
| phone, note | Nomor HP dan catatan. Boleh kosong |
| debt_limit | Batas utang. Kosong berarti tanpa batas, 0 berarti tidak boleh bon |
| is_active | Pelanggan nonaktif tidak bisa bon lagi, tapi masih bisa membayar sisa utangnya |
| created_at, updated_at | |

### debt_payments

Pembayaran (pelunasan) bon. Tidak dihapus, hanya dibatalkan satu kali.

| Kolom | Keterangan |
|---|---|
| id | |
| customer_id | Pelanggan yang membayar |
| user_id | Kasir yang menerima uangnya |
| shift_id | Shift kasir itu. Kosong kalau pemilik mencatat QRIS atau transfer tanpa shift |
| amount | Jumlah dibayar, 1 sampai sisa utang |
| payment_method | `cash`, `qris`, atau `transfer` |
| customer_debt | Sisa utang setelah pembayaran ini, seperti tercetak di struk |
| cancelled_at, cancelled_by, cancel_reason | Waktu, yang membatalkan, dan alasannya. Kosong kalau pembayaran sah |
| created_at | Waktu dibayar |

### cash_outs

Kas keluar: uang yang diambil dari laci saat shift. Tidak dihapus, hanya dibatalkan satu kali.

| Kolom | Keterangan |
|---|---|
| id | |
| user_id | Yang mengambil uangnya |
| shift_id | Shift yang lacinya dipakai |
| type | `biaya_toko` (plastik, es batu, parkir; mengurangi laba) atau `diambil_pemilik` (hanya mengurangi isi laci) |
| amount | Jumlah, 1 sampai uang yang seharusnya ada di laci |
| note | Untuk apa uangnya |
| cancelled_at, cancelled_by, cancel_reason | Waktu, yang membatalkan, dan alasannya. Kosong kalau kas keluar sah |
| created_at | Waktu diambil |

### expenses

Biaya di luar laci: sewa, listrik, air, atau bensin yang dibayar pemilik dari rekening atau dompet. Tidak dihapus, hanya dibatalkan satu kali.

| Kolom | Keterangan |
|---|---|
| id | |
| user_id | Pemilik yang mencatat |
| paid_on | Tanggal bayar (hari toko, WIB), dari 31 hari yang lalu sampai hari ini |
| amount | Jumlah, Rp1 sampai Rp100.000.000 |
| note | Untuk apa uangnya |
| cancelled_at, cancelled_by, cancel_reason | Waktu, yang membatalkan, dan alasannya. Kosong kalau biaya sah |
| created_at, updated_at | |

### advances

Kasbon: uang yang diambil karyawan lebih dulu dari gajinya, mulai 29 Desember 2026. Tidak dihapus, hanya dibatalkan satu kali.

| Kolom | Keterangan |
|---|---|
| id | |
| user_id | Karyawan yang kasbon |
| recorded_by | Pemilik yang memberi |
| shift_id | Shift yang lacinya dipakai. Kosong kalau di luar laci |
| amount | Jumlah, Rp1 sampai Rp100.000.000 |
| note | Catatan, boleh kosong |
| cancelled_at, cancelled_by, cancel_reason | Waktu, yang membatalkan, dan alasannya. Kosong kalau kasbon sah |
| created_at, updated_at | |

### suppliers

Pemasok: tempat membeli buah dan paket. Tidak dihapus, hanya dinonaktifkan.

| Kolom | Keterangan |
|---|---|
| id | |
| name | Nama, harus beda dari pemasok lain |
| phone | Nomor HP, boleh kosong |
| note | Catatan, boleh kosong |
| is_active | Pemasok nonaktif tidak bisa dipilih di Stok masuk, tapi utangnya tetap bisa dibayar |

### supplier_payments

Pembayaran utang ke pemasok. Tidak dihapus, hanya dibatalkan satu kali.

| Kolom | Keterangan |
|---|---|
| id | |
| supplier_id | Pemasok yang dibayar |
| user_id | Pemilik yang mencatat |
| shift_id | Shift yang lacinya dipakai. Kosong kalau dibayar di luar laci |
| amount | Jumlah, 1 sampai sisa utang (dan sampai isi laci kalau dari laci) |
| cancelled_at, cancelled_by, cancel_reason | Waktu, yang membatalkan, dan alasannya. Kosong kalau pembayaran sah |
| created_at | Waktu dibayar |

### price_changes

Riwayat harga. Satu baris untuk harga awal produk baru dan untuk setiap simpan harga yang mengubah harga produk itu. Tidak pernah diubah atau dihapus.

| Kolom | Keterangan |
|---|---|
| id | |
| product_id | Produk yang harganya berubah |
| user_id | Pemilik yang mengubah |
| previous_price, previous_wholesale_price, previous_wholesale_min_gram | Harga eceran, harga grosir, dan berat minimal grosir sebelumnya. Semua kosong untuk harga awal |
| price, wholesale_price, wholesale_min_gram | Harga sesudahnya |
| avg_cost | Modal rata-rata produk saat harganya diubah |
| created_at | Waktu diubah |

### orders

Pesanan untuk diambil atau diantar nanti. Tidak bisa diubah, hanya dibatalkan satu kali. Pesanan dianggap sudah selesai selama ada transaksi sah dengan order_id-nya.

| Kolom | Keterangan |
|---|---|
| id | Nomor bukti pesanan |
| customer_name | Nama pemesan |
| phone | Nomor WhatsApp pemesan, boleh kosong. Hanya terlihat oleh pemilik dan yang mencatat |
| pickup_on | Tanggal ambil atau antar, hari toko (WIB) |
| note | Catatan, boleh kosong |
| is_delivery | Ya kalau diantar kurir toko |
| delivery_address | Alamat antar, wajib untuk pesanan diantar. Hanya terlihat oleh pemilik dan yang mencatat, seperti phone |
| delivery_time | Jam antar seperti "sekitar 10.00", boleh kosong |
| tax_percent, tax, total | Seperti di sales. Dihitung saat pesanan dicatat dan dipakai lagi saat diambil. Total sudah termasuk ongkir |
| shipping_fee | Ongkir, 0 sampai Rp1.000.000. Tidak kena pajak. 0 untuk pesanan yang diambil |
| deposit | DP, 0 sampai total |
| deposit_method | `cash`, `qris`, atau `transfer`. Kosong kalau tanpa DP |
| shift_id | Shift yang lacinya menerima DP tunai. Kosong untuk DP nontunai dan pesanan tanpa DP |
| user_id | Yang mencatat |
| cancelled_at, cancelled_by, cancel_reason | Waktu, pemilik yang membatalkan, dan alasannya. Kosong kalau tidak dibatalkan |
| deposit_outcome | `dikembalikan` atau `hangus`, untuk pesanan batal yang punya DP |
| refund_shift_id | Shift yang lacinya dipakai mengembalikan DP. Kosong kalau dikembalikan di luar laci |
| created_at | Waktu dicatat |

### order_items

| Kolom | Keterangan |
|---|---|
| id | |
| order_id | |
| product_id | |
| product_name, sell_by, price, quantity, discount, subtotal | Seperti di sale_items, dihitung saat pesanan dicatat. Modal baru diambil saat pesanan diambil |

### sale_returns

Barang yang dikembalikan pembeli dari satu transaksi. Tidak bisa diubah atau dibatalkan. Satu transaksi boleh diretur berkali-kali sampai barangnya habis.

| Kolom | Keterangan |
|---|---|
| id | |
| sale_id | Transaksi yang diretur |
| user_id | Yang mencatat |
| shift_id | Shift yang lacinya dipakai mengembalikan uang tunai. Kosong kalau dari luar laci atau bukan tunai |
| refund | Uang yang dikembalikan lewat cara bayar transaksinya. Untuk bon: utang yang berkurang |
| tax | Pajak yang ikut dikembalikan, bagian dari refund |
| reason | Alasan retur, paling banyak 200 huruf |
| created_at | Waktu retur, hari yang dipakai laporan |

### sale_return_items

| Kolom | Keterangan |
|---|---|
| id | |
| sale_return_id | |
| sale_item_id | Baris struk yang diretur. Nama, harga, dan diskonnya diambil dari sini |
| quantity | Gram atau jumlah paket yang kembali |
| subtotal | Turunnya subtotal baris itu, tanpa pajak |
| cost | Nilai modal saat terjual dari buah yang kembali |
| discarded | Ya kalau buahnya dibuang, tidak kalau kembali ke stok |

### markdowns

Harga obral, mulai 29 Desember 2026. Satu baris untuk setiap obral yang dipasang. Tidak dihapus.

| Kolom | Keterangan |
|---|---|
| id | |
| product_id | Produk yang diobral |
| price | Harga obral per kg atau per paket, lebih murah dari harga eceran saat dipasang |
| created_by | Pemilik yang memasang |
| ended_at, ended_by | Kapan dan siapa yang mengakhiri lebih cepat, atau yang memasang obral baru untuk produk itu. Kosong kalau obral berakhir sendiri di akhir hari |
| created_at, updated_at | Obral berlaku dari created_at sampai hari toko itu selesai (WIB) |

### payment_checks

Centang pemilik untuk QRIS dan transfer yang sudah terlihat di rekening toko, mulai 30 Desember 2026. Tidak dihapus: membatalkan centang mengisi unchecked_at, dan mencentang lagi menambah baris baru.

| Kolom | Keterangan |
|---|---|
| id | |
| sale_id, order_id, debt_payment_id | Tepat satu yang terisi: transaksi, DP pesanan, atau bayar bon yang dicentang |
| checked_by | Pemilik yang mencentang |
| unchecked_at, unchecked_by | Kapan dan siapa yang membatalkan centangnya. Kosong selama centangnya berlaku |
| created_at, updated_at | created_at adalah waktu dicentang |

### change_logs

Catatan perubahan pengaturan, akun, dan produk untuk halaman Aktivitas, mulai 29 Desember 2026. Satu baris untuk setiap akun atau produk baru dan setiap simpan yang mengubah sesuatu. Tidak pernah diubah atau dihapus.

| Kolom | Keterangan |
|---|---|
| id | |
| user_id | Yang mengubah |
| subject | pengaturan, akun, atau produk |
| subject_id | Baris pengaturan, akun, atau produk yang diubah |
| subject_name | Namanya sesudah diubah (nama usaha untuk pengaturan) |
| is_new | Ya untuk akun atau produk baru |
| changes | Daftar perubahan yang sudah ditulis, misalnya "Pajak: 10% → 11%". Password dan PIN hanya "Password diganti" atau "PIN diganti", tanpa isinya |
| created_at | Waktu diubah |

## 6. Aturan

1. Harga dan total dihitung di server. Angka dari browser tidak dipercaya.
   Pengecualian saat offline: browser menghitung total memakai daftar harga terakhir yang tersimpan (termasuk grosir dan pembulatan). Saat online lagi, server menghitung ulang. Kalau berbeda, transaksi tetap disimpan apa adanya, tapi ditandai untuk dicek pemilik.
2. Transaksi, perubahan stok, dan catatan stok disimpan dalam satu transaksi database. Kalau satu gagal, semua batal.
3. Transaksi tidak dihapus, hanya dibatalkan satu kali. Stok kembali saat dibatalkan, senilai modal saat dijual. Modal rata-rata tidak berubah.
4. Perubahan harga tidak mengubah transaksi lama.
5. Transaksi dan buah terbuang yang dibatalkan tidak dihitung di laporan. Laba = penjualan - pajak - modal buah terjual - buah terbuang + selisih stok opname (minus kalau kurang, plus kalau lebih) - biaya toko.
6. Stok boleh minus. Penjualan tidak ditolak karena stok, tapi pemilik mendapat peringatan.
7. Modal rata-rata diperbarui setiap stok masuk dan packing: (modal lama x stok lama + nilai masuk) / stok baru, dibulatkan ke rupiah terdekat. Kalau stok lama 0 atau minus, modal baru = harga yang masuk saja. Buah terbuang menurunkan stok tanpa mengubah modal rata-rata.
8. Metode pembayaran hanya bisa diganti sebelum transaksi disimpan.

## 7. Urutan pengerjaan

Diperbarui 18 Desember 2026. Disetujui.

| Langkah | Selesai kalau |
|---|---|
| 1. Rancangan | Bagian 3 terjawab, bagian 4 dan 5 disetujui |
| 2. Buat proyek dan login | Bisa login, pendaftaran publik ditutup, peran pemilik dan karyawan berjalan |
| 3. Daftar produk dan harga | Bisa tambah, cari, nonaktifkan, dan ubah harga eceran dan grosir dengan cepat |
| 4. Stok masuk, terbuang, dan packing | Tes lolos: stok dan modal rata-rata sesuai catatan |
| 5. Shift | Tes lolos: pilihan shift sesuai jam, logout 15.00, selisih laci benar |
| 6. Simpan transaksi | Tes lolos: subtotal berat, grosir, dan pembulatan benar, stok berkurang, gagal berarti semua batal |
| 7. Layar kasir dan struk | Satu penjualan selesai dari pilih buah sampai struk tercetak |
| 8. Pembatalan | Tes lolos: stok kembali, tidak bisa batal dua kali |
| 9. Laporan | Total dan laba cocok dengan transaksi sah |
| 10. Mode offline | Penjualan saat offline tersinkron, hitung ulang server benar, nomor struk tidak ganda |
| 11. Keamanan dan backup | Semua celah ditutup, backup berhasil dipulihkan |

Diputuskan 20 Desember 2026: halaman Pengaturan (nama usaha dan lebar struk) dibuat sebagai langkah kecil setelah langkah 9. Sampai saat itu, struk memakai nama dari `APP_NAME` dan kertas 58 mm.

Diputuskan 21 Desember 2026, untuk laporan (langkah 9):
- Karyawan hanya melihat penjualannya sendiri hari ini, tanpa modal dan laba.
- Pemilik memilih hari, minggu (Senin sampai Minggu), atau bulan kalender. Minggu dan bulan menampilkan ringkasan dan tabel per hari.
- Laporan hari menampilkan catatan stok (masuk, terbuang, packing).
- Peringatan transaksi offline yang hitungannya berbeda dibuat bersama langkah 10.

Diputuskan 21 Desember 2026, untuk mode offline (langkah 10), dikerjakan dalam tiga bagian:
- A. Tetap bisa jual saat internet putus dan terkirim otomatis saat online (selesai).
- B. Membuka aplikasi dan login dengan PIN tanpa internet (selesai).
- C. Menutup dan membuka shift tanpa internet (selesai).

Aturan bagian A:
- Transaksi disimpan di PC kasir (IndexedDB) kalau internet putus atau server tidak menjawab dalam 10 detik. PC mencoba mengirim lagi setiap 15 detik, dan langsung saat internet kembali.
- Selama masih ada transaksi yang belum terkirim, transaksi berikutnya ikut antre, supaya urutan nomor struk benar.
- Kalau server ternyata sudah menyimpan transaksinya tapi jawabannya hilang, transaksi itu tidak dobel. Nomornya mengikuti struk offline yang sudah dicetak.
- Transaksi tercatat atas nama kasir yang menjualnya, walaupun yang sedang login saat terkirim orang lain. Buktinya kartu login kasir itu, yang dienkripsi server.
- Transaksi offline hanya bisa dibatalkan setelah terkirim, lewat Riwayat.
- Transaksi yang perlu dicek tampil di Laporan pemilik sampai pemilik menekan "Sudah dicek" di struknya. Transaksi yang sudah dibatalkan tidak ditampilkan.
- Stok dan modal dihitung saat transaksi sampai di server.

Aturan bagian B:
- Setelah login online, kasir mengetik PIN sekali di halaman Kasir untuk mengaktifkan login offline di PC itu. PIN diketik lagi hanya kalau PIN-nya diganti.
- PC menyimpan kartu login yang dienkripsi server dan dikunci dengan PIN. PIN dan acakannya tidak pernah disimpan di PC. Server membatasi lima percobaan PIN per menit.
- Akun yang dinonaktifkan atau PIN-nya diganti dilupakan PC saat halaman Kasir dibuka lagi dengan internet. Selama PC masih offline, PIN lama tetap berlaku.
- Saat internet putus atau server tidak menjawab dalam 10 detik, halaman apa pun yang dibuka di PC itu berganti menjadi layar Kasir offline.
- Layar Kasir offline melanjutkan shift yang terakhir terbuka di PC itu, kalau yang login pemilik shift-nya. Harga memakai daftar terakhir yang tersimpan.
- Tidak ada catatan login offline tersendiri. Nama kasir di transaksi sudah cukup.
- Fitur ini butuh alamat HTTPS (atau localhost), karena browser hanya mengizinkan penyimpanan halaman dan enkripsi di alamat yang aman.

Aturan bagian C:
- Aturan shift offline sama dengan online: pilihan shift mengikuti jam, Reguler hanya untuk pemilik, peringatan 14.45, Shift 1 keluar otomatis jam 15.00, dan membuka shift baru menandai shift yang tertinggal "belum dihitung".
- Hanya akun yang PIN-nya sudah aktif di PC itu yang bisa membuka shift offline.
- Saat menutup shift, kasir tetap menghitung uang laci. Selisihnya dihitung server dan tampil di Laporan setelah terkirim.
- Shift dikirim lebih dulu, lalu transaksinya. Pengiriman ulang tidak membuat data dobel.
- Hitungan laci yang sudah tercatat tidak bisa diganti. Kalau server sudah menandai shift itu "belum dihitung", hitungan offline yang datang kemudian melengkapinya.
- Shift offline diberi tanda "offline" di Laporan, karena jamnya dari PC kasir.
- Setelah ganti kasir saat offline, kasir baru login dengan password begitu internet kembali, karena browser masih memakai login kasir sebelumnya.

Diputuskan 21 Desember 2026, untuk keamanan dan backup (langkah 11, selesai). Rinciannya di `docs/keamanan-dan-backup.md`:
- Aplikasi dipasang di Coolify, tanpa FrankenPHP.
- Backup dibuat sekali sehari jam 23.30 WIB, dienkripsi, dikirim ke penyimpanan cloud, dan disimpan 30 hari.
- Percobaan login dibatasi lima per menit untuk tiap username, dan 20 per menit untuk tiap alamat internet.
- Browser tidak menyimpan halaman yang sudah dibuka, dan hanya menjalankan file dari server ini.
- Jam shift dan transaksi offline tidak bisa melewati jam server.

Diputuskan 22 Desember 2026, untuk desain ulang tampilan, dikerjakan dalam tiga bagian:
- A. Kerangka, Beranda, dan Login (selesai). Sidebar hijau pinus dengan menu Jualan, Stok, dan Toko, tombol Buka kasir di atasnya, dan akun di bawahnya. Di HP, sidebar menjadi menu geser.
- B. Halaman Profil (selesai). Setiap akun boleh mengganti nama, password, dan PIN sendiri. Dibuka dari nama akun di bawah sidebar.
- C. Semua halaman lain dirapikan mengikuti gaya baru (selesai). Setiap halaman memakai judul yang sama, tabel di atas kartu, label status, dan pesan kosong yang sama. Laporan memakai angka utama dan daftar perlu dicek yang sama dengan Beranda. Halaman error, struk, shift, dan kasir offline ikut dirapikan.
- Pesan login salah dan batas percobaan login sekarang berbahasa Indonesia. Batasnya tetap 5 kali per menit untuk tiap username dari satu alamat, dan hitungannya dihapus setelah login berhasil.

Aturan Beranda:
- Pemilik melihat penjualan, transaksi, dan laba hari ini dibanding kemarin, uang masuk per metode bayar, grafik penjualan dan laba 7 hari terakhir (bisa dilihat sebagai tabel), daftar perlu dicek, lima produk terlaris hari ini, dan stok tiap produk aktif.
- Daftar perlu dicek berisi stok minus, transaksi offline yang perlu dicek, shift offline karyawan yang belum dicek, lembur karyawan yang belum disetujui, dan shift 7 hari terakhir yang ditutup tanpa hitung laci.
- Karyawan melihat shift-nya, penjualannya sendiri hari ini tanpa modal dan laba, dan lima transaksi terakhirnya.
- Halaman login menampilkan nama toko, alamat, dan telepon dari Pengaturan.

Aturan Profil:
- Nama bebas diganti. Username dan peran tetap diatur pemilik di halaman Karyawan.
- Password atau PIN baru harus diketik dua kali dan butuh password sekarang. Salah tebak password sekarang dibatasi 5 kali per menit, dihitung bersama halaman Karyawan.
- Aturan password sekarang juga berlaku saat pemilik mengubah password atau PIN akunnya sendiri di halaman Karyawan. Password atau PIN karyawan tetap bisa diganti pemilik tanpa password pemilik, untuk karyawan yang lupa.
- Setelah password diganti, perangkat yang dipakai tetap masuk dan perangkat lain keluar.
- Karyawan yang mengganti PIN sendiri membuat pemilik tidak lagi tahu PIN itu. Kalau karyawan lupa, pemilik tetap bisa memasang PIN baru di halaman Karyawan.
- Setelah PIN diganti, ketik PIN baru sekali di halaman Kasir saat online supaya login offline tetap bisa dipakai.

Diputuskan 22 Desember 2026, dari audit keamanan dan bug:
- Transaksi online dan offline, pembatalan, packing, simpan harga, dan buka shift diproses server satu per satu. Transaksi yang masuk bersamaan tidak lagi gagal, dan nomor struknya tidak pernah ganda.
- Satu transaksi paling banyak 100 baris, dan satu packing paling banyak 20 buah, supaya kiriman buatan yang sangat panjang tidak bisa memperlambat server.
- Hitungan laci offline yang datang terlambat tidak menggeser jam tutup shift melewati saat server mengakhirinya, jadi tidak menambah lembur. Jam tutup juga tidak pernah lebih awal dari jam buka.
- Angka yang terlalu besar untuk disimpan menghentikan permintaan, bukan tersimpan sebagai angka yang salah.

Diputuskan 22 Desember 2026, shift offline dicek pemilik sebelum dibayar:
- Shift karyawan yang dibuka atau ditutup saat offline menunggu dicek pemilik, karena jamnya dari PC kasir. Shift pemilik tidak perlu dicek, karena pemilik tidak digaji.
- Shift ini muncul di daftar perlu dicek di Beranda dan Laporan, bertanda "Perlu dicek" di tabel shift, dan ditampilkan terpisah di halaman Bayar gaji sebagai "Menunggu dicek".
- Di Rincian shift, pemilik memilih "Sudah dicek" (ikut dibayar) atau "Jangan dibayar". Shift yang tidak dibayar beserta penjualannya tetap tercatat, dan masih bisa dibayar lewat "Bayar juga" selama gajinya belum dibayar.
- Shift offline yang sudah ada sebelum aturan ini dan belum dibayar ikut menunggu dicek.

Diputuskan 22 Desember 2026, lembur disetujui pemilik:
- Lembur karyawan baru dihitung setelah disetujui pemilik, online maupun offline. Lembur pemilik tidak perlu disetujui, karena pemilik tidak digaji.
- Satu shift, satu keputusan: lemburnya dihitung penuh atau tidak sama sekali. Lembur yang ditolak tidak dibayar, tapi upah shift-nya tetap dibayar.
- Shift yang lemburnya belum diputuskan belum ikut dibayar. Shift ini muncul di daftar perlu dicek dan di bagian "Menunggu dicek" di halaman Bayar gaji. Lemburnya bertanda "Belum disetujui" atau "Ditolak" di tabel shift.
- Di Rincian shift, pemilik memilih "Setujui lembur" atau "Tolak lembur". Lembur yang ditolak masih bisa disetujui lewat "Setujui juga" selama gajinya belum dibayar. Lembur yang sudah disetujui tidak bisa ditolak lagi, kekeliruannya diperbaiki lewat potongan.
- Shift offline dengan lembur butuh dua keputusan: shift-nya dicek, lalu lemburnya disetujui atau ditolak.
- Lembur yang belum dibayar sebelum aturan ini ikut menunggu persetujuan.

Diputuskan 22 Desember 2026, kirim struk lewat WhatsApp:
- Di halaman struk ada kotak "WhatsApp pembeli". Kasir mengetik nomor HP pembeli lalu menekan "Kirim struk". WhatsApp terbuka di tab baru (aplikasi WhatsApp kalau terpasang di PC, kalau tidak WhatsApp Web) dengan teks struk yang sudah terisi, lalu kasir menekan kirim sendiri.
- Nomor yang diterima hanya nomor Indonesia: 08…, 62…, atau +62…, boleh memakai spasi atau tanda strip.
- Nomor pembeli tidak dikirim ke server dan tidak disimpan. Teks struk disusun di browser dari struk yang tampil, isinya sama dengan struk cetak.
- Struk tetap dicetak di setiap transaksi. Transaksi yang dibatalkan tidak bisa dikirim.
- Layar kasir offline tidak punya tombol ini, karena WhatsApp butuh internet. Setelah transaksi offline terkirim, struknya bisa dikirim dari Riwayat.
- PC kasir perlu WhatsApp yang sudah login dengan nomor toko.

Diputuskan 22 Desember 2026, bon pelanggan, dikerjakan dalam tiga bagian:
- A. Daftar pelanggan (selesai). Halaman Pelanggan untuk pemilik: tambah, ubah, cari, nonaktifkan, dan batas utang.
- B. Bon di layar kasir (selesai): metode bayar "Bon", pilih pelanggan, cek batas utang, struk bon, laporan, dan pembatalan.
- C. Pelunasan (selesai): pembayaran dicatat kasir, struk pembayaran, uang tunai masuk laci, dan laporan uang masuk.

Aturan bon:
- Semua kasir (karyawan dan pemilik) boleh memberi bon, tapi hanya untuk pelanggan aktif yang sudah didaftarkan pemilik. Karyawan tidak bisa menambah atau mengubah pelanggan.
- Bon adalah metode bayar keempat, jadi satu transaksi tetap satu metode: seluruh totalnya menjadi utang.
- Bon ditolak kalau sisa utang pelanggan ditambah total transaksi lewat batas utangnya.
- Sisa utang = total bon yang tidak dibatalkan dikurangi semua pembayaran. Angka ini dihitung, tidak disimpan.
- Bon dan pelunasan hanya bisa saat online. Di layar kasir offline, pilihan Bon tidak muncul.
- Struk bon mencantumkan nama pelanggan dan sisa utang setelah belanja.
- Penjualan dan laba dari bon dihitung di hari belanja. Bon tidak masuk hitungan laci, dan tampil sebagai baris sendiri di uang masuk per metode bayar.
- Transaksi bon boleh dibatalkan selama sisa utang pelanggan masih sebesar total struk itu atau lebih. Kalau lebih kecil, artinya struk itu sudah dibayar: pembayarannya dibatalkan dulu, uangnya dikembalikan ke pelanggan, baru transaksinya bisa dibatalkan.
- Di layar kasir, pilihan pelanggan hanya berisi pelanggan aktif yang batasnya bukan 0, beserta sisa utangnya. Kasir melihat sisa utang setelah belanja, dan tombol simpan mati kalau lewat batas.
- Kalau internet putus atau server tidak menjawab saat bon disimpan, bon tidak disimpan di PC. Kasir mencoba lagi, atau memilih cara bayar lain. Selama masih ada transaksi offline yang belum terkirim, pilihan Bon disembunyikan supaya urutan nomor struk tetap benar.
- Kalau bon ternyata sudah tersimpan di server tapi jawabannya hilang, lalu kasir mencetak struk offline dengan cara bayar lain, struk offline itu yang berlaku dan bon-nya tidak menjadi utang.

Aturan pelunasan:
- Pembayaran dicatat per pelanggan, sejumlah berapa pun sampai sisa utangnya, dan bisa dicicil. Pelanggan yang mau bayar sebagian saat belanja: transaksinya bon penuh, lalu langsung dicatat pembayarannya.
- Pembayaran dicatat kasir yang sedang shift, dengan tunai, QRIS, atau transfer. Pembayaran tunai masuk hitungan laci shift itu (seharusnya di laci = uang awal + penjualan tunai + pelunasan bon tunai).
- Pemilik boleh mencatat pembayaran QRIS atau transfer tanpa membuka shift. Tunai tetap harus lewat kasir yang sedang shift, karena uangnya masuk laci.
- Pembayaran dicatat di halaman rincian pelanggan, yang juga menampilkan sisa utang, batas utang, dan 30 pembayaran terakhir. Tombol "Lunas" mengisi jumlah dengan seluruh sisa utang.
- Setiap pembayaran mencetak struk kecil berisi nama toko, waktu, kasir, nama pelanggan, jumlah dibayar, metode, dan sisa utang. Struk bisa dicetak ulang dari rincian pelanggan oleh kasir mana pun.
- Pembayaran muncul sebagai uang masuk di Laporan dan Beranda pada hari dibayar, ditambahkan ke metode bayarnya, dengan baris "Termasuk pelunasan bon". Pembayaran bukan penjualan, jadi penjualan dan laba tidak berubah. Karyawan hanya melihat pembayaran yang mereka terima sendiri.
- Karyawan bisa membuka daftar dan rincian pelanggan untuk melihat sisa utang dan mencatat pembayaran, tapi tanpa nomor HP dan catatan pelanggan.
- Pembatalan pembayaran mengikuti pembatalan transaksi: pemilik bisa membatalkan kapan saja, karyawan hanya pembayaran dari shift-nya yang masih terbuka. Alasan wajib diisi, tampil di struk bersama nama yang membatalkan dan waktunya, dan pembatalan tidak bisa diurungkan. Sisa utang naik lagi, dan pembayaran tunai keluar lagi dari hitungan laci.

Diputuskan 22 Desember 2026, stok opname:
- Hanya pemilik, karena selisihnya mengubah laba. Halamannya Stok opname di menu Stok.
- Satu halaman berisi semua produk aktif beserta stok tercatat. Pemilik mengisi hasil timbang (gram untuk buah timbang, jumlah untuk paket) hanya untuk produk yang ditimbang. Produk yang dikosongkan tidak berubah. Semua disimpan sekali.
- Stok diganti dengan hasil timbang. Selisihnya dicatat sebagai `opname`, dinilai dengan modal rata-rata. Modal rata-rata tidak berubah.
- Selisih masuk laba di hari opname: kurang mengurangi laba seperti buah terbuang, lebih menambah laba. Laporan menampilkan baris "Selisih stok opname", dan catatan stok menampilkan setiap selisih.
- Kalau stok produk berubah sejak halaman dibuka (ada penjualan, stok masuk, atau lainnya), produk itu tidak disimpan dan ditandai merah untuk ditimbang ulang. Produk lain tetap disimpan.
- Kirim dulu penjualan offline yang tertunda sebelum opname. Penjualan offline yang terkirim setelah opname mengurangi stok lagi, padahal buahnya sudah tidak ikut ditimbang.

Diputuskan 22 Desember 2026, kartu stok:
- Hanya pemilik. Dibuka dari halaman Produk lewat "Kartu stok" di setiap baris.
- Rentangnya hari, minggu, atau bulan seperti Laporan. Baris pertama Stok awal, baris terakhir Stok akhir, dan setiap baris di antaranya menampilkan perubahan dan sisa stok setelahnya.
- Stok awal adalah jumlah semua perubahan sebelum hari pertama, karena stok selalu sama dengan jumlah catatan stoknya.
- Penjualan yang berurutan di hari yang sama dijumlah menjadi satu baris berisi jumlah transaksinya, begitu juga pembatalan. Kalau di antaranya ada catatan lain (stok masuk, terbuang, packing, opname), penjualannya dipisah di situ, supaya sisa stok di setiap baris tetap tepat. Rincian per struk tetap ada di Riwayat.
- Nama yang mencatat dan keterangan baris jumlahan hanya tampil kalau sama untuk semua isinya.

Diputuskan 22 Desember 2026, tagih bon lewat WhatsApp:
- Hanya pemilik, karena nomor HP pelanggan disembunyikan dari karyawan. Tombolnya ada di rincian pelanggan selama masih ada utang.
- Nomor tujuan terisi nomor HP pelanggan. Boleh diganti sebelum kirim, tapi gantinya tidak disimpan. Nomor diterima seperti struk WhatsApp: 08…, 62…, atau +62….
- Pesan berisi nama dan kontak toko, sapaan, daftar bon yang belum lunas (tanggal, nomor struk, total, dan sisanya kalau sudah dibayar sebagian), sisa utang, dan terima kasih. WhatsApp terbuka dengan pesan itu, lalu pemilik menekan kirim sendiri. Tidak ada yang dikirim ke server, dan pengiriman tidak dicatat.
- Pembayaran tidak ditujukan ke satu bon, jadi untuk daftar ini pembayaran dianggap melunasi bon paling lama dulu. Daftar yang sama tampil di rincian pelanggan sebagai "Bon belum lunas" untuk semua kasir. Nomor struknya hanya bisa dibuka pemilik, karena karyawan hanya membuka struknya sendiri.

Diputuskan 22 Desember 2026, umur utang:
- Umur utang adalah jumlah hari toko (WIB) sejak bon tertua yang belum lunas, dengan pembayaran melunasi bon paling lama dulu seperti di "Bon belum lunas". Bon hari ini berumur 0 hari ("Hari ini").
- Daftar Pelanggan menampilkan umur utang untuk semua kasir. Daftar tetap urut nama, dengan pilihan "Utang paling lama" yang mengurutkan dari bon tertua. Pelanggan tanpa utang ada di bawah dengan urutan biasa.
- Batasnya satu angka di Pengaturan, bawaannya 14 hari. Bon yang belum lunas lebih dari batas itu (bukan sama dengan) membuat pelanggannya masuk Perlu dicek di Beranda dan Laporan, satu baris per pelanggan, dari yang paling lama, dengan tautan ke rinciannya untuk menagih. Batas dikosongkan berarti tidak ada pengingat.
- Perlu dicek hanya untuk pemilik. Di daftar Pelanggan, umur yang lewat batas ditandai merah bata dengan ikon, supaya karyawan juga tahu.
- Pelanggan nonaktif yang masih punya utang tetap dihitung, karena utangnya belum hilang.

Diputuskan 22 Desember 2026, laporan per produk:
- Hanya pemilik, karena memuat modal dan laba. Tampil sebagai bagian "Per produk" di Laporan, di bawah Rincian laba, mengikuti pilihan hari, minggu, atau bulan.
- Setiap produk menampilkan jumlah terjual, penjualan setelah diskon tanpa pajak, modal buah terjual, buah terbuang (rupiah dan jumlahnya), selisih stok opname (hanya kalau ada opname di periode itu), dan laba.
- Laba produk = penjualan − modal − buah terbuang ± selisih stok opname. Urutan dari laba terbesar, jadi produk yang rugi ada di bawah dan berwarna merah bata.
- Total transaksi dibulatkan ke Rp500, dan pembulatan itu bukan milik produk mana pun. Karena itu tabel ditutup baris "Pembulatan total ke Rp500" dan "Jumlah", supaya jumlahnya sama dengan Laba di Laporan.
- Transaksi yang dibatalkan tidak dihitung. Produk tanpa penjualan tapi ada buah terbuang atau opname tetap tampil. Produk tanpa catatan apa pun di periode itu tidak tampil. Nama produk memakai nama sekarang.

Diputuskan 23 Desember 2026, perkiraan stok habis:
- Pemakaian adalah jumlah terjual (transaksi batal tidak dihitung) ditambah buah yang dipakai packing (packing batal tidak dihitung), selama 7 hari toko penuh sebelum hari ini. Hari ini tidak dihitung karena belum selesai. Buah terbuang tidak dihitung karena tidak teratur.
- Stok cukup untuk = stok × 7 ÷ pemakaian, dibulatkan ke bawah ke hari utuh. Tampil "±4 hari", "Kurang dari 1 hari", atau "Habis".
- Tidak diperkirakan (tampil "—") untuk produk tanpa pemakaian, produk nonaktif, dan stok minus, karena stok minus sudah punya peringatannya sendiri.
- Tampil di daftar Produk (kolom "Cukup untuk" beserta pemakaian 7 hari) dan di panel Stok Beranda. Keduanya hanya untuk pemilik.
- Batasnya di Pengaturan, bawaannya 2 hari, boleh 1 sampai 30. Produk aktif yang cukup untuk kurang dari batas itu masuk Perlu dicek di Beranda dan Laporan, dari yang paling cepat habis, dengan tautan ke Stok masuk. Batas dikosongkan berarti tidak ada pengingat.

Diputuskan 23 Desember 2026, kas keluar:
- Dua jenis. Biaya toko (plastik, es batu, parkir) mengurangi laba di hari diambil, tampil sebagai baris "Biaya toko" di Rincian laba, Per produk, dan Per hari. Diambil pemilik hanya mengurangi isi laci, karena uangnya tidak hilang.
- Seharusnya di laci = uang awal + penjualan tunai + pelunasan bon tunai - kas keluar. Kas keluar tidak boleh lebih dari uang yang seharusnya ada di laci saat itu.
- Karyawan mencatat ke laci shift-nya sendiri. Pemilik mencatat ke laci shift yang sedang berjalan, siapa pun kasirnya. Shift 1 yang sudah lewat jam 15.00 tidak dihitung berjalan. Keterangan wajib diisi.
- Karyawan hanya membatalkan catatannya sendiri selama shift itu masih buka. Pemilik bisa membatalkan semua. Alasan wajib diisi, dan pembatalan hanya sekali. Yang dibatalkan tetap tampil, ditandai "Dibatalkan".
- Karyawan melihat kas keluar dari lacinya sendiri, termasuk yang dicatat pemilik. Pemilik melihat semua di Laporan.
- Hanya online. Saat offline, kasir mencatatnya setelah online lagi selama shift masih buka.

Diputuskan 23 Desember 2026, modal di halaman Harga:
- Untung dihitung dari modal rata-rata, sama seperti laba di Laporan: untung = harga - modal, persennya dari modal. Contoh: modal Rp15.000, jual Rp19.500, untung Rp4.500 (30%). Tampil di bawah kolom harga eceran dan harga grosir, dan berubah saat pemilik mengetik.
- Harga di bawah modal tampil merah "Rugi" dan tetap bisa disimpan, karena kadang buah sengaja dijual murah supaya tidak terbuang.
- Beli terakhir adalah stok masuk paling akhir produk itu, dihitung per kg atau per paket dan dibulatkan ke rupiah terdekat, beserta tanggalnya. Hanya catatan, tidak dipakai menghitung untung. Produk yang belum pernah stok masuk tidak menampilkannya.
- Produk tanpa modal tampil "Modal belum ada" dan tanpa untung.

Diputuskan 23 Desember 2026, utang ke pemasok:
- Pemasok dicatat di halaman Pemasok (menu Stok), hanya oleh pemilik: nama (harus beda), nomor HP, catatan, dan aktif atau tidak. Di Stok masuk, semua kasir memilih pemasok aktif dari daftar. Pemasok baru ditambahkan pemilik dulu.
- Nama pemasok yang dulu diketik di stok masuk dipindah otomatis ke daftar, satu pemasok per nama (huruf besar dan kecil dianggap sama). Stok masuk lama dianggap lunas. Kartu stok tetap menampilkan nama saat stok masuk, jadi mengganti nama pemasok tidak mengubah catatan lama.
- Setiap stok masuk dipilih "Lunas" (bawaan) atau "Belum dibayar (tempo)". Semua kasir boleh memilih tempo, karena merekalah yang menerima kiriman. Harga beli stok tempo menjadi utang toko ke pemasoknya. Modal rata-rata dan laba tidak berbeda antara lunas dan tempo.
- Sisa utang = harga beli semua stok masuk tempo dikurangi semua pembayaran yang tidak dibatalkan. Angka ini dihitung, tidak disimpan.
- Pembayaran tidak ditujukan ke satu stok masuk, jadi pembayaran melunasi stok masuk paling lama dulu. Umur utang adalah jumlah hari toko (WIB) sejak stok masuk tertua yang belum lunas.
- Daftar Pemasok menampilkan sisa dan umur utang, urut dari utang yang paling lama, lalu nama. Tidak ada pengingat di Perlu dicek.
- Hanya pemilik yang mencatat pembayaran, di rincian pemasok, sejumlah berapa pun sampai sisa utangnya (boleh dicicil). Uangnya dipilih dari laci atau di luar laci (transfer, atau uang pemilik sendiri).
- Dari laci berarti laci shift yang sedang berjalan, siapa pun kasirnya, dan tidak boleh lebih dari uang yang seharusnya ada di laci. Seharusnya di laci = uang awal + penjualan tunai + pelunasan bon tunai - kas keluar - bayar pemasok dari laci. Halaman shift menampilkan baris "Bayar pemasok".
- Pembayaran bukan biaya, karena modal buah sudah dihitung saat buahnya terjual. Jadi pembayaran tidak mengubah laba, dan belum tampil di Laporan selain lewat hitungan laci shift.
- Pembatalan pembayaran hanya oleh pemilik, alasan wajib, sekali, dan tidak bisa diurungkan. Utangnya naik lagi, dan uang dari laci dihitung ada di laci lagi.
- Stok masuk yang salah dibatalkan lewat Batalkan stok masuk (aturannya di bawah). Stok masuk yang hanya salah ditandai tempo bisa juga dilunasi dengan pembayaran di luar laci sebesar harganya.

Diputuskan 23 Desember 2026, batalkan stok masuk:
- Halaman Stok masuk menampilkan "Stok masuk hari ini" (hari toko WIB), yang terbaru di atas. Pemilik melihat semua, karyawan hanya catatannya sendiri. Yang dibatalkan tetap tampil, ditandai "Dibatalkan". Setiap baris membuka rinciannya.
- Pemilik juga membuka stok masuk lama dari kartu stok dan dari daftar belum dibayar di rincian pemasok.
- Karyawan hanya membatalkan catatannya sendiri yang dicatat selama shift-nya yang masih buka. Pemilik bisa membatalkan semua, kapan pun. Alasan wajib diisi, pembatalan hanya sekali, dan tidak bisa diurungkan.
- Pembatalan menarik lagi jumlah dan harga belinya lewat satu baris "Batal stok masuk", yang tampil di kartu stok dan catatan stok Laporan bersama alasannya. Stok boleh jadi minus.
- Modal rata-rata kembali persis seperti sebelum stok masuk itu, selama belum ada perubahan stok lain pada produk itu sesudahnya. Kalau sudah ada (penjualan, buah terbuang, packing, stok opname, atau stok masuk lain), modal tetap, karena perubahan itu sudah dihitung dengan modal yang sekarang. Stok masuk yang dicatat sebelum fitur ini juga membuat modal tetap.
- Stok masuk tempo yang dibatalkan tidak lagi menjadi utang. Kalau sisa utang ke pemasoknya kurang dari harga stok itu, berarti sebagian sudah dibayar, jadi pembatalan ditolak: batalkan dulu pembayarannya, lalu minta uangnya kembali dari pemasok. Sama seperti aturan bon.
- Stok masuk yang dibatalkan tidak dipakai sebagai Beli terakhir di halaman Harga. Laba tidak berubah, karena stok masuk tidak mengubah laba.

Diputuskan 24 Desember 2026, batalkan buah terbuang:
- Halaman Buah terbuang menampilkan "Buah terbuang hari ini" (hari toko WIB), yang terbaru di atas. Pemilik melihat semua, karyawan hanya catatannya sendiri. Yang dibatalkan tetap tampil, ditandai "Dibatalkan". Setiap baris membuka rinciannya.
- Hanya buah terbuang hari ini yang bisa dibatalkan, juga oleh pemilik, supaya laporan hari yang sudah lewat tidak pernah berubah. Salah catat dari hari lalu diperbaiki pemilik lewat stok opname.
- Karyawan hanya membatalkan catatannya sendiri yang dicatat selama shift-nya yang masih buka. Alasan wajib diisi, pembatalan hanya sekali, dan tidak bisa diurungkan.
- Pembatalan mengembalikan jumlah dan nilainya lewat satu baris "Batal terbuang", yang tampil di kartu stok dan catatan stok Laporan bersama alasannya. Buah terbuang yang dibatalkan tidak lagi mengurangi laba dan tidak dihitung di Laporan per produk. Modal rata-rata tidak berubah, sama seperti saat buahnya dicatat terbuang.
- Kalau sesudah buah terbuang itu ada stok opname untuk produk yang sama, pembatalan ditolak. Stok opname sudah menyamakan stok dengan hasil timbang, dan selisihnya sudah ikut dihitung di laba, jadi mengembalikan buahnya akan menghitungnya dua kali.
- Batalkan stok masuk tetap boleh walaupun sesudahnya ada stok opname, supaya utang tempo yang salah tetap bisa dihapus. Stok yang jadi kurang disamakan lagi oleh pemilik lewat stok opname.

Diputuskan 24 Desember 2026, batalkan packing:
- Halaman Packing menampilkan "Packing hari ini" (hari toko WIB), yang terbaru di atas, bersama isi tiap paket. Yang dibatalkan tetap tampil, ditandai "Dibatalkan". Setiap baris membuka rinciannya.
- Hanya pemilik yang membatalkan, karena hanya pemilik yang mencatat packing. Hanya packing hari ini, supaya catatan stok hari yang sudah lewat tidak pernah berubah. Salah packing dari hari lalu diperbaiki lewat stok opname. Alasan wajib diisi, pembatalan hanya sekali, dan tidak bisa diurungkan.
- Pembatalan mengembalikan setiap buah ke stoknya dan menarik semua paket dari packing itu, masing-masing lewat satu baris "Batal packing" bersama alasannya. Modal rata-rata buah tidak berubah, sama seperti saat dipacking.
- Paket yang sudah terjual atau terbuang tetap ikut ditarik, jadi stok paket bisa minus sampai pemilik packing ulang. Modal paket kembali seperti sebelum packing itu kalau belum ada perubahan lain pada paket itu sesudahnya. Kalau sudah ada, modal tetap, sama dengan aturan batal stok masuk.
- Kalau sesudah packing itu ada stok opname untuk paketnya atau salah satu buahnya, pembatalan ditolak, karena stok opname sudah menyamakan stok dengan hasil timbang.
- Buah dari packing yang dibatalkan tidak dihitung sebagai pemakaian di perkiraan stok habis.
- Packing yang dicatat sebelum 24 Desember 2026 tidak mencatat buah mana yang dipakai, jadi tidak bisa dibatalkan.

Diputuskan 24 Desember 2026, laba setelah gaji:
- Gaji dihitung di hari toko (WIB) saat dibayar, di laporan hari, minggu, dan bulan, sesuai uang yang benar-benar keluar. Laporan hari gajian memang terlihat turun.
- Laba setelah gaji = laba - gaji yang dibayar di periode itu.
- Baris "Gaji dibayar" dan "Laba setelah gaji" tampil di Rincian laba di bawah Laba, hanya kalau ada gaji yang dibayar di periode itu, bersama tautan ke halaman Gaji. Angka Laba di atas, tabel per hari, Laporan per produk, dan Beranda tetap tanpa gaji. Sejak 28 Desember 2026 "Laba setelah gaji" menjadi "Laba bersih", yang juga dikurangi biaya di luar laci.
- Hanya pemilik yang melihatnya, sama seperti upah dan gaji. Laporan karyawan tidak berubah.
- Gaji yang dibayar dari uang laci dicatat sebagai kas keluar "Diambil pemilik", bukan "Biaya toko", supaya hitungan laci pas dan gaji tidak mengurangi laba dua kali. Halaman Kas keluar menuliskan petunjuk ini.

Diputuskan 24 Desember 2026, cari struk di Riwayat:
- Hanya pemilik yang mencari. Karyawan tetap melihat transaksi shift-nya yang masih buka saja.
- Kotak cari mencocokkan sebagian nomor struk (misalnya "1030" atau "21-12-26") atau sebagian nama pelanggan bon, tanpa membedakan huruf besar dan kecil.
- Pencarian melihat semua tanggal, bukan hanya tanggal yang dipilih. Hasilnya yang terbaru di atas, paling banyak 50 struk. Kalau hasilnya sampai 50, halaman menuliskan bahwa hanya 50 struk terbaru yang tampil, supaya pemilik mengetik lebih lengkap.
- Memilih tanggal lagi menghapus pencarian. Kotak cari yang dikosongkan kembali ke daftar per tanggal.
- Daftar Riwayat menampilkan nama pelanggan di bawah "Bon", untuk pemilik dan karyawan.

Diputuskan 24 Desember 2026, batalkan gaji:
- Setiap baris di "Sudah dibayar" pada halaman Gaji membuka rincian gajinya. Gaji yang dibatalkan tetap tampil, ditandai "Dibatalkan".
- Hanya pemilik yang membatalkan. Alasan wajib diisi, pembatalan hanya sekali, dan tidak bisa diurungkan.
- Hanya gaji yang dibayar hari ini (hari toko WIB), supaya laporan hari yang sudah lewat tidak pernah berubah. Salah bayar dari hari lalu diperbaiki lewat bonus atau potongan di gaji berikutnya, karena uangnya memang sudah diberikan.
- Hanya gaji terakhir karyawan itu yang masih sah. Untuk membatalkan gaji yang lebih awal, batalkan dulu yang sesudahnya. Ini menjaga aturan shift yang ditutup lalu dibuka lagi di hari yang sama tetap dihitung satu kali saat digaji ulang. Gaji karyawan lain tidak menghalangi.
- Pembatalan mengembalikan semua shift gaji itu menjadi belum dibayar, jadi tampil lagi di "Belum dibayar" dan bisa digaji ulang dengan upah yang berlaku sekarang. Pemilik juga bisa lagi mengubah keputusan cek shift dan lembur untuk shift itu.
- Gaji yang dibatalkan tidak dihitung di "Gaji dibayar" dan "Laba bersih" di Laporan.
- Kas keluar "Diambil pemilik" untuk gaji itu tidak ikut batal, karena tidak terhubung dengan gajinya. Halaman pembatalan mengingatkan pemilik untuk membatalkannya sendiri kalau uangnya kembali ke laci.

Diputuskan 24 Desember 2026, riwayat harga:
- Yang dicatat: harga awal saat produk ditambahkan, dan setiap simpan di halaman Harga yang mengubah harga eceran, harga grosir, atau berat minimal grosir suatu produk. Halaman Harga menyimpan semua produk sekaligus, tapi produk yang harganya tetap tidak dicatat.
- Setiap baris menyimpan harga sebelum dan sesudah, siapa yang mengubah, dan modal rata-rata produk saat itu, supaya pemilik bisa melihat apakah harga naik karena modalnya naik.
- Produk yang ada sebelum 24 Desember 2026 mulai tercatat dari perubahan harga berikutnya.
- Riwayat tampil di halaman per produk, terbaru di atas. Halaman Harga punya tautan "Riwayat harga" di setiap produk yang membuka tab baru, supaya harga yang sudah diketik tapi belum disimpan tidak hilang. Kartu stok juga punya tautan ke riwayat harga.
- Hanya pemilik yang melihatnya, sama seperti halaman Harga. Riwayat harga tidak bisa diubah atau dihapus.

Diputuskan 26 Desember 2026, daftar belanja:
- Hanya pemilik, sama seperti perkiraan stok habis. Halamannya Daftar belanja di menu Stok. Tidak ada yang disimpan ke server.
- Pemilik memilih daftar itu untuk berapa hari, 1 sampai 7, bawaannya 2 hari. Angka lain kembali ke 2.
- Saran = pemakaian 7 hari terakhir (sama dengan perkiraan stok habis) ÷ 7 × jumlah hari − stok sekarang, dibulatkan ke atas ke kg utuh. Stok minus dianggap 0. Produk yang sarannya 0 atau kurang tidak masuk daftar, begitu juga produk tanpa pemakaian dan produk nonaktif.
- Hanya buah timbang. Paket tidak ikut, karena dibuat lewat packing, dan buah yang dipakai packing sudah ikut dihitung di pemakaian buahnya.
- Dikelompokkan menurut pemasok stok masuk terakhir yang tidak dibatalkan, urut nama pemasok. Buah yang belum pernah stok masuk, atau pemasok terakhirnya sudah nonaktif, masuk kelompok "Tanpa pemasok" di paling bawah.
- Jumlahnya bisa diubah, juga pecahan kg, atau dikosongkan sebelum dikirim. Setiap kelompok punya tombol kirim WhatsApp dengan nomor pemasok sudah terisi. Cetakannya selebar kertas struk dan hanya memuat buah yang jumlahnya diisi.

Diputuskan 26 Desember 2026, penjualan per jam:
- Hanya pemilik, sebagai bagian "Per jam" di Laporan di bawah Per produk, mengikuti pilihan hari, minggu, atau bulan.
- Jam memakai jam toko (WIB). Jam 08 berarti 08.00 sampai 08.59. Penjualan dihitung sama dengan angka Penjualan di Laporan, jadi untuk satu hari jumlah semua jam sama dengan angka itu. Transaksi yang dibatalkan tidak dihitung.
- Minggu dan bulan menampilkan rata-rata per hari buka: jumlah jam itu dibagi banyaknya hari yang ada penjualan, supaya sebanding dengan satu hari biasa.
- Jam yang tampil mulai dari jam pertama sampai jam terakhir yang ada penjualan di periode itu. Jam sepi di antaranya tampil 0.
- Grafik batang menunjukkan jumlah transaksi, dan jam paling ramai diberi angka. Penjualan tampil saat batang disentuh dan di tampilan tabel, sama seperti grafik di Beranda.

Diputuskan 26 Desember 2026, label harga:
- Hanya pemilik, di halaman Label harga yang dibuka dari tombol "Cetak label" di halaman Harga, tidak dari menu. Selama ada harga yang diketik tapi belum disimpan, tombolnya diganti tulisan "Simpan dulu untuk mencetak label", supaya ketikan itu tidak hilang.
- Label selalu memakai harga yang sudah disimpan. Semua produk aktif tampil urut nama, dengan kotak centang dan pilih semua. Pilihan tidak disimpan ke server.
- Produk yang punya catatan di Riwayat harga pada hari ini (WIB) sudah tercentang dan diberi tanda "Berubah hari ini", termasuk produk yang baru ditambahkan hari ini.
- Satu label berisi nama, harga eceran besar per kg atau per paket, harga grosir dan berat minimalnya kalau ada, dan tanggal cetak kecil supaya label lama mudah dikenali.
- Dicetak selebar kertas struk di Pengaturan, satu label di bawah label lain, dengan garis putus-putus untuk dipotong.

Diputuskan 26 Desember 2026, pesanan parsel:
- Pemilik dan karyawan bisa mencatat pesanan dan mencatat pesanan diambil, dari menu Pesanan. Hanya pemilik yang bisa membatalkan. Nomor WhatsApp pemesan hanya terlihat oleh pemilik dan yang mencatat, sama seperti nomor pelanggan.
- Isi pesanan berupa produk dan jumlah. Harganya dihitung seperti di kasir: eceran atau grosir, diskon per baris dengan batas diskon karyawan, pajak, dan pembulatan Rp500. Semuanya dikunci saat dicatat, jadi saat diambil totalnya tetap walau harga sudah berubah atau produknya sudah nonaktif. Pesanan tidak bisa diubah: batalkan, lalu catat ulang.
- Tanggal ambil tidak boleh sebelum hari ini.
- DP boleh 0 sampai lunas, dibayar tunai, QRIS, atau transfer. DP tunai hanya bisa diterima kasir yang shift-nya buka, dan masuk laci shift itu.
- Bukti pesanan berisi isi pesanan, DP, dan sisa bayar. Bukti tercetak otomatis setelah pesanan disimpan, dan bisa dikirim lewat WhatsApp selama pesanan menunggu.
- Saat diambil, kasir yang shift-nya buka mencatat sisa pembayarannya, tanpa pilihan bon. Pesanan menjadi transaksi biasa dengan nomor struk, dan stok serta modal baru diambil saat itu. Struknya mencetak baris "DP pesanan". Kalau DP sudah lunas, tidak ada yang dibayar lagi.
- Kalau transaksi pengambilan dibatalkan, pesanan kembali menunggu dan DP-nya tetap tercatat.
- Hanya pesanan yang menunggu yang bisa dibatalkan, dengan alasan. DP-nya dikembalikan atau hangus. DP yang dikembalikan diambil dari laci shift yang sedang berjalan (paling banyak sebesar uang yang seharusnya ada di laci) atau dari luar laci.
- Laci bertambah sebesar DP tunai dan berkurang sebesar DP yang dikembalikan dari laci. Transaksi pengambilan hanya menambah laci sebesar sisanya.
- Uang masuk mencatat DP pada hari diterima, dengan keterangan "Termasuk DP pesanan". Penjualan, laba, dan penjualan per jam menghitung seluruh total pesanan pada hari diambil. DP hangus menjadi laba pada hari pesanan dibatalkan, sebagai baris "DP hangus" di Rincian laba.
- Perlu dicek milik pemilik, di Beranda dan Laporan, menampilkan pesanan menunggu yang tanggal ambilnya hari ini atau sudah lewat. Daftar Pesanan memberi tanda "Hari ini", "Besok", atau "Lewat N hari" untuk semua orang.
- Daftar Pesanan punya tiga pilihan: Menunggu (urut tanggal ambil), Diambil, dan Dibatalkan. Dua pilihan terakhir menampilkan 50 terbaru.

Diputuskan 28 Desember 2026, retur sebagian:
- Yang boleh retur sama dengan yang boleh membatalkan: karyawan hanya transaksinya sendiri selama shift-nya masih buka, pemilik semua transaksi termasuk hari sebelumnya. Hanya online.
- Struk yang dibatalkan dan transaksi pengambilan pesanan tidak bisa diretur (batalkan saja pengambilannya). Struk yang sudah diretur tidak bisa dibatalkan lagi, tapi sisa barangnya boleh diretur sampai habis.
- Yang dikembalikan boleh sebagian berat atau jumlah dari setiap baris. Harga per kg tetap seperti di struk, jadi harga grosir tetap grosir, dan diskon baris ikut berkurang sebanding.
- Sisa barang dihitung ulang dengan pajak di struk (bukan pajak sekarang) dan pembulatan Rp500. Uang kembali = sisa total sebelumnya dikurangi sisa total yang baru. Kalau semua barang kembali, seluruh sisa total dikembalikan.
- Buahnya dipilih per baris: kembali ke stok, atau dibuang dan dicatat sebagai buah terbuang dengan alasan retur. Keduanya bernilai modal saat terjual.
- Uang kembali mengikuti cara bayarnya. Tunai dari karyawan keluar dari laci shift-nya sendiri. Pemilik memilih laci shift yang sedang berjalan atau di luar laci, seperti mengembalikan DP. Uang dari laci paling banyak sebesar uang yang seharusnya ada di laci. QRIS dan transfer dikembalikan di luar laci. Bon mengurangi utang pelanggan, dan ditolak kalau utangnya sudah kurang dari uang retur.
- Laporan menghitung retur pada hari retur, jadi hari penjualannya tidak berubah. Penjualan, pajak, modal, dan angka per produk turun pada hari itu, dan Rincian laba menampilkan baris "Retur". Uang masuk per cara bayar ikut berkurang, dengan keterangan "Sudah dikurangi retur".
- Grafik per jam, Terlaris di Beranda, dan perkiraan stok habis tetap menghitung penjualan asli, karena ketiganya melihat kapan dan berapa banyak pembeli datang.
- Bukti retur tercetak otomatis setelah disimpan, berisi barang yang kembali, uang kembali, sisa total struk, dan alasannya. Struk asli yang dicetak ulang menampilkan bagian RETUR dengan sisa totalnya. Pesan WhatsApp struk tetap berisi struk asli.

Diputuskan 28 Desember 2026, umur stok buah:
- Stok yang tersisa dianggap berasal dari kedatangan paling baru, karena buah yang lama terjual duluan. Kedatangan adalah stok masuk dan paket hasil packing, keduanya yang tidak dibatalkan. Umur stok = hari toko (WIB) sejak kedatangan tertua yang masih tersisa, beserta jumlah yang tersisa darinya, misalnya "4 hari, 3 kg". Yang masuk hari ini tertulis "Hari ini".
- Kedatangan ditelusuri 30 hari toko ke belakang. Retur, stok opname plus, dan batal buah terbuang bukan kedatangan baru, karena buahnya sudah ada di toko sebelumnya. Kalau stok lebih banyak dari semua kedatangan yang tercatat, bagian itu tertulis "Lebih dari N hari", dengan N umur kedatangan tertua yang tercatat (30 kalau tidak ada).
- Tidak dihitung (tampil "—") untuk produk nonaktif dan stok nol atau minus.
- Batas tahan diisi per produk di form Tambah dan Ubah produk, 1 sampai 90 hari, karena pisang, jeruk, dan apel tahannya berbeda. Kosong berarti produk itu tidak diingatkan.
- Produk aktif yang umur stoknya sudah sama dengan batas tahannya atau lebih masuk Perlu dicek di Beranda dan Laporan, dari yang paling lama, dengan tautan ke halaman Harga untuk menurunkan harganya. Pada hari terakhirnya, buah itu masih sempat dijual murah atau dijadikan parsel.
- Tampil di daftar Produk (kolom "Umur stok" beserta batas tahannya, dan di HP hanya tanda untuk yang sudah lama) dan di kartu stok (umur stok hari ini, apa pun tanggal kartunya). Semuanya hanya untuk pemilik.

Diputuskan 28 Desember 2026, retur ke pemasok:
- Dicatat dari rincian stok masuk, hanya oleh pemilik, karena uang dan utang pemasok adalah urusan pemilik. Hanya untuk stok masuk yang tidak dibatalkan, kapan pun, karena buah rusak sering baru dibawa pemasok pada kiriman berikutnya. Jumlahnya 1 sampai sisa stok masuk itu yang belum diretur, alasan wajib diisi.
- Nilainya harga beli stok itu: harga beli x jumlah retur / jumlah stok masuk, dibulatkan ke rupiah terdekat. Retur yang menghabiskan sisanya memakai sisa harganya, supaya total retur sama persis dengan harga beli. Kalau pemasok hanya mau mengganti sebagian, pemilik mencatat sebagian sebagai retur dan sisanya sebagai buah terbuang.
- Stok tempo: nilainya mengurangi utang ke pemasok. Retur ditolak kalau sisa utang ke pemasok sudah kurang dari nilainya, karena stok itu sudah dibayar. Daftar stok belum lunas di rincian pemasok memakai jumlah dan harga yang sudah dikurangi retur, sebelum pembayaran melunasi yang paling lama.
- Stok lunas: uangnya kembali, dan pemilik memilih masuk ke laci shift yang sedang berjalan (siapa pun kasirnya) atau di luar laci. Uang yang masuk laci menambah seharusnya di laci, dan halaman shift menampilkan baris "Retur pemasok".
- Buahnya keluar dari stok (boleh jadi minus) seperti tidak jadi dibeli, jadi laba tidak berubah. Modal rata-rata dihitung ulang tanpa harga beli buah itu. Kalau stok yang tersisa nol atau kurang, atau nilainya jadi kurang dari nol, modal tetap.
- Stok masuk yang punya retur yang tidak dibatalkan tidak bisa dibatalkan. Batalkan dulu returnya.
- Pembatalan retur hanya oleh pemilik, alasan wajib, sekali, dan tidak bisa diurungkan. Buahnya kembali ke stok lewat satu baris "Batal retur pemasok", dan utangnya naik lagi atau uangnya dianggap tidak jadi masuk laci. Modal kembali seperti sebelum retur kalau belum ada perubahan stok lain sesudahnya, kalau sudah ada modal tetap, sama dengan aturan batal stok masuk. Ditolak kalau sesudah retur ada stok opname untuk produk itu.
- Tampil di rincian stok masuk (jumlah yang diretur dan daftar returnya, juga untuk karyawan yang mencatat stok itu), di "Retur terakhir" rincian pemasok, di kartu stok ("ke" nama pemasok, dengan tautan ke stok masuknya), dan di catatan stok Laporan. Buah yang diretur tidak dihitung sebagai kedatangan di umur stok. Tidak ada bukti tercetak.

Diputuskan 28 Desember 2026, biaya di luar laci:
- Dicatat di halaman Biaya, hanya oleh pemilik, karena uangnya tidak lewat laci. Isinya jumlah (Rp1 sampai Rp100.000.000), tanggal bayar, dan keterangan bebas tanpa jenis tetap. Tidak ada biaya rutin otomatis, karena listrik dan air berubah setiap bulan, jadi pemilik mencatat setiap kali membayar. Biaya kecil yang diambil dari laci (plastik, es batu, parkir) tetap dicatat di Kas keluar. Hanya online.
- Tanggal bayar bawaannya hari ini, boleh mundur paling lama 31 hari, dan tidak boleh tanggal yang akan datang (hari toko, WIB). Biaya yang terlambat dicatat tetap masuk ke hari bayarnya, sedangkan laporan bulan-bulan lama tidak berubah diam-diam.
- Biaya dihitung di tanggal bayarnya. Rincian laba di Laporan menampilkan "Gaji dibayar", "Biaya di luar laci" (dengan tautan ke halaman Biaya bulan itu), lalu "Laba bersih" = laba - gaji - biaya di luar laci. Setiap baris hanya tampil kalau ada isinya di periode itu. "Laba bersih" menggantikan "Laba setelah gaji" dari keputusan 24 Desember 2026. Angka Laba di atas, tabel per hari, Laporan per produk, Beranda, dan laporan karyawan tetap tanpa biaya ini, supaya hari bayar sewa tidak terlihat rugi besar.
- Halaman Biaya menampilkan biaya satu bulan (dipilih lewat tanggal), dari yang terbaru, beserta totalnya. Yang dibatalkan tetap tampil dengan tanda "Dibatalkan" dan alasannya, tetapi tidak dihitung.
- Pembatalan oleh pemilik, alasan wajib, sekali, kapan pun, dan tidak bisa diurungkan. Biayanya keluar dari Laporan.

Diputuskan 28 Desember 2026, unduh laporan:
- Hanya pemilik, karena isinya modal dan laba. Tautannya ada di bawah judul Laporan: "CSV per hari", "CSV per transaksi", "Excel", dan "Cetak / PDF". Semuanya memakai hari, minggu, atau bulan yang sedang dilihat. Nama filenya memuat rentangnya, misalnya laporan-per-hari-2026-12-01-2026-12-31.csv, atau satu tanggal untuk satu hari.
- CSV memakai titik koma sebagai pemisah, supaya Excel berbahasa Indonesia langsung membaginya ke kolom, ditulis UTF-8 dengan penanda BOM. Uang ditulis sebagai angka polos tanpa Rp dan titik ribuan, supaya bisa dijumlah. Tidak ada baris total.
- CSV per hari berisi semua tanggal di rentang itu, termasuk yang kosong. Kolomnya mengikuti Rincian laba: Tanggal, Transaksi, Penjualan (sebelum retur), Retur, Pajak, Modal, Terbuang, Selisih stok opname, Biaya toko, DP hangus, Laba, Gaji dibayar, Biaya di luar laci, Laba bersih. Gaji dan biaya di luar laci dihitung di hari dibayar.
- CSV per transaksi berisi semua struk di rentang itu dari yang paling lama, termasuk yang dibatalkan, dengan kolom Status (Sah atau Dibatalkan). Kolomnya: Nomor struk, Waktu (WIB), Kasir, Cara bayar, Pelanggan, Barang, Diskon, Pajak, DP, Total, Retur. Pelanggan hanya nama pelanggan bon atau pemesan, tanpa nomor HP dan catatan. Barang ditulis dalam satu kolom, misalnya "Jeruk Medan 1,2 kg; Parsel Besar 1 paket". Retur adalah semua uang retur struk itu, kapan pun returnya.
- Teks yang diawali =, +, -, @, tab, atau enter diberi tanda petik satu di depannya, supaya Excel tidak menjalankannya sebagai rumus.
- File Excel (.xlsx) berisi dua lembar, "Per hari" dan "Per transaksi", dengan isi yang sama dengan kedua CSV. Judul kolom tebal dan tetap terlihat saat digulir, uang berformat ribuan, dan lembar "Per hari" punya baris Total berisi rumus SUM. Teks selalu ditulis sebagai teks, bukan rumus.
- Cetak / PDF membuka dialog cetak browser, dan PDF dibuat dengan memilih "Simpan sebagai PDF". Isinya nama toko, rentangnya, tanggal cetak, Rincian laba sampai Laba bersih, Uang masuk per cara bayar, dan tabel per hari untuk minggu dan bulan. Bagian lain Laporan tidak ikut tercetak.

Diputuskan 28 Desember 2026, banding periode lalu:
- Tiga angka besar di Laporan pemilik (Penjualan, Transaksi, Laba) dibandingkan dengan periode tepat sebelumnya: hari sebelumnya, minggu sebelumnya (Senin sampai Minggu), atau bulan sebelumnya. Angka pembandingnya dihitung sama dengan angka di atas, jadi penjualan sudah dikurangi retur dan laba tanpa gaji dan biaya di luar laci. Laporan karyawan, Cetak / PDF, CSV, dan Excel tidak berubah.
- Minggu atau bulan yang memuat hari ini dibandingkan dengan hari yang sama di periode sebelumnya, supaya adil: minggu ini sampai Rabu dengan Senin sampai Rabu minggu lalu, dan 1 sampai 28 Desember dengan 1 sampai 28 November. Kalau bulan sebelumnya lebih pendek, dipotong di akhir bulannya (1 sampai 30 Maret dengan seluruh Februari). Periode yang sudah lewat dan yang belum dimulai dibandingkan penuh. Satu hari selalu dibandingkan dengan hari sebelumnya penuh, sama seperti Beranda.
- Tulisannya di bawah setiap angka, dengan rentang pembandingnya: "Naik 12% dari 1–28 Nov 2026" hijau dengan panah naik, "Turun 5% dari 27 Des 2026" merah bata dengan panah turun, atau "Sama dengan ..." abu-abu. Persen dibulatkan ke angka bulat. Kalau periode sebelumnya nol, tertulis "Belum ada di ...".
- Kalau laba periode sebelumnya rugi atau nol, persen menyesatkan, jadi yang ditulis selisih rupiahnya, misalnya "Naik Rp150.000 dari 1–28 Nov 2026". Laba di Beranda ikut aturan ini, dengan tulisan "dari kemarin".

Diputuskan 29 Desember 2026, catatan aktivitas:
- Halaman Aktivitas hanya untuk pemilik, di menu Toko. Karyawan tidak melihat menunya dan ditolak kalau membuka alamatnya.
- Isinya satu hari toko (WIB), dipilih lewat tanggal seperti Riwayat, terbaru di atas. Tanggal yang belum tiba menampilkan hari ini. Bisa disaring ke satu orang, termasuk akun nonaktif. Setiap baris berisi jam, siapa, apa yang dilakukan, keterangan, dan uang atau nilai stoknya tanpa tanda minus, dengan tautan ke halaman asalnya.
- Yang tercatat: batal struk, retur, pesanan (dibuat, diambil, dibatalkan), kas keluar, bayar bon, bayar pemasok, stok masuk (dengan "tempo" kalau belum dibayar), buah terbuang, packing, stok opname ("Kurang" atau "Lebih"), retur pemasok, ubah harga, bayar gaji, biaya di luar laci, buka dan tutup shift, serta pembatalan masing-masing dengan alasannya. Shift yang berakhir sendiri tanpa dihitung, karena shift berikutnya dibuka atau jamnya habis, tertulis "Shift berakhir" dengan keterangan "Belum dihitung", atas nama pemilik shift itu. Penjualan biasa tidak ikut, karena sudah ada di Riwayat. Login tidak dicatat.
- Sesuatu yang dibuat di satu hari dan dibatalkan di hari lain tampil di dua hari itu: pembuatannya di hari pertama, pembatalannya di hari kedua. Biaya di luar laci tampil di hari dicatat, bukan hari bayarnya.
- Pengaturan, akun karyawan (termasuk profil sendiri), dan produk dicatat mulai 29 Desember 2026 di tabel change_logs, dengan isi sebelum dan sesudah, misalnya "Upah per shift: Rp80.000 → Rp90.000" atau "Ingatkan stok: 3 hari → kosong". Akun dan produk baru hanya tertulis "Akun baru" atau "Produk baru". Simpan tanpa perubahan tidak dicatat. Password dan PIN tidak pernah disimpan, hanya "Password diganti" atau "PIN diganti".
- Harga produk tetap dicatat di price_changes dan tampil sebagai "Ubah harga". Harga awal produk baru bukan perubahan, jadi tidak tampil sebagai "Ubah harga". Harga awal itu tetap ada di riwayat harga produknya.
- Siapa yang membayar gaji dicatat mulai 29 Desember 2026 (payrolls.paid_by). Gaji yang lebih lama tertulis "Tidak tercatat".

Diputuskan 29 Desember 2026, rekap WhatsApp, banding harga pemasok, dan penjualan per kasir:
- Rekap ke WhatsApp hanya ada di Laporan pemilik, untuk hari, minggu, atau bulan yang sedang dilihat. Tombolnya membuka WhatsApp tanpa nomor, jadi pemilik memilih chatnya sendiri. Tidak ada nomor yang disimpan, dan teksnya dibuat di browser dari angka yang sudah ada di halaman.
- Isi rekap: penjualan dan transaksi beserta naik atau turunnya dari periode sebelumnya, laba bersih, uang masuk tunai, QRIS, dan transfer, bon baru yang belum dibayar, kas keluar yang tidak dibatalkan (biaya toko dan diambil pemilik), buah terbuang, laci kurang, laci lebih, dan shift belum dihitung. Baris yang nilainya nol tidak ditulis, kecuali penjualan, transaksi, laba bersih, dan uang masuk.
- Banding harga pemasok hanya di halaman Harga (pemilik). Untuk setiap buah diambil stok masuk terakhir dari setiap pemasok selama 30 hari toko terakhir, hari ini ikut, tanpa stok masuk yang dibatalkan dan tanpa stok masuk lama yang tidak punya pemasok (dicatat sebelum daftar pemasok ada). Harganya per kg atau per paket, termurah di atas, dengan nama pemasok seperti di kartu stok dan tanggal belinya. Daftar ini baru tampil kalau ada 2 pemasok atau lebih. Satu pemasok saja tidak punya pembanding, dan harganya sudah ada di baris "Beli terakhir". Semua harga yang sama dengan yang termurah ditandai "termurah".
- Per kasir berisi setiap orang yang membuat struk atau membuka shift di periode itu, termasuk pemilik, diurutkan dari penjualan terbesar. Penjualan adalah struk yang tidak dibatalkan dikurangi retur atas struk orang itu, jadi jumlah semua baris sama dengan Penjualan di Laporan.
- Struk batal dan retur dihitung untuk kasir yang membuat struknya, siapa pun yang membatalkan atau mencatat returnya. Struk batal ikut di hari struknya dibuat, retur di hari returnya dicatat, sama seperti di Rincian laba.
- Selisih laci dari shift yang dibuka di periode itu. Kurang dan lebih dijumlah terpisah supaya tidak saling menutupi, ditambah jumlah shift yang belum dihitung. Per kasir ikut di ringkasan PDF, tapi tidak di Excel dan CSV.

Diputuskan 29 Desember 2026, struk tutup shift, pembelian per pemasok, dan laporan tahunan:
- Struk tutup shift bisa dicetak dari halaman shift setelah shift ditutup, sudah dihitung atau belum. Karyawan hanya mencetak shift-nya sendiri, pemilik semua shift, dan struknya bisa dicetak ulang kapan saja. Shift 1 yang lewat jam 15.00 tapi belum ditutup belum bisa dicetak, karena lacinya masih bisa dihitung.
- Isi struk: jumlah transaksi, uang yang diterima per cara bayar (tunai, QRIS, transfer, dan bon baru), struk batal, retur, rincian laci dari uang awal sampai seharusnya di laci, uang dihitung, selisih, dan tempat tanda tangan kasir dan pemilik. Pesanan yang diambil hanya dihitung sisanya, karena DP-nya masuk saat dipesan. Struk batal dan retur dihitung atas struk dari shift itu, juga yang dicatat setelah shift ditutup. Tidak ada modal atau laba di struk.
- Per pemasok berisi stok masuk yang tidak dibatalkan di periode itu dan retur ke pemasok yang tidak dibatalkan, di hari returnya dicatat, walaupun stoknya dibeli sebelum periode itu. Belum lunas adalah sisa tempo hari ini dari stok masuk periode itu, dengan pembayaran melunasi stok masuk paling lama dulu seperti di halaman pemasok. Nama pemasok memakai namanya sekarang. Stok masuk lama tanpa pemasok menjadi satu baris "Tanpa pemasok" di paling bawah, pemasok lain diurutkan dari pembelian terbesar.
- Per pemasok ada di halaman Laporan, ringkasan PDF, dan sheet Pemasok di Excel dengan total di baris terakhir, tapi tidak di CSV.
- Tahun berjalan dari 1 Januari sampai 31 Desember. Tahun yang masih berjalan dibandingkan dengan tahun lalu sampai tanggal yang sama, dihitung dalam bulan dan hari supaya 29 Februari tidak menggeser tanggalnya.
- Di periode Tahun, tabel Per hari diganti Per bulan di halaman dan PDF. Daftar shift hanya berisi shift yang lacinya kurang, lebih, atau belum dihitung, sedangkan Per kasir tetap menghitung semua shift. CSV per hari dan sheet Per hari di Excel tetap per hari, dan Excel mendapat sheet Per bulan. Kartu stok tetap hanya hari, minggu, dan bulan.
- Laci semua shift di laporan dihitung sekaligus, bukan satu per satu, supaya setahun berisi sekitar 700 shift tetap terbuka dalam kurang dari satu detik.

Diputuskan 29 Desember 2026, kasbon karyawan, harga obral, dan layar pelanggan:
- Hanya pemilik yang mencatat, melihat, dan membatalkan kasbon, dan hanya untuk akun karyawan. Kasbon dicatat dari halaman Kasbon setiap karyawan, dibuka dari bagian Kasbon di halaman Gaji.
- Kasbon diambil dari laci shift yang sedang buka, siapa pun kasirnya, paling banyak sebesar uang yang seharusnya ada di laci, atau di luar laci. Kasbon dari laci mengurangi uang yang seharusnya di laci, dan tampil sebagai baris "Kasbon" di halaman shift dan struk tutup shift, tanpa nama karyawannya.
- Sisa kasbon = kasbon yang tidak dibatalkan - potongan kasbon di gaji yang tidak dibatalkan. Saat membayar gaji, kolom "Potong kasbon" terisi otomatis sebesar sisa kasbon, atau sebesar gaji setelah bonus dan potongan kalau gajinya lebih kecil. Pemilik boleh menurunkannya, dan sisanya menunggu gaji berikutnya. Potongannya tidak boleh lebih dari sisa kasbon atau dari gajinya. Gaji yang dibatalkan mengembalikan potongan kasbonnya menjadi utang.
- Kasbon bisa dibatalkan pemilik dengan alasan, satu kali, selama belum ikut dipotong dari gaji, yaitu selama sisa kasbon masih sebesar kasbon itu atau lebih. Kasbon dari laci hanya bisa dibatalkan selama shift lacinya masih buka. Kasbon di luar laci bisa dibatalkan kapan saja.
- Kasbon bukan biaya. Laporan menghitung gaji sebelum dipotong kasbon, karena kasbon adalah bagian gaji yang sudah diterima lebih dulu. Kasbon dan pembatalannya tampil di Aktivitas.
- Harga obral dipasang dan diakhiri pemilik dari halaman Harga, untuk satu produk aktif, dan harus lebih murah dari harga eceran. Obral berlaku sampai hari toko itu selesai (WIB), atau sampai diakhiri. Memasang obral baru untuk produk yang sedang obral mengakhiri obral lamanya.
- Kasir memakai yang lebih murah antara harga obral dan harga biasanya, termasuk grosir. Harga obral di bawah modal tetap boleh, dengan peringatan "di bawah modal" di halaman Harga.
- Pesanan tidak memakai harga obral, karena diambil di hari lain setelah obralnya selesai.
- Penjualan offline memakai obral yang tersimpan di PC, hanya di hari obral itu dipasang. Saat terkirim, server memakai obral yang masih berlaku saat itu, sama seperti harga biasa. Kalau obralnya sudah selesai, transaksinya tersimpan apa adanya dan ditandai untuk dicek pemilik.
- Obral tertulis di layar kasir, di struk ("(obral)" setelah harga) dan teks struk WhatsApp, di label harga (harga obral dengan harga biasanya, tanpa baris grosir kalau obralnya sama murah atau lebih murah dari grosir), dan di Laporan per produk (berapa yang terjual dengan harga obral, sudah dikurangi retur). Riwayat harga hanya berisi harga biasa. Obral yang dipasang dan diakhiri tampil di Aktivitas. Excel dan CSV tidak berubah.
- Layar pelanggan dibuka dari tombol di layar kasir, sebagai jendela kedua yang bisa dipindah ke layar yang menghadap pembeli. Isinya dikirim layar kasir di browser yang sama, jadi tetap jalan tanpa internet. Halamannya terbuka untuk siapa saja dan disimpan service worker, karena hanya berisi nama toko dan kalimat penutup struk.
- Isi layar pelanggan: nama barang, berat atau jumlah, harga per kg atau per paket, tanda obral, diskon, subtotal, dan total. Setelah transaksi tersimpan, tampil total, uang yang dibayar, dan kembalian selama 8 detik, atau sampai kasir memasukkan barang berikutnya. Pesanan yang diambil menampilkan sisanya setelah DP. Tidak ada modal, data pelanggan, atau nama kasir.

Diputuskan 30 Desember 2026, hitung laci per pecahan, cek QRIS dan transfer, dan kode cepat produk:
- Laci selalu dihitung per pecahan saat menutup shift, online maupun offline: Rp100.000, 50.000, 20.000, 10.000, 5.000, 2.000, 1.000, 500, 200, dan 100. Baris Rp1.000 untuk uang kertas dan koin sekaligus. Totalnya dihitung server dari pecahannya, jadi pecahan lain ditolak. Uang awal tetap satu jumlah.
- Rincian pecahan tampil di halaman shift dan struk tutup shift. Shift lama hanya menampilkan totalnya. Tutup shift offline yang tersimpan oleh versi lama tetap diterima dengan totalnya saja.
- Hanya pemilik yang membuka halaman Cek pembayaran, mencentang, dan membatalkan centang. Halamannya per tanggal, berisi total QRIS, total transfer, dan berapa yang sudah dicek.
- Yang perlu dicentang adalah semua uang yang masuk ke rekening: transaksi QRIS atau transfer yang tidak dibatalkan (untuk pesanan yang diambil, hanya sisa yang dibayar saat diambil), DP pesanan QRIS atau transfer, termasuk pesanan yang kemudian dibatalkan karena uangnya sudah masuk, dan bayar bon QRIS atau transfer yang tidak dibatalkan. Pesanan yang lunas dengan DP tidak menambah uang saat diambil.
- Yang belum dicentang masuk Perlu dicek di Beranda dan Laporan mulai 2 hari toko kemudian, satu baris per tanggal dengan jumlah dan totalnya.
- Centang bisa dibatalkan, lalu pembayarannya menunggu lagi dan bisa dicentang ulang. Mencentang dan membatalkan centang tampil di Aktivitas, juga setelah transaksinya dibatalkan.
- Pembayaran sebelum fitur ini dipasang tetap tampil di halaman, ditandai "Sebelum cek dimulai", tanpa pengingat.
- Kode cepat diisi pemilik di form produk, 1 sampai 9999, boleh kosong, dan tidak boleh sama dengan produk lain, termasuk produk nonaktif, supaya label lama tidak menunjuk buah lain.
- Di kasir, angka yang sama persis dengan sebuah kode menaruh produk itu paling depan, jadi Enter menambahkannya. Produk yang namanya mengandung angka itu tetap tampil sesudahnya. Kode tertulis di kotak produk kasir, label harga, dan daftar Produk, dan perubahan kode tampil di Aktivitas.

Diputuskan 30 Desember 2026, tahan keranjang, bayar campuran, dan faktur bon A4:
- Keranjang yang ditahan disimpan di browser PC kasir, bukan di server, jadi jalan juga saat offline dan bisa dilanjutkan semua kasir di PC itu. Yang ditahan dari hari toko sebelumnya terhapus sendiri, karena harga buah berganti setiap hari.
- Yang disimpan adalah buah, jumlah, diskon, nama atau ciri pembeli (boleh kosong), dan jam tahan. Cara bayar tidak ikut. Saat dilanjutkan, harganya memakai harga yang berlaku saat itu, termasuk obral, dan produk yang sudah nonaktif dikeluarkan dengan pesan.
- Melanjutkan keranjang saat keranjang di layar masih berisi akan menukar keduanya: yang di layar ikut ditahan dengan namanya. Keranjang yang ditahan tidak tercatat di server, Aktivitas, atau laporan.
- Bayar campuran hanya cash dengan QRIS atau transfer, online maupun offline, dan tidak untuk bon atau sisa pesanan saat diambil. Kasir mengetik uang cash yang diterima, lebih dari 0 dan kurang dari total, lalu memilih QRIS atau transfer untuk sisanya. Tidak ada kembalian.
- Hanya bagian cash yang masuk hitungan laci. Laporan per cara bayar, halaman shift, dan struk tutup shift membagi struk itu ke Tunai dan QRIS atau transfer, dan Cek pembayaran hanya memuat bagian QRIS atau transfer.
- Struk, struk WhatsApp, layar pelanggan, Riwayat, dan CSV per transaksi menampilkan kedua bagiannya.
- Retur dari struk campuran selalu dikembalikan cash, dari laci atau di luar laci seperti retur cash biasa, juga kalau lebih dari bagian cash-nya. Batal struk tetap seperti biasa.
- Faktur bon hanya untuk pemilik, dibuka dari halaman pelanggan yang masih punya utang. Kopnya memakai nama, alamat, dan telepon toko, lalu nama pelanggan dan tanggal cetak.
- Isinya setiap bon yang belum lunas, terlama dulu: tanggal, nomor struk, rincian buah, total, retur, bagian yang sudah dibayar, dan sisanya. Paling bawah total sisa utang. Faktur tanpa nomor dan tanpa rekening, dan tidak disimpan di server.

Diputuskan 30 Desember 2026, ongkos angkut, pesanan diantar, dan potongan per struk:
- Ongkos angkut diisi per stok masuk, boleh kosong, oleh siapa saja yang mencatat stok masuk. Ongkosnya masuk ke modal rata-rata, tidak jadi utang ke pemasok, dan tidak menyentuh laci.
- Utang tempo, retur ke pemasok, pembelian per pemasok, dan banding harga pemasok memakai harga beli saja. Retur ke pemasok hanya mengembalikan harga beli, jadi ongkosnya tetap di modal stok yang tersisa. Membatalkan stok masuk menarik keduanya.
- "Beli terakhir" di halaman Harga per kg sudah termasuk ongkos dan diberi tanda "termasuk ongkos". Ongkos tampil di daftar dan rincian stok masuk serta di Aktivitas. Kartu stok tetap tanpa harga.
- Pesanan bisa diambil atau diantar. Yang mengantar kurir toko sendiri, jadi ongkirnya uang toko. Pesanan diantar wajib punya alamat dan nomor WhatsApp, jam antar boleh kosong, dan ongkir boleh 0 sampai Rp1.000.000.
- Ongkir tidak kena pajak. Totalnya belanjaan ditambah pajak, dibulatkan ke Rp500, lalu ditambah ongkir. DP boleh menutup ongkir juga.
- "Sudah diantar" dicatat seperti pesanan diambil, dan uang tunainya masuk laci shift yang mencatat. Ongkir tidak masuk penjualan buah dan laporan per produk. Di Rincian laba, ongkir punya baris "Ongkir" sendiri dan ikut laba, dan di Uang masuk ikut terhitung.
- Bukti pesanan memuat alamat, jam antar, nomor WhatsApp, ongkir, dan "Tagih" untuk sisa yang dibayar saat diantar. Alamat mengikuti aturan nomor WhatsApp: hanya terlihat oleh pemilik dan yang mencatat. Tab pesanan "Diambil" diganti namanya menjadi "Selesai".
- Potongan per struk dalam rupiah, dipotong sebelum pajak dan pembulatan, paling banyak sebesar belanjaan setelah diskon per barang. Potongan dibagi ke setiap baris sebanding nilainya, dan sisa rupiah pembagiannya diberikan ke baris pertama yang masih punya ruang. Laporan per produk dan retur jadi tetap benar, dan retur ikut mengurangi potongannya.
- Diskon per barang ditambah potongan ikut batas diskon karyawan. Potongan berlaku di kasir online dan offline. Potongan offline yang lewat batas tetap disimpan, tapi ditandai untuk dicek pemilik.
- Struk, struk WhatsApp, dan layar pelanggan menampilkan satu baris "Potongan". Diskon di laporan sudah termasuk potongan. Potongan ikut tersimpan di keranjang yang ditahan. Pesanan tidak memakai potongan.

## 8. Risiko

- Laravel Rust masih beta, jadi update bisa merusak kode lama. Pakai data contoh dulu sampai stabil.
- Banyak tutorial memakai versi 0.1, sedangkan penulisan migration dan transaksi database berubah di 0.3. Ikuti versi di `Cargo.toml`.
- Belum ditemukan dukungan Filament, jadi halaman admin kemungkinan dibuat sendiri.
- Mode offline adalah bagian paling rumit (penyimpanan di browser, sinkron, login PIN). Karena itu dikerjakan setelah fitur online berjalan.
- Server online butuh biaya sewa dan perawatan. Daftar pengaturannya ada di `docs/keamanan-dan-backup.md`.
