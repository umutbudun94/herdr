# 🌐 Diğer projelere yenilikler: Zig ve pi

Ders kapsamında verilen üç projeden ([herdr](https://herdr.dev/), [Zig](https://codeberg.org/ziglang/zig), [pi](https://pi.dev/)) herdr'a ek olarak **Zig'e 4, pi'ye 8 olmak üzere toplam 12 yenilik** getirildi. Her yenilik temiz bir CI makinesinde doğrulandı: pi'de projenin kendi kontrolleri (`npm run check`) ve `coding-agent` test takımının tamamı, Zig'de değişen `std.ascii` testleri, `zig fmt --check` ve `zig build` üzerinde uçtan uca senaryolar çalıştırıldı ([CI çalıştırması](https://github.com/umutbudun94/herdr/actions/runs/48298227159): herdr fork'undaki `diger-v32-test` iş akışı, `zig` ve `pi` işleri). Değişiklikler `git am` ile uygulanabilen yama serileri olarak yayımlandı.

## 📊 Özet

| # | Proje | Yenilik | Kullanıcı ne görür? | Yeni otomatik test |
|---|---|---|---|---|
| Z1 | **Zig** | `zig build` yanlış adım adına öneri + `std.ascii` düzenleme uzaklığı | `zig build tset` → `no such step: tset; did you mean 'test'?` | 2 |
| Z2 | **Zig** | Yanlış yazılmış `-D` seçeneğine öneri | `zig build -Denable-tsets` → `invalid option: "enable-tsets"; did you mean "enable-tests"?` | 0 |
| Z3 | **Zig** | `zig build` seçeneklerinin yanlış yazılmış değerine öneri | `zig build --summary failure` → `found "failure"; did you mean "failures"?` | 0 |
| Z4 | **Zig** | 🧮 `std.math.RunningStats`: Welford ile akış ortalaması/varyansı, Chan ile paralel birleştirme | `1e9 + {4,7,13,16}` → varyans 22,5 (ders kitabı formülü f64'te 0 verir) | 5 |
| P1 | **pi** | Yanlış yazılmış slash komutu modele gitmez, en yakın komut önerilir | `/setings` → `Did you mean /settings?` | 5 |
| P2 | **pi** | `/export oturum.md` ile Markdown transkript | Okunabilir oturum: kullanıcı, yanıt, araç çağrısı, katlanabilir sonuç | 3 |
| P3 | **pi** | Bilinmeyen komut satırı seçeneğine öneri | `pi --mdoel x` → `Unknown option: --mdoel (did you mean --model?)` | 5 |
| P4 | **pi** | Markdown dışa aktarmada oturum istatistikleri tablosu | Mesaj, araç çağrısı (araç başına), hata, token ve maliyet toplamları | 1 |
| P5 | **pi** | Komut satırından Markdown dışa aktarma | `pi --export oturum.jsonl oturum.md` | 1 |
| P6 | **pi** | Yanlış yazılmış model ve sağlayıcı adına öneri | `--model claude-sonet-4-5` → `Did you mean "claude-sonnet-4-5"?` | 4 |
| P7 | **pi** | `--thinking`, `--mode`, `--tui-mode` için geçersiz değere öneri | `--thinking medum` → `Did you mean "medium"?` | 1 |
| P8 | **pi** | 🧮 Zaman ve önbellek profili (model/araç süresi, en yavaş araçlar p50/max, önbellek isabeti, çıktı hızı) | `bash p50 1.2s · max 31.0s (×3)`, `hit rate 60.0%` | 5 |

Z1–Z3 ayrıca `zig build` üzerinde uçtan uca senaryolarla doğrulandı (aşağıdaki Zig kanıtı tablosu). Toplam yeni otomatik test: **32** (Zig 7, pi 25).

🗂️ **Nasıl sayılmalı?** 12 yeniliğin 7'si (Z1–Z3, P1, P3, P6, P7) aynı "did you mean" öneri motorunun farklı arayüzlerdeki kullanımıdır; bunlar tek bir fikir olarak değerlendirilmelidir. Diğer beşi farklı mühendislik konularıdır: Markdown dışa aktarma (P2, P5), oturum istatistikleri ve profil (P4, P8) ve sayısal olarak kararlı istatistik (Z4).

👉 **Ortak fikir:** herdr'daki `suggest-rule` gibi, kullanıcının elle yaptığı düzeltmeyi araca yaptırmak. Aynı Levenshtein (düzenleme uzaklığı) fikri iki dilde (Zig, TypeScript) ve yedi farklı yerde (derleme adımı, `-D` seçeneği, `zig build` seçenek değeri, sohbet komutu, komut satırı seçeneği, model/sağlayıcı adı, seçenek değeri) her dilde tek bir ortak öneri fonksiyonuyla uygulandı:

| Dil | Ortak yardımcı | Kullanan yerler |
|---|---|---|
| Zig | `std.ascii.closestMatchIgnoreCase` | Z1 (`Maker.zig`), Z2 (`configurer.zig`), Z3 (`Maker.zig`) |
| TypeScript | `closestName` (`slash-commands.ts`) | P1 (slash komutu), P3 (komut satırı seçeneği), P6 (model/sağlayıcı), P7 (seçenek değeri) |

## 🔧 Zig

### Z1. `zig build` için "did you mean" ve std'de düzenleme uzaklığı

**Sorun:** `zig build tset` yazan kullanıcı yalnızca `no such step: tset` hatasını görür.

**Çözüm:**

- `lib/std/ascii.zig` dosyasına iki genel fonksiyon eklendi:
  - `editDistanceIgnoreCase(gpa, a, b)`: Levenshtein uzaklığı, ASCII büyük/küçük harf duyarsız, yalnızca tek bir DP satırı kadar bellek, O(len(b)).
  - `closestMatchIgnoreCase(gpa, needle, candidates, max_distance)`: en yakın adayın indeksi; sınır aşılırsa `null`.
- `lib/compiler/Maker.zig`: adım bulunamazsa en yakın üst düzey adım (en çok 2 düzenleme) önerilir. Eşleşme yoksa eski mesaj aynen kalır.

### Z2. Yanlış yazılmış `-D` seçeneğine öneri

**Sorun:** `zig build -Denable-tsets` yazıldığında Zig, paketin **tüm** seçeneklerini listeler ve `invalid option` der. Büyük projelerde bu liste uzundur; kullanıcı yazım hatasını listede kendisi arar.

**Çözüm:** Aynı `closestMatchIgnoreCase` ile, bildirilmiş seçenekler arasında en yakın ad hata satırına eklenir:

```text
error: invalid option: "enable-tsets"; did you mean "enable-tests"?
```

Değişiklik `lib/compiler/configurer.zig` dosyasındadır: Zig 0.18'de komut satırında verilen `-D` seçenekleri, kök paketin yapılandırma (configure) aşamasında burada denetlenir. Yardımcı fonksiyon Z1'de eklenen `closestMatchIgnoreCase`'tir; yeni algoritma kodu yazılmadı.

Eşleşme yoksa mesaj ve seçenek listesi eskisi gibidir.

### Z3. `zig build` seçeneklerinin yanlış yazılmış değerine öneri

**Sorun:** `zig build --summary failure` yazan kullanıcı `expected [all|new|failures|...] after "--summary"; found "failure"` hatasını görür. Doğru değeri listeden kendisi bulmak zorundadır.

**Çözüm:** `Maker.zig` içindeki ortak `fatalEnumHint` fonksiyonuna öneri eklendi. Bu fonksiyon, değeri bir `enum` olan **bütün** `zig build` seçenekleri için çağrılır (`--summary`, `--color` ve diğerleri). Aday listesi elle yazılmadı; `enum`'un alan adlarından **derleme zamanında (comptime)** üretilir. Bu yüzden Zig'e yeni bir değer eklendiğinde öneri listesi kendiliğinden güncel kalır.

```text
error: expected [all|new|failures|...] after "--summary"; found "failure"; did you mean "failures"?
```

### Z4. `std.math.RunningStats`: sayısal olarak kararlı akış istatistikleri

**Sorun:** Bir veri akışının (ör. benchmark süreleri) ortalaması ve varyansı çoğu zaman ders kitabı formülüyle, `Var = E[x²] − E[x]²`, hesaplanır. Değerler büyük bir ortak sabit taşıdığında bu iki büyük sayının farkı **yuvarlama hatasında kaybolur** (catastrophic cancellation). Zig'in standart kütüphanesinde akış hâlinde ortalama/varyans tutan bir yardımcı yoktu (CI'da `lib/std` içinde aranarak doğrulandı).

**Çözüm:** `lib/std/math/running_stats.zig`, `std.math.RunningStats(T)` olarak dışa açılır:

| Fonksiyon | Ne yapar? |
|---|---|
| `add(x)` | Welford güncellemesi: tek geçiş, sabit bellek |
| `merge(other)` | İki kısmi sonucu (ör. iki iş parçacığı) Chan–Golub–LeVeque formülüyle birleştirir |
| `mean`, `variance`, `sampleVariance`, `stdDev`, `min`, `max` | Değer yoksa (ya da örnek varyansı için 2'den az değer varsa) `null` döner |

```text
x = 1e9 + {4, 7, 13, 16}         (f64)
ders kitabı formülü  → 0          (cevap tamamen kayboldu; test, hatanın > 1 olduğunu kontrol eder)
RunningStats         → 22.5       (doğru)
```

**Testler (5):** boş ve tek değer; bilinen veri kümesi (ortalama 5, varyans 4, örnek varyansı 32/7, std 2); büyük sabitte kararlılık (ders kitabı formülünün hatasının 1'den büyük olduğu da testte gösterilir); **her bölme noktası için** `merge(önek, sonek)` = sıralı sonuç ve boş küme ile birleştirmenin etkisizliği; `f32`.

### ✅ Zig kanıtı (Z1–Z4)

Uçtan uca senaryolar, CI iş akışının "End-to-end zig build suggestions" adımında şu küçük örnek proje üzerinde çalıştırıldı:

```zig
const std = @import("std");

pub fn build(b: *std.Build) void {
    _ = b.option(bool, "enable-tests", "Build the tests") orelse false;
    _ = b.step("test", "Run the tests");
    _ = b.step("docs", "Build the docs");
}
```

| Kontrol | Sonuç |
|---|---|
| `zig fmt --check` (değişen 5 dosya) | ✅ |
| `zig test lib/std/std.zig --test-filter ascii` (yeni 2 test dahil) | ✅ |
| Uçtan uca: `zig build tset` → `did you mean 'test'?` | ✅ |
| Uçtan uca: `zig build benchmark` → öneri yok | ✅ |
| Uçtan uca: `zig build -Denable-tsets` → `did you mean "enable-tests"?` | ✅ |
| Uçtan uca: `zig build -Dfrobnicate` → öneri yok, `invalid option` | ✅ |
| Uçtan uca: `zig build --summary failure` → `did you mean "failures"?` | ✅ |
| Uçtan uca: `zig build --color atuo` → `did you mean "auto"?` | ✅ |
| Uçtan uca: `zig build --summary bogus` → öneri yok | ✅ |
| `zig test lib/std/std.zig --test-filter RunningStats` (Z4, 5 test) | ✅ |

Temel commit: Codeberg `ziglang/zig` commit `99ab0934a5bc`. Test derleyicisi: Zig `0.18.0-dev.1708+99ab0934a` (aynı commit'ten üretilmiş gece sürümü; `lib/` klasörü yamalı kaynakla değiştirildi). CI çalıştırması: [48298227159](https://github.com/umutbudun94/herdr/actions/runs/48298227159).

## 🤖 pi

### P1. Yanlış yazılmış slash komutuna öneri

**Sorun:** `/setings` gibi bir yazım hatası komut olarak tanınmaz ve **modele istem olarak gönderilir**: token harcar, kafa karıştırır.

**Çözüm:** Metin bilinen bir komuta yakınsa (4 harfe kadar 1, daha uzun kelimelerde 2 düzenleme) gönderilmez; `Unknown command. Did you mean /settings? Press Enter again to send it as a message.` uyarısı gösterilir. Aynı metin tekrar gönderilirse olduğu gibi iletilir. Adaylar: yerleşik, şablon, eklenti ve beceri (skill) komutları. `/etc/hosts` gibi yollar hiçbir zaman işaretlenmez.

### P2. `/export oturum.md` ile Markdown dışa aktarma

**Sorun:** `/export` yalnızca HTML ve JSONL üretiyordu; PR açıklamasına ya da rapora konacak okunabilir bir biçim yoktu.

**Çözüm:** Geçerli dal Markdown olarak yazılır: kullanıcı/asistan bölümleri, JSON argümanlı araç çağrıları, `<details>` içinde katlanabilir araç sonuçları. Düşünme (thinking) blokları dışarıda kalır. Kod çiti, içerikteki en uzun backtick dizisinden uzun seçilir; araç çıktısı belgeyi bozamaz.

### P3. Bilinmeyen komut satırı seçeneğine öneri

**Sorun:** `pi --mdoel claude` yazan kullanıcı yalnızca `Unknown option: --mdoel` görür.

**Çözüm:**

```text
Unknown option: --mdoel (did you mean --model?)
```

- Adaylar: pi'nin **41 yerleşik seçeneği** (`args.ts` içindeki `BUILTIN_LONG_OPTIONS` dizisi) ve yüklü **eklentilerin kaydettiği seçenekler** (ör. bir eklentinin `--plan-mode` bayrağı).
- Yerleşik seçenek listesi `args.ts` içinde dışa aktarılır. Bir test, listenin ayrıştırıcının (`parseArgs`) gerçekten tanıdığı seçeneklerle **birebir aynı** olduğunu kaynak koddan doğrular; yeni bir seçenek eklenip listeye yazılmazsa test kırılır.
- P1 ile aynı `closestName` yardımcısını kullanır (kod tekrarı yok).

### P4. Markdown dışa aktarmada oturum istatistikleri

**Sorun:** Dışa aktarılan transkriptte oturumun kaç mesaj, araç çağrısı, token ve ne kadar maliyet harcadığı görünmüyordu.

**Çözüm:** Markdown dosyası, transkriptten önce bir özet tabloyla başlar. Örnek çıktı (`export-markdown.test.ts` içindeki test oturumundan):

| Metric | Value |
|---|---|
| User messages | 1 |
| Assistant replies | 2 |
| Tool calls | 1 (`bash` ×1) |
| Tool errors | 0 |
| Tokens (input / output) | 1,201 / 341 |
| Cost | $0.0125 |

Araçlar en çok kullanılandan aza sıralanır; maliyet sıfırsa satır gösterilmez. Değerler oturum kayıtlarındaki `usage` alanlarından hesaplanır (`collectSessionBranchStats`).

### P5. Komut satırından Markdown dışa aktarma

**Sorun:** Markdown dışa aktarma yalnızca açık bir oturumun içinden (`/export`) yapılabiliyordu; kayıtlı bir `.jsonl` oturum dosyasını komut satırından Markdown'a çevirmenin yolu yoktu.

**Çözüm:** `pi --export oturum.jsonl oturum.md` artık Markdown yazar (çıktı adı `.md` ile bitiyorsa). Diğer adlar eskisi gibi HTML üretir. Yardım metni ve `docs/cli.md` güncellendi. Bulunamayan dosya için açık bir hata verilir.

### P6. Yanlış yazılmış model ve sağlayıcı adına öneri

**Sorun:** pi'nin model eşleştirmesi alt dize (substring) aramasıdır. `claude-sonet-4-5` gibi tek harfli bir yazım hatası hiçbir modelle eşleşmez ve kullanıcı yalnızca `not found` görür.

**Çözüm:** Üç hata yoluna öneri eklendi:

| Durum | Yeni mesaj |
|---|---|
| Model bulunamadı | `Model "claude-sonet-4-5" not found. Did you mean "claude-sonnet-4-5"? Use --list-models ...` |
| Sağlayıcı bulunamadı | `Unknown provider "antropic". Did you mean "anthropic"? ...` |
| Sağlayıcı doğru, model yok (özel model kimliğine düşer) | `Model "gtp-4o" not found for provider "openai". Did you mean "gpt-4o"? Using custom model id.` |

Son durumda davranış değişmez (özel model kimliği hâlâ kullanılır); yalnızca uyarı daha yardımcı olur.

### P7. Geçersiz seçenek değerine öneri

**Sorun:** `--thinking medum` gibi bir hata yalnızca geçerli değerlerin listesini gösteriyordu.

**Çözüm:** `--thinking medum` → `Invalid thinking level "medum". Did you mean "medium"? Valid values: ...`. Aynı öneri `--mode` ve `--tui-mode` için de vardır.

### P8. Zaman ve önbellek profili

**Sorun:** P4'teki istatistik tablosu, bir oturumun **zamanının nereye gittiğini** göstermiyordu; ayrıca yalnızca `input` tokenlarını sayıyordu, önbellekten okunan (cache) tokenlar sayılmadığı için istem boyutu olduğundan küçük görünüyordu.

**Çözüm:** pi'nin zaten kaydettiği `durationMs` ve `usage.cacheRead/cacheWrite` alanlarından dört satır eklenir:

| Satır | Hesap |
|---|---|
| Time (model / tools, summed) | Model ve araç sürelerinin toplamı; paralel araç çağrıları duvar saatini aşabileceği için "summed" yazılır; süresi kaydedilmemiş eski sonuçlar ayrıca sayılır |
| Slowest tools | En uzun çağrısına göre ilk 3 araç; **en yakın sıra (nearest-rank)** yüzdelik dilimiyle p50 ve max |
| Cache tokens (read / write / hit rate) | isabet = okunan / (input + okunan + yazılan) |
| Output speed | süresi kaydedilmiş yanıtların çıktı tokenı / model süresi |

Örnek (test oturumu): `| Slowest tools | bash p50 1.2s · max 31.0s (×3); read p50 100ms · max 100ms (×1) |`, `| Cache tokens (read / write / hit rate) | 3,000 / 0 / 60.0% |`. Verisi olmayan satırlar yazılmaz; eski oturumlar eski tabloyu korur ve çıktıda hiçbir zaman `NaN` görünmez.

### ✅ pi kanıtı (P1–P8)

| Kontrol | Sonuç |
|---|---|
| `npm run build` | ✅ |
| `npm run check` (Biome, `tsc --noEmit` ve diğer depo kontrolleri) | ✅ |
| `slash-command-suggestions.test.ts` (5 test) | ✅ |
| `export-markdown.test.ts` (5 test: P2 + P4 + P5) | ✅ |
| `cli-option-suggestions.test.ts` (6 test: P3 + P7) | ✅ |
| `model-suggestions.test.ts` (4 test: P6) | ✅ |
| `session-profile.test.ts` (5 test: P8 — yüzdelik dilim, süre biçimi, profil satırları, eski oturum) | ✅ |
| `packages/coding-agent` test takımının tamamı (Vitest) | ✅ |

Temel commit: GitHub `earendil-works/pi` `475d8087b4cb`. CI çalıştırması: [48298227159](https://github.com/umutbudun94/herdr/actions/runs/48298227159). Belgeler (`docs/usage.md`, `docs/sessions.md`, `docs/slash-commands.md`, `docs/cli.md`) ve `CHANGELOG.md` güncellendi.

## 📦 Yamalar

| Dosya | Commit sayısı | İçerik |
|---|---|---|
| [`zig-yenilikler.patch`](zig-yenilikler.patch) | 4 | Z1, Z2, Z3, Z4 |
| [`pi-yenilikler.patch`](pi-yenilikler.patch) | 4 | P1+P2, P3+P4+P5, P6+P7, P8 |

Neden bazı pi commit'leri birden çok yenilik içeriyor? Commit'ler, yeniliklerin geliştirildiği turlara göre oluştu. P1 (slash önerisi) ile P2 (Markdown dışa aktarma) **birbirinden bağımsızdır** ve ayrı commit'lere bölünebilirdi; bölünmedi. P4 ve P5, P2'nin `session-export.ts` dosyasını genişletir; P3 aynı commit'te `closestName` yardımcısını `args.ts`'e taşır. Her commit tek başına derlenir ve testlerini geçer.

## ▶️ Yeniden üretme

Önce bu klasördeki iki `.patch` dosyasını indirin.

```bash
# Zig — gereken derleyici: zig 0.18.0-dev.1708+99ab0934a (aynı commit'in gece sürümü)
git clone https://codeberg.org/ziglang/zig && cd zig
git checkout 99ab0934a5bc
git am ../zig-yenilikler.patch
zig fmt --check lib/std/ascii.zig lib/std/math.zig lib/std/math/running_stats.zig lib/compiler/Maker.zig lib/compiler/configurer.zig
zig test lib/std/std.zig --zig-lib-dir lib --test-filter ascii
zig test lib/std/std.zig --zig-lib-dir lib --test-filter RunningStats
# Uçtan uca: gece sürümünün lib/ klasörünü bu lib/ ile değiştirip yukarıdaki build.zig klasöründe çalıştırın
#   zig build tset             → no such step: tset; did you mean 'test'?
#   zig build -Denable-tsets   → invalid option: "enable-tsets"; did you mean "enable-tests"?
#   zig build --summary failure → ...; did you mean "failures"?
cd ..

# pi
git clone https://github.com/earendil-works/pi && cd pi
git checkout 475d8087b4cb
git am ../pi-yenilikler.patch
npm ci --ignore-scripts && npm run build && npm run test --workspace packages/coding-agent
```

Yamalar, iş akışının kendi CI'ında uygulanıp test edildikten sonra `git format-patch` ile üretildi. Biçimlendirme (Biome, `zig fmt`) yamaya dahildir.

## ⚠ Sınırlar

- Öneriler yalnızca yakın yazım hatalarında çıkar. pi'de (P1, P3, P6, P7) 4 harfe kadar kelimelerde en çok 1, daha uzunlarda en çok 2 düzenleme; Zig'de (Z1–Z3) her uzunlukta en çok 2 düzenleme (`tset` → `test` gibi yer değiştirmeler 2 düzenleme sayılır). Alakasız adlar için eski mesaj değişmeden kalır; yanlış öneri riski bu yüzden düşüktür.
- Yamalar henüz projelerin ana depolarına gönderilmedi (upstream PR açılmadı); fork'ta ve CI'da doğrulandı.
- Zig'in davranış kuralları ("Strict No LLM / No AI Policy", [ziglang.org/code-of-conduct](https://ziglang.org/code-of-conduct/)) LLM ile üretilmiş kod ve metni kabul etmez. Bu çalışma yapay zekâ desteğiyle yapıldığı için Zig yamaları ders çalışması olarak kalır ve bu hâliyle upstream'e gönderilemez.
- Zig'de derleyicinin kendisi yeniden derlenmedi ve tam `zig build test` çalıştırılmadı (çok uzun sürer); değişiklikler derleme sistemi ve std dosyalarında olduğu için gece sürümünün `lib/` klasörü yamalı kaynakla değiştirilerek denendi.
