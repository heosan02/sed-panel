====================================================
  SED Panel CEP  v3.6
  Scene Edit Detection Panel — Adobe After Effects
  (c) 2026 Heosan
====================================================


====================================================
  CHANGELOG
====================================================

v3.6.1 — lihat CHANGELOG.md untuk riwayat versi lengkap.
  - UI/UX redesain: palet warm graphite, tipografi Instrument Sans,
    ikon SVG konsisten, sidebar lebih lebar, action footer selalu tampil.
  - Perbaikan: posisi scroll grid & daftar scene tidak melompat ke atas
    setelah Merge Scene.

v3.5.1 — lihat CHANGELOG.md untuk riwayat versi lengkap.
  - FIX: Posisi scroll grid & daftar scene tidak lagi melompat ke atas
    setelah Merge Scene.

v3.5.0 — lihat CHANGELOG.md untuk riwayat versi lengkap.
  - FIX: Thumbnail gagal total ("Thumbs failed", 0/N) — AE butuh
    faktor integer untuk resolutionFactor ([4,4] = quarter res),
    bukan [0.25,0.25] yang melempar error sebelum saveFrameToPng.
  - FIX: Timeout poller thumbnail dihitung dari ETA (2x ETA + 60s),
    bukan tetap 300s — proses yang masih jalan tidak lagi dibunuh.
  - FIX: Thumbnail gelap berkedip saat scroll (kartu yang masih terlihat
    dipakai ulang, animasi fade-in dihapus).
  - FIX: Layout melompat setelah panel dikecilkan (tinggi baris diukur ulang).
  (Catatan: nomor "v9.0.0/v8.x" di bawah adalah penomoran internal lama —
   maksudnya fitur yang kini menjadi bagian dari rilis 3.x.)

v9.0.0 — 2026-06-22
  - NEW: Multi-Layer Read Markers — membaca marker dari SEMUA layer
    dalam komposisi, menggabungkan semua unique cut time (dedup otomatis).
    Scene hasil memiliki layerIndex untuk identifikasi sumber layer.
  - NEW: Thumbnail Multi-Layer — thumbnail pipeline support per-layer
    source path. Setiap scene menggunakan source file dari layer asalnya.
    getAllSourceFilesInfo() di host.jsx mengembalikan source info semua layer.
  - NEW: Delete All Except Selected — layer hasil potongan sekarang
    memiliki marker (MarkerValue) di start_sec masing-masing, sehingga
    marker tidak hilang setelah cut.
  - NEW: Merge Scene untuk layer yang sudah dipotong — jika layer sudah
    di-split, merge scene akan menggabungkan layer secara fisik:
    layer pertama diperpanjang outPoint-nya, layer tengah dihapus,
    marker internal dibersihkan. Terdeteksi otomatis vs marker-based merge.
  - CHANGE: Semua versi file diupdate (sekarang v3.4.0).

v8.3.0 — 2026-06-22
  - FIX: "Scene Edit Detection tidak tersedia" di AE 2026 (v26.x)
  - FIX: Parsing app.version diperketat — strip suffix "(Build X)" sebelum
         parseFloat agar AE 2026 tidak salah terbaca sebagai "unknown"
  - FIX: runDetect() menambahkan 3 fallback signature untuk doSceneEditDetection():
         standard, tanpa options, dan tanpa key 'apply' (kompatibilitas AE 2025/2026)
  - FIX: applyAECompat() menambahkan safety net: major >= 22 selalu tampilkan
         tombol Detect meski sedSupport flag bernilai false karena parsing error
  - FIX: Expand menu command fallback list untuk AE 2026
  - UPDATE: manifest.xml — tambah komentar CSXS 12 = AE 2026 eksplisit
  - UPDATE: Semua versi string diupdate (sekarang v3.4.0)

STRUKTUR FOLDER
----------------------------------------------------
com.heosan.sedpanel/
├── CSXS/
│   └── manifest.xml          ← metadata CEP
├── css/
│   └── style.css
├── js/
│   ├── CSInterface.js        ← ⚠ GANTI dulu (lihat bawah)
│   └── main.js
├── jsx/
│   └── host.jsx              ← semua logika ExtendScript / AE
├── py/
│   ├── thumb_gen.exe         ← thumbnail generator (Rust, tanpa Python)
│   └── ffmpeg.exe            ← decoder sidecar (libdav1d, dipanggil thumb_gen.exe)
└── index.html                ← UI panel (HTML + CSS)

====================================================
LANGKAH 1 — GANTI CSInterface.js
====================================================
File CSInterface.js di folder js/ adalah stub.
Ganti dengan versi resmi Adobe sebelum install:

  https://github.com/Adobe-CEP/CEP-Resources/
          blob/master/CEP_12.x/CSInterface.js

  1. Buka link → klik "Raw"
  2. Ctrl+S → simpan sebagai  CSInterface.js
  3. Timpa file di  com.heosan.sedpanel\js\CSInterface.js

  ATAU jalankan install.bat — akan download otomatis.

====================================================
LANGKAH 2 — INSTALL OTOMATIS
====================================================
Klik kanan  install.bat  → Run as Administrator

  Script ini akan:
  ✓ Download CSInterface.js otomatis (jika belum ada)
  ✓ Aktifkan CEP Debug Mode di registry (CSXS 9–13)
  ✓ Salin semua file ke folder CEP extensions
  ✓ Verifikasi semua file terpasang dengan benar
  (AE boleh tetap terbuka — cukup buka ulang panelnya
   via Window → Extensions → SED Panel setelah install.)

====================================================
LANGKAH 3 — MANUAL (jika install.bat gagal)
====================================================
Aktifkan Debug Mode — jalankan di CMD sebagai Admin:

  Windows:
    REG ADD "HKEY_CURRENT_USER\SOFTWARE\Adobe\CSXS.12" ^
        /v PlayerDebugMode /t REG_SZ /d 1 /f
    (Ganti "12" sesuai versi CEP: AE 2023=11, AE 2024/25/26=12)

  macOS:
    defaults write com.adobe.CSXS.12 PlayerDebugMode 1

Salin folder ke CEP extensions:

  Windows:
    %APPDATA%\Adobe\CEP\extensions\

  macOS:
    ~/Library/Application Support/Adobe/CEP/extensions/

Hasil: .../CEP/extensions/com.heosan.sedpanel/
                           ├── CSXS/
                           ├── css/
                           ├── js/
                           ├── jsx/
                           ├── py/
                           └── index.html

====================================================
LANGKAH 4 — BUKA DI AFTER EFFECTS
====================================================
  1. Tutup AE jika sedang terbuka, lalu buka lagi.
  2. Window → Extensions → SED Panel
  3. Panel terbuka — siap digunakan!

====================================================
CARA PAKAI (ringkas)
====================================================
1. Buka komposisi, klik layer VIDEO di Timeline.
2. Klik ↻ di panel jika nama layer belum muncul.
3. Klik [▶ DETEKSI SCENE] untuk deteksi otomatis.
   — ATAU: Layer → Scene Edit Detection →
             Create Layer Markers → OK →
             klik [Baca Marker] (baca dari 1 layer)
   — Multi-Layer: buat marker di beberapa layer berbeda,
             lalu klik [Baca Marker] — semua unique cut time
             dari semua layer akan digabung otomatis.
4. Klik scene di daftar atau grid untuk navigasi.
5. Ctrl+Click kartu / Double-click baris = tandai scene.
6. Klik 🖼 Thumbs untuk generate preview thumbnail.
   (Multi-Layer: thumbnail pakai source file dari layer asal scene)
7. ⛓ Gabungkan Scene — tandai 2+ scene yang BERDEKATAN (Ctrl+Click
   atau Double-click), lalu klik ⛓ Gabungkan Scene.
   Jika layer sudah dipotong: layer pertama diperpanjang, layer
   tengah dihapus, marker internal dibersihkan — semua otomatis.
   Jika masih 1 layer utuh: marker internal dihapus seperti v8.
8. Gunakan tombol aksi:
   ✂ Potong Semua Cut Points  — split layer per scene
   ✂ Potong Hanya Terpilih   — split scene yang ditandai
   🗑 Hapus Selain Terpilih  — hapus semua kecuali ditandai
     (v9.0: layer hasil potongan tetap punya marker)
   ⬡ Tambah Comp Markers     — marker di comp
   🎬 Export → Render Queue  — export scene terpilih
9. Settings → Bahasa & Temp Folder kustom.

====================================================
CHANGELOG
====================================================
v8.2 (major design overhaul)
  • Desain ulang total: Linear-inspired dark UI
  • Color system: deep black (#0a0a0b) + violet-blue accent
  • Typography: Geist + Geist Mono (lebih tajam & modern)
  • Semua transisi & animasi dioptimalkan (cubic-bezier)
  • Scene card: shimmer loading, fade-in thumbnail, hover lift
  • Sidebar: section-based layout, cleaner hierarchy
  • Tombol: minimal border style, hover state konsisten
  • Modal: scale+fade animation saat buka/tutup
  • Scrollbar: ultra-thin 4px, auto-hide di sidebar
  • GPU-accelerated overlay & card transitions
  • Load time: font preconnect, will-change hints
  • Onboarding: slide transition lebih smooth (20px vs 30px)
  • Semua warna via CSS variables — mudah di-theme

v6.1 (sebelumnya)
  • Panel kini muncul di Window → Extensions pada semua
    AE CC 2014 (v13) hingga terbaru (manifest fix)
  • AE versi lama (< 2022): tombol Detect Scene diganti
    notice "fitur belum tersedia" + instruksi upgrade
  • AE 2022+: tombol Detect tampil normal seperti biasa
  • manifest.xml: format CSXS 6.0 yang paling kompatibel
    (fix panel tidak terbaca di beberapa AE)

v6.0 (major release)
  • Support semua versi AE: CS6 (v11) hingga terbaru
    — deteksi otomatis AE 2022+ (native API),
      fallback menu command untuk AE lama
  • manifest.xml: CSXS 4-13 + MinSize panel
  • install.bat: registry CSXS 4-13 (AE CS6-2026)
  • Tombol Detect: loading state visual saat AE proses
  • Thumbnail: shimmer animation, fade-in saat load
  • Thumbnail: fail streak counter — warning otomatis
    jika 3 scene berturut gagal (deteksi Temp Folder)
  • _waitForOut: initial delay 80ms sebelum polling
    (kurangi operasi disk tak perlu di awal)

v5.5 (sebelumnya)
  • Hapus Selain Terpilih: urutan scene selalu mengikuti
    urutan kronologis walaupun dipilih secara acak
    — hasil layer di AE selalu rapi & terurut
  • Thumbnail tetap tampil setelah Hapus Selain Terpilih
    (di-remap ke index baru, tidak dihapus)

v5.4
  • IN / OUT / DUR menyamping satu baris (wrap hanya
    saat panel < 440px)
  • Tombol Back & Start Using bilingual EN/ID
  • Hapus Selain Terpilih: hapus marker dulu sebelum
    duplicate → jauh lebih cepat
  • Potong Scene: hapus marker sebelum splitLayer()
    → hilangkan lag/crash saat banyak scene
  • Polling thumbnail: 100ms → 50ms

v5.3
  • Tutorial onboarding sepenuhnya bilingual (EN/ID)
    termasuk judul "Welcome" dan catatan bawah
  • Thumbnail: file:// URI dengan onload-delete
  • Urutan "Hapus Selain Terpilih" diperbaiki
  • Tombol Thumbs & Tmp pindah ke sidebar kiri
  • Teks konfirmasi thumbnail tidak terpotong lagi

v5.2
  • Perbaikan bug thumbnail stuck di scene 1-3
  • Sequential capture (tidak ada batch CEP)
  • Tombol Thumbs & Tmp di sidebar kiri
  • Tutorial bilingual EN/ID

v5.1 / v5.0
  • Rilis awal SED Panel CEP

====================================================
TIPS
====================================================
• Double-click baris di daftar scene = toggle mark
• Ctrl+Click kartu grid = toggle mark
• Transport ⏮ ◀ ▶ ⏭ untuk pindah antar scene
• Tombol Col (2/3/4/5) mengubah jumlah kolom grid
• Jika thumbnail gagal: Settings → Temp Folder →
  pilih folder lain yang bisa ditulis (contoh: D:\Temp)

====================================================
TROUBLESHOOTING
====================================================
Panel tidak muncul di Window → Extensions?
  → Pastikan debug mode aktif (Langkah 2/3)
  → Cek folder sudah di path yang benar
  → Restart AE sepenuhnya

Tombol tidak bereaksi / error?
  → CSInterface.js belum diganti / belum didownload
  → Klik kanan panel → Inspect → Console → lihat error

Thumbnail gagal semua?
  → Settings → Temp Folder → pilih folder yang bisa ditulis
  → Coba folder di drive lain (D:\Temp, dll.)
  → Jalankan debug.bat untuk diagnostik lengkap

====================================================
SOCIAL MEDIA
====================================================
  TikTok    : https://www.tiktok.com/@heosan/
  Instagram : https://www.instagram.com/_heosan/
  Website   : https://heosan.my.id/

====================================================
