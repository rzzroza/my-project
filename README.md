# LUNA-7 — Voxel Moon Base Diorama (Pure Rust · Android · iOS)

> **Diorama Pangkalan Bulan 3D Interaktif Bergaya Voxel — Dibangun 100% Prosedural dengan Rust Murni**
>
> Target Platform: **Android (Vulkan / GLES3)** · **iOS (Metal)** · **Desktop (Native)** · **Web (WASM)**  
> Status Proyek: **Tahap 1 — Spesifikasi Arsitektur & Dokumentasi (`README.md`)**

---

## Daftar Isi

1. [Ringkasan Proyek](#1-ringkasan-proyek)
2. [Mengapa Murni Rust?](#2-mengapa-murni-rust)
3. [Status & Roadmap Bertahap](#3-status--roadmap-bertahap)
4. [Arsitektur Sistem & Struktur Proyek Target](#4-arsitektur-sistem--struktur-proyek-target)
5. [Spesifikasi Teknis Mendalam (Human & AI Reference)](#5-spesifikasi-teknis-mendalam-human--ai-reference)
   - [5.1 Mesin Voxel, Chunk 32x32x32, Palet, & Ambient Occlusion](#51-mesin-voxel-chunk-32x32x32-palet--ambient-occlusion)
   - [5.2 Generasi Medan (Terrain) & Ruangan Prosedural](#52-generasi-medan-terrain--ruangan-prosedural)
   - [5.3 Katalog Struktur Pangkalan & Interaksi](#53-katalog-struktur-pangkalan--interaksi)
   - [5.4 Sistem Entitas Dinamis, Kurva, Pathfinding, & State Machine](#54-sistem-entitas-dinamis-kurva-pathfinding--state-machine)
   - [5.5 Sistem Partikel GPU Ring-Buffer](#55-sistem-partikel-gpu-ring-buffer)
   - [5.6 Siklus Siang/Malam, Pencahayaan, & Cuaca Dinamis](#56-siklus-siangmalam-pencahayaan--cuaca-dinamis)
   - [5.7 Audio Prosedural Murni Rust](#57-audio-prosedural-murni-rust)
6. [Desain Khusus Mobile (Android & iOS)](#6-desain-khusus-mobile-android--ios)
   - [6.1 Pemetaan Kontrol Sentuh (Touch Gestures) & Mobile HUD](#61-pemetaan-kontrol-sentuh-touch-gestures--mobile-hud)
   - [6.2 Anggaran Performa & Optimasi Baterai](#62-anggaran-performa--optimasi-baterai)
   - [6.3 Manajemen Siklus Hidup Aplikasi Mobile (Lifecycle)](#63-manajemen-siklus-hidup-aplikasi-mobile-lifecycle)
7. [Alur Toolchain & Build Target (Tahap Implementasi)](#7-alur-toolchain--build-target-tahap-implementasi)
8. [Kontrak Engineering untuk Kolaborator & AI Agent](#8-kontrak-engineering-untuk-kolaborator--ai-agent)

---

## 1. Ringkasan Proyek

**LUNA-7** adalah simulasi sekaligus game diorama 3D interaktif bertema **pangkalan bulan bergaya voxel (*voxel-art tabletop diorama*)** yang berdiri di atas meja kayu di dalam ruangan luar angkasa dengan planet Bumi yang terbit dan tenggelam di latar belakang.

Ciri khas utama proyek ini adalah **Zero External 3D/Texture Assets**:
- **Seluruh dunia, kawah, bangunan, kendaraan, astronot, meja kayu, hingga planet Bumi** dibentuk secara **prosedural dari kode Rust** menggunakan grid voxel dan *vertex colors*.
- **Seluruh animasi hidup secara real-time**: kereta rel melayang mengelilingi pangkalan, rover berpatroli di jalan berliku, astronot berjalan antar kubah (*airlock*) menghindari halangan, roket meluncur dan mendarat kembali secara vertikal, wahana *hopper* melompat antar landasan, *crane* kontainer memindahkan kargo, *drone* mengorbit menara, antena radar memindai langit, robot penambang menggali kawah, serta hujan meteor dan badai debu.
- **Interaktif penuh**: pengguna dapat menyentuh/mengklik elemen apa pun untuk memicu aksi (meluncurkan roket, menyalakan/mematikan lampu pangkalan, mengirim patroli rover, membuat astronot melambai, memicu *dust ripple* di tanah, hingga mengunci kamera mengikuti wahana bergerak).

Proyek ini dirancang untuk dibangun **secara bertahap** dengan fondasi **Rust murni, modern, efisien, dan ramah mobile (Android & iOS)**.

---

## 2. Mengapa Murni Rust?

Memilih **Rust** (dengan arsitektur Data-Oriented ECS `Bevy` + abstraksi GPU modern `wgpu`) memberikan keunggulan krusial untuk game 3D prosedural di perangkat mobile:

1. **Tanpa *Garbage Collector* (*Zero GC Pause*):** Animasi kamera, partikel, dan fisika berjalan mulus di 60/120 FPS tanpa *frame drop* mendadak akibat pembersihan memori.
2. **Komputasi Voxel Paralel Berkecepatan Tinggi:** Generasi ratusan ribu voxel dan perhitungan *Ambient Occlusion* dilakukan paralel di banyak core CPU (`rayon` / `AsyncComputeTaskPool`) dalam hitungan milidetik saat *startup*.
3. **Ukuran Paket Aplikasi (*APK / IPA*) Sangat Ramping:** Karena seluruh geometri, tekstur bintang/lantai, dan bahkan efek suara dapat dihasilkan secara prosedural di Rust, tidak ada ratusan megabita file `.glb`, `.fbx`, atau tekstur 4K yang membengkak.
4. **Satu Basis Kode untuk Semua Platform:** Logika simulasi ditulis sekali dalam Rust murni (`luna7_core`), lalu dikompilasi ke:
   - **Android** melalui `wgpu` (**Vulkan** utama + fallback **OpenGL ES 3.2**) di dalam `GameActivity`.
   - **iOS** melalui `wgpu` (**Metal**) yang di-*link* ke wrapper Xcode (`UIKit`).
   - **Desktop & Web (WASM)** untuk iterasi pengembangan dan pengujian cepat sebelum *deploy* ke perangkat fisik.

---

## 3. Status & Roadmap Bertahap

Proyek ini dikembangkan secara **inkremental dan terverifikasi** dalam 6 tahap:

| Tahap | Fokus | Status | Hasil Akhir (*Deliverable*) |
| :--- | :--- | :---: | :--- |
| **Tahap 1** | **Blueprint & Spesifikasi** | 🟢 **Selesai / Aktif** | `README.md` komprehensif untuk manusia & AI sebagai *single source of truth*. |
| **Tahap 2** | **Fondasi Rust & Mesin Voxel** | ⬜ Menunggu | Workspace Cargo (`cdylib` + `rlib` + `bin`), PRNG deterministik, Noise FBM, `VoxelWorld` ($32^3$ chunk), *Culled Mesher* + 4-level AO, 3 kelas material, kamera orbit. |
| **Tahap 3** | **Terrain, Ruangan, & Struktur Base** | ⬜ Menunggu | Heightmap $320\times 320$, 22 kawah, 13 *pads*, meja kayu, ruangan antariksa + voxel Bumi, seluruh bangunan pangkalan + rel melayang + *hitbox*. |
| **Tahap 4** | **Kurva, Entitas, Animasi, & Partikel** | ⬜ Menunggu | `Catmull-Rom` + *arc-length LUT*, graf BFS astronot, 9 tipe entitas bergerak + *state machine*, GPU *instanced particle ring-buffer* (debu, api, meteor, badai, *ripple*). |
| **Tahap 5** | **Interaksi Mobile, HUD, & Audio** | ⬜ Menunggu | *Touch gestures* (1-jari orbit, 2-jari pinch/pan, tap raycast), HUD adaptif *safe-area*, *billboard labels*, siklus siang/malam, sintesis audio prosedural Rust. |
| **Tahap 6** | **Packaging Android, iOS, & Profiling** | ⬜ Menunggu | Wrapper `android/` (`GameActivity` + Gradle + `cargo-ndk`), wrapper `ios/` (Xcode + `staticlib`), optimasi thermal/VRAM, uji perangkat nyata. |

> **Catatan Status Repositori:** Saat ini repositori baru berisi **Tahap 1 (`README.md`)**. Kode sumber Rust (`Cargo.toml`, `src/`, `android/`, `ios/`) akan dibuat secara berurutan mulai Tahap 2.

---

## 4. Arsitektur Sistem & Struktur Proyek Target

Untuk mendukung **Android (`cdylib`)**, **iOS (`staticlib`)**, dan **Desktop (`bin`)** secara bersih tanpa duplikasi kode, struktur repositori target dirancang sebagai berikut:

```text
luna7/
├── README.md                    # Dokumentasi induk & kontrak arsitektur (Tahap 1)
├── Cargo.toml                   # Konfigurasi crate (lib cdylib/staticlib/rlib + bin)
├── src/
│   ├── main.rs                  # Entry point tipis untuk Desktop (`cargo run`)
│   ├── lib.rs                   # Entry point utama (`#[bevy_main]` untuk mobile & app setup)
│   ├── math.rs                  # LCG PRNG deterministik, hash3, Value Noise, FBM, smoothstep
│   ├── voxel/
│   │   ├── mod.rs               # VoxelWorld (HashMap<IVec3, Chunk 32³>), operasi primitif (box/cyl/sphere)
│   │   ├── palette.rs           # Tabel palet warna, dither factor, & MatClass (Opaque/Emissive/Glass)
│   │   └── mesher.rs            # Hidden face culling, 4-level vertex AO, diagonal flip, Bevy Mesh builder
│   ├── world/
│   │   ├── terrain.rs           # Grid 320×320, kawah, pads, jalan, rel clearance, boulders
│   │   ├── structures.rs        # Kubah habitat, greenhouse, tower, garasi, launch pad, reaktor, meja kayu
│   │   └── room.rs              # Dinding/lantai ruangan, tekstur prosedural bintang, voxel Bumi
│   ├── sim/
│   │   ├── curves.rs            # Catmull-Rom tertutup + Arc-Length Lookup Table (LUT)
│   │   ├── pathfinding.rs       # Graf navigasi 26 node, Liang-Barsky segment-AABB test, BFS
│   │   ├── models.rs            # Pembentuk model voxel dinamis (astronot 4-frame, rover, roket, dll.)
│   │   ├── entities.rs          # Components & Systems (Astro, Rover, Train, Rocket, Hopper, Crane, Drone, Miner)
│   │   ├── particles.rs         # Ring-buffer particle pool (debu, api stretched, meteor, badai, ripple)
│   │   └── weather.rs           # Siklus siang/malam 240s, pencahayaan adaptif, hujan meteor, badai debu
│   ├── interaction/
│   │   ├── camera.rs            # Kamera orbit sferis, exponential damping, follow, flyTo, touch/mouse input
│   │   └── picking.rs           # Raycasting berjenjang (Entitas Dinamis -> Hitbox Struktur -> Tanah)
│   ├── audio/
│   │   └── mod.rs               # Sintesis audio prosedural murni Rust & manajemen state background
│   └── ui/
│       └── mod.rs               # HUD kontrol mobile-friendly, safe-area layout, toast, 3D labels, modal help
├── android/                     # Wrapper Gradle + Kotlin GameActivity + jniLibs (Tahap 6)
└── ios/                         # Proyek Xcode + Swift/ObjC bridging untuk Metal & UIKit (Tahap 6)
```

### Stack Crate Rust yang Direkomendasikan
- **Engine & Rendering:** `bevy` (v0.20+ dengan fitur minimal terkurasi agar kompilasi cepat dan ukuran binary mobile kecil; backend `wgpu` untuk Vulkan/GLES3/Metal).
- **Matematika:** `glam` (`Vec3`, `IVec3`, `Quat`, `Mat4` — terintegrasi langsung di `bevy::math`).
- **Paralelisme CPU:** `rayon` atau `bevy::tasks::AsyncComputeTaskPool` untuk *chunk meshing* multithread.
- **UI Overlay:** `bevy_ui` (native, ringan, nol dependensi eksternal) atau `bevy_egui` (opsional untuk prototipe cepat).
- **Audio Prosedural:** `rodio` / `cpal` / `kira` atau generator PCM langsung lewat `bevy_audio` (*custom `Decodable` asset*).

---

## 5. Spesifikasi Teknis Mendalam (Human & AI Reference)

Bagian ini mendefinisikan **spesifikasi eksak** setiap subsistem sehingga pengembang manusia maupun agen AI dapat mengimplementasikan ulang perilaku `LUNA-7` dengan presisi tinggi tanpa menebak-nebak.

### 5.1 Mesin Voxel, Chunk 32x32x32, Palet, & Ambient Occlusion

1. **Penyimpanan Chunk (`32 × 32 × 32`):**
   - Setiap chunk menyimpan array tetap `[u8; 32_768]` (32 KB) dengan indeks:
     $$\text{idx}(x, y, z) = ((x \land 31) \ll 10) \mid ((y \land 31) \ll 5) \mid (z \land 31)$$
   - Koordinat chunk dihitung dengan pembagian Euclidean `pos.div_euclid(IVec3::splat(32))` agar koordinat negatif (seperti meja di `y = -60..-1` dan `x, z ∈ [-184, 183]`) bekerja konsisten tanpa bug pembulatan ke nol.

2. **Tiga Kelas Material (`MatClass`):**
   Setiap entri palet memiliki `(rgb: [u8; 3], dither: f32, class: MatClass)`:
   - `Opaque (0)`: Material standar terkena cahaya matahari, *point light*, dan menerima/membuat bayangan (*cast & receive shadow*).
   - `Emissive (1)`: Material *unlit* menyala terang (jendela, lampu navigasi, indikator reaktor, lampu strip) — dapat di-toggle global (`lightsOn`).
   - `Glass (2)`: Kaca semi-transparan (`alpha = 0.5`, `depth_write = false`, tanpa bayangan), dirender setelah material padat (`renderOrder = 2`).

3. **Algoritma *Meshing* per Chunk:**
   Setiap chunk menghasilkan maksimal 3 sub-mesh (satu per `MatClass`):
   - **Hidden Face Culling:** Untuk tiap sisi `f ∈ 0..6`, cek voxel tetangga `nb = world.get(pos + normal)`. Sisi dilewati jika `nb != 0`, **kecuali** jika `nb` bertipe `Glass` dan voxel saat ini bukan `Glass`.
   - **Per-Vertex Ambient Occlusion (AO):** Khusus untuk voxel `Opaque`, hitung 3 tetangga di bidang sisi tersebut (`side1`, `side2`, `corner`):
     $$\text{ao} = \begin{cases} 0 & \text{jika } s_1 = 1 \land s_2 = 1 \\ 3 - (s_1 + s_2 + s_3) & \text{selainnya} \end{cases}$$
     Petakan ke faktor kecerahan `AOF = [0.40, 0.62, 0.83, 1.0]`.
   - **Color Dithering:** Kalikan warna dasar dengan `1.0 + (hash3(x, y, z) - 0.5) * 2.0 * dither` dan faktor AO sehingga setiap kubus memiliki variasi mikro yang alami.
   - **Diagonal Quad Flip:** Saat membuat 2 segitiga dari 4 titik sudut `(0, 1, 2, 3)`:
     - Jika `ao[0] + ao[2] >= ao[1] + ao[3]` → indeks `(b, b+1, b+2, b, b+2, b+3)`.
     - Selainnya → indeks `(b+1, b+2, b+3, b+1, b+3, b)` untuk menghindari artefak bayangan miring.

4. **Skalabilitas Mobile:**
   - Gunakan `u16` index buffer jika jumlah vertex per sub-mesh `<= 65_535`, dan `u32` jika lebih besar (menghemat 50% bandwidth memori indeks di GPU mobile).

---

### 5.2 Generasi Medan (Terrain) & Ruangan Prosedural

Seluruh generasi dunia bersifat **deterministik** menggunakan LCG PRNG (`seed = 90210`, `s = s.wrapping_mul(1664525).wrapping_add(1013904223)`):

1. **Grid Terrain ($320 \times 320$, `L = 160`, `B = 14`):**
   - Elevasi dasar dibentuk dari dua lapis *FBM Value Noise* (`256×256` lookup grid dengan interpolasi *cubic Hermite*).
   - Di batas utara (`z < -138`), elevasi dinaikkan secara kuadratik untuk membentuk pegunungan/tebing latar belakang.
2. **22 Kawah:**
   - 1 *Mining Crater* tetap di `(-95, -85)` radius `26`, kedalaman `10`, dasar `B - 9`.
   - 21 kawah acak (`r ∈ [4, 13]`) ditempatkan via *rejection sampling* agar menjaga jarak aman dari *pads*, jalan, rel, dan kawah lain.
   - Profil ketinggian: cekungan `d^2` dengan eksponen `1.3` di dalam (`d < 1.0`) dan bibir kawah meninggi di `0.72 < d < 1.38`.
3. **13 Area Datar (*Pads*) & Jalan Raya:**
   - Area bangunan diratakan ke ketinggian pad menggunakan `smoothstep(d / 6.0)`.
   - Jalan raya meratakan elevasi menggunakan *moving average* sepanjang kurva jalan (`±14` sampel) lalu mewarnai permukaan (`ROAD` & jejak ban `TRK`).
   - 4 lintasan jejak rover acak dilukis di atas regolit terbuka; 110 batu (*boulders*) berbentuk *squashed ellipsoid* (`sy = 0.8`) disebar di luar zona pad/jalan/rel.
4. **Meja Kayu, Ruangan Antariksa, & Voxel Bumi:**
   - Alas meja diorama `[-184..183, -9..-1, -184..183]` warna kayu (`WOOD`, `WOOD_D`) dengan 4 kaki meja (`WOOD_L`) turun hingga lantai ruangan di `y = -60`.
   - Dinding & langit-langit ruangan menampilkan tekstur *pixel-art* bintang (*nearest-neighbor filter*) beserta 4 poster berbingkai.
   - **Voxel Bumi (`R = 28`):** Kulit bola voxel berlubang di `(-70, 60, -266)` dengan pewarnaan FBM untuk lautan, daratan, gurun ekuator, es kutub, dan lapisan awan, serta *baked lighting* arah tetap.

---

### 5.3 Katalog Struktur Pangkalan & Interaksi

| Struktur | Koordinat / Deskripsi | Aksi Saat Di-Tap / Diklik |
| :--- | :--- | :--- |
| **Habitat Cluster** | 4 kubah kaca berusuk + terowongan penghubung + *airlock* | Menyalakan siklus *airlock* & memunculkan astronot baru (+ batas maks 16) |
| **Greenhouses (×3)** | 3 rumah kaca silinder berisi bedengan tanah & tanaman | Toggle lampu tumbuh (*grow-lights* warna magenta) & terbang kamera |
| **Command Tower** | Menara kendali pusat tinggi (`y = B..B+52`) | Toggle **seluruh lampu emissive & point light** pangkalan |
| **Rover Garage** | Garasi 3 pintu dengan garis peringatan kuning-gelap | Mengirim **3 rover patroli** keluar garasi menuju jalan lingkar |
| **Launch Pad & Gantry** | Landasan peluncuran lingkaran (`r = 26`) + menara merah | Memicu **urutan peluncuran roket** jika roket di landasan |
| **Hopper Pads A & B** | 2 landasan huruf "H" di timur & barat pangkalan | Memanggil **Hopper** terbang melintasi pangkalan menuju pad tersebut |
| **Propellant Farm** | 6 tangki putih-oranye/biru + jaringan pipa ke launch pad | Terbang kamera ke tangki propelan |
| **Solar Farm** | 4×6 panel surya miring + jalur pipa kabel | Menampilkan status daya & terbang kamera |
| **Fission Reactor** | Bangunan reaktor dengan inti cahaya biru berdenyut | Memicu **lonjakan daya (*power surge*)** intensitas cahaya reaktor |
| **Regolith Plant** | Pabrik pengolahan + konveyor dari kawah + gantry di atas rel | Menyemburkan uap/partikel dari cerobong pabrik |
| **Mining Crater** | Kawah tambang barat laut tempat robot penggali beroperasi | Fokus kamera ke area tambang |
| **Container Yards (×2)** | 2 pelataran peti kemas warna-warni + 1 Tower Crane | Fokus kamera ke area logistik |
| **Transit Station** | Stasiun selatan dengan lampu indikator kuning | Fokus kamera ke stasiun |
| **Orbital Rail Loop** | Jalur rel melayang tertutup (`y = 29..30`) + pilar penyangga | — (dilalui kereta 7 gerbong nonstop) |

---

### 5.4 Sistem Entitas Dinamis, Kurva, Pathfinding, & State Machine

1. **Kurva `Catmull-Rom` + *Arc-Length LUT* (Jalan & Rel Kereta):**
   - Titik kontrol jalan (`13` titik) dan rel (`11` titik) diubah menjadi kurva tertutup.
   - Evaluasi kurva disampel ulang berdasarkan **panjang busur seragam** agar kecepatan kendaraan konstan di tikungan tajam maupun trek lurus.
   - **Kereta Orbital (`ENT.train`):** 1 lokomotif + 6 gerbong bergerak dengan kecepatan `15` (atau `24` *express mode* saat diklik), diposisikan pada `u - i * (12.0 / track_len)`.

2. **Astronot (*4-Frame Voxel Swapping* + *BFS Pathfinding*):**
   - Tiap warna aksen (Oranye, Biru, Merah, Hijau, Teal) membangun **4 model voxel sekali saja**: `Frame 0` (berdiri), `Frame 1` (langkah kiri), `Frame 2` (langkah kanan), `Frame 3` (melambai). Animasi berjalan cukup mengganti visibilitas/handle mesh tanpa regenerasi voxel.
   - Graf navigasi memiliki `26` simpul (`NODES`), `10` di antaranya pintu bangunan (`DOORS`). Garis penghubung antar simpul divalidasi dengan *Liang-Barsky segment-AABB test* terhadap kotak halangan (`OBST`), lalu rute terpendek dicari dengan **BFS**.
   - State: `Idle` → `Inside` (bersembunyi di dalam kubah) atau `Walk` → `Wave` (menghadap kamera saat diklik).

3. **Rover (`Road` & `Patrol Waypoints`):**
   - Badan rover + **4 child mesh roda** yang berotasi sebesar `speed * dt / 1.5`.
   - Rover patroli keluar garasi melalui titik *waypoint* (`GARAGE_OUT -> ROAD_ENTRY`), memutari pangkalan 2 putaran, lalu kembali masuk garasi dan *despawn*. Klik rover memicu klakson + *speed boost* + kamera *follow*.

4. **Roket & Hopper (*Rust `enum` State Machine*):**
   - **Roket:** `OnPad` → `Ignite (2.2s)` → `Ascend (a = 22 u/s² hingga y > 420)` → `Gone (9s)` → `Descend (14s dari y = 380 ke landasan dengan kurva ease-out 1 - (1 - t)^2.2)`.
   - **Hopper:** `OnPad(at)` ↔ `InFlight(7s)` bergerak dari pad A ke B dengan lintasan parabola `sin(t * PI) * 46` dan efek kemiringan (*roll*).

5. **Hierarki Mekanik & Gerak Periodik:**
   - **Crane:** `Jib (rot Y)` → `Trolley (pos Z)` → `Cable (scale Y)` → `Container (pos Y, counter-rot Y)`.
   - **Drone:** Mengorbit menara (`r = 28`, `y = B + 46 + sin(t*2.3)*4`, miring `0.25 rad`).
   - **Radar Dishes (×2):** `Yaw (rot Y)` → `Tilt (rot X sinusoidal)`.
   - **Mining Robot:** Mengelilingi dasar kawah (`r = 5.5`), lengan penggali berayun dan memercikkan debu.
   - **Blinking Beacons (×4):** Mengedipkan kubus emissive di puncak menara & gantry.

---

### 5.5 Sistem Partikel GPU Ring-Buffer

Seluruh efek partikel dikelola oleh **1 alokasi pool statis** (maksimal `2.600` kubus pada profil *High*, dapat diskalakan ke `1.200–1.800` pada profil *Battery Saver* mobile):
- Alokasi menggunakan indeks *ring buffer* (`next = (next + 1) % capacity`) → **O(1)** dan **0 alokasi heap** saat simulasi berjalan.
- Setiap partikel mendukung parameter `(pos, vel, life, max_life, size, gravity, stretch, color)`.
- **Mode *Stretch*:** Saat `stretch > 0` (api roket & jejak meteor), kubus diarahkan sejajar vektor `vel` dan diskalakan memanjang `(s * 0.6, s * 0.6, s * stretch)`.
- **Efek *Dust Ripple*:** Klik tanah memancarkan 40 partikel membentuk cincin simetris `cos/sin` dengan kecepatan radial `11` + gravitasi `3`.

---

### 5.6 Siklus Siang/Malam, Pencahayaan, & Cuaca Dinamis

- **Siklus Hari (`DAY_LEN = 240` detik):** Sudut matahari menggerakkan `DirectionalLight` dan menghitung faktor siang `day = smoothstep((dir.y + 0.05) / 0.24)`. Saat malam tiba, intensitas `PointLight` pangkalan naik otomatis agar lampu base bersinar hangat di kegelapan bulan.
- **Hujan Meteor:** Selama durasi aktif (`22s`), meteor muncul di langit dan jatuh dengan kecepatan `260`, menyisakan jejak partikel panjang (`stretch = 9`), lalu meledak di permukaan dengan partikel debu, percikan api bergravitasi, dan `PointLight` kilatan sesaat (`flash`).
- **Badai Debu:** Menggeser kerapatan *Exponential Fog*, mewarnai latar belakang kecokelatan, meredupkan matahari hingga 60%, dan meniupkan partikel debu dari arah barat (`vx = 28..48`).

---

### 5.7 Audio Prosedural Murni Rust

Agar tidak bergantung pada file `.wav`/`.mp3` eksternal dan tetap bekerja *offline* di Android/iOS dengan ukuran binary minimal, seluruh 7 suara disintesis di Rust menggunakan gelombang dasar & *filtered noise*:
1. `hum` — Dengung mesin base pelan (gelombang sinus/triangle frekuensi rendah + modulasi LFO, *looping*).
2. `click` — Klik UI & impak ringan (*short exponential-decay sine/noise burst*).
3. `chime` — Denting *dust ripple* saat menyentuh tanah (harmonik sinus + *decay* lembut).
4. `launch` — Deru peluncuran roket (*low-pass filtered white/pink noise* dengan *envelope* panjang).
5. `whoosh` — Suara meteor melintas (*band-pass noise sweep* frekuensi turun).
6. `hopper` — Semburan *thruster* hopper (*filtered noise + sub-bass pulse*).
7. `horn` — Klakson rover & kereta (*dual-tone square/sawtooth* teredam).

---

## 6. Desain Khusus Mobile (Android & iOS)

Mengubah diorama desktop/web menjadi game **Android dan iOS** yang nyaman dimainkan membutuhkan penyesuaian khusus pada **input, UI, grafis, dan manajemen daya**.

### 6.1 Pemetaan Kontrol Sentuh (*Touch Gestures*) & Mobile HUD

| Aksi Desktop (Referensi) | Kontrol Sentuh Mobile (Android & iOS) | Perilaku Kamera / Simulasi |
| :--- | :--- | :--- |
| Left-Drag | **1-Jari Geser (*Drag*)** | Orbit kamera (`theta`, `phi` dibatasi `0.06..1.56 rad`) |
| Mouse Wheel | **2-Jari Cubit (*Pinch*)** | Zoom in/out (`dist` antara `5.0..900.0`) |
| Right/Shift-Drag | **2-Jari Geser (*Two-Finger Pan*)** | Geser target kamera di bidang pandang kamera |
| Left-Click | **Ketuk (*Tap*, gerak < 10 px)** | Raycast: Entitas Dinamis → Hitbox → Tanah (*ripple*) |
| Double-Click | **Ketuk Ganda (*Double-Tap*)** | Reset kamera ke sudut pandang utama |
| Keyboard `1–9, 0` | **Drawer / Carousel Viewpoint** | Tombol cepat lompat ke sudut pandang preset / *follow* |

**Aturan UI Mobile:**
- Gunakan *safe-area padding* agar HUD tidak tertutup *notch / Dynamic Island* (iOS) atau *camera cutout / navigation bar* (Android).
- Ukuran tombol minimal **`48×48 dp`** (Android) / **`44×44 pt`** (iOS) dengan tata letak *collapsible toolbar* agar layar HP tetap lapang menampilkan diorama.
- Pertahankan dukungan **Mouse, Trackpad, & Keyboard** (untuk iPadOS, Android tablet, dan Desktop testing).

### 6.2 Anggaran Performa & Optimasi Baterai

Perangkat mobile memiliki batas termal (*thermal throttling*) dan *memory bandwidth* lebih ketat dibanding PC:

| Parameter | Profil Desktop / High | Profil Mobile Default (Android & iOS) | Profil Hemat Baterai |
| :--- | :--- | :--- | :--- |
| **Shadow Map Size** | `4096 × 4096` | `2048 × 2048` (PCF/Basic) | `1024 × 1024` |
| **Render Scale / DPR** | Hingga `2.0` | Clamp maksimal `1.5` | `1.0` |
| **Batas Partikel Pool** | `2.600` kubus | `1.800` kubus | `1.000` kubus |
| **Draw Calls Statis** | Digabung per `MatClass` per chunk | Digabung / di-batch ketat | Digabung / di-batch ketat |
| **Target FPS** | 60 / VSync | 60 FPS (opsi 30 FPS di pengaturan) | 30 FPS |

**Tips Efisiensi Kritis di GPU Mobile:**
- **MSAA vs Render Scale:** Di GPU tile-based mobile (Adreno, Mali, Apple GPU), MSAA 4× relatif murah atau gunakan *scale factor* `≤ 1.5` agar *fill-rate* tetap rendah dan baterai awet.
- **Fallback OpenGL ES 3.2 di Android:** Beberapa perangkat Android lawas atau emulator memiliki driver Vulkan yang bermasalah. Konfigurasikan `wgpu` agar mencoba **Vulkan** terlebih dahulu dan otomatis fallback ke **GLES** bila inisialisasi Vulkan gagal.
- **Zero Per-Frame Allocation:** Hindari `Vec::new()` atau alokasi `String` di dalam sistem `Update` yang berjalan 60 kali per detik; gunakan *buffer* yang sudah dialokasikan sebelumnya (*pre-allocated buffers*).

### 6.3 Manajemen Siklus Hidup Aplikasi Mobile (*Lifecycle*)

Android dan iOS sering menghentikan sementara aplikasi saat pengguna berpindah aplikasi atau mengunci layar:
- Saat menerima event **Suspend / Lost Focus / Background**:
  1. Hentikan sementara *audio stream* (`hum` dan SFX).
  2. Jeda akumulasi `dt` dan hentikan render surface (`wgpu` surface reconfiguration harus aman saat *resume*).
- Saat menerima event **Resume / Regain Focus**:
  1. Re-inisialisasi/re-konfigurasi surface layar sesuai orientasi terbaru (*Portrait / Landscape*).
  2. Reset delta time `last_frame` agar simulasi tidak "melompat" jauh akibat selisih waktu selama aplikasi tertidur.

---

## 7. Alur Toolchain & Build Target (Tahap Implementasi)

> Bagian ini mendokumentasikan arsitektur *build pipeline* standar Rust modern yang akan disiapkan pada **Tahap 2 hingga Tahap 6** (belum ada skrip/kode build di repositori pada Tahap 1).

### Prasyarat Toolchain
- **Rust & Cargo** (terbaru via `rustup`).
- **Target Rust yang diperlukan:**
  - Android: `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android` (emulator).
  - iOS (memerlukan macOS + Xcode): `aarch64-apple-ios`, `aarch64-apple-ios-sim`.
  - Web (opsional untuk preview cepat): `wasm32-unknown-unknown`.

### Strategi Android (`GameActivity` + `cargo-ndk`)
Pendekatan modern yang direkomendasikan adalah menggunakan **`GameActivity`** (Android Jetpack) dan **`cargo-ndk`** — bukan `cargo-apk` lama — agar kompatibel dengan Android API terbaru, manajemen *lifecycle*, dan *safe-area insets*:
1. Rust dikompilasi menjadi shared library `libluna7.so` ke folder `android/app/src/main/jniLibs/<abi>/`.
2. Proyek Gradle minimal di `android/` memuat `GameActivity` dan memanggil library Rust melalui `#[bevy_main]` / `android_main`.

### Strategi iOS (Xcode + `staticlib`)
1. Rust dikompilasi menjadi static archive `libluna7.a` untuk `aarch64-apple-ios` (perangkat) dan `aarch64-apple-ios-sim` (simulator).
2. Proyek Xcode minimal di `ios/` menautkan `libluna7.a` serta framework sistem Apple (`Metal`, `QuartzCore`, `UIKit`, `CoreAudio`, `AudioToolbox`, `CoreMotion`, `Foundation`).

### Strategi Iterasi Cepat (Desktop)
Selama pengembangan logika game, terrain, animasi, dan shader (Tahap 2–5), seluruh pengembangan dilakukan dan diuji di Desktop (`cargo run --release`) dengan rasio layar simulasi HP (*portrait/landscape*) sebelum dikemas ke APK/IPA pada Tahap 6.

---

## 8. Kontrak Engineering untuk Kolaborator & AI Agent

Bagian ini dibuat agar setiap pengembang manusia maupun **AI coding assistant** yang melanjutkan proyek ini ke tahap berikutnya tetap konsisten:

1. **Invarian Wajib:**
   - **Pure Rust Core:** Seluruh logika simulasi, *mesher*, *noise*, kurva, *pathfinding*, dan sintesis audio berada di modul Rust murni tanpa ketergantungan skrip eksternal (JS/Python/C++ custom).
   - **No-Panic Simulation:** Hindari `.unwrap()` / `.expect()` di *runtime loop*; tangani indeks grid/chunk dan state secara aman.
   - **Deterministik:** Generasi dunia memakai PRNG bertipe eksplisit dengan *seed* tetap agar hasil pangkalan selalu konsisten dan mudah di-debug.
   - **Mobile-First Constraints:** Setiap fitur grafis baru wajib mempertimbangkan kompatibilitas `wgpu` di **Vulkan, GLES3, dan Metal**, serta batas sentuh jari di layar kecil.

2. **Aturan Pekerjaan Bertahap:**
   - Kerjakan **satu tahap pada satu waktu** sesuai tabel pada [Bagian 3](#3-status--roadmap-bertahap).
   - Setiap selesai satu tahap, perbarui status checklist di `README.md` ini agar konteks proyek selalu akurat bagi manusia dan AI di sesi berikutnya.
   - Pastikan seluruh kode dapat dikompilasi bersih (`cargo check` / `cargo clippy`) dan memiliki *unit test* untuk komponen matematika/logika kritis (chunk indexing, AO calculation, Catmull-Rom LUT, Liang-Barsky & BFS pathfinding).

3. **Prioritas Tahap Selanjutnya (Tahap 2):**
   - Inisialisasi `Cargo.toml`, `src/lib.rs`, `src/main.rs`.
   - Implementasi `math.rs`, `voxel/palette.rs`, `voxel/mod.rs`, `voxel/mesher.rs`, dan `interaction/camera.rs`.
   - Verifikasi render kubus voxel uji dengan *4-level AO*, 3 kelas material, dan kontrol orbit mulus.
