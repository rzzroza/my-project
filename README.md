# LUNA-7 — Voxel Moon Base Live Game (Pure Rust · Android · iOS)

> **Master Architectural Blueprint & Technical Specification**  
> **Game Diorama Pertahanan & Aksi Pangkalan Bulan 3D Interaktif untuk TikTok Live — 100% Prosedural Pure Rust**
>
> - **Platform Target:** **Android (Vulkan / OpenGL ES 3.2)** · **iOS (Metal)** *(100% Mobile-Only · Tanpa Desktop · Tanpa Web/WASM)*
> - **Orientasi Layar:** **Wajib Landscape (Layar Miring Horizontal `16:9` / `19.5:9`)**
> - **Loop Permainan:** **TikTok Live Interactive Infinity (24 Jam Nonstop · Tanpa Kondisi Menang/Tamat)**
> - **Status Proyek:** **Tahap 2 — Fondasi Rust Mobile, Mesin Voxel, & Kamera Landscape (Menunggu Verifikasi CI)**

---

## Daftar Isi

1. [Visi Game & Pilar Desain Utama](#1-visi-game--pilar-desain-utama)
2. [Keputusan Arsitektur: Pure Rust ECS + wgpu Mobile-Only](#2-keputusan-arsitektur-pure-rust-ecs--wgpu-mobile-only)
3. [Roadmap Implementasi & Kriteria Selesai (Tahap 1–6)](#3-roadmap-implementasi--kriteria-selesai-tahap-16)
4. [Struktur Repositori & Pembagian Modul Rust](#4-struktur-repositori--pembagian-modul-rust)
5. [Spesifikasi Mesin Voxel, Material, & Palet Warna Eksak](#5-spesifikasi-mesin-voxel-material--palet-warna-eksak)
   - [5.1 Storage Chunk 32x32x32 & Indexing](#51-storage-chunk-32x32x32--indexing)
   - [5.2 Pipeline Meshing, 4-Level AO, Dithering, & Diagonal Flip](#52-pipeline-meshing-4-level-ao-dithering--diagonal-flip)
   - [5.3 Pemisahan Mesh Statis Dunia vs Mesh Modular Bangunan](#53-pemisahan-mesh-statis-dunia-vs-mesh-modular-bangunan)
   - [5.4 Tabel Palet Warna Eksak (60 Entri)](#54-tabel-palet-warna-eksak-60-entri)
6. [Generasi Dunia Prosedural Deterministik (`seed = 90210`)](#6-generasi-dunia-prosedural-deterministik-seed--90210)
   - [6.1 PRNG, Value Noise, & FBM](#61-prng-value-noise--fbm)
   - [6.2 Grid Terrain 320x320, 22 Kawah, 13 Pads, Jalan, Rel, & Boulders](#62-grid-terrain-320x320-22-kawah-13-pads-jalan-rel--boulders)
   - [6.3 Meja Kayu, Ruangan Antariksa, & Voxel Planet Bumi](#63-meja-kayu-ruangan-antariksa--voxel-planet-bumi)
7. [Katalog Struktur Base, HP Modul, Cooldown Auto-Rebuild, & Animasi Pekerja](#7-katalog-struktur-base-hp-modul-cooldown-auto-rebuild--animasi-pekerja)
   - [7.1 Tabel Spesifikasi 14 Modul Pangkalan (Koordinat, HP, Cooldown)](#71-tabel-spesifikasi-14-modul-pangkalan-koordinat-hp-cooldown)
   - [7.2 Algoritma Generasi Varian Puing/Rusak Prosedural](#72-algoritma-generasi-varian-puingrusak-prosedural)
   - [7.3 State Machine Modul & Animasi Visual Pekerja Membangun Ulang](#73-state-machine-modul--animasi-visual-pekerja-membangun-ulang)
   - [7.4 Spesifikasi Voxel Detail 14 Struktur Base](#74-spesifikasi-voxel-detail-14-struktur-base)
8. [Integrasi TikTok Live Real-Time (Full Android & iOS)](#8-integrasi-tiktok-live-real-time-full-android--ios)
   - [8.1 Arsitektur Konektor WebCast Rust & Trait Pluggable](#81-arsitektur-konektor-webcast-rust--trait-pluggable)
   - [8.2 Katalog Perintah Komentar Penonton & Aturan Balancing](#82-katalog-perintah-komentar-penonton--aturan-balancing)
   - [8.3 Antrean Backpressure, Anti-Spam Rate Limiter, & Nameplate Pool](#83-antrean-backpressure-anti-spam-rate-limiter--nameplate-pool)
   - [8.4 Normalisasi Komentar Unicode & Ketahanan Sesi Live](#84-normalisasi-komentar-unicode--ketahanan-sesi-live)
9. [Desain Unit Voxel, Navigasi, Animasi, & Pertempuran Infinity](#9-desain-unit-voxel-navigasi-animasi--pertempuran-infinity)
   - [9.1 Kurva Catmull-Rom + Arc-Length LUT](#91-kurva-catmull-rom--arc-length-lut)
   - [9.2 Graf Navigasi Darat (26 Node, 10 Doors, 13 Obstacles, BFS + Liang-Barsky)](#92-graf-navigasi-darat-26-node-10-doors-13-obstacles-bfs--liang-barsky)
   - [9.3 Blueprint Model & Animasi Unit Pangkalan (9 Entitas Bawaan)](#93-blueprint-model--animasi-unit-pangkalan-9-entitas-bawaan)
   - [9.4 Blueprint Model, AI, & Animasi Unit Musuh dan Sekutu Penonton](#94-blueprint-model-ai--animasi-unit-penonton)
   - [9.5 Sistem Turret Pertahanan Base & Loop Infinity 24 Jam](#95-sistem-turret-pertahanan-base--loop-infinity-24-jam)
   - [9.6 Blueprint Voxel Grid Eksak Unit Penonton, Turret, & Pekerja Rebuild](#96-blueprint-voxel-grid-eksak-unit-penonton-turret--pekerja-rebuild)
   - [9.7 Tabel Parameter Tempur, Proyektil, & Hitbox Tabrakan](#97-tabel-parameter-tempur-proyektil--hitbox-tabrakan)
10. [Spesifikasi Efek Visual (VFX), Partikel GPU, Pencahayaan, & Cuaca](#10-spesifikasi-efek-visual-vfx-partikel-gpu-pencahayaan--cuaca)
    - [10.1 Pool Partikel GPU Instanced Ring-Buffer (Zero Allocation)](#101-pool-partikel-gpu-instanced-ring-buffer-zero-allocation)
    - [10.2 Katalog Efek Tempur, Spawn Beam, Hit-Flash, & Camera Shake](#102-katalog-efek-tempur-spawn-beam-hit-flash--camera-shake)
    - [10.3 Siklus Siang/Malam 240s, Dynamic PointLights, Hujan Meteor, & Badai Debu](#103-siklus-siangmalam-240s-dynamic-pointlights-hujan-meteor--badai-debu)
    - [10.4 Pipeline Pencahayaan, Shadow Frustum, & Material Hit-Flash Mobile wgpu](#104-pipeline-pencahayaan-shadow-frustum--material-hit-flash-mobile-wgpu)
11. [Kontrol Host, Auto Pilot, & Tombol Pause = Save Persisten](#11-kontrol-host-auto-pilot--tombol-pause--save-persisten)
    - [11.1 Kamera Landscape, Touch Gestures, & Picking Hierarchy](#111-kamera-landscape-touch-gestures--picking-hierarchy)
    - [11.2 Auto Pilot: Auto-Director Kamera & AI Pertahanan Base](#112-auto-pilot-auto-director-kamera--ai-pertahanan-base)
    - [11.3 Spesifikasi Atomic SaveState (`PAUSE = SAVE`)](#113-spesifikasi-atomic-savestate-pause--save)
12. [Sistem Audio Prosedural DSP 100% Pure Rust](#12-sistem-audio-prosedural-dsp-100-pure-rust)
13. [Desain UI/HUD Landscape Live TikTok & Manajemen Perangkat Mobile](#13-desain-uihud-landscape-live-tiktok--manajemen-perangkat-mobile)
    - [13.1 Tata Letak HUD Landscape, Safe-Area, & Keterbacaan Stream](#131-tata-letak-hud-landscape-safe-area--keterbacaan-stream)
    - [13.2 Arsitektur Stabilitas 24 Jam Nonstop (Anti-Leak, Anti-Drift, & Termal)](#132-arsitektur-stabilitas-24-jam-nonstop-anti-leak-anti-drift--termal)
    - [13.3 Siklus Hidup OS Mobile (Android & iOS Lifecycle)](#133-siklus-hidup-os-mobile-android--ios-lifecycle)
14. [Pipeline Build & Packaging Native (Android & iOS)](#14-pipeline-build--packaging-native-android--ios)
15. [Kontrak Engineering & Standar Mutu Kode](#15-kontrak-engineering--standar-mutu-kode)
    - [15.1 Invarian Mutlak & Langkah Tahap 2](#151-invarian-mutlak--langkah-tahap-2)
    - [15.2 Checklist QA & Verifikasi Ketahanan 24 Jam (Tahap 2–6)](#152-checklist-qa--verifikasi-ketahanan-24-jam-tahap-26)

---

## 1. Visi Game & Pilar Desain Utama

**LUNA-7** adalah **game aksi pertahanan diorama 3D *real-time* bergaya voxel** yang dibangun khusus sebagai **game interaktif siaran Live TikTok** di perangkat **Android dan iOS** dalam posisi **layar miring (*Landscape*)**.

### Mengapa Format Ini Menarik untuk Live TikTok 24 Jam?
- **Penonton Merasa Hadir di Arena:** Setiap komentar penonton langsung memanggil unit fisik ke atas meja diorama bulan dengan **lampu *spawn beam* dari langit** dan **nama `@username` TikTok** menempel di atas kepalanya.
- **Infinity 24 Jam Tanpa Kemenangan:** Tidak ada layar "You Win" atau "Game Over". Mau siaran berlangsung 1 jam atau 24 jam nonstop, pangkalan dan pasukan penonton terus bertempur dalam siklus hidup-rusak-bangun-ulang yang dinamis.
- **Konsekuensi Nyata + Animasi Pekerja Rebuild:** Struktur pangkalan bisa hancur digempur musuh penonton dan masuk **cooldown pemulihan 2–5 menit**. Selama masa pemulihan, **pekerja konstruksi voxel muncul memainkan animasi visual membangun & mengelas ulang bangunan** sebelum modul bangkit kembali otomatis.
- **Fleksibel Penuh untuk Host:** Host bisa duduk santai mengaktifkan **Auto Pilot** (kamera sinematik berpindah otomatis ke titik pertempuran + pertahanan base menembak otomatis), langsung mengambil alih kendali dengan sentuhan jari di layar miring kapan saja, atau menekan **Pause** untuk membekukan arena sekaligus **menyimpan progres penuh (*Auto-Save*)**.

---

## 2. Keputusan Arsitektur: Pure Rust ECS + wgpu Mobile-Only

1. **Pure Rust Mobile Core (`Bevy` + `wgpu`):**
   - Tidak ada skrip JS/Python/C# eksternal. Seluruh matematika, *mesher*, pathfinding, AI, partikel, audio DSP, save binary, dan konektor WebCast TikTok berjalan di Rust murni.
   - **Zero GC Pause:** Menghilangkan jeda *garbage collector* sehingga frame-time tetap rata (`16.6 ms` pada 60 FPS atau `33.3 ms` pada 30 FPS mode maraton) walau ratusan komentar masuk.
2. **Strict Mobile-Only (`Android` + `iOS`):**
   - Tidak ada binary Desktop dan tidak ada target Web/WASM.
   - Android memakai backend **Vulkan** (prioritas utama) dengan fallback otomatis **OpenGL ES 3.2** via `GameActivity`.
   - iOS memakai backend **Metal** native via static archive (`libluna7.a`) di Xcode.
3. **Zero External Assets:**
   - Geometri, tekstur ruangan berbintang, lantai, planet Bumi, partikel, hingga 11 efek suara dihasilkan 100% secara prosedural dalam Rust. Ukuran paket APK/IPA tetap sangat kecil (< 25 MB).

---

## 3. Roadmap Implementasi & Kriteria Selesai (Tahap 1–6)

Setiap tahap dikerjakan berurutan, diverifikasi dengan unit test / kompilasi, dan checklist ini diperbarui setiap selesai satu tahap:

| Tahap | Lingkup Pekerjaan | Kriteria Selesai (*Definition of Done*) | Status |
| :--- | :--- | :--- | :---: |
| **Tahap 1** | **Master Blueprint (`README.md`)** | Spesifikasi lengkap: palet, koordinat terrain, 14 modul, konektor TikTok Live, unit musuh/sekutu, animasi pekerja, VFX, Audio DSP, Pause=Save, & stabilitas 24h. | 🟢 **Selesai** |
| **Tahap 2** | **Fondasi Rust Mobile & Mesin Voxel** | `Cargo.toml` (`cdylib`+`staticlib`+`rlib`), `src/lib.rs`, `math.rs`, `voxel/` ($32^3$, 60 palet, AO 4-level, *dithering*, *diagonal flip*), `camera.rs` (Landscape + touch). Lulus `cargo test --lib`. | 🟡 **Kode Lengkap · Menunggu Verifikasi CI** |
| **Tahap 3** | **Terrain, Ruangan, & Struktur Modular** | Terrain $320\times 320$, 22 kawah, 13 *pads*, jalan, rel, 110 batu, meja kayu, ruangan bintang + voxel Bumi, serta 14 bangunan modular (varian *Active* & *Rubble* terpisah). | ⬜ Menunggu |
| **Tahap 4** | **Entitas, Navigasi, Tempur, & VFX Pool** | `Catmull-Rom` LUT, graf 26-node BFS + Liang-Barsky, 9 entitas base, 4 musuh + 3 sekutu penonton, *rebuild workers*, turret, *projectile/beam pools*, 1.800 partikel GPU, *hit-flash*, *camera shake*. | ⬜ Menunggu |
| **Tahap 5** | **TikTok Live Real-Time, Auto Pilot, Pause=Save, HUD & Audio** | Konektor Rust `tiktok-live-connector-rust` (`rustls`) + trait cadangan, parser perintah & rate-limiter, nameplate pool, Auto Pilot kamera/pertahanan, **Pause = Save** atomik, HUD Landscape *safe-area*, 11 suara DSP Rust. | ⬜ Menunggu |
| **Tahap 6** | **Packaging Android, iOS, & Uji Ketahanan 24 Jam** | Proyek `android/` (`GameActivity` + `cargo-ndk` + `sensorLandscape`), proyek `ios/` (Xcode + `staticlib` + Landscape lock), profiling RAM/VRAM/termal, uji perangkat nyata. | ⬜ Menunggu |

---

## 4. Struktur Repositori & Pembagian Modul Rust

```text
luna7/
├── README.md                          # Master Blueprint & Kontrak Engineering (Tahap 1)
├── Cargo.toml                         # Crate lib: crate-type = ["cdylib", "staticlib", "rlib"]
├── src/
│   ├── lib.rs                         # #[bevy_main] setup Bevy App, plugin mobile, & lifecycle hooks
│   ├── config.rs                      # Profil performa (Mobile Balanced vs Marathon 30fps) & rule config
│   ├── math.rs                        # LcgRng (seed 90210), hash3, vnoise, fbm, smoothstep, lerp
│   ├── voxel/
│   │   ├── mod.rs                     # VoxelWorld (HashMap<IVec3, Chunk>), VoxModel, primitif fill/cyl/sphere
│   │   ├── palette.rs                 # PAL[61] tabel warna eksak (0=Air, 1..=60), dither, MatClass
│   │   └── mesher.rs                  # Hidden face culling, 4-level AO, diagonal flip, u16/u32 mesh builder
│   ├── world/
│   │   ├── terrain.rs                 # Heightmap 320x320, 22 kawah, 13 pads, jalan, clearance rel, 110 batu
│   │   ├── structures.rs              # Builder 14 modul (Active + Rubble), rel orbital, meja kayu, hitbox
│   │   └── room.rs                    # Dinding bintang, lantai ubin, 4 poster, voxel planet Bumi (R=28)
│   ├── arena/
│   │   ├── mod.rs                     # Master ArenaClock (f64 anti-drift), ArenaPhase, & Infinity loop
│   │   ├── curves.rs                  # Catmull-Rom tertutup + Arc-Length Uniform LUT
│   │   ├── pathfinding.rs             # Graf 26 NODES, 10 DOORS, 13 OBST, Liang-Barsky & BFS solver
│   │   ├── models.rs                  # Voxel builders: 9 unit base + UFO, RaiderBot, HijackerRover, Worker
│   │   ├── entities.rs                # ECS Components & Update Systems seluruh entitas + combat targeting
│   │   ├── combat.rs                  # ProjectilePool (256), BeamPool (16), Turret AI, & Damage resolver
│   │   ├── rebuild.rs                 # Cooldown modul (2-5 menit), spawner animasi pekerja, & rise-up anim
│   │   ├── autopilot.rs               # Auto-Director kamera (dist 70-130) & AI pertahanan otomatis
│   │   ├── particles.rs               # Ring-buffer GPU Instanced ParticlePool (1800/1000 kubus) + VFX
│   │   └── weather.rs                 # Siklus siang/malam 240s, PointLights dinamis, meteor, badai debu
│   ├── live/
│   │   ├── mod.rs                     # Trait LiveCommentSource, BoundedQueue, & Auto-Reconnect supervisor
│   │   ├── tiktok_webcast.rs          # Runtime Tokio async client (piratetok-live-rs + fallback trait)
│   │   └── commands.rs                # Parser teks komentar (!ufo, !serang, !bantu, dll.) & rate-limiter
│   ├── save/
│   │   └── mod.rs                     # Pause = Save state schema v1, CRC32 check, & atomic file swap
│   ├── interaction/
│   │   ├── camera.rs                  # Kamera orbit Landscape, touch pan/pinch/orbit, & trauma shake
│   │   └── picking.rs                 # Raycast sentuh: Musuh/Unit -> Struktur -> Tanah (dust ripple)
│   ├── audio/
│   │   └── mod.rs                     # Procedural DSP engine (11 suara, 16-voice mixer, soft limiter)
│   └── ui/
│       ├── mod.rs                     # HUD Landscape safe-area, tombol Pause=Save, Auto Pilot, & Live status
│       └── nameplates.rs              # Fixed 32-slot screen-projected billboard nameplates & timer bar
├── android/                           # Gradle + Kotlin GameActivity + sensorLandscape + jniLibs
└── ios/                               # Xcode project + Swift/ObjC UIKit/Metal + Landscape lock
```

### Dependensi Cargo Utama yang Direkomendasikan
- **Core Game Engine:** `bevy` (minimal features: `bevy_core_pipeline`, `bevy_pbr`, `bevy_render`, `bevy_ui`, `bevy_text`, `bevy_audio`, `android_shared_stdcxx` untuk Android).
- **Paralelisme CPU:** `rayon` (atau `AsyncComputeTaskPool` bawaan Bevy) untuk meshing multithread saat loading awal.
- **Konektor TikTok Live Real-Time:**
  - Primer: `tiktok-live-connector-rust` (`0.2.0`, memakai `reqwest` `rustls-tls` + `tokio-tungstenite` `rustls-tls-webpki-roots` + `prost` — TLS murni Rust, nol dependensi OpenSSL untuk Android/iOS).
  - Adapter Cadangan: adaptasi `rustls` dari protokol direct-WebCast `piratetok-live-rs` di balik trait `LiveCommentSource`.
- **Serialisasi & Integritas Save:** `serde`, `bincode` (atau `serde_json`), `crc32fast`.
- **Audio Hardware Output:** `cpal` atau `bevy_audio` (`Decodable` custom PCM stream) dengan synthesizer DSP murni Rust.

---

## 5. Spesifikasi Mesin Voxel, Material, & Palet Warna Eksak

### 5.1 Storage Chunk 32x32x32 & Indexing
- Setiap chunk menyimpan array tetap `[u8; 32_768]` (32 KB), di mana `0` adalah udara/kosong dan `1..=60` adalah indeks palet (`PAL[61]`).
- Indexing bit-packed di dalam chunk:
  $$\text{idx}(x, y, z) = ((x \land 31) \ll 10) \mid ((y \land 31) \ll 5) \mid (z \land 31)$$
- Konversi koordinat dunia ke koordinat chunk **wajib menggunakan pembagian Euclidean** agar koordinat negatif meja (`x, z ∈ [-184, 183]`, `y ∈ [-60, -1]`) akurat:
  ```rust
  let chunk_coord = pos.div_euclid(IVec3::splat(32));
  let local = pos.rem_euclid(IVec3::splat(32));
  ```
- Simpan cache *last-accessed chunk* (`last_key`, `last_ptr`) saat loop generasi terrain/struktur untuk menghindari lookup `HashMap` berulang kali.

### 5.2 Pipeline Meshing, 4-Level AO, Dithering, & Diagonal Flip
Setiap chunk menghasilkan maksimal 3 sub-mesh berdasarkan `MatClass`:
1. **`Opaque (0)`:** Menerima & memancarkan bayangan (`cast_shadow = true`, `receive_shadow = true`), dihitung 4-level AO.
2. **`Emissive (1)`:** *Unlit* menyala terang di kegelapan bulan (`unlit = true`, tanpa shadow casting). Dapat di-toggle global (`lights_on`) atau dimatikan per modul saat `Rebuilding`/`Blackout`.
3. **`Glass (2)`:** Kaca semi-transparan (`alpha = 0.50`, `AlphaMode::Blend`, `depth_write = false`), tanpa bayangan, dirender setelah geometri padat.

**Aturan Face Culling & AO per Vertex:**
- Cek tetangga sisi `nb = world.get(pos + normal)`. Lewati sisi bila `nb != 0`, **kecuali** jika `PAL[nb].class == Glass && self_class != Glass`.
- Khusus `Opaque`: untuk tiap 4 sudut sisi `(0..4)`, cek 3 tetangga bidang sisi (`side1`, `side2`, `corner`):
  $$\text{ao}[k] = \begin{cases} 0 & \text{jika } s_1 = 1 \land s_2 = 1 \\ 3 - (s_1 + s_2 + s_3) & \text{selainnya} \end{cases}$$
- Faktor kecerahan AO: `AOF = [0.40, 0.62, 0.83, 1.00]`.
- Faktor *dither* deterministik per voxel:
  $$\text{dth} = 1.0 + (\text{hash3}(x, y, z) - 0.5) \times 2.0 \times \text{dither}$$
- **Diagonal Quad Flip (Anti-Shadow Anisotropy):**
  - Jika `ao[0] + ao[2] >= ao[1] + ao[3]` → indeks `(b, b+1, b+2, b, b+2, b+3)`
  - Selainnya → indeks `(b+1, b+2, b+3, b+1, b+3, b)`
- **Index Buffer Mobile Optimization:** Jika vertex count `<= 65_535`, gunakan `Indices::U16`; selainnya `Indices::U32` (menghemat 50% memory bandwidth pada GPU Adreno/Mali/Apple).

### 5.3 Pemisahan Mesh Statis Dunia vs Mesh Modular Bangunan
**Aturan Arsitektur Kritis untuk Mobile 60 FPS:**
- **Layer Statis Dunia:** Medan bulan (`320×320`), 22 kawah, jalan raya, rel orbital beserta pilar penyangganya, 110 batu, dan meja kayu + kaki meja dibangun ke dalam `VoxelWorld` global dan di-mesh sekali saat startup (multithread).
- **Layer Modular Bangunan (14 Modul Terpisah):** Setiap bangunan pangkalan (kubah habitat, rumah kaca, menara komando, garasi rover, launch pad + gantry, hopper pad A/B, tangki propelan, solar farm, reaktor, pabrik regolith, 2 pelataran kontainer, stasiun transit) **TIDAK digabung ke chunk tanah** — masing-masing dibangun sebagai `VoxModel` independen dengan **2 set mesh pre-baked**:
  1. `active_meshes` (Utuh: `Opaque`, `Emissive`, `Glass`)
  2. `rubble_meshes` (Puing/Rusak: dihasilkan saat startup lewat algoritma kerusakan prosedural di Bagian 7.2)
- **Keuntungan Vital:** Ketika sebuah bangunan hancur oleh serangan UFO penonton atau selesai di-rebuild pekerja, game **cukup menukar visibility handle mesh (`0.01 ms`)** tanpa pernah melakukan *re-mesh* chunk tanah!

### 5.4 Tabel Palet Warna Eksak (60 Entri)

Indeks `0` adalah kosong (*Air*). Entri `1..=51` identik dengan palet inti LUNA-7; entri `52..=60` adalah tambahan khusus puing, unit musuh, sekutu, dan percikan las:

| ID | Konstanta | Hex RGB | Dither | MatClass | Penggunaan |
|---:| :--- | :--- |---:| :--- | :--- |
| 1 | `REG` | `0x8F8C92` | `0.10` | `Opaque` | Regolit permukaan bulan dasar |
| 2 | `REG_D` | `0x6A676D` | `0.10` | `Opaque` | Dasar kawah gelap |
| 3 | `REG_L` | `0xA9A6AB` | `0.08` | `Opaque` | Bibir kawah terang |
| 4 | `ROAD` | `0x57555B` | `0.06` | `Opaque` | Permukaan jalan lingkar |
| 5 | `TRK` | `0x45434A` | `0.05` | `Opaque` | Jejak ban rover di jalan/regolit |
| 6 | `BOULDER` | `0x777379` | `0.13` | `Opaque` | Batu-batuan bulan (110 buah) |
| 7 | `WOOD` | `0x8F5A2A` | `0.15` | `Opaque` | Papan meja kayu atas |
| 8 | `WOOD_D` | `0x6A4020` | `0.12` | `Opaque` | Bingkai & tepi meja kayu |
| 9 | `WOOD_L` | `0xA86B35` | `0.12` | `Opaque` | 4 kaki meja kayu |
| 10 | `WHITE` | `0xE9E9EE` | `0.03` | `Opaque` | Badan putih roket, kubah, astronot, rover |
| 11 | `PANEL` | `0xC4C9D3` | `0.04` | `Opaque` | Panel dinding abu-abu terang |
| 12 | `DARK` | `0x363944` | `0.05` | `Opaque` | Rangka gelap, ban, pintu airlock, dasar struktur |
| 13 | `METAL` | `0x7B8290` | `0.05` | `Opaque` | Tiang penyangga, menara, mekanik crane |
| 14 | `LMETAL` | `0xB2B8C5` | `0.04` | `Opaque` | Logam terang, hopper, menara komando |
| 15 | `BLUE` | `0x4A7CC4` | `0.05` | `Opaque` | Aksen biru rover/astronot/tangki |
| 16 | `ORANGE` | `0xFF8A2A` | `0.05` | `Opaque` | Aksen oranye lokomotif, hopper, roket |
| 17 | `YELLOW` | `0xF6C93A` | `0.05` | `Opaque` | Crane, robot penambang, garis pad |
| 18 | `RED` | `0xD93B31` | `0.05` | `Opaque` | Gantry peluncur, ujung roket, kontainer |
| 19 | `GREEN` | `0x3FAE4C` | `0.06` | `Opaque` | Kontainer, aksen astronot |
| 20 | `TEAL` | `0x35A39E` | `0.05` | `Opaque` | Kontainer crane, aksen rover/astronot |
| 21 | `PURPLE` | `0x7A52C7` | `0.05` | `Opaque` | Kontainer, rover patroli #3 |
| 22 | `SOLAR` | `0x1C2C66` | `0.09` | `Opaque` | Sel panel surya biru tua |
| 23 | `SOLAR_L` | `0x3557B4` | `0.05` | `Opaque` | Rangka/garis panel surya |
| 24 | `CONC` | `0x6D6B72` | `0.05` | `Opaque` | Beton landasan pad & garasi |
| 25 | `CONC_L` | `0x8D8B91` | `0.05` | `Opaque` | Variasi beton landasan |
| 26 | `PYLON` | `0x5B6172` | `0.04` | `Opaque` | Pilar penyangga rel orbital & konveyor |
| 27 | `RAIL` | `0xD8DCE4` | `0.03` | `Opaque` | Rel kereta melayang |
| 28 | `SOIL` | `0x4A3A2A` | `0.10` | `Opaque` | Bedengan tanah rumah kaca |
| 29 | `LEAF` | `0x4DC257` | `0.12` | `Opaque` | Daun tanaman terang |
| 30 | `LEAF_D` | `0x2F8F3A` | `0.10` | `Opaque` | Daun tanaman gelap |
| 31 | `PIPE` | `0x9AA3B2` | `0.04` | `Opaque` | Pipa propelan, kabel daya surya/reaktor |
| 32 | `RUST` | `0x9A5A34` | `0.10` | `Opaque` | Pita karat pabrik regolith & puing |
| 33 | `LWHITE` | `0xFFFFFF` | `0.00` | `Emissive` | Lampu tiang, lampu depan, marka pad |
| 34 | `LWARM` | `0xFFD99A` | `0.00` | `Emissive` | Lampu hangat interior kubah, garasi, tambang |
| 35 | `LBLUE` | `0x63D8FF` | `0.00` | `Emissive` | Lampu menara, strip jalan, jendela lokomotif |
| 36 | `LRED` | `0xFF4040` | `0.00` | `Emissive` | Beacon merah, lampu belakang |
| 37 | `LGREEN` | `0x5CFF7F` | `0.00` | `Emissive` | Indikator siap tangki, backpack astronot |
| 38 | `LCYAN` | `0x2EF1E0` | `0.00` | `Emissive` | Lampu terowongan, rel orbital, meja |
| 39 | `LMAG` | `0xFF5CE6` | `0.00` | `Emissive` | Grow-lights rumah kaca |
| 40 | `LYELLOW` | `0xFFE066` | `0.00` | `Emissive` | Lampu stasiun, gantry, gerbong tambang |
| 41 | `LORANGE` | `0xFF9A3C` | `0.00` | `Emissive` | Cerobong pabrik, radiator reaktor, hopper |
| 42 | `LBLUE_D` | `0x2A63FF` | `0.00` | `Emissive` | Inti reaktor fisi berdenyut |
| 43 | `VISOR` | `0xFFC040` | `0.00` | `Emissive` | Visor helm astronot emas |
| 44 | `GLASS` | `0x9FDCFF` | `0.02` | `Glass` | Kaca kubah habitat & kabin rover/hopper |
| 45 | `GGLASS` | `0xB7F0C4` | `0.02` | `Glass` | Kaca rumah kaca kehijauan |
| 46 | `OCEAN` | `0x2B63C9` | `0.05` | `Opaque` | Lautan voxel Bumi |
| 47 | `LAND` | `0x4AA650` | `0.08` | `Opaque` | Daratan hijau voxel Bumi |
| 48 | `LAND_D` | `0x2F7A3A` | `0.06` | `Opaque` | Hutan gelap voxel Bumi |
| 49 | `CLOUD` | `0xF3F6FF` | `0.03` | `Opaque` | Awan putih voxel Bumi |
| 50 | `ICE` | `0xE6F2FF` | `0.02` | `Opaque` | Kutub es voxel Bumi |
| 51 | `DESERT` | `0xC9B56A` | `0.08` | `Opaque` | Gurun ekuator voxel Bumi |
| 52 | `RUBBLE_CHAR` | `0x24262E` | `0.12` | `Opaque` | Voxel hangus/reruntuhan modul |
| 53 | `ENEMY_ARMOR` | `0x2B1D26` | `0.06` | `Opaque` | Zirah gelap Robot Penyerang & Rover Pembajak |
| 54 | `ENEMY_RED` | `0xB8222A` | `0.05` | `Opaque` | Pelat merah agresif unit musuh |
| 55 | `UFO_HULL` | `0x483862` | `0.05` | `Opaque` | Badan piring terbang UFO penonton |
| 56 | `UFO_GLOW` | `0xB84DFF` | `0.00` | `Emissive` | Cincin energi & laser ungu UFO |
| 57 | `ENEMY_VISOR` | `0xFF2442` | `0.00` | `Emissive` | Visor & meriam menyala merah musuh |
| 58 | `ALLY_GLOW` | `0x38FFBE` | `0.00` | `Emissive` | Aksen menyala sekutu & turret base |
| 59 | `BUILDER_VEST` | `0xFFB82E` | `0.04` | `Opaque` | Helm & rompi kuning-oranye pekerja rebuild |
| 60 | `WELD_ARC` | `0xD8FBFF` | `0.00` | `Emissive` | Busur cahaya & percikan las putih-biru pekerja |

---

## 6. Generasi Dunia Prosedural Deterministik (`seed = 90210`)

### 6.1 PRNG, Value Noise, & FBM
- **LCG PRNG Deterministik (`seed = 90210`):**
  ```rust
  seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
  let f = (seed as f32) / 4_294_967_296.0;
  ```
- **`hash3(x, y, z)` (0.0..1.0):**
  ```rust
  let mut h = x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663) ^ z.wrapping_mul(83492791);
  h = h.wrapping_mul(h ^ (h >> 13)).wrapping_mul(1274126177);
  h ^= h >> 16;
  (h & 1023) as f32 / 1023.0
  ```
- **Value Noise Grid:** `256 × 256` table (`NG`) diisi dari LCG awal, diinterpolasi memakai *cubic Hermite* $s(t) = t^2(3 - 2t)$.
- **FBM:** `o = 4` oktaf, pengali amplitudo `0.5`, pengali frekuensi `2.13`, dinormalisasi dengan jumlah bobot amplitudo.

### 6.2 Grid Terrain 320x320, 22 Kawah, 13 Pads, Jalan, Rel, & Boulders
- **Konstanta Grid:** `L = 160`, `SZ = 320` (`x, z ∈ [-160, 159]`), elevasi dasar `B = 14`.
- **Elevasi Awal + Pegunungan Utara:**
  $$h = 14 + 2.4 \cdot (2 \cdot \text{fbm}(0.024x + 7, 0.024z + 3) - 1) + 1.3 \cdot (2 \cdot \text{fbm}_3(0.075x + 40, 0.075z + 11) - 1)$$
  Untuk $z < -138$, $t = \text{clamp}((-138 - z)/22, 0, 1)$, tambahkan $17 t^2 (0.55 + 0.5 \cdot \text{fbm}(0.05x + 9, 0.05z))$.
- **22 Kawah:**
  1. Kawah Tambang tetap: `(-95, -85)`, `r = 26`, `depth = 10`, `rim = 3`.
  2. 21 kawah acak (`r ∈ [4, 13]`) lewat *rejection sampling* (maks 3.000 percobaan) menjaga jarak aman `>= r+5` dari pads, `>= r+7` dari jalan, `>= r+5` dari rel, dan `>= r+c.r+3` dari kawah lain.
  3. Profil kawah: dalam ($d < 1$) turun $d_{\text{depth}}(1 - d^2)^{1.3}$; bibir ($0.72 < d < 1.38$) naik proporsional ke `rim`.
- **13 Area Datar (*Pads*) Eksak (dengan margin blend `M = 6`):**
  1. Plaza Utama: `[-78..88, -32..132]`, `h = 14`
  2. Container Yard A: `[98..142, 68..117]`, `h = 14`
  3. Container Yard B: `[100..140, 0..40]`, `h = 14`
  4. Launch Pad: lingkaran `(110, -70)`, `r = 26`, `h = 15`
  5. Propellant Tanks: `[56..90, -118..-84]`, `h = 14`
  6. Hopper Pad A: lingkaran `(60, -40)`, `r = 11`, `h = 14`
  7. Hopper Pad B: lingkaran `(-118, -42)`, `r = 11`, `h = 14`
  8. Mining Floor: lingkaran `(-95, -85)`, `r = 12`, `h = 5`
  9. Regolith Plant: `[-58..-22, -120..-90]`, `h = 14`
  10. Reactor: `[-140..-90, 80..124]`, `h = 14`
  11. Solar Farm: `[-146..-90, -8..54]`, `h = 14`
  12. Transit Station: `[-24..24, 136..158]`, `h = 14`
  13. Loading Chute: `[-56..-24, -138..-122]`, `h = 14`
- **Jalan Raya & Rel Orbital:**
  - `ROAD_PTS` (13 titik): `(-10,96), (30,104), (80,104), (92,58), (92,0), (86,-46), (55,-76), (5,-92), (-42,-80), (-76,-52), (-84,-8), (-78,62), (-56,102)` — diratakan *moving average* `±14` sampel, lebar jalan `3.4`, jejak ban pada offset `±2.1`, strip lampu biru tepi jalan tiap 9 langkah di `±4.6`.
  - `TRACK_PTS` (11 titik): `(-152,-30), (-152,80), (-125,146), (0,150), (125,146), (152,80), (152,-30), (128,-118), (60,-132), (-60,-132), (-125,-115)` — tinggi balok rel `y = 29..30`, jarak bebas tanah di bawah rel dipangkas maks `B + 6 = 20`.
- **Jejak Rover Liar & 110 Batu:** 4 lintasan jejak rover acak di regolit + 110 *boulders* (`r ∈ [1.0, 3.6]`, `sy = 0.8`) di luar pads/jalan/rel.

### 6.3 Meja Kayu, Ruangan Antariksa, & Voxel Planet Bumi
- **Meja Diorama:** Papan utama `[-184..183, -4..-1, -184..183]` (`WOOD`, pinggir `WOOD_D`), bingkai bawah `y = -9..-5`, papan nama depan `[-40..40, -1..0, 166..170]` (`DARK` + `LCYAN` tiap 4 voxel), 4 kaki meja di `(±170, ±170)` lebar `11×11` turun ke `y = -60` (`WOOD_L`).
- **Ruangan Luar Angkasa:** Lantai ubin prosedural `760×760` di `y = -60`, dinding bintang *pixel-art* (*nearest-neighbor filter*) di `z = -300`, `z = 380`, `x = ±380`, langit-langit `y = 200`, plus 4 poster berbingkai kayu di dinding.
- **Voxel Planet Bumi (`R = 28`):** Kulit bola voxel berlubang (`R-0.7 <= d <= R+0.5`) di posisi dasar `(-70, 60, -266)`, menggunakan FBM terpisah untuk `OCEAN`, `LAND`, `LAND_D`, `DESERT` (`|uy| < 0.3`), `ICE` (`|uy| > 0.8..0.9`), dan `CLOUD`, dengan *baked directional shade* `0.10 + 0.9 * max(0, dot(n, (0.42, 0.35, 0.84)))^0.6`.

---

## 7. Katalog Struktur Base, HP Modul, Cooldown Auto-Rebuild, & Animasi Pekerja

### 7.1 Tabel Spesifikasi 14 Modul Pangkalan (Koordinat, HP, Cooldown)

Seluruh bangunan berada di atas ketinggian dasar `B = 14` (kecuali tambang `B - 9 = 5`). Saat HP modul turun menjadi `0`, modul tidak menghapus pangkalan secara permanen — modul masuk **Cooldown Auto-Rebuild** yang pasti selesai dan kembali aktif:

| ID | Modul | Pusat & Hitbox `(x, y, z | w×h×d)` | Max HP | Cooldown Rebuild | Efek Saat Rusak & Aksi Tap Host |
|---:| :--- | :--- |---:|---:| :--- |
| 1 | **Command Tower** | `(10, 42, -10 \| 20×56×20)` | `500` | `300s` (5m) | Turret utama padam & lampu redup; Auto-Director tetap jalan. Tap: toggle lampu |
| 2 | **Habitat Cluster** | 4 kubah: `(-40,20), (-18,38), (-44,50), (-62,32)` + 3 terowongan | `360` | `180s` (3m) | Spawn astronot pembela berhenti sementara. Tap: siklus airlock & spawn astronot |
| 3 | **Fission Reactor** | `(-120, 22, 102 \| 42×18×40)` | `420` | `240s` (4m) | *Blackout* parsial, laju tembak turret base turun `40%`. Tap: picu *Power Surge* |
| 4 | **Solar Farm** | `(-118, 17, 24 \| 56×8×54)` | `260` | `150s` (2.5m) | Bonus percepatan *rebuild* (`+15%`) nonaktif sementara. Tap: cek daya & fokus |
| 5 | **Rover Garage** | `(-10, 20, 118 \| 42×13×22)` | `320` | `180s` (3m) | Pintu garasi tertutup puing, tidak bisa kirim patroli. Tap: kirim 3 rover patroli |
| 6 | **Launch Pad & Gantry** | `(110, 17, -70 \| 52×4×52)` + gantry `(132,-70)` | `400` | `240s` (4m) | Peluncuran roket tertunda hingga selesai dibangun. Tap: luncurkan roket |
| 7 | **Hopper Pad A** | `(60, 15, -40 \| 22×3×22)` | `200` | `120s` (2m) | Hopper mengalihkan pendaratan ke Pad B. Tap: panggil hopper ke A |
| 8 | **Hopper Pad B** | `(-118, 15, -42 \| 22×3×22)` | `200` | `120s` (2m) | Hopper mengalihkan pendaratan ke Pad A. Tap: panggil hopper ke B |
| 9 | **Greenhouses (×3)** | `(57, 17, 58/72/86 \| 28×7×12)` | `220` | `120s` (2m) | Lampu *grow-light* magenta padam. Tap: toggle *grow-lights* |
| 10 | **Propellant Farm** | `(74, 21, -102 \| 34×16×30)` | `280` | `180s` (3m) | Memicu ledakan api besar saat HP 0. Tap: fokus tangki propelan |
| 11 | **Regolith Plant** | `(-41, 22, -105 \| 26×20×22)` | `300` | `180s` (3m) | Cerobong berhenti mengepulkan uap. Tap: semburan uap pabrik |
| 12 | **Container Yards (×2)** | Yard A `(120,24,92)` + Crane; Yard B `(120,20,20)` | `250` | `120s` (2m) | *Tower Crane* berhenti sementara. Tap: fokus logistik |
| 13 | **Transit Station** | `(-1, 26, 143 \| 36×26×10)` | `280` | `120s` (2m) | Kereta melambat menjadi `7 u/s` saat melewati stasiun. Tap: fokus stasiun |
| 14 | **Perimeter Turrets (×2)** | Pos Utara `(35, 16, -68)` & Pos Barat `(-72, 16, 65)` | `240` | `150s` (2.5m) | Turret pertahanan berhenti menembak hingga selesai dibangun ulang. Tap: fokus turret |

### 7.2 Algoritma Generasi Varian Puing/Rusak Prosedural
Agar tidak perlu memodelkan manual 14 bangunan rusak dan tetap nol aset eksternal, varian **Puing/Rusak** dari tiap `VoxModel` dihasilkan deterministik saat startup melalui pass transformasi voxel:
1. Untuk setiap voxel `(x, y, z, c)` di model `Active` dengan rentang tinggi `[y_min, y_max]`:
   - Hitung tinggi relatif $r_y = (y - y_{\min}) / \max(1, y_{\max} - y_{\min})$.
   - **Hapus Kaca & Lampu:** Jika `PAL[c].class` adalah `Glass` atau `Emissive`, hapus (`0`) 85% di antaranya (sisakan beberapa blok yang diganti `DARK` atau sesekali `LORANGE` membara).
   - **Potong Bagian Atas:** Jika $r_y > 0.38 + 0.28 \cdot \text{hash3}(x/3, 0, z/3)$, hapus voxel kecuali tiang rangka metal tertentu (`METAL`/`PYLON`) agar tampak rangka bangunan yang tersisa.
   - **Hanguskan Permukaan (*Scorch*):** Pada tepi potongan ($r_y > 0.25$), ganti `65%` voxel menjadi `RUBBLE_CHAR`, `DARK`, atau `RUST`.
   - **Tumpukan Puing Bawah:** Tambahkan gundukan puing acak setinggi `1–2` voxel di lantai dasar sekitar reruntuhan (`RUBBLE_CHAR` / `CONC`).

### 7.3 State Machine Modul & Animasi Visual Pekerja Membangun Ulang
Setiap modul menjalankan mesin status eksplisit:
- `Active`: Mesh utuh aktif, *point light* & *emissive* aktif, HP > 0.
- `Damaged` (`0 < HP <= 0.4 * MaxHP`): Tetap memakai mesh utuh, namun muncul **asap hitam naik kontinu** (`1` partikel tiap `0.18s`) + **percikan listrik konslet** (`LORANGE`/`LBLUE` tiap `0.9s`) + bar HP kuning/merah di atas modul.
- `Rebuilding` (`HP == 0`, durasi `cooldown_total = 120..300s`):
  1. **Swap Instan ke Varian Puing:** `active_meshes` disembunyikan, `rubble_meshes` ditampilkan, `point_light` modul dimatikan.
  2. **Ledakan Kehancuran Awal:** 38 partikel puing/api + *PointLight* kilat + *camera shake* `0.35` + suara `explosion`.
  3. **Spawner 2–4 Pekerja Visual (`RebuildWorker`):**
     - Muncul di `2–4` titik keliling radius `module_radius + 3.0`, menempel ke elevasi `groundY(x, z)`.
     - Pekerja bergerak perlahan berganti sudut di sekeliling reruntuhan setiap `4.0–7.0s` (menghadap pusat modul).
     - Memainkan animasi 2-frame mengayun alat las/konstruksi (`6 Hz`) sambil memancarkan **percikan api las (`weld_spark`, warna `WELD_ARC` `0xD8FBFF` → `0xFF9A3C`, gravitasi `18`)** mengarah ke reruntuhan.
     - **Murni Animasi Visual:** Pekerja tidak punya HP, tidak memblokir jalan unit lain, dan tidak bisa diserang musuh.
  4. **Indikator HUD Dunia:** Muncul timer `MM:SS` & bar progres melayang tepat di atas modul rusak.
  5. **Selesai Cooldown (`remaining <= 0.0`):**
     - Pekerja menghilang dengan kepulan debu putih kecil.
     - `rubble_meshes` diganti kembali ke `active_meshes` dengan **Animasi *Rise-Up* (`1.8s`)**: skala vertikal `scale.y` & posisi bergerak dengan kurva *ease-out* dari `-35%` ketinggian ke `0` + gelombang debu melingkar + kilatan cahaya biru-putih + suara `chime` naik.
     - HP pulih ke `100%` (`Active`).

### 7.4 Spesifikasi Voxel Detail 14 Struktur Base
Setiap modul dibangun deterministik sebagai `VoxModel` independen di atas ketinggian dasar `B = 14` (kecuali lantai tambang `B - 9 = 5`):
1. **Habitat Cluster:** 4 kubah `GLASS` berusuk `WHITE` dengan cincin pada `50%` & `85%` tinggi kubah, inti lampu `LWARM`, lampu puncak `LWHITE`/`LRED`, airlock `WHITE`/`DARK` + `LBLUE`, dan 3 terowongan penghubung `r = 3` beratap strip `LCYAN`.
2. **Command Tower:** Fondasi `17×6×17` berstrip `LBLUE`, 4 pilar sudut, kolom inti silinder `r = 3` hingga `B + 34`, dek observasi silinder `r = 8..9` pada `B + 35..42` berkaca `LBLUE`, antena `B + 43..52`, puncak beacon merah kedip di `(10.5, B+53.5, -9.5)`.
3. **Greenhouses (×3):** Silinder setengah lengkung `hl = 13, r = 5` berusuk `WHITE` tiap `4` voxel + kaca `GGLASS`, bedengan `SOIL` dengan tanaman `LEAF`/`LEAF_D`, serta strip lampu `LMAG` (`0xFF5CE6`) dinamis di puncak atap yang dapat di-toggle.
4. **Rover Garage:** Bangunan `[-30..10, 108..128]` tinggi `12`, 3 gerbang masuk (`x = -24, -12, 0`), garis peringatan `YELLOW`/`DARK` pada `y = B + 8`, antena atap + beacon `LRED`.
5. **Launch Pad & Gantry:** Landasan lingkaran `r = 26` (`CONC`/`CONC_L`, target `YELLOW`, cincin `LWHITE` 24 titik), lubang buang asap pusat, dan menara gantry rangka `RED` di `(132, -70)` setinggi `43` voxel + lengan akses `LMETAL` + beacon `LWHITE`.
6. **Hopper Pads A & B:** Landasan lingkaran `r = 9` bermarka huruf `"H"` warna `YELLOW` dikelilingi 8 lampu perimeter `LBLUE`.
7. **Propellant Farm:** 6 tangki silinder (`x ∈ {63, 74, 85}`, `z ∈ {-110, -94}`) berujung kubah `r = 3`, sabuk bergantian `BLUE`/`ORANGE`, lampu atas `LGREEN`, dan jaringan pipa `PIPE` menuju Launch Pad.
8. **Solar Farm:** Grid `4×6` panel surya miring (`SOLAR`/`SOLAR_L`) + jalur pipa `PIPE` + 2 tiang lampu.
9. **Fission Reactor:** Bangunan utama `(-112, 102)` dengan menara inti `r = 5` bersinar `LBLUE_D` berdenyut (`1 + 0.35 * sin(t * 3)`), 4 panel radiator `WHITE`/`RED`/`LORANGE` di `x = -137`, dan jaringan pipa pendingin.
10. **Regolith Plant & Mining Crater:** Pabrik `[-52..-30, -114..-96]` + silo + cerobong `B + 28` (`LORANGE`), konveyor miring dari bibir kawah `(-72, -90)` ke atap pabrik, gantry pemuatan di atas rel `y = 31..33`, dan kawah tambang `(-95, -85)` di kedalaman `B - 9`.
11. **Container Yards (×2) & Crane:** Tumpukan peti kemas acak deterministik (7 warna `CONT`), ditambah **Tower Crane** di `(120, 14, 90)` setinggi `32` voxel dengan `jib`, `trolley`, `cable`, dan peti kemas `TEAL` bergerak terus-menerus.
12. **Transit Station:** Stasiun selatan `[-18..15, 140..146]` setinggi `23` voxel dengan strip lampu `LYELLOW` & tiang `LWHITE`.
13. **Orbital Rail Loop & Street Strips:** Rel melayang `y = 29..30` bertepi `LCYAN` tiap 6 langkah dan pilar `PYLON` tiap 13 langkah; lampu jalan `LBLUE` tiap 9 langkah + 12 tiang lampu (`mast`) & 14 peti logistik di plaza.
14. **Perimeter Turrets (×2):** Dudukan beton `5×3×5` warna `CONC`/`DARK` + leher berputar `METAL` + laras kembar `LMETAL` berujung `ALLY_GLOW` di pos Utara `(35, 14, -68)` dan pos Barat `(-72, 14, 65)`.

---

## 8. Integrasi TikTok Live Real-Time (Full Android & iOS)

### 8.1 Arsitektur Konektor WebCast Rust & Trait Pluggable
Karena game berjalan **100% di Android & iOS tanpa Desktop**, modul `src/live/` menjalankan koneksi langsung ke ruang Live TikTok melalui async Tokio runtime di background thread:

```rust
pub enum LiveConnectionState {
    Disconnected,
    Connecting { username: String },
    Connected { username: String, room_id: String },
    Reconnecting { attempt: u32, next_retry_secs: u64 },
    Error { reason: String },
}

pub struct ViewerChatEvent {
    pub viewer_id: String,
    pub display_name: String, // "@username"
    pub text: String,
    pub timestamp_ms: u64,
}
```

1. **Trait Modular (`LiveCommentSource`):**
   - Implementasi utama memakai **`tiktok-live-connector-rust`** (`0.2.0`) yang mengandalkan **`tokio` + `tokio-tungstenite` (`rustls-tls-webpki-roots`) + `reqwest` (`rustls-tls`) + `prost`**.
   - Penggunaan **`rustls`** (bukan OpenSSL) wajib dipertahankan agar kompilasi silang ke `aarch64-linux-android` dan `aarch64-apple-ios` bersih tanpa dependensi library C sistem (`piratetok-live-rs` `0.5.0` default memakai `native-tls`, sehingga jika dipakai sebagai adapter direct-WebCast wajib dialihkan ke `rustls`).
   - Implementasi cadangan opsional membungkus adaptor direct-WebCast `rustls` di balik trait `LiveCommentSource`.
2. **Alur Koneksi oleh Host:**
   - Di panel koneksi (muncul saat setup awal atau dari menu Pause), Host mengetik **`@username` akun TikTok yang sedang Live** (tersimpan otomatis di `SaveState` agar tidak perlu mengetik ulang).
   - Game mencoba terhubung ke room live secara langsung. Jika jaringan seluler/Wi-Fi HP putus sementara, supervisor melakukan *reconnect* otomatis dengan backoff `2s → 4s → 8s → 16s → max 30s` tanpa membekukan rendering 3D.

### 8.2 Katalog Perintah Komentar Penonton & Aturan Balancing
Hanya **komentar teks** yang dibaca (tanpa mekanik gift/like/follow). Pencocokan bersifat *case-insensitive*, memeriksa token kata pertama atau kata kunci yang diawali `!` (atau perintah teks singkat yang dikonfigurasi Host):

| Perintah Komentar | Kubu | Efek di Arena LUNA-7 | Cooldown Per Penonton | Batas Aktif Bersamaan |
| :--- | :--- | :--- |---:|---:|
| `!ufo` / `!alien` | **Musuh** | Spawn **UFO Penonton** di langit dengan laser ke struktur aktif | `10s` | Maks `6` UFO |
| `!serang` / `!robot` | **Musuh** | Spawn **Raider Bot** di pinggir zona pangkalan menuju modul | `6s` | Maks `12` Bot |
| `!pembajak` / `!rovermusuh` | **Musuh** | Spawn **Hijacker Rover** berkecepatan tinggi di jalan lingkar | `8s` | Maks `5` Rover Musuh |
| `!meteor` | **Musuh** | Jatuhkan **1 Meteor Terarah** menghantam dekat struktur aktif (`45 dmg`) | `12s` | Maks `4` per 3s |
| `!bantu` / `!astronot` | **Sekutu** | Spawn **Astronot Pembela** keluar dari Habitat mencegat musuh darat | `6s` | Maks `10` Astronot Sekutu |
| `!drone` | **Sekutu** | Panggil **Guardian Drone** selama `45s` mengawal modul diserang | `10s` | Maks `4` Guardian Drone |
| `!perbaiki` / `!repair` | **Sekutu** | Percepat **12 detik** cooldown *Auto-Rebuild* modul paling rusak | `15s` | — |
| `!badai` | **Event** | Memicu **Badai Debu** selama `20s` (cooldown global `90s`) | `30s` | `1` event aktif |
| `!blackout` | **Event** | Memicu kedip mati listrik base selama `8s` (cooldown global `75s`) | `30s` | `1` event aktif |

### 8.3 Antrean Backpressure, Anti-Spam Rate Limiter, & Nameplate Pool
Agar HP Android/iOS tidak pernah *drop FPS* atau kehabisan memori meskipun ratusan penonton mengirim komentar secara bersamaan:
1. **Bounded Channel (`capacity = 512`):** Jika pesan masuk melebihi kapasitas buffer selama lonjakan chat ekstrem, pesan terlama di antrean digeser keluar (*drop oldest*) agar tidak menumpuk di RAM.
2. **Per-Viewer Cooldown Map (`LruMap` maks `2.048` entri):** Menyimpan `last_command_time` tiap `viewer_id`. Map berkapasitas tetap (*fixed-capacity ring/LRU*) sehingga pemakaian RAM tidak pernah membesar walaupun 100.000 penonton unik ikut berkomentar selama 24 jam!
3. **Global Spawn Cap (`MAX_VIEWER_UNITS = 32` pada Balanced, `20` pada Marathon):** Jika arena sudah penuh `32` unit penonton, perintah baru dari chat masuk ke *waiting queue* berdurasi singkat (`max_wait = 10s`) dan muncul segera begitu ada unit musuh/sekutu yang kalah atau habis masa aktifnya.
4. **Fixed Nameplate Pool (`32` slot UI):** Nameplate nama `@username` di atas kepala unit tidak membuat entitas teks atau tekstur GPU baru per komentar. Game menggunakan **32 slot UI/text pre-allocated** yang diproyeksikan ke koordinat layar 2D (`camera.world_to_viewport`), lalu cukup di-assign teks & warna badge kubu (**Merah `#FF3B4E`** untuk Musuh, **Hijau-Toska `#2EFFB2`** untuk Sekutu).

### 8.4 Normalisasi Komentar Unicode & Ketahanan Sesi Live
- **Sanitasi Teks Komentar:** Spasi berlebih, emoji, dan karakter kontrol dibersihkan aman pada batas *UTF-8 char* (`chars().take(16)`) tanpa pernah memotong di tengah multi-byte UTF-8 (anti-panic). Nama yang kosong setelah sanitasi diganti `"@viewer"`.
- **Fallback Glyph Font Mobile:** UI memakai font dengan dukungan ASCII + Latin lengkap; karakter non-Latin/emoji langka yang tidak ada di glyph atlas diabaikan atau diganti aman agar tidak memicu pembengkakan *glyph texture atlas* selama 24 jam.
- **Deteksi Sesi Live Berakhir/Restart:** Jika streamer TikTok mematikan live sebentar lalu menyalakan live ulang dengan `@username` sama, konektor otomatis mendeteksi status `RoomEnded` dan polling ringan tiap `15s` untuk kembali tersambung otomatis begitu siaran baru aktif.

---

## 9. Desain Unit Voxel, Navigasi, Animasi, & Pertempuran Infinity

### 9.1 Kurva Catmull-Rom + Arc-Length LUT
- `CatmullRomCurve` tertutup (*centripetal/uniform tension `0.5`*) dibangun untuk `roadCurve` (13 titik) dan `trackCurve` (11 titik).
- Disampel ke **Lookup Table Panjang Busur Seragam** (mis. `512` segmen jarak sama) agar kecepatan rover dan kereta orbital konstan di tikungan tajam maupun trek lurus.

### 9.2 Graf Navigasi Darat (26 Node, 10 Doors, 13 Obstacles, BFS + Liang-Barsky)
- **26 `NODES` Koordinat `(x, z)`:**
  `(-40,3), (-1,38), (-44,67), (-79,32), (10,3), (40,58), (40,72), (40,86), (-10,104), (40,27), (-30,75), (0,75), (-62,72), (-5,30), (25,45), (-5,-8), (30,5), (-70,10), (-76,55), (62,45), (-20,90), (20,88), (70,100), (-60,-12), (30,-25), (-30,-10)`
- **10 `DOORS` (Indeks `0..=9`):** Titik pintu kubah, menara, rumah kaca, dan garasi.
- **13 `OBST` Kotak Halangan `[x0, z0, x1, z1]`:**
  `[-50,10,-30,30], [-28,28,-8,48], [-53,41,-35,59], [-71,23,-53,41], [-34,25,-24,33], [-37,41,-25,47], [-57,22,-45,30], [1,-19,19,-1], [43,52,71,64], [43,66,71,78], [43,80,71,92], [-31,107,11,129], [36,11,44,19]`
- Saat startup, seluruh pasangan simpul dengan jarak `< 95` diuji dengan **Liang-Barsky Segment-AABB Test** (`margin = 1.0`) terhadap `OBST`; sisi yang bebas halangan masuk ke graf adjacency untuk pencarian rute terpendek **BFS**.

### 9.3 Blueprint Model & Animasi Unit Pangkalan (9 Entitas Bawaan)

| Entitas | Spesifikasi Model Voxel | Animasi & Perilaku |
| :--- | :--- | :--- |
| **Astronot Base (×10 awal)** | 4 frame pre-built (`Stand`, `Step-L`, `Step-R`, `Wave`) per 5 warna aksen (`ORANGE`, `BLUE`, `RED`, `GREEN`, `TEAL`); visor `VISOR`, backpack `LGREEN`. | Berjalan BFS antar pintu (`3.2..4.4 u/s`), masuk kubah (`4..9s`), melambai ke kamera saat di-tap (`2.4s`). |
| **Rover Patroli** | Badan putih beraksen + `GLASS` kabin + lampu depan `LWHITE` & belakang `LRED` + 4 *child mesh* roda di `(±3, 1.5, ±2)`. | Berjalan sepanjang `roadCurve` (`9..12 u/s`), roda berputar `speed * dt / 1.5`, patroli garasi 2 putaran (`GARAGE_IN=(-21,B,120)`, `GARAGE_OUT=(-21,B,103)`, `ROAD_ENTRY=(-10,B,96)`). |
| **Kereta Orbital (7 Gerbong)** | 1 lokomotif (`ORANGE`+`LBLUE`+`LYELLOW`) + 6 gerbong muatan regolit (`METAL`/`LMETAL`+`REG_L`). | Mengelilingi `trackCurve` pada `y = 31` dengan jarak antar gerbong `12.0 / track_len`, kecepatan `15 u/s` (`cruise`) atau `24 u/s` (`express`). |
| **Roket & Booster** | Silinder kerucut tinggi `32` voxel (`WHITE` + pita `ORANGE` + puncak `RED`), 4 sirip, lampu `LRED`. | State: `OnPad` → `Ignite (2.2s)` → `Ascend (a=22 u/s², y>420)` → `Gone (9s)` → `Descend (14s, ease-out 1-(1-t)^2.2)` ke `(110, B+1, -70)`. |
| **Hopper** | Kotak `LMETAL` + sabuk `ORANGE` + kaca kabin + 4 kaki pendaratan + nozzle `LORANGE`. | Melompat parabolik antar `HPADS` `(60.5,B,-39.5)` ↔ `(-117.5,B,-41.5)` dalam `7s`: tinggi `sin(t*PI)*46`, miring `-sin(t*2*PI)*0.12`, thruster menyala di `t<0.22 || t>0.78`. |
| **Drone Pengintai** | Rangka `DARK` + 4 rotor `LMETAL` + indikator `LGREEN`/`LRED`. | Mengorbit menara di `r = 28`, `y = B + 46 + sin(t*2.3)*4`, miring `0.25 rad` + membantu tembak musuh terdekat. |
| **Tower Crane** | `Jib` (`YELLOW`, panjang 22) → `Trolley` (`z = 13+sin(t*0.25)*7`) → `Cable` (`scale.y = 5+max(0,sin(t*0.4))*14`) → `Container` (`counter-rot Y`). | Bekerja otomatis di Container Yard A saat Yard A `Active`. |
| **Radar Dishes (×2)** | Piringan parabola `16×16` di `(40,15)` dan `(-64,-38)`. | `Yaw` berputar terus `0.18 * dir rad/s`, `Tilt` mengangguk `-0.55 + sin(t*0.35)*0.25`. |
| **Mining Robot** | Badan kuning beroda rantai + lengan penggali berayun di dasar kawah `(-95, B-9, -85)`. | Mengitari `r = 5.5`, lengan menggali `-0.3 - |sin(t*1.4)|*0.7`, memercikkan debu tiap `0.35s`. |

### 9.4 Blueprint Model, AI, & Animasi Unit Penonton

Setiap unit yang lahir dari komentar TikTok membawa komponen `ViewerOwner { display_name, faction }` dan billboard `@username`:

1. **UFO Penonton (`!ufo` — Musuh Udara):**
   - **Model Voxel:** Piringan `11×3×11` (`UFO_HULL`), kubah kokpit atas `GLASS`, cincin bawah 8 titik `UFO_GLOW` ungu berputar, proyektor sinar di bawah.
   - **Gerakan & Animasi:** Terbang di ketinggian `y = B + 26..36`, melayang naik-turun (`sin(t*3.2)*1.5`), berputar perlahan, dan miring `0.18 rad` ke arah gerak.
   - **AI Serang:** Memilih modul `Active` terdekat → terbang hingga jarak `18–26` → `LockOn (0.6s)` (cincin ungu membesar) → menembakkan **sinar/bolt laser ungu** (`16 dmg` per tembakan tiap `2.0s`). **HP:** `120`, **Speed:** `16 u/s`.
2. **Raider Bot (`!serang` — Musuh Darat):**
   - **Model Voxel (4 Frame):** `Stand`, `Step-L`, `Step-R`, `Shoot` — badan `ENEMY_ARMOR`, pelat bahu `ENEMY_RED`, visor menyala `ENEMY_VISOR`, meriam lengan kanan.
   - **Navigasi & AI:** Spawn di zona luar pangkalan (`radius 130..150`) dengan *spawn beam*, memakai BFS menuju simpul terdekat modul `Active` atau langsung mengejar astronot pembela dalam radius `24`. Menembak bolt merah (`10 dmg` tiap `1.4s`, jarak `28`). **HP:** `70`, **Speed:** `6.5 u/s`.
3. **Hijacker Rover (`!pembajak` — Musuh Jalan):**
   - **Model Voxel:** Sasis `ENEMY_ARMOR` + pelat `ENEMY_RED` + 4 roda berputar + lampu sirine atap berkedip bergantian `LRED` & `LBLUE_D` (`6 Hz`).
   - **Gerakan & AI:** Melaju kencang di `roadCurve` (`19 u/s`) mengeluarkan asap gelap dan menembaki modul terdekat dalam radius `38` (`12 dmg` tiap `1.6s`). **HP:** `95`.
4. **Astronot Pembela (`!bantu` — Sekutu Darat):**
   - **Model Voxel (4 Frame):** Seperti astronot pangkalan namun memakai aksen `TEAL`/`GREEN` dan strip visor/lampu dada `ALLY_GLOW` (`0x38FFBE`) + pistol energi kecil di lengan kanan.
   - **AI:** Keluar dari pintu Habitat, memakai BFS mengejar Raider Bot / Hijacker Rover terdekat, menembak bolt plasma toska (`14 dmg` tiap `1.1s`, jarak `26`). **HP:** `85`, **Lifetime maks:** `120s`.
5. **Guardian Drone (`!drone` — Sekutu Udara):**
   - **Model Voxel:** Mirip Drone Pengintai dengan 4 rotor + lampu `ALLY_GLOW`.
   - **AI:** Mengorbit modul yang sedang diserang atau memiliki HP terendah (`r = 14`, `y = B + 22`), menembak cepat (`10 dmg` tiap `0.7s`, jarak `48`) ke UFO dan Raider Bot. **HP:** `90`, **Lifetime:** `45s`.

### 9.5 Sistem Turret Pertahanan Base & Loop Infinity 24 Jam
- **2 Perimeter Turret + Turret Command Tower:** Memiliki pangkal statis + **kepala meriam berputar (`Yaw` & `Pitch` tracking)** yang membidik musuh terdekat dalam jarak `85` (atau target pilihan Host) dan menembakkan bolt `ALLY_GLOW` (`18 dmg` tiap `1.2s`). Saat Reaktor `Rebuilding`, interval tembak melambat `40%` (`1.68s`).
- **Mekanisme Tanpa Kekalahan & Tanpa Kemenangan (*Infinity Loop*):**
  - Tidak ada skor pemenang dan tidak ada kondisi akhir permainan.
  - Jika seluruh modul pangkalan kebetulan rusak bersamaan, pangkalan masuk **"Mode Darurat"** singkat (lampu merah berkedip di menara) hingga modul pertama dengan sisa cooldown terpendek selesai dibangun ulang pekerja visual — lalu pangkalan bangkit kembali secara otomatis!

### 9.6 Blueprint Voxel Grid Eksak Unit Penonton, Turret, & Pekerja Rebuild
1. **UFO Penonton (`11×5×11`, pivot tengah bawah):**
   - Piringan utama cakram `r = 5` (`y = 1..2`, `UFO_HULL`), cincin bawah 8 voxel neon `UFO_GLOW` (`y = 0`, radius `4`), kubah kokpit atas `r = 2.5` (`y = 3..4`, `GLASS`), proyektor tengah bawah `(0, 0, 0)` warna `ENEMY_VISOR`.
2. **Raider Bot (`5×8×4`, 4-Frame Pre-Built):**
   - Kaki `[-1,0..2]` & `[1,0..2]` dengan 4 frame animasi langkah/tembak identik struktur kaki Astronot; torso `[-1..1, 3..5, -1..1]` (`ENEMY_ARMOR`) + pelat bahu `ENEMY_RED`; kepala `[-1..1, 6..7, 0..1]` bervisor garis `ENEMY_VISOR`; lengan kanan memegang laras meriam memanjang 2 voxel ke depan (`z = +2`) di `Frame 3 (Shoot)`.
3. **Hijacker Rover (`5×6×7` + 4 Roda):**
   - Sasis `ENEMY_ARMOR` + pelat samping `ENEMY_RED` + kaca depan gelap + lampu depan `ENEMY_VISOR` + 2 blok sirine atap (`(-1, 5, 0)` & `(1, 5, 0)`) yang materialnya bergantian `LRED` / `LBLUE_D` setiap `0.16s`.
4. **Rebuild Worker (`5×8×4`, 2-Frame Pengelasan):**
   - Badan astronot teknisi `WHITE`/`BUILDER_VEST` (`0xFFB82E`), visor `VISOR`, lengan kanan mengangkat batang alat las `METAL` berujung `WELD_ARC` yang mengayun maju-mundur pada `Frame A`/`Frame B` (`6 Hz`).
5. **Defense Turret (`5×6×5` Base + Head Pivot):**
   - Child node `Head` berotasi `Yaw` tak terbatas & `Pitch ∈ [-0.25, 1.15] rad` pada kecepatan maksimum `3.2 rad/s`, dilengkapi laras kembar `LMETAL` sepanjang `5` voxel dengan ujung emisi `ALLY_GLOW`.

### 9.7 Tabel Parameter Tempur, Proyektil, & Hitbox Tabrakan

| Penembak | Kecepatan Bolt | Damage | Jarak Max | Cooldown Tembak | Warna Emisi Bolt | Radius Hitbox Target |
| :--- |---:|---:|---:|---:| :--- |---:|
| **UFO Penonton** | `55 u/s` | `16` | `55` | `2.0s` | `UFO_GLOW (0xB84DFF)` | `r = 5.5` |
| **Raider Bot** | `45 u/s` | `10` | `28` | `1.4s` | `ENEMY_VISOR (0xFF2442)` | `r = 2.5` |
| **Hijacker Rover** | `50 u/s` | `12` | `38` | `1.6s` | `LRED (0xFF4040)` | `r = 4.0` |
| **Meteor Terarah** | `260 u/s` | `45` (AoE `r=14`) | — | — | `LYELLOW (0xFFE066)` | Titik impak |
| **Astronot Pembela** | `52 u/s` | `14` | `26` | `1.1s` | `ALLY_GLOW (0x38FFBE)` | `r = 2.2` |
| **Guardian Drone** | `62 u/s` | `10` | `48` | `0.7s` | `LBLUE (0x63D8FF)` | `r = 2.5` |
| **Defense Turret** | `75 u/s` | `18` | `85` | `1.2s` (`1.68s` blackout) | `LCYAN (0x2EF1E0)` | — (modul HP) |
| **Klik Serang Host** | `90 u/s` | `35` | `180` | `0.4s` | `LWHITE (0xFFFFFF)` | Prioritas musuh |

---

## 10. Spesifikasi Efek Visual (VFX), Partikel GPU, Pencahayaan, & Cuaca

### 10.1 Pool Partikel GPU Instanced Ring-Buffer (Zero Allocation)
- **1 alokasi pool tetap** saat inisialisasi: `1.800` kubus pada profil *Mobile Default* (`1.000` pada profil *Live Marathon*).
- Indeks berputar `next = (next + 1) % capacity` → **O(1)** dan **0 alokasi heap** selama 24 jam.
- Parameter tiap partikel: `(pos, vel, life, max_life, size, gravity, stretch, color_rgb)`.
- **Mode *Stretched* (`stretch > 0`):** Kubus berorientasi searah vektor `vel` dengan skala `(s * 0.6, s * 0.6, s * stretch)` untuk api roket, proyektil laser cepat, dan ekor meteor.

### 10.2 Katalog Efek Tempur, Spawn Beam, Hit-Flash, & Camera Shake
1. **Projectile Pool (`256` slot) & Laser Beam Pool (`16` slot):**
   - Peluru & sinar laser memakai pool entitas pre-allocated (diaktifkan/disembunyikan tanpa `spawn`/`despawn` memori baru).
   - Setiap tembakan memunculkan **Muzzle Flash** (`3` partikel terang, `life = 0.12s`) di ujung laras/UFO dan percikan benturan (`6–10` partikel) saat mengenai target.
2. **Spawn Beam Penonton (`0.55s`):**
   - Saat komentar penonton memunculkan unit baru, kolom cahaya tipis vertikal (`height = 48`, warna merah untuk musuh / toska untuk sekutu, radius menyusut `2.4 → 0.0`) muncul tepat di titik lahir disertai `14` partikel debu cincin bawah.
3. **Hit-Flash (`0.12s`):**
   - Unit atau bangunan yang terkena tembakan berkedip terang sesaat (warna *tint/emissive* putih-merah selama `120 ms`), menggunakan material handle cadangan atau instance parameter — **tanpa kloning material per tembakan**.
4. **Trauma-Based Camera Shake:**
   - Setiap ledakan besar menambah nilai `trauma ∈ [0.0, 1.0]` (`+0.35` saat modul hancur, `+0.45` saat meteor besar jatuh di dekat kamera).
   - Getaran dihitung dari `shake = trauma * trauma * max_offset` menggunakan dua gelombang frekuensi tinggi yang cepat mereda (`trauma = (trauma - dt * 2.2).max(0.0)`), menjaga layar tetap nyaman dilihat penonton stream.
5. **Ledakan Modul & *Power Surge Ripple*:**
   - Ledakan modul memancarkan `38` partikel api/puing bergravitasi (`gravity = 22`) + kilat `PointLight` sesaat.
   - Reaktor *Power Surge* atau sentuhan Host memancarkan cincin energi biru meluas (`28` partikel) di atas modul.
6. **Dust Ripple Sentuh Tanah:** Klik/tap permukaan bulan memancarkan `40` partikel melingkar radial kecepatan `11 u/s`, `gravity = 3`.

### 10.3 Siklus Siang/Malam 240s, Dynamic PointLights, Hujan Meteor, & Badai Debu
- **Siklus Hari (`DAY_LEN = 240.0s`):** Menggunakan jam arena `f64` yang dimodulus rapi agar tidak pernah kehilangan presisi walau berjalan 24+ jam.
- Matahari (`DirectionalLight`) berotasi penuh; faktor siang `day = smoothstep((dir.y + 0.05) / 0.24)`. Saat malam tiba, intensitas `PointLight` pangkalan naik `0.35 → 1.40` agar bangunan bersinar hangat kontras dengan efek laser & percikan api.
- **Planet Bumi:** Terbit dan tenggelam seiring fase hari (`y = 8 + 150 * max(0, sin((phase + 0.42)*2π))`) dan berotasi perlahan.
- **Hujan Meteor & Badai Debu:** Dapat terjadi otomatis berkala (atau lewat `!meteor` / `!badai` / tombol Host). Badai debu menggeser kerapatan `FogExp2` (`0 → 0.0036`), mewarnai langit kecokelatan, meredupkan matahari 60%, dan meniup partikel debu dari arah barat (`vx = 28..48`).

### 10.4 Pipeline Pencahayaan, Shadow Frustum, & Material Hit-Flash Mobile `wgpu`
- **DirectionalLight (Matahari):** Frustum bayangan ortografik `[-215..215, -215..215]`, `near = 50.0`, `far = 1300.0`, `shadow_depth_bias = 0.0006`, `shadow_normal_bias = 0.7`, menargetkan titik `(0, 10, 0)` pada radius orbit `520`.
- **Hemisphere / Ambient Fill:** Interpolasi warna langit dari malam `(0.45, 0.55, 1.0)` ke siang `(0.56, 0.70, 1.0)` dengan intensitas `0.16 → 0.66`.
- **14 PointLight Pre-Allocated (Nol Spawn Lampu Dinamis Saat Runtime):**
  - `10` lampu struktur tetap (Command Tower, Habitat, Garage, Launch Pad, Solar Farm, Reactor, Regolith Plant, Mining Crater, Transit Station, + `1` flash ledakan bersama `range = 60` yang dipindah-pindahkan posisinya) + `3` lampu grow-light rumah kaca (`0xFF5CE6`, `range = 26`).
  - Pembatasan ketat maks `14` PointLight sekaligus menjaga performa fragment shader di GPU tile-based Android & iOS.
- **Zero-Alloc Hit-Flash Material:** Saat startup, siapkan `1` handle `StandardMaterial` khusus *Hit-Flash* (`emissive = LinearRgba::rgb(4.0, 1.2, 1.2)`). Saat entitas terkena tembakan, cukup ganti handle materialnya selama `0.12s` lalu kembalikan ke handle semula — nol alokasi material baru!

---

## 11. Kontrol Host, Auto Pilot, & Tombol Pause = Save Persisten

### 11.1 Kamera Landscape, Touch Gestures, & Picking Hierarchy
- Kamera perspektif (`FOV = 50°`) disesuaikan otomatis untuk **rasio layar miring (*Landscape*)**.
- Interpolasi eksponensial mulus `k = 1.0 - 0.0008_f32.powf(dt)` untuk `target`, `theta`, `phi ∈ [0.06, 1.56]`, dan `dist ∈ [5.0, 900.0]`, dengan batas lantai `camera.y >= -56.0`.

| Input Sentuh (Android & iOS) | Aksi |
| :--- | :--- |
| **1-Jari Geser (*Drag*)** | Orbit kamera mengelilingi arena (otomatis men-pause Auto-Director sebentar agar Host bebas mengarahkan) |
| **2-Jari Cubit (*Pinch*)** | Zoom in/out (`5.0..900.0`) |
| **2-Jari Geser (*Pan*)** | Menggeser fokus kamera di bidang pandang |
| **Ketuk (*Tap*, gerak < 10 px)** | Raycast berjenjang: **1) Musuh/Sekutu** (tembak serangan Host pada musuh / follow sekutu) → **2) Hitbox Struktur** (aksi cepat / info HP) → **3) Tanah** (*dust ripple* + geser kamera) |
| **Ketuk Ganda (*Double-Tap*)** | Reset sudut pandang utama Landscape (`target = (0, 10, -6)`, `theta = 0`, `phi = 1.25`, `dist = 195`) |

### 11.2 Auto Pilot: Auto-Director Kamera & AI Pertahanan Base
- **Auto-Director Kamera (Jarak Menengah Landscape `dist ~70–130`):**
  - Menghitung skor ketertarikan tiap zona setiap `2.5s`:
    - Prioritas tertinggi: Modul sedang diserang UFO/musuh atau baru saja meledak (`dist ~85–115`).
    - Prioritas berikutnya: Spawn baru unit penonton (`flyTo` halus `dist ~75–100`) atau modul yang sedang dikelilingi pekerja rebuild (`dist ~70–95`).
    - Saat tenang: Mengorbit pelan kereta orbital, roket meluncur, atau *establishing shot* luas (`dist ~130–165`).
  - Jika Host menyentuh layar untuk menggeser kamera manual saat `Auto Pilot` aktif, kamera otomatis masuk masa **Host Override (`8s`)** sebelum kembali mengikuti Auto-Director.
- **Auto-Defense AI:** Turret, drone, rover patroli, dan astronot pangkalan otomatis membidik ancaman terdekat; saat banyak musuh darat menumpuk di sekitar landasan atau HP modul kritis, Auto Pilot dapat mengirim patroli rover atau meluncurkan roket secara berkala.

### 11.3 Spesifikasi Atomic SaveState (`PAUSE = SAVE`)
Menekan tombol **Pause** (atau saat aplikasi pindah ke background) langsung membekukan seluruh update `dt` arena **dan menyimpan file `luna7_save.bin` secara atomik** (`tulis ke luna7_save.tmp` → `flush/sync` → `rename ke luna7_save.bin`) dengan header versi & checksum `CRC32`:

```rust
pub struct SaveStateV1 {
    pub magic: [u8; 4],            // b"LN7S"
    pub version: u16,              // 1
    pub saved_unix_secs: u64,
    pub tiktok_username: String,   // akun live terakhir
    pub autopilot_on: bool,
    pub lights_on: bool,
    pub day_phase: f32,            // 0.0..1.0
    pub weather_storm_rem: f32,
    pub weather_meteor_rem: f32,
    pub camera_target: [f32; 3],
    pub camera_orbit: [f32; 3],    // theta, phi, dist
    pub modules: Vec<SavedModule>, // id, hp, state (Active/Rebuilding), cooldown_rem_secs
    pub viewer_units: Vec<SavedViewerUnit>, // jenis, owner_name, pos, hp, remaining_life
}
```
- **Resume Tanpa Kehilangan Progres:** Saat game dibuka ulang atau tombol **Resume** ditekan, seluruh HP modul, sisa cooldown menit pekerja rebuild, unit penonton aktif, waktu hari, dan koneksi `@username` dipulihkan persis seperti sebelum Pause.
- **Silent Checkpoint Otomatis:** Selain saat tombol Pause ditekan, game juga menulis checkpoint otomatis ke penyimpanan lokal setiap `300` detik (`5 menit`) di background thread agar aman bila baterai HP habis mendadak.

---

## 12. Sistem Audio Prosedural DSP 100% Pure Rust

Seluruh audio disintesis secara matematis di Rust pada `44.1 kHz` tanpa file `.wav`/`.mp3`, dilengkapi **Mixer Maksimal 16 Voice Bersamaan** (*voice stealing* suara tertua) dan **Soft Clipper / Limiter (`tanh`)** agar speaker HP tidak pecah saat pertempuran ramai:

| ID Suara | Resep Sintesis DSP Rust | Pemicu |
| :--- | :--- | :--- |
| `hum` | Sinus `55 Hz` + harmonik `110 Hz` (amplitudo 0.3) dimodulasi LFO `0.25 Hz`, *looping* | Latar mesin base (hening saat Pause) |
| `click` | Burst *short sine sweep* `680→220 Hz` (`35 ms`) + *transient noise* | Ketuk tombol HUD / impak ringan |
| `chime` | Dua sinus harmonik (`523 Hz` + `784 Hz`) *exponential decay* (`0.6s`) | Tap tanah (*dust ripple*) & modul selesai *rebuild* |
| `launch` | *White/pink noise* lewat *biquad low-pass filter* cutoff naik `120→900 Hz` + sub-bass `48 Hz` (`2.8s`) | Peluncuran roket |
| `whoosh` | *Band-pass filtered noise* frekuensi sweep turun `1600→260 Hz` (`0.65s`) | Meteor melintas di langit |
| `hopper` | *Filtered noise* + pulsa sub-bass `72 Hz` (`0.8s`) | Wahana hopper lepas landas/mendarat |
| `horn` | Dual-tone `340 Hz` + `425 Hz` *triangle-square soft* (`0.28s`) | Tap rover / kereta orbital |
| `laser` | *Sawtooth/sine pitch drop* cepat `1100→190 Hz` (`0.16s`) | Tembakan UFO, turret base, & bot |
| `explosion` | Sub-bass `90→28 Hz` + *low-pass noise burst* decay `0.75s` | Modul base hancur / UFO meledak / impak meteor |
| `weld_spark` | Mikropulsa noise *high-pass* (`3.5 kHz`, `25 ms`) berbunyi acak pelan | Percikan las pekerja *rebuild* (saat kamera dekat) |
| `alarm` | Dua pulsa *sine* lembut `520 Hz` (`0.18s` on, `0.25s` off) | Mode darurat / modul utama kritis |

---

## 13. Desain UI/HUD Landscape Live TikTok & Manajemen Perangkat Mobile

### 13.1 Tata Letak HUD Landscape, Safe-Area, & Keterbacaan Stream
Game **dikunci pada layar miring (*Landscape*)** agar pangkalan terlihat lebar (`≥ 85%` layar bebas untuk arena 3D):
- **Margin *Safe-Area* Otomatis:** Membaca inset *notch / Dynamic Island / gesture bar* di sisi kiri, kanan, atas, dan bawah.
- **Pojok Kiri Atas (Panel Live TikTok):**
  - Badge status koneksi: titik **Hijau (`LIVE · @akun`)** / **Kuning (`RECONNECTING`)** / **Abu (`OFFLINE`)** + tombol buka pengaturan `@username`.
  - **Ticker Mini 3 Baris:** Menampilkan 3 perintah penonton terbaru (mis. `🔴 @andi: !ufo`, `🟢 @sinta: !bantu`).
- **Pojok Kanan Atas (Kontrol Host — Minimal Target Sentuh `48×48 dp` / `44×44 pt`):**
  - Tombol besar **`PAUSE / SAVE`** (berubah jadi **`▶ RESUME`** saat terjeda).
  - Toggle **`AUTO PILOT: ON / OFF`**.
  - Tombol **`AUDIO`** & **`SETTINGS`** (atur profil *60 FPS* vs *Marathon 30 FPS*, durasi cooldown, daftar perintah).
- **Pojok Kiri Bawah (Status Kesehatan Modul Rusak):**
  - Hanya muncul ringkas jika ada modul dalam fase `Rebuilding` (ikon modul + sisa waktu `MM:SS`) — tidak memenuhi layar saat semua modul sehat.

### 13.2 Arsitektur Stabilitas 24 Jam Nonstop (Anti-Leak, Anti-Drift, & Termal)
Dirancang agar aman berjalan berjam-jam tanpa restart manual:
1. **Zero Heap Growth Over Time:** Partikel (`1.800`), Proyektil (`256`), Laser (`16`), Nameplates (`32`), dan LRU Cooldown Penonton (`2.048`) seluruhnya memakai struktur kapasitas tetap. Penggunaan RAM dan VRAM tetap datar dari jam ke-1 hingga jam ke-24.
2. **Anti-Drift Waktu (`f64` Wrapped Clock):** Jam utama arena memakai `f64` dan sudut animasi periodik selalu dibungkus (`modulo 2π` atau `phase ∈ [0, 1)`) sehingga animasi setelah 24 jam tetap halus persis seperti menit pertama.
3. **Dua Profil Termal Mobile:**
   - **`Mobile Balanced` (Default):** Shadow `2048×2048`, render scale maks `1.5`, partikel `1.800`, maks unit penonton `32`, target `60 FPS`.
   - **`Live Marathon` (Hemat Panas 24 Jam):** Shadow `1024×1024`, render scale `1.0`, partikel `1.000`, maks unit penonton `20`, target `30 FPS`.

### 13.3 Siklus Hidup OS Mobile (Android & iOS Lifecycle)
- **Saat App Masuk Background / Layar Terkunci / Telepon Masuk:**
  1. Segera jalankan **Pause + SaveState atomik**.
  2. Hentikan output stream audio DSP (`hum` & SFX).
  3. Bekukan delta waktu `dt`.
- **Saat App Kembali Aktif (*Resumed*):**
  1. Re-konfigurasi surface `wgpu` mengikuti dimensi Landscape terbaru.
  2. Reset `last_frame_timestamp` untuk mencegah lonjakan `dt`.
  3. Tampilkan overlay **Paused & Saved** agar Host tinggal menekan **`RESUME`** kapan pun siap melanjutkan siaran.

---

## 14. Pipeline Build & Packaging Native (Android & iOS)

Tidak ada build Desktop atau Web — target kompilasi Rust difokuskan murni ke mobile:

### 1. Android (`GameActivity` + `cargo-ndk`)
- **Rust Targets:** `aarch64-linux-android` (utama 64-bit), `armv7-linux-androideabi`, `x86_64-linux-android`.
- **Output:** `libluna7.so` masuk ke `android/app/src/main/jniLibs/<abi>/`.
- **AndroidManifest.xml Wajib:**
  - `android:screenOrientation="sensorLandscape"` (wajib miring).
  - `<uses-permission android:name="android.permission.INTERNET" />` (untuk koneksi WebCast TikTok Live).
  - `android:keepScreenOn="true"` pada surface view agar layar tidak mati saat Live Marathon.
- **Rendering:** `wgpu` memilih **Vulkan** dan otomatis fallback ke **OpenGL ES 3.2** pada perangkat lawas.

### 2. iOS (Xcode + `staticlib`)
- **Rust Targets:** `aarch64-apple-ios` (iPhone/iPad) dan `aarch64-apple-ios-sim`.
- **Output:** `libluna7.a` di-link dalam proyek Xcode di `ios/`.
- **Info.plist Wajib:**
  - `UISupportedInterfaceOrientations`: hanya `UIInterfaceOrientationLandscapeLeft` & `UIInterfaceOrientationLandscapeRight`.
  - `UIIdleTimerDisabled = YES` saat live aktif agar layar iPhone/iPad tidak redup/terkunci otomatis.
  - Link framework sistem Apple: `Metal`, `QuartzCore`, `UIKit`, `CoreAudio`, `AudioToolbox`, `Network`, `Foundation`.

---

## 15. Kontrak Engineering & Standar Mutu Kode

### 15.1 Invarian Mutlak & Langkah Tahap 2

1. **Invarian Mutlak:**
   - **100% Pure Rust Core, 100% Android & iOS:** Dilarang menambah target binary Desktop maupun Web/WASM.
   - **Wajib Landscape (Layar Miring):** Kamera, proyeksi UI, *safe-area*, dan konfigurasi manifest OS selalu terkunci di orientasi Landscape.
   - **Murni Game Live Interaktif:** Seluruh dokumen, penamaan modul, dan teks UI menyebut proyek ini sebagai **game live interaktif (*real-time live game*)** penuh aksi.
   - **Zero Unwrap di Loop Utama & Parser Live:** Setiap data jaringan WebCast Protobuf, file `SaveState`, maupun indeks array wajib ditangani aman tanpa panic.
   - **Zero Per-Frame Allocation pada Hot Path:** Tidak ada alokasi `Vec`/`String`/`Texture` baru di sistem render, partikel, proyektil, nameplate, maupun DSP audio.
   - **Unit Test Wajib (`cargo test --lib`):** Setiap subsistem murni (`math`, `voxel` indexing & AO, *rubble generator*, `curves` LUT, `pathfinding` Liang-Barsky & BFS, `commands` parser, `save` CRC32 round-trip) wajib memiliki unit test yang lolos di setiap tahap.

2. **Langkah Berikutnya (Tahap 2):**
   - Menyiapkan toolchain Rust di lingkungan kerja (`rustc`/`cargo`).
   - Membuat `Cargo.toml` (`cdylib` + `staticlib` + `rlib`), `src/lib.rs`, `src/config.rs`, `src/math.rs`, `src/voxel/palette.rs`, `src/voxel/mod.rs`, `src/voxel/mesher.rs`, dan `src/interaction/camera.rs`.
   - Memverifikasi seluruh logika Tahap 2 dengan unit test sebelum melangkah ke Tahap 3.

### 15.2 Checklist QA & Verifikasi Ketahanan 24 Jam (Tahap 2–6)
- **Tahap 2 (Mesin Voxel & Kamera):** Uji unit indeks chunk koordinat negatif (`div_euclid`/`rem_euclid`), uji `ao[k]` sudut cekung vs cembung, uji diagonal quad flip, uji batas zoom/pitch kamera Landscape.
- **Tahap 3 (Dunia & 14 Modul):** Verifikasi jumlah voxel dunia (`~1.5–2 juta` voxel awal sebelum culling), verifikasi 22 kawah bebas tabrakan pad/jalan, verifikasi swap instan `active_meshes` ↔ `rubble_meshes` tanpa *re-mesh* terrain.
- **Tahap 4 (Tempur, Pekerja, & VFX):** Uji 26-node BFS menemukan jalur bebas tabrakan terhadap 13 `OBST`, uji cooldown rebuild modul 0 → animasi pekerja muncul → timer 0 → modul *rise-up* pulih tanpa crash, uji ring-buffer partikel/proyektil di batas penuh tidak bocor memori.
- **Tahap 5 (Live TikTok, Pause=Save, Audio):** Uji stress parser dengan 1.000 komentar campuran ASCII/Unicode/emoji/spam berturut-turut, uji disconnect/reconnect WebSocket saat jaringan putus, uji **Pause = Save → tutup app paksa → Resume** memulihkan 100% sisa cooldown & HP modul, uji 16-voice audio limiter tanpa clipping.
- **Tahap 6 (Android & iOS Endurance):** Uji APK (`Vulkan` & `GLES3`) dan IPA (`Metal`) dalam mode **Live Marathon** terkunci Landscape selama sesi panjang: pastikan pertumbuhan RAM `< 2 MB/jam`, suhu stabil tanpa drop di bawah target FPS, dan izin `INTERNET` + `keepScreenOn` aktif.
