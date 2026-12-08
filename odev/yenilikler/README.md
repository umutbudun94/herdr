# 🌐 Diğer projelere yenilikler: Zig ve pi

Hocanın listelediği üç projeden ([herdr](https://herdr.dev/), [Zig](https://codeberg.org/ziglang/zig), [pi](https://pi.dev/)) herdr'a ek olarak **Zig ve pi'ye toplam 3 yenilik** getirildi. Üçü de ortak bir fikre dayanır: **yazım hatası yapan kullanıcıya "bunu mu demek istediniz?" önerisi** (Levenshtein düzenleme uzaklığı). Bu fikir herdr'daki `suggest-rule` çalışmasının devamıdır. pi'ye ayrıca bir dışa aktarma biçimi eklendi.

| # | Proje | Yenilik | Kullanıcı ne görür? | Yama |
|---|---|---|---|---|
| 1 | **Zig** (derleyici ve std) | `std.ascii.editDistanceIgnoreCase` + `closestMatchIgnoreCase`; `zig build` yanlış adım adına öneri | `zig build tset` → `no such step: tset; did you mean 'test'?` | [`zig-yenilik.patch`](zig-yenilik.patch) |
| 2 | **pi** (kodlama ajanı) | Yanlış yazılmış slash komutuna öneri | `/setings` model'e gönderilmez → `Did you mean /settings?` | [`pi-yenilikler.patch`](pi-yenilikler.patch) |
| 3 | **pi** (kodlama ajanı) | `/export oturum.md` ile **Markdown** dışa aktarma | Okunabilir transkript: kullanıcı, yanıt, araç çağrısı (JSON), katlanabilir araç sonucu | [`pi-yenilikler.patch`](pi-yenilikler.patch) |

## 1. Zig: `zig build` için "did you mean" ve std'de düzenleme uzaklığı

**Sorun:** `zig build tset` yazan kullanıcı yalnızca `no such step: tset` hatasını görür; doğru adı kendisi bulmak zorundadır.

**Çözüm:**

- `lib/std/ascii.zig` dosyasına iki genel fonksiyon eklendi:
  - `editDistanceIgnoreCase(gpa, a, b)`: Levenshtein uzaklığı, ASCII büyük/küçük harf duyarsız. Yalnızca tek satırlık bellek kullanır (O(len(b))).
  - `closestMatchIgnoreCase(gpa, needle, candidates, max_distance)`: En yakın adayın indeksini döndürür; uzaklık sınırı aşılırsa `null` döner.
- `lib/compiler/Maker.zig` (Zig 0.18'in derleme sistemi): Adım bulunamazsa en yakın üst düzey adım (en çok 2 düzenleme) önerilir. Eşleşme yoksa eski mesaj aynen kalır.

**Kanıt (CI):**

| Kontrol | Sonuç |
|---|---|
| `zig fmt --check` (değişen 2 dosya) | ✅ |
| `zig test lib/std/std.zig --test-filter ascii` (yeni 2 test dahil std.ascii testleri) | ✅ |
| Uçtan uca: `zig build tset` → `did you mean 'test'?` | ✅ |
| Uçtan uca: `zig build benchmark` → öneri yok, eski mesaj | ✅ |

Taban: Codeberg `ziglang/zig` commit `1261d08ffd93`. Test derleyicisi: Zig `0.18.0-dev.1452+1261d08ff` (aynı commit'ten üretilmiş gece sürümü).

## 2. pi: yanlış yazılmış slash komutuna öneri

**Sorun:** pi'de `/setings` gibi bir yazım hatası komut olarak tanınmaz ve **modele istem (prompt) olarak gönderilir**. Bu hem token harcatır hem kafa karıştırır.

**Çözüm:** Editör, metin bilinen bir komuta en çok 1 düzenleme (4 harfe kadar kelimelerde) ya da 2 düzenleme uzaklığındaysa mesajı göndermez. Uyarı gösterir: `Unknown command. Did you mean /settings? Press Enter again to send it as a message.` Aynı metin tekrar gönderilirse olduğu gibi iletilir; kullanıcının kontrolü elinde kalır. Aday listesi yerleşik komutları, istem şablonlarını, eklenti komutlarını ve skill komutlarını kapsar. `/etc/hosts` gibi yollar ve bilinen komutlar hiçbir zaman işaretlenmez.

## 3. pi: Markdown dışa aktarma

**Sorun:** `/export` yalnızca HTML (tarayıcıda görüntülemek için) ve JSONL (makine için) üretiyordu. Bir oturumu PR açıklamasına, nota ya da rapora koymak için okunabilir bir metin biçimi yoktu.

**Çözüm:** `/export oturum.md` geçerli dalı Markdown olarak yazar:

- kullanıcı ve asistan bölümleri;
- araç çağrıları (biçimlendirilmiş JSON argümanlarıyla);
- `<details>` içinde katlanabilir araç sonuçları;
- kabuk komutları ve sıkıştırma özetleri.

Düşünme (thinking) blokları dışarıda bırakılır. Her kod bloğunun çiti, içindeki en uzun backtick dizisinden uzun seçilir; böylece araç çıktısı belgeyi bozamaz.

**Kanıt (CI, pi'nin kendi kontrolleri):**

| Kontrol | Sonuç |
|---|---|
| `npm run build` | ✅ |
| `npm run check` (Biome, `tsc --noEmit` ve diğer depo kontrolleri) | ✅ |
| Yeni testler: `slash-command-suggestions.test.ts` (5 test), `export-markdown.test.ts` (3 test) | ✅ |
| `packages/coding-agent` test takımının tamamı (Vitest) | ✅ |

Taban: GitHub `earendil-works/pi` commit `475d8087b4cb`. Dokümanlar (`docs/usage.md`, `docs/sessions.md`, `docs/slash-commands.md`) ve `CHANGELOG.md` güncellendi.

## ▶️ Yeniden üretme

```bash
# Zig
git clone https://codeberg.org/ziglang/zig && cd zig
git checkout 1261d08ffd93
git am ../zig-yenilik.patch

# pi
git clone https://github.com/earendil-works/pi && cd pi
git checkout 475d8087b4cb
git am ../pi-yenilikler.patch
npm ci --ignore-scripts && npm run build && npm run test --workspace packages/coding-agent
```

Yamalar, iş akışının kendi CI'ında (temiz Ubuntu makinesi) uygulanıp test edildikten sonra `git format-patch` ile üretildi. Biçimlendirme (Biome, `zig fmt`) yamaya dahildir.
