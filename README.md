# LUNA-7 — Voxel Moon Base Live Game (Pure Rust · Android · iOS)

> **Game Diorama Pertahanan & Aksi Pangkalan Bulan 3D Interaktif untuk Live TikTok — Dibangun 100% Prosedural dengan Rust Murni**
>
> Target Platform: **Android (Vulkan / GLES3)** · **iOS (Metal)** *(100% Mobile-Only · Orientasi Landscape)*  
> Mode Permainan: **TikTok Live Interactive Infinity (24 Jam Nonstop · Tanpa Kemenangan)**  
> Status Proyek: **Tahap 1 — Blueprint Arsitektur & Spesifikasi Game (`README.md`)**

---

## Daftar Isi

1. [Ringkasan & Tujuan Game](#1-ringkasan--tujuan-game)
2. [Mengapa Murni Rust (Android & iOS Only)?](#2-mengapa-murni-rust-android--ios-only)
3. [Status & Roadmap Bertahap](#3-status--roadmap-bertahap)
4. [Arsitektur Sistem & Struktur Proyek Target](#4-arsitektur-sistem--struktur-proyek-target)
5. [Spesifikasi Teknis Mendalam (Human & AI Reference)](#5-spesifikasi-teknis-mendalam-human--ai-reference)
   - [5.1 Mesin Voxel, Chunk 32x32x32, Palet, & Ambient Occlusion](#51-mesin-voxel-chunk-32x32x32-palet--ambient-occlusion)
   - [5.2 Generasi Medan (Terrain) & Ruangan Prosedural](#52-generasi-medan-terrain--ruangan-prosedural)
   - [5.3 Katalog Struktur Pangkalan, HP Modul, Cooldown Auto-Rebuild, & Animasi Pekerja](#53-katalog-struktur-pangkalan-hp-modul-cooldown-auto-rebuild--animasi-pekerja)
   - [5.4 Integrasi TikTok Live Real-Time (Komentar Penonton)](#54-integrasi-tiktok-live-real-time-komentar-penonton)
   - [5.5 Entitas Arena, Kurva, Pathfinding, & Pertempuran Infinity](#55-entitas-arena-kurva-pathfinding--pertempuran-infinity)
   - [5.6 Kontrol Host, Auto Pilot, & Tombol Pause = Save](#56-kontrol-host-auto-pilot--tombol-pause--save)
   - [5.7 Partikel GPU Ring-Buffer, Efek Tempur, Cuaca, & Audio Prosedural](#57-partikel-gpu-ring-buffer-efek-tempur-cuaca--audio-prosedural)
6. [Desain Khusus Mobile Landscape (Android & iOS)](#6-desain-khusus-mobile-landscape-android--ios)
   - [6.1 Orientasi Layar Miring (Landscape), Touch Gestures, & HUD](#61-orientasi-layar-miring-landscape-touch-gestures--hud)
   - [6.2 Anggaran Performa & Optimasi Baterai](#62-anggaran-performa--optimasi-baterai)
   - [6.3 Manajemen Siklus Hidup Aplikasi Mobile (Lifecycle)](#63-manajemen-siklus-hidup-aplikasi-mobile-lifecycle)
7. [Alur Toolchain & Build Target (Android & iOS)](#7-alur-toolchain--build-target-android--ios)
8. [Kontrak Engineering untuk Kolaborator & AI Agent](#8-kontrak-engineering-untuk-kolaborator--ai-agent)

---

## 1. Ringkasan & Tujuan Game

**LUNA-7** adalah **game live interaktif 3D bergaya voxel (*voxel-art tabletop diorama*)** bertema pangkalan bulan di atas meja kayu dalam ruangan luar angkasa dengan planet Bumi yang terbit dan tenggelam di latar belakang. Game ini dirancang **khusus untuk siaran Live TikTok di HP Android & iOS dalam posisi layar miring (*Landscape*)** agar area pandang pangkalan bulan luas dan nyaman ditonton.

### Pilar Utama Gameplay
1. **Dikontrol Penonton Lewat Komentar TikTok Live (Real-Time):**
   - Penonton cukup mengetik perintah di kolom komentar **TikTok Live** untuk ikut bermain.
   - Penonton dapat menjadi **Musuh** (UFO alien, robot penyerang, rover pembajak, serangan meteor), mengirim **Sekutu/Bantuan** (astronot pembela, drone pelindung, suplai energi), atau memicu **Event Arena** (badai debu, *blackout* reaktor, hujan meteor).
   - **Nama akun TikTok penonton** tampil langsung di atas unit atau ancaman yang mereka panggil.
2. **Konsep *Infinity* 24 Jam Nonstop (Tanpa Kemenangan):**
   - Game berjalan terus-menerus tanpa akhir dan **tidak memiliki kondisi menang maupun tamat** (dimainkan 24 jam penuh pun tetap berlanjut).
   - **Auto-Rebuild + Cooldown Beberapa Menit:** Struktur pangkalan memiliki ketahanan (*HP*). Saat hancur diserang musuh penonton, modul pangkalan memasuki fase **cooldown pemulihan selama beberapa menit (`2–5 menit`)** sebelum pulih otomatis.
   - **Animasi Pekerja Membangun Ulang Base:** Selama cooldown pemulihan berlangsung, unit pekerja (astronot/robot teknisi visual) muncul di sekitar reruntuhan untuk memainkan **animasi membangun ulang & mengelas modul** (*hanya animasi visual*, bukan unit tempur/ekonomi terpisah) sampai modul bangkit kembali.
3. **Host ("Tukang Kontrol") + Mode Auto Pilot:**
   - **Auto Pilot ON:** Kamera otomatis mengarahkan sorotan (*auto-director*) ke titik pertempuran paling ramai atau kemunculan unit penonton terbaru, sekaligus sistem pertahanan pangkalan (turret, drone, rover patroli, peluncuran roket) bergerak melawan musuh secara otomatis.
   - **Host Control (Manual):** Kapan saja Host dapat menyentuh layar untuk mengambil alih kamera, membidik target, mengerahkan pertahanan, memicu aksi struktur, atau mengatur tempo permainan.
4. **Tombol Pause = Save Otomatis:**
   - Menekan tombol **Pause** langsung membekukan seluruh arena, pergerakan entitas, dan timer cooldown **sekaligus menyimpan seluruh state game ke penyimpanan lokal HP**. Host dapat menutup aplikasi atau beristirahat lalu melanjutkan (*Resume*) tepat dari kondisi terakhir.
5. **100% Prosedural Murni Rust (Zero External 3D/Texture/Audio Assets):**
   - Seluruh dunia voxel, kawah, struktur, unit, partikel, hingga efek suara dihasilkan langsung oleh kode Rust tanpa aset eksternal `.glb`, `.png`, maupun `.wav` sehingga ukuran APK/IPA sangat ramping.

---

## 2. Mengapa Murni Rust (Android & iOS Only)?

Proyek ini **tidak menargetkan Desktop maupun Web** — 100% difokuskan untuk perangkat **Android** dan **iOS** dengan keunggulan arsitektur ECS (`Bevy`) + GPU modern (`wgpu`):

1. **Tanpa *Garbage Collector* (*Zero GC Pause*):** Pertempuran ramai dengan puluhan entitas penonton dan ribuan partikel tetap berjalan stabil di 60 FPS tanpa *stutter* mendadak.
2. **Komputasi Voxel Paralel Berkecepatan Tinggi:** Generasi ratusan ribu voxel dan *Ambient Occlusion* berjalan paralel di CPU multicore mobile saat startup.
3. **Ukuran Paket APK / IPA Ramping:** Nol aset model 3D/tekstur eksternal membuat aplikasi ringan diunduh dan cepat dipasang di HP.
4. **Satu Basis Kode Mobile:** Inti game (`luna7_core`) ditulis sekali dalam Rust murni dan dikompilasi langsung ke:
   - **Android** melalui `wgpu` (**Vulkan** utama + fallback **OpenGL ES 3.2**) di dalam `GameActivity`.
   - **iOS** melalui `wgpu` (**Metal**) yang di-*link* ke wrapper Xcode (`UIKit`).

---

## 3. Status & Roadmap Bertahap

Proyek dikembangkan secara **inkremental dan terverifikasi** dalam 6 tahap:

| Tahap | Fokus | Status | Hasil Akhir (*Deliverable*) |
| :--- | :--- | :---: | :--- |
| **Tahap 1** | **Blueprint & Spesifikasi** | 🟢 **Selesai / Verifikasi** | `README.md` komprehensif untuk game Live TikTok Infinity Android & iOS. |
| **Tahap 2** | **Fondasi Rust Mobile & Mesin Voxel** | ⬜ Menunggu | `Cargo.toml` (`cdylib` + `staticlib` + `rlib`), PRNG deterministik, Noise FBM, `VoxelWorld` ($32^3$ chunk), *Culled Mesher* + 4-level AO, 3 kelas material, kamera orbit *Landscape*. |
| **Tahap 3** | **Terrain, Ruangan, & Struktur Destructible** | ⬜ Menunggu | Heightmap $320\times 320$, 22 kawah, 13 *pads*, meja kayu, ruangan antariksa + voxel Bumi, seluruh bangunan pangkalan sebagai mesh modular terpisah (*Utuh* vs *Puing*) + rel melayang. |
| **Tahap 4** | **Entitas, Pertempuran, & Animasi Pekerja** | ⬜ Menunggu | `Catmull-Rom` + LUT, graf BFS, entitas base + model musuh/sekutu berlabel nama TikTok + *spawn beam*, animasi pekerja rebuild selama cooldown 2–5 menit, GPU *particle ring-buffer* + efek tempur. |
| **Tahap 5** | **TikTok Live Real-Time, Auto Pilot, Pause=Save, & Audio** | ⬜ Menunggu | Konektor Rust **TikTok Live Real-Time** (`piratetok-live-rs` / `tiktok-live-rust` + adapter cadangan), parser perintah komentar & *rate-limiter*, **Pause = Save**, Auto Pilot kamera jarak menengah & pertahanan, HUD *Landscape*, audio prosedural lengkap Rust. |
| **Tahap 6** | **Packaging Android, iOS, & Uji Perangkat** | ⬜ Menunggu | Wrapper `android/` (`GameActivity` + Gradle + `cargo-ndk` + kunci *Landscape*), wrapper `ios/` (Xcode + `staticlib` + kunci *Landscape*), optimasi termal/baterai, uji perangkat Android & iOS nyata. |

> **Catatan Status Repositori:** Saat ini repositori baru berisi **Tahap 1 (`README.md`)**. Kode sumber Rust (`Cargo.toml`, `src/`, `android/`, `ios/`) akan dibangun berurutan mulai Tahap 2 setelah `README.md` diverifikasi.

---

## 4. Arsitektur Sistem & Struktur Proyek Target

Untuk mendukung **Android (`cdylib`)** dan **iOS (`staticlib`)** secara bersih tanpa target Desktop atau Web, struktur repositori dirancang sebagai berikut:

```text
luna7/
├── README.md                    # Dokumentasi induk & kontrak arsitektur (Tahap 1)
├── Cargo.toml                   # Konfigurasi crate (lib cdylib/staticlib/rlib — Android & iOS only)
├── src/
│   ├── lib.rs                   # Entry point utama (`#[bevy_main]` untuk Android & iOS)
│   ├── math.rs                  # LCG PRNG deterministik, hash3, Value Noise, FBM, smoothstep
│   ├── voxel/
│   │   ├── mod.rs               # VoxelWorld (HashMap<IVec3, Chunk 32³>), operasi primitif
│   │   ├── palette.rs           # Tabel palet warna, dither factor, & MatClass (Opaque/Emissive/Glass)
│   │   └── mesher.rs            # Hidden face culling, 4-level vertex AO, diagonal flip, Mesh builder
│   ├── world/
│   │   ├── terrain.rs           # Grid 320×320, kawah, pads, jalan, rel clearance, boulders
│   │   ├── structures.rs        # Struktur pangkalan (HP, status hancur/cooldown), rel, meja kayu
│   │   └── room.rs              # Dinding/lantai ruangan, tekstur prosedural bintang, voxel Bumi
│   ├── arena/
│   │   ├── curves.rs            # Catmull-Rom tertutup + Arc-Length Lookup Table (LUT)
│   │   ├── pathfinding.rs       # Graf navigasi 26 node, Liang-Barsky segment-AABB test, BFS
│   │   ├── models.rs            # Model voxel dinamis (astronot, pekerja rebuild, UFO, rover, roket)
│   │   ├── entities.rs          # Entitas base, unit musuh/sekutu penonton, & state machine pertempuran
│   │   ├── rebuild.rs           # Cooldown auto-rebuild (2–5 menit) & spawner animasi visual pekerja
│   │   ├── autopilot.rs         # Auto-director kamera & AI pertahanan pangkalan otomatis
│   │   ├── particles.rs         # Ring-buffer particle pool (debu, api, ledakan, percikan las, meteor)
│   │   └── weather.rs           # Siklus siang/malam 240s, pencahayaan adaptif, hujan meteor, badai debu
│   ├── live/
│   │   ├── mod.rs               # Trait konektor TikTok Live real-time & manajemen reconnect
│   │   ├── tiktok_webcast.rs    # Implementasi live client Rust (`piratetok-live-rs` / fallback adapter)
│   │   └── commands.rs          # Parser komentar penonton (!serang, !ufo, !bantu, dll.) & antrean adil
│   ├── save/
│   │   └── mod.rs               # Persistensi Pause = Save ke storage lokal Android/iOS (JSON/bincode)
│   ├── interaction/
│   │   ├── camera.rs            # Kamera orbit Landscape, exponential damping, follow, flyTo, touch
│   │   └── picking.rs           # Raycasting sentuh (Musuh/Entitas -> Struktur -> Tanah)
│   ├── audio/
│   │   └── mod.rs               # Sintesis audio prosedural murni Rust & manajemen state audio
│   └── ui/
│       └── mod.rs               # HUD Landscape ramah sentuh, safe-area, status TikTok, Pause=Save, Auto Pilot
├── android/                     # Wrapper Gradle + Kotlin GameActivity (Landscape lock + jniLibs)
└── ios/                         # Proyek Xcode + Swift/ObjC Metal & UIKit (Landscape lock + staticlib)
```

### Stack Crate Rust yang Direkomendasikan
- **Engine & Rendering:** `bevy` (fitur minimal terkurasi khusus mobile; backend `wgpu` untuk Vulkan/GLES3/Metal).
- **Matematika:** `glam` (`Vec3`, `IVec3`, `Quat`, `Mat4` via `bevy::math`).
- **Paralelisme CPU:** `rayon` atau `bevy::tasks::AsyncComputeTaskPool` untuk *chunk meshing* multithread.
- **TikTok Live Real-Time:** `piratetok-live-rs` (atau `tiktok-live-rust`) berbasis `tokio` + `tokio-tungstenite` + `rustls` (TLS murni Rust tanpa OpenSSL agar kompilasi silang Android/iOS mulus) + `prost`, dengan adapter cadangan opsional untuk `tiktoklive` / `tiktok_live_connector_rust`.
- **Serialisasi Save State:** `serde` + `serde_json` / `bincode` untuk mekanik **Pause = Save** di direktori data aplikasi mobile.
- **UI Overlay:** `bevy_ui` (native, ringan, mendukung *safe-area* dan teks *billboard* nama penonton).
- **Audio Prosedural:** `rodio` / `cpal` atau generator PCM langsung lewat `bevy_audio` (*custom `Decodable` asset*).

---

## 5. Spesifikasi Teknis Mendalam (Human & AI Reference)

Bagian ini mendefinisikan **spesifikasi eksak** setiap subsistem sehingga pengembang manusia maupun agen AI dapat mengimplementasikan ulang `LUNA-7` dengan presisi tinggi.

### 5.1 Mesin Voxel, Chunk 32x32x32, Palet, & Ambient Occlusion

1. **Penyimpanan Chunk (`32 × 32 × 32`):**
   - Array tetap `[u8; 32_768]` (32 KB) dengan indeks:
     $$\text{idx}(x, y, z) = ((x \land 31) \ll 10) \mid ((y \land 31) \ll 5) \mid (z \land 31)$$
   - Koordinat chunk dihitung memakai pembagian Euclidean `pos.div_euclid(IVec3::splat(32))` agar koordinat negatif (meja di `y = -60..-1`, `x, z ∈ [-184, 183]`) konsisten.

2. **Tiga Kelas Material (`MatClass`):**
   - `Opaque (0)`: Material padat terkena cahaya matahari, *point light*, menerima/membuat bayangan.
   - `Emissive (1)`: Material menyala terang (jendela, lampu navigasi, indikator reaktor, laser/thruster) — mendukung toggle `lightsOn` dan status padam saat modul rusak/`blackout`.
   - `Glass (2)`: Kaca semi-transparan (`alpha = 0.5`, `depth_write = false`), dirender setelah material padat.

3. **Algoritma *Meshing* per Chunk:**
   - **Hidden Face Culling:** Cek 6 tetangga sisi; sisi dilewati jika tetangga terisi, kecuali jika tetangga bertipe `Glass` dan voxel saat ini bukan `Glass`.
   - **Per-Vertex Ambient Occlusion (AO):** Hitung 3 tetangga sisi (`side1`, `side2`, `corner`):
     $$\text{ao} = \begin{cases} 0 & \text{jika } s_1 = 1 \land s_2 = 1 \\ 3 - (s_1 + s_2 + s_3) & \text{selainnya} \end{cases}$$
     Petakan ke faktor kecerahan `AOF = [0.40, 0.62, 0.83, 1.0]`.
   - **Color Dithering:** Kalikan warna dasar dengan `1.0 + (hash3(x, y, z) - 0.5) * 2.0 * dither` dan faktor AO.
   - **Diagonal Quad Flip:** Flip indeks segitiga berdasarkan perbandingan `ao[0] + ao[2] >= ao[1] + ao[3]` untuk menghindari artefak bayangan miring.
   - **Index Buffer Mobile:** Gunakan `u16` jika vertex `<= 65_535`, dan `u32` jika lebih besar.
   - **Pemisahan Mesh per Modul (*Modular Building Swap*):** Medan bulan, jalan, rel, dan meja kayu di-mesh ke chunk statis global, sedangkan setiap struktur utama pangkalan dibangun sebagai `VoxModel` terpisah (varian **Utuh** & varian **Puing/Rusak**). Saat modul hancur atau selesai *rebuild*, hanya mesh modul tersebut yang ditukar instan tanpa memicu *re-mesh* seluruh dunia.

---

### 5.2 Generasi Medan (Terrain) & Ruangan Prosedural

Generasi dunia bersifat **deterministik** menggunakan LCG PRNG (`seed = 90210`, `s = s.wrapping_mul(1664525).wrapping_add(1013904223)`):

1. **Grid Terrain ($320 \times 320$, `L = 160`, `B = 14`):**
   - Dua lapis *FBM Value Noise* (`256×256` lookup grid + interpolasi *cubic Hermite*), dengan pegunungan latar di sisi utara (`z < -138`).
2. **22 Kawah & 110 Batu:**
   - 1 *Mining Crater* tetap di `(-95, -85)` radius `26`, kedalaman `10`, plus 21 kawah acak via *rejection sampling*.
   - 110 *boulders* (*squashed ellipsoid* `sy = 0.8`) disebar di luar jalur jalan/rel/pad.
3. **13 Area Datar (*Pads*) & Jalan Raya:**
   - Area bangunan diratakan dengan `smoothstep(d / 6.0)`; jalan raya diratakan via *moving average* sepanjang kurva jalan (`±14` sampel).
4. **Meja Kayu, Ruangan Antariksa, & Voxel Bumi:**
   - Alas meja `[-184..183, -9..-1, -184..183]` + 4 kaki hingga `y = -60`.
   - Dinding ruangan berbintang (*pixel-art nearest-neighbor*) + 4 poster + **Voxel Bumi (`R = 28`)** di `(-70, 60, -266)`.

---

### 5.3 Katalog Struktur Pangkalan, HP Modul, Cooldown Auto-Rebuild, & Animasi Pekerja

Setiap struktur utama pangkalan memiliki **integritas (HP)**, dapat diserang musuh penonton, dan masuk siklus **Auto-Rebuild** saat HP mencapai `0`:

| Struktur | Peran di Arena | Status Saat Hancur & Cooldown | Aksi Tap Host |
| :--- | :--- | :--- | :--- |
| **Command Tower** | Pusat komando, radar utama, & kontrol lampu pangkalan | **Cooldown `4–5 menit`**: lampu base redup/darurat, Auto-Director tetap aktif | Toggle seluruh lampu & fokus kamera |
| **Habitat Cluster (×4 kubah)** | Tempat keluar-masuk astronot pembela | **Cooldown `3 menit`**: kubah retak/berasap, spawn astronot berhenti sementara | Kirim astronot pembela & siklus *airlock* |
| **Fission Reactor** | Sumber daya & penguat turret/perisai energi | **Cooldown `4 menit`**: pangkalan masuk mode hemat daya/*blackout* parsial | Picu *power surge* pertahanan |
| **Solar Farm** | Penyuplai daya tambahan & pengurang waktu cooldown modul lain | **Cooldown `2–3 menit`**: panel surya padam, bonus kecepatan pemulihan nonaktif | Cek status daya & fokus kamera |
| **Rover Garage** | Bengkel & titik keluar rover patroli/tempur | **Cooldown `3 menit`**: pintu tertutup puing | Kerahkan 3 rover patroli tempur |
| **Launch Pad & Gantry** | Landasan peluncuran roket serangan balik/suplai | **Cooldown `4 menit`**: peluncuran tertunda hingga selesai dibangun | Luncurkan roket |
| **Hopper Pads A & B** | Landasan wahana *hopper* pengangkut logistik | **Cooldown `2 menit`**: pad nonaktif sementara | Panggil *hopper* ke pad terkait |
| **Greenhouses (×3)** | Modul penunjang astronot | **Cooldown `2 menit`**: lampu *grow-light* padam | Toggle *grow-lights* magenta |
| **Propellant Farm** | Tangki bahan bakar roket & *hopper* | **Cooldown `3 menit`**: memicu ledakan visual saat hancur | Fokus kamera tangki |
| **Regolith Plant & Mining Crater** | Pengolahan mineral bahan perbaikan | **Cooldown `3 menit`**: cerobong berhenti mengepul | Semburan uap / fokus area tambang |
| **Container Yards (×2) & Crane** | Area logistik & *tower crane* | **Cooldown `2 menit`**: crane berhenti beroperasi | Fokus logistik |
| **Transit Station & Orbital Rail** | Jalur kereta 7 gerbong nonstop mengelilingi pangkalan | Kereta melambat/berhenti darurat di stasiun jika stasiun rusak (`2 menit`) | Fokus stasiun / *express mode* |

#### Mekanik Cooldown & Animasi Pekerja Membangun Ulang Base
1. **Fase `Active`:** Struktur memakai mesh utuh, lampu emissive menyala normal, semua fungsi aktif.
2. **Fase `Damaged` (`HP < 40%`):** Muncul efek asap hitam naik terus, percikan listrik konslet (*spark*), dan indikator bar HP kuning-merah di atas modul.
3. **Fase `Rebuilding` (`HP == 0` -> Cooldown `2–5 menit` sesuai modul):**
   - Struktur ditukar ke varian mesh rusak/puing (*collapsed/darkened*) dengan timer hitung mundur `MM:SS` dan cincin progres di atasnya.
   - **Animasi Pekerja Membangun Ulang:** `2–4` model voxel pekerja konstruksi (astronot/robot teknisi berhelm kuning-oranye) otomatis muncul mengelilingi titik modul rusak, berjalan mengitari fondasi, mengayunkan alat las, dan memancarkan partikel percikan las biru-oranye (`spark`) ke arah bangunan.
   - **Penting:** Pekerja rebuild bersifat **animasi visual murni** (tidak memiliki HP, tidak ditarget musuh, dan tidak memerlukan pengumpulan sumber daya).
4. **Fase Pemulihan Selesai (`timer == 0`):** Modul terangkat naik secara visual (*rise-up animation*) disertai kilatan cahaya (*flash*) & efek suara, pekerja konstruksi menghilang (*despawn*), dan struktur kembali memakai mesh `Active` dengan HP penuh.

---

### 5.4 Integrasi TikTok Live Real-Time (Komentar Penonton)

Aplikasi terhubung langsung ke **TikTok Live** dari HP Android/iOS tanpa perantara komputer Desktop:

1. **Konektor Real-Time (`src/live/`):**
   - Menggunakan library Rust berbasis WebCast WebSocket + Protobuf (`piratetok-live-rs` / `tiktok-live-rust` dengan `rustls` untuk kompatibilitas TLS murni di Android & iOS).
   - Host cukup mengetik **`@username` TikTok** yang sedang melakukan siaran langsung di panel koneksi game.
   - Disediakan *trait* `LiveCommentSource` yang modular agar dapat beralih mulus ke adapter fallback (`tiktoklive` / `tiktok_live_connector_rust` dengan opsi *signing key* bila suatu saat protokol TikTok berubah).
   - **Reconnect Otomatis:** Jika koneksi seluler/Wi-Fi HP terputus sesaat, thread Tokio melakukan *exponential backoff reconnect* tanpa mengganggu jalannya frame rendering game.
2. **Peta Perintah Komentar Penonton (Teks Komentar Saja):**
   - **Kubu Musuh (Menyerang Pangkalan):**
     - `!ufo` / `!alien` → Memunculkan pesawat UFO penembak laser di langit pangkalan.
     - `!serang` / `!robot` → Memunculkan robot penyerang darat yang menuju modul terdekat.
     - `!pembajak` / `!rovermusuh` → Memunculkan rover musuh berkecepatan tinggi di jalur jalan.
     - `!meteor` → Menjatuhkan meteor terarah ke struktur pangkalan.
   - **Kubu Sekutu / Bantuan (Membela Pangkalan):**
     - `!bantu` / `!astronot` → Memunculkan astronot pembela dari Habitat untuk mencegat musuh darat.
     - `!drone` → Memanggil drone bersenjata sementara yang mengawal struktur yang diserang.
     - `!perbaiki` / `!repair` → Mempercepat timer cooldown *auto-rebuild* struktur yang sedang rusak beberapa detik.
   - **Event Lingkungan:**
     - `!badai` → Memicu badai debu yang mengurangi jarak pandang & kecepatan unit.
     - `!blackout` → Memicu gangguan listrik singkat di reaktor.
   - *(Daftar kata kunci perintah dapat ditambah/diubah oleh Host di pengaturan atau file konfigurasi).*
3. **Efek Spawn Beam, Label Nama Penonton, & Perlindungan Performa:**
   - **Spawn Beam & Notifikasi:** Setiap unit baru penonton muncul disertai kilatan cahaya vertikal singkat (*spawn beam*) + ticker ringan di pojok layar agar penonton melihat langsung perintahnya masuk arena.
   - **Label `@username` Kontras Tinggi:** Billboard nama akun TikTok (maks ~16 karakter, huruf tebal berbingkai gelap) tampil di atas unit dengan warna badge kubu (**Merah = Musuh**, **Biru/Hijau = Sekutu**) agar tetap terbaca jelas setelah kompresi video Live TikTok.
   - **Rate-Limiter & Antrean Adil (*Bounded Ring Queue*):** Per penonton dikenakan *cooldown* perintah (mis. `5–8 detik`) dan batas unit aktif bersamaan di arena (mis. maks `24–32` unit penonton aktif) agar GPU mobile tetap menjaga 60 FPS meski komentar masuk ratusan per detik.

---

### 5.5 Entitas Arena, Kurva, Pathfinding, & Pertempuran Infinity

1. **Kurva `Catmull-Rom` + *Arc-Length LUT*:**
   - Jalan raya (13 titik kontrol) dan rel orbital (11 titik kontrol) disampel ulang berdasarkan panjang busur seragam untuk kereta orbital 7 gerbong, rover patroli, dan rover pembajak penonton.
2. **Model & Animasi Unit Penonton + Pertahanan:**
   - **UFO Penonton (`!ufo`):** Piring terbang voxel melayang (*hover bobbing* + rotasi pelan) dengan cincin lampu neon ungu/hijau serta **sinar laser/*tractor beam*** dari udara ke target.
   - **Robot Penyerang (`!serang`):** Model voxel 4-frame merah-hitam dengan visor menyala merah, animasi langkah, dan lengan senjata berayun saat menembak.
   - **Rover Pembajak (`!pembajak`):** Rover gelap-merah dengan sirine berkedip merah-biru dan jejak asap gelap sepanjang jalan lingkar.
   - **Unit Pangkalan & Sekutu:** Astronot 4-frame (berdiri, langkah kiri/kanan, melambai), Rover patroli 4-roda berputar, Drone pengawal, Kereta orbital 7 gerbong nonstop, Roket & Hopper, Tower Crane, 2 Radar, dan Robot Penambang.
3. **Navigasi Darat (`BFS Pathfinding` + `Liang-Barsky`):**
   - Graf navigasi 26 simpul (`NODES`) dengan uji tabrakan segmen terhadap kotak rintangan bangunan (`OBST`), digunakan oleh astronot pembela, robot penyerang penonton, dan pekerja animasi rebuild agar bergerak rapi menghindari bangunan.
4. **Pertempuran Tanpa Kemenangan (*Infinity Loop*):**
   - Musuh penonton bergerak ke modul pangkalan aktif terdekat dan menembakkan proyektil/serangan hingga modul rusak (masuk cooldown 2–5 menit) atau musuh dihancurkan oleh turret base / astronot / drone / tembakan langsung dari Host.
   - Jika seluruh modul utama sedang dalam cooldown sekaligus, pangkalan masuk kondisi **"Mode Darurat"** selama beberapa detik hingga modul tercepat selesai di-rebuild oleh animasi pekerja — **tidak ada layar kekalahan maupun kemenangan** selama 24 jam penuh.

---

### 5.6 Kontrol Host, Auto Pilot, & Tombol Pause = Save

1. **Mode Auto Pilot (Otomatis Penuh Saat Host Santai):**
   - **Auto-Director Kamera (Jarak Menengah Landscape):** Berpindah halus (*flyTo* / *orbit tracking* pelan di jarak menengah `dist ~70–130`, lebih dekat dibanding view overview `214`) mengikuti zona dengan intensitas aksi tertinggi (struktur yang sedang diserang, meteor jatuh, kedatangan UFO penonton, atau proses pekerja membangun ulang modul) agar aksi terlihat besar & jelas di layar HP.
   - **Auto-Defense AI:** Menara komando, drone, rover patroli, dan roket secara otomatis menargetkan ancaman terdekat dan memprioritaskan modul yang hampir hancur.
2. **Peran Host ("Tukang Kontrol"):**
   - Sentuhan langsung di layar otomatis memberi kendali ke Host (atau Host dapat men-toggle saklar `AUTO PILOT ON/OFF` di HUD).
   - Host bisa men-tap unit musuh untuk langsung menembakkan serangan pertahanan pangkalan, men-tap struktur untuk memicu aksi cepat (luncurkan roket, kirim rover, toggle lampu), mengatur batas *rate-limit* chat, atau membersihkan antrean jika diperlukan.
3. **Tombol `PAUSE = SAVE` Persisten:**
   - Menekan **Pause**:
     1. Membekukan `dt` arena, AI musuh/sekutu, timer cooldown *auto-rebuild*, cuaca, dan siklus siang/malam.
     2. Langsung melakukan **serialisasi penuh (`SaveState`)** ke penyimpanan lokal internal HP (`AppData` Android / `Library/Application Support` iOS), mencakup: HP setiap struktur, sisa timer cooldown rebuild, daftar unit aktif & pemilik komentar TikTok, posisi kamera/mode Auto Pilot, cuaca, siklus waktu hari, dan `@username` TikTok terakhir.
   - Saat aplikasi dibuka kembali setelah ditutup atau pindah aplikasi, tombol **Resume** memuat `SaveState` terakhir secara instan sehingga sesi 24 jam bisa dilanjutkan kapan pun Host siap.

---

### 5.7 Partikel GPU Ring-Buffer, Efek Tempur, Cuaca, & Audio Prosedural

1. **Partikel GPU Ring-Buffer & Efek Visual Tempur:**
   - 1 alokasi pool statis (`1.800` kubus pada profil Mobile Default; `1.000` pada Hemat Baterai) → **O(1)** tanpa alokasi heap di loop update.
   - **Efek Bawaan & Tempur:** api roket, laser/proyektil *emissive* memanjang (*stretched*), kilatan moncong (*muzzle flash*), ledakan puing voxel bergravitasi + *PointLight flash*, percikan api pengelasan pekerja *rebuild*, gelombang cincin *power surge* energi biru, badai debu, dan *dust ripple* 40 partikel saat disentuh.
   - **Hit-Flash & Camera Shake:** Kedip putih/merah sesaat pada unit/modul yang tertembak serta getaran kamera mikro (*camera shake*) saat modul hancur atau meteor besar menghantam tanah.
2. **Siklus Siang/Malam (`240` detik) & Cuaca Dinamis:**
   - `DirectionalLight` matahari bergerak mengelilingi diorama dengan transisi malam di mana lampu *emissive* & *point light* pangkalan menyala hangat, ditambah kejadian berkala hujan meteor dan badai debu.
3. **Audio Prosedural 100% Murni Rust:**
   - Disintesis langsung dari gelombang dasar & *filtered noise* di Rust tanpa file `.wav`/`.mp3` eksternal: `hum` (dengung base), `click` (UI/impak), `chime` (sentuhan tanah), `launch` (deru roket), `whoosh` (meteor), `hopper` (thruster), `horn` (klakson rover/kereta), plus efek tempur (`laser`, `explosion`, `weld_spark`, `alarm`).

---

## 6. Desain Khusus Mobile Landscape (Android & iOS)

### 6.1 Orientasi Layar Miring (Landscape), Touch Gestures, & HUD

Game ini **wajib berjalan dalam orientasi Landscape (layar miring horizontal)** baik di Android maupun iOS agar bentang arena bulan terlihat lebar dan tidak sempit:
- **Android:** `android:screenOrientation="sensorLandscape"` di `AndroidManifest.xml`.
- **iOS:** `UIInterfaceOrientationMaskLandscape` di `Info.plist` / `AppDelegate`.

| Kontrol Sentuh (Landscape) | Perilaku di Game |
| :--- | :--- |
| **1-Jari Geser (*Drag*)** | Orbit kamera mengelilingi arena (`theta`, `phi` `0.06..1.56 rad`) |
| **2-Jari Cubit (*Pinch*)** | Zoom in/out (`dist` `5.0..900.0`) |
| **2-Jari Geser (*Two-Finger Pan*)** | Geser titik fokus kamera di bidang pandang |
| **Ketuk (*Tap*, gerak < 10 px)** | Raycast: Musuh/Unit Penonton (tembak/follow) → Struktur (aksi/status) → Tanah (*dust ripple*) |
| **Ketuk Ganda (*Double-Tap*)** | Reset kamera ke sudut pandang utama Landscape |

**Aturan HUD Landscape TikTok Live:**
- Patuhi *safe-area padding* (menghindari *notch / Dynamic Island* dan *gesture bar* di sisi kanan/kiri/bawah layar miring).
- **Minimalis & Bersih di Tepi Layar:**
  - **Pojok Kiri Atas:** Status koneksi `@username` TikTok Live (indikator hijau *Connected* / jumlah komentar masuk) + ticker mini komentar perintah terbaru.
  - **Pojok Kanan Atas:** Tombol besar **`PAUSE / SAVE`**, toggle **`AUTO PILOT`**, tombol suara, dan info ringkas kesehatan modul yang sedang *rebuild*.
  - **Tengah Layar Bebas Halangan:** Arena pangkalan bulan tampil seluas mungkin (`≥ 85%` area layar) untuk tayangan Live TikTok.
- Ukuran target sentuh tombol minimal **`48×48 dp`** (Android) / **`44×44 pt`** (iOS).

### 6.2 Anggaran Performa & Optimasi Baterai

Karena sesi live bisa berjalan berjam-jam di HP, manajemen panas (*thermal throttling*) menjadi prioritas utama:

| Parameter | Profil Mobile Default (Android & iOS) | Profil Live Marathon (Hemat Baterai / Anti-Panas) |
| :--- | :--- | :--- |
| **Shadow Map Size** | `2048 × 2048` | `1024 × 1024` |
| **Render Scale / DPR** | Clamp maksimal `1.5` | `1.0` |
| **Batas Partikel Pool** | `1.800` kubus | `1.000` kubus |
| **Maks Unit Penonton Aktif** | `32` entitas | `20` entitas |
| **Target FPS** | 60 FPS | 30 FPS (mode live marathon) |

- **Fallback OpenGL ES 3.2 di Android:** Konfigurasikan `wgpu` mencoba **Vulkan** terlebih dahulu lalu fallback otomatis ke **GLES** jika driver perangkat kurang stabil.
- **Zero Per-Frame Allocation:** Gunakan *pre-allocated buffers* untuk *meshing*, antrean komentar TikTok, dan update partikel.

### 6.3 Manajemen Siklus Hidup Aplikasi Mobile (*Lifecycle*)

- Saat aplikasi masuk **Background / Lost Focus / Panggilan Masuk**:
  1. Otomatis picu **Pause + SaveState** agar progres tidak hilang jika OS menutup proses aplikasi di background.
  2. Hentikan sementara *audio stream* dan bekukan `dt`.
  3. Jaga koneksi TikTok Live tetap aman atau tutup rapi untuk *reconnect* saat kembali aktif.
- Saat **Resume / Regain Focus**:
  1. Re-konfigurasi *surface* `wgpu` sesuai resolusi Landscape aktif.
  2. Reset `last_frame` agar tidak ada lompatan waktu besar, lalu tampilkan tombol **Lanjutkan (Resume)** di layar Pause yang sudah tersimpan.

---

## 7. Alur Toolchain & Build Target (Android & iOS)

> Pipeline build khusus **Android & iOS** yang akan diimplementasikan bertahap pada Tahap 2 hingga Tahap 6:

### Prasyarat Toolchain
- **Rust & Cargo** via `rustup`.
- **Target Kompilasi Mobile:**
  - Android: `aarch64-linux-android` (perangkat modern 64-bit), `armv7-linux-androideabi`, `x86_64-linux-android`.
  - iOS (memerlukan macOS + Xcode): `aarch64-apple-ios` (iPhone/iPad), `aarch64-apple-ios-sim`.

### Strategi Android (`GameActivity` + `cargo-ndk`)
1. Rust dikompilasi menjadi shared library `libluna7.so` ke `android/app/src/main/jniLibs/<abi>/`.
2. Proyek Gradle di `android/` memuat Jetpack `GameActivity` (dengan izin `INTERNET` untuk TikTok Live dan kunci layar `sensorLandscape`) lalu memanggil `#[bevy_main]`.

### Strategi iOS (Xcode + `staticlib`)
1. Rust dikompilasi menjadi static archive `libluna7.a`.
2. Proyek Xcode di `ios/` menautkan `libluna7.a` beserta framework Apple (`Metal`, `QuartzCore`, `UIKit`, `CoreAudio`, `AudioToolbox`, `Network`, `Foundation`) dengan orientasi terkunci Landscape.

---

## 8. Kontrak Engineering untuk Kolaborator & AI Agent

1. **Invarian Wajib:**
   - **Pure Rust Mobile Core:** Seluruh logika arena, *mesher*, *noise*, kurva, *pathfinding*, konektor TikTok Live, serialisasi *save*, dan sintesis audio ditulis dalam Rust murni.
   - **100% Android & iOS Only:** Jangan menambahkan target binary Desktop atau Web/WASM ke aplikasi.
   - **Orientasi Wajib Landscape:** Semua desain kamera, UI, dan konfigurasi manifest Android/iOS harus menjaga mode layar miring (*Landscape*).
   - **Murni Game Live Interaktif:** Seluruh dokumen, penamaan modul, dan teks UI/HUD menyebut proyek ini secara konsisten sebagai **game live interaktif** (*real-time live game*) yang kompetitif dan penuh aksi, bukan sandbox pasif.
   - **Infinity + Pause=Save:** Tidak ada kondisi menang/kalah final; modul rusak wajib pulih via cooldown beberapa menit dengan **animasi visual pekerja**; tombol Pause wajib memicu penyimpanan persisten.
   - **No-Panic Runtime:** Hindari `.unwrap()` / `.expect()` di loop utama maupun saat mem-parsing paket Protobuf TikTok Live.
   - **Deterministik pada Generasi Dunia:** Pangkalan bulan memakai PRNG bertipe eksplisit dengan seed tetap (`90210`).

2. **Aturan Pekerjaan Bertahap:**
   - Kerjakan **satu tahap pada satu waktu** sesuai tabel pada [Bagian 3](#3-status--roadmap-bertahap).
   - Setiap selesai satu tahap, perbarui status di `README.md` ini dan verifikasi `cargo check` / `cargo test --lib`.

3. **Prioritas Tahap Selanjutnya (Tahap 2):**
   - Inisialisasi `Cargo.toml` (`cdylib` + `staticlib` + `rlib`), `src/lib.rs`.
   - Implementasi `math.rs`, `voxel/palette.rs`, `voxel/mod.rs`, `voxel/mesher.rs`, dan `interaction/camera.rs` (preset rasio & kamera *Landscape*).
   - Verifikasi logika dengan unit test (`cargo test --lib`) untuk chunk indexing, 4-level AO, dan proyeksi kamera.
