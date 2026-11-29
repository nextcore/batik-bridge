# 🌉 Batik-Bridge — Universal C-ABI FFI Gateway for Batik-RS

**Batik-Bridge** (`libbatik_bridge.so`) adalah jembatan FFI (*Foreign Function Interface*) universal berbasis C-ABI standar yang menghubungkan runner scripting **Batik-RS** dengan berbagai backend engine Rust (default: **Pakem-RS Core**).

---

## 🌐 Peran & Arsitektur Universal

Batik-Bridge bertindak sebagai **Hardware Abstraction Layer (HAL) untuk Web Engine**:
- Mengisolasi runner `batik-rs` dari kompleksitas dependensi internal engine backend.
- Menangani marshalling memori C-string aman (*null-pointer protection*, *zero-copy pass-through*).
- Menjadikan Batik-RS sepenuhnya **bebas vendor lock-in**: backend engine di baliknya dapat diarahkan ke Pakem-RS, Actix-Web, Axum, maupun custom native engine tanpa mengubah antarmuka runner Batik.

```text
┌──────────────────────┐
│   BATIK-RS RUNNER    │
└──────────┬───────────┘
           │ batik_bridge_invoke(slot, payload)
┌──────────▼───────────┐
│     BATIK-BRIDGE     │  <-- Universal C-ABI Gateway (~400 KB)
└──────────┬───────────┘
           │ C-ABI Dynamic Link
┌──────────▼───────────┐
│  Target Core Engine  │  (Default: libpakem.so / Pluggable: Actix, Axum, etc.)
└──────────────────────┘
```

---

## 🚀 Keunggulan Teknis
1. **Zero Heavy Dependencies:** Hanya bergantung pada Rust standard library (`std`).
2. **Kompilasi Super Instan:** Waktu build ulang hanya **~0.27 detik**.
3. **Overhead Nyaris Nol:** Panggilan FFI berlangsung di level register CPU (~2-5 nanodetik).

---

## 📜 Lisensi
Apache License 2.0.
