# ☀️ Sunshine — Linux'ta çözünürlük eşleştirme ve arayüz yenilikleri

| | |
|---|---|
| **Hazırlayan** | Umut Büdün — Ankara Üniversitesi, Yapay Zeka ve Veri Mühendisliği |
| **Upstream proje** | [SunshineStream/Sunshine](https://github.com/SunshineStream/Sunshine): Moonlight istemcileri için kendi sunucunda oyun/masaüstü akışı (C++ sunucu + Vue web arayüzü) |
| **Fork** | [umutbudun94/Sunshine](https://github.com/umutbudun94/Sunshine) · değişiklikler [`odev-yenilikler-v2`](https://github.com/umutbudun94/Sunshine/tree/odev-yenilikler-v2) dalında (4 commit). İlk sürüm `odev-yenilikler` dalında duruyor; v2, bağımsız incelemenin bulduğu hataları düzeltir |
| **Temel commit** | [`3c65730`](https://github.com/SunshineStream/Sunshine/commit/3c65730a2bc9bd43eadefb50f72baff948c91644) (upstream `master`, 9 Aralık 2026) |
| **Yama** | [`odev-yenilikler-v2.patch`](https://github.com/umutbudun94/Sunshine/compare/3c65730a2bc9bd43eadefb50f72baff948c91644...odev-yenilikler-v2.patch): GitHub'ın ürettiği 4 commit'lik yama, `git am` ile uygulanır |
| **CI kanıtı** | [odev-ci çalıştırması](https://github.com/umutbudun94/Sunshine/actions/runs/48558881955) |

> **Özet.** Hocanın belirttiği iki eksik giderildi. **(1) Çözünürlük:** Sunshine, Moonlight istemcisinin çözünürlüğüne ve yenileme hızına uyacak şekilde ekranı otomatik değiştirmeyi yalnızca Windows ve macOS'ta yapıyordu; Linux'ta bu ayarlar hiçbir şey yapmıyordu. Linux için `xrandr`, `wlr-randr` ve `kscreen-doctor` ile çalışan bir ekran ayarları yöneticisi yazıldı. **(2) Arayüz:** Bu ayarlar web arayüzünde Linux'ta hiç görünmüyordu; artık görünüyor ve ekran aracı arayüzden seçiliyor. Bunlara ek olarak üç yenilik daha eklendi: desteklenmeyen çözünürlükte **en yakın modun seçilmesi**, hazırlık komutlarının **örnek değerlerle önizlenmesi** ve ayarların **yedeklenip geri yüklenmesi**. Toplam **57 yeni otomatik test** (37 C++, 20 web) yazıldı; değişiklikler CI'da projenin kendi derleme ve test takımıyla doğrulandı.

## 📑 İçindekiler

1. [Sorun: Linux'ta çözünürlük değişmiyordu](#s1)
2. [Yenilikler](#s2)
3. [Tasarım: neden bu yol?](#s3)
4. [Test ve doğrulama](#s4)
5. [Commit serisi](#s5)
6. [Sınırlar ve şeffaflık](#s6)
7. [Yeniden üretme](#s7)

<a id="s1"></a>

## 1. 🖥️ Sorun: Linux'ta çözünürlük değişmiyordu

Moonlight istemcisi (ör. 2560x1600 bir dizüstü ya da 1280x800 bir Steam Deck) bağlandığında sunucunun ekranı istemcininkiyle aynı çözünürlükte olmazsa görüntü ölçeklenir, kenarlarda siyah bant oluşur ya da metin bulanıklaşır. Sunshine bunun için `dd_` ile başlayan "display device" ayarlarını sunar. Bu ayarlar libdisplaydevice kütüphanesinin `SettingsManagerInterface` arayüzü üzerinden çalışır.

Kaynak kodda bu arayüzün **Linux karşılığı yoktu**:

```cpp
// src/display_device.cpp, değişiklikten önce (sadeleştirilmiş: oluşturucu argümanları kısaltıldı)
#ifdef _WIN32
      return std::make_unique<SettingsManager>(...);      // Windows
#elif defined(__APPLE__)
      return std::make_unique<MacSettingsManager>(...);   // macOS
#else
      return nullptr;                                     // Linux: hiçbir şey yapılmaz
#endif
```

Bu yüzden Linux kullanıcıları her masaüstü için kendi komutunu "prep command" olarak elle yazmak zorundaydı (Sunshine belgelerindeki `xrandr --output HDMI-1 --mode ${SUNSHINE_CLIENT_WIDTH}x...` örnekleri). Bu komutlar akış bittikten sonra eski moda dönmeyi, Sunshine çökerse geri almayı ve ekranın desteklemediği çözünürlükleri ele almaz. Web arayüzündeki ekran ayarları paneli de yalnızca Windows'ta görünüyordu.

<a id="s2"></a>

## 2. ✨ Yenilikler

| # | Yenilik | Hoca isteği / ek | Nerede | Test |
|---|---|---|---|---|
| S1 | 🖥️ **Linux'ta istemci çözünürlüğüne otomatik geçiş** (`xrandr`, `wlr-randr`, `kscreen-doctor`) ve akıştan sonra, çökmeden sonra bile **eski moda dönüş** | Hoca: çözünürlük problemi | `src/platform/linux/display_settings.{h,cpp}`, `src/display_device.cpp`, `src/config.*` | 35 C++ (+2 yapılandırma) |
| S2 | 🧭 **Web arayüzünde Linux ekran ayarları**: panel Linux'ta görünür, ekran aracı seçilir, Linux'ta çalışmayan seçenekler gizlenir | Hoca: GUI | `DisplayDeviceOptions.vue`, `config_tabs.json`, `en.json` | 5 web |
| S3 | 🎯 **Akıllı en yakın mod**: ekran istenen çözünürlüğü desteklemiyorsa en yakın en-boy oranı, sonra en yakın piksel sayısı, sonra en yakın yenileme hızı seçilir | Ek | `choose_mode()` | S1 testleri içinde (2520x1680 → 2560x1600) |
| S4 | 🔍 **Hazırlık komutu önizlemesi**: `${SUNSHINE_CLIENT_WIDTH}` gibi değişkenler kullanan her komutun altında 1920x1080, 60 FPS örnek istemciyle nasıl çalışacağı gösterilir | Ek | `prep_preview.js`, `Apps.vue` | 5 web |
| S5 | 💾 **Ayar yedeği**: ayarlar tek JSON dosyası olarak indirilir ve geri yüklenir; geri yükleme yalnızca formu doldurur, kullanıcı "Kaydet"e basmadan hiçbir şey değişmez | Ek | `config_backup.js`, `Config.vue` | 10 web |

### S1. Linux'ta çözünürlük eşleştirme

Yeni `linux_settings_manager_t` sınıfı libdisplaydevice'ın beş metotlu arayüzünü uygular. Böylece Sunshine'ın **mevcut** mekanizmaları Linux'ta da çalışmaya başlar: istemcinin çözünürlüğünü okuma, mod eşleme tablosu (`dd_mode_remapping`), akış bitince ve istemci ayrılınca geri alma, geri alma için yeniden deneme döngüsü ve kalıcılık dosyası.

| Metot | Linux'ta ne yapar? |
|---|---|
| `applySettings` | Masaüstü aracıyla çıkışları listeler, hedef ekranı seçer, en uygun modu bulur, **önce eski modu kalıcılık dosyasına yazar**, sonra modu değiştirir. Kayıt başka bir ekrana aitse önce o ekranı geri yükler; geri yükleyemezse yeni ekrana dokunmaz |
| `revertSettings` | Kayıtlı eski modu geri yükler ve kaydı siler. Geri yükleme başarısız olursa kayıt silinmez: Sunshine'ın mevcut mantığı bir ekran takılıp çıkarıldığında ve bir sonraki açılışta tekrar dener |
| `resetPersistence` | Kaydı geri yüklemeden siler (web arayüzündeki "sıfırla" düğmesi) |
| `enumAvailableDevices` | Bağlı ekranları güncel modlarıyla listeler (Sunshine açılışta günlüğe yazar) |
| `getDisplayName` | Adı **değiştirmeden** döndürür, çünkü Linux'ta `output_name` ekran yakalama seçicisidir |

**Araç seçimi** (`dd_linux_backend = auto` iken): KDE Plasma → `kscreen-doctor`; diğer Wayland bileşikleri (Sway, Hyprland…) → `wlr-randr`; X11 → `xrandr`. Seçim oturum değişkenlerine (`XDG_CURRENT_DESKTOP`, `WAYLAND_DISPLAY`, `DISPLAY`) bakar; Sunshine bunları göremeyen bir servis olarak çalışıyorsa hata mesajı bunu söyler. GNOME desteklenmez ve günlüğe GNOME'a özel bir mesaj yazılır. İstenirse araç ayardan elle seçilir.

**Güvenlik ve sağlamlık:**
- Komutlar kabuk (`sh -c`) olmadan, `posix_spawnp` ile argüman dizisi olarak çalıştırılır. Ekran adları yalnızca harf, rakam, `-`, `_`, `.` içerebilir ve `-` ile başlayamaz. Böylece ayar dosyasındaki bir ekran adı komut enjeksiyonuna dönüşemez (testte `DP-1; rm -rf ~` ve `$(reboot)` reddedilir).
- Her komutun **10 saniyelik zaman aşımı** vardır. X sunucusu ya da D-Bus oturumu kapanmış bir araç takılırsa öldürülür, böylece yayının başlaması veya geri alma sonsuza kadar beklemez (test: `sleep 10` 200 ms'de durdurulur).
- Sunshine'ın açık dosyaları ve ağ soketleri çalıştırılan araca **aktarılmaz** (test: açık bir dosya tanımlayıcısı çocuk süreçte görünmez).

**Çökme sonrası geri alma:** Eski mod, değişiklikten **önce** Sunshine'ın mevcut kalıcılık dosyasına yazılır. Sunshine akış sırasında çökerse, bir sonraki açılışta mevcut "başlangıçta geri al" mantığı bu kaydı bulur ve ekranı eski haline getirir (test: `RestoresAfterARestartFromThePersistenceFile`). Kayıt tek bir ekranı tutar; kayıt başka bir ekrana aitse yeni değişiklikten önce o ekran geri yüklenir (test: `RestoresAnotherDisplayBeforeChangingThisOne`).

### S2. Web arayüzünde Linux ekran ayarları

Ekran ayarları paneli Linux'ta da gösterilir. "Ekran aracı (Linux)" seçimi eklenir (otomatik / xrandr / wlr-randr / kscreen-doctor). Linux'ta uygulanamayan HDR, HDR gecikme ayarı, "kapalı ekranı aç", "birincil yap" ve "tek ekran yap" seçenekleri Linux'ta gösterilmez, böylece kullanıcıya çalışmayan bir düğme sunulmaz. Ayar belgelere (`docs/configuration.md`) ve varsayılan değerlere eklendi; projenin kendi "ayarlar her dosyada aynı sırada mı" testi bunu denetler.

### S3. Akıllı en yakın mod

Örnek (gerçek bir issue'dan: 2520x1680 dizüstü istemci): ekranın modları 3840x2160, 2560x1600, 1920x1200, 1920x1080 ise

```text
istek: 2520x1680 (en-boy 1,50)
16:9 modlar  → en-boy hatası %19
16:10 modlar → en-boy hatası %7   ← en yakın oran
  2560x1600 → piksel farkı %3     ← seçilen
  1920x1200 → piksel farkı %46
```

Eşit uzaklıkta iki yenileme hızı varsa yüksek olan seçilir (60 FPS isteğinde 59,94 Hz yerine 60 Hz).

### S4. Hazırlık komutu önizlemesi

Uygulama düzenleyicisinde bir hazırlık komutu Sunshine değişkeni içeriyorsa altında örnek çıktısı görünür:

```text
sh -c "xrandr --output HDMI-1 --mode ${SUNSHINE_CLIENT_WIDTH}x${SUNSHINE_CLIENT_HEIGHT} --rate $SUNSHINE_CLIENT_FPS"
Örnek (1920x1080, 60 FPS istemci): sh -c "xrandr --output HDMI-1 --mode 1920x1080 --rate 60"
```

`${AD}`, `$AD` (Linux/macOS kabukları) ve `%AD%` (Windows `cmd`) biçimleri desteklenir. Bilinmeyen bir değişken (ör. yazım hatalı `${SUNSHINE_CLIENT_WIDHT}`) olduğu gibi bırakılır, böylece hata önizlemede hemen görülür.

### S5. Ayar yedeği

Ayarlar sayfasına "Dışa aktar" ve "İçe aktar" düğmeleri eklendi. Dışa aktarılan dosyada biçim işareti, biçim sürümü ve Sunshine sürümü bulunur. İçe aktarmada:

| Durum | Davranış |
|---|---|
| JSON değil / Sunshine yedeği değil / daha yeni biçim | Açık bir hata mesajı; form değişmez |
| Bu sürümün bilmediği ayarlar veya türü formla uyuşmayan değerler (ör. liste beklenen yerde metin) | Atlanır ve adları listelenir |
| Geçerli yedek | Form doldurulur; **"Kaydet"e basılmadan sunucuya hiçbir şey gönderilmez** |

<a id="s3"></a>

## 3. 🧩 Tasarım: neden bu yol?

| Seçenek | Neden seçilmedi / seçildi |
|---|---|
| ❌ Hazır `xrandr` komutlarını belgelere eklemek | Kullanıcı yine elle yazar; geri alma, çökme ve desteklenmeyen mod çözülmez |
| ❌ Doğrudan DRM/KMS ile mod değiştirmek | Masaüstü oturumu açıkken bileşik (compositor) ile çakışır ve root gerektirir |
| ✅ Masaüstünün kendi aracını libdisplaydevice arayüzü arkasında kullanmak | Mevcut geri alma, kalıcılık ve mod eşleme kodu **olduğu gibi** yeniden kullanılır; Windows/macOS kodu değişmez; araçlar sahte bir "komut çalıştırıcı" ile tamamen test edilebilir |

Varsayılan davranış değişmez: `dd_configuration_option` varsayılanı `disabled` olduğu için özellik yalnızca kullanıcı açarsa çalışır. `getDisplayName` adı değiştirmediği için Linux'ta ekran yakalama seçimi (`output_name`) etkilenmez.

<a id="s4"></a>

## 4. 🧪 Test ve doğrulama

| Kontrol | Sonuç |
|---|---|
| Yamanın upstream temel commit'ine `git am` ile uygulanması | ✅ 4/4 commit |
| Web arayüzü testleri (Vitest, tüm takım) | ✅ **239/239** test, 16/16 dosya (20 yeni test) |
| Web arayüzü derlemesi (`vite build`) | ✅ |
| Değişen C++ dosyalarında `clang-format` (proje biçimi) | ✅ |
| Linux derlemesi (upstream'in `linux_build.sh` betiği, Ubuntu 22.04) | ✅ |
| Yeni ve etkilenen C++ testleri (`LinuxDisplaySettings*`, yapılandırma, ekran ayarları), sanal X11 masaüstünde | ✅ **213/213** (35 yeni `LinuxDisplaySettings*` testi dahil) |
| Tüm C++ test takımı (`test_sunshine`) | ✅ **1228** testin **1222**'si geçti, **0 başarısız**; 6'sı bu makinede olmayan donanım (CUDA, PipeWire, NVENC, VA-API) ya da yalnızca Windows'ta çalışan testler olduğu için atlandı |

**Yeni C++ testleri (35 + 2):** üç aracın gerçekçi çıktılarının ayrıştırılması (renk kodlu `kscreen-doctor` çıktısı, `xrandr`'da araya boşluk girmiş `+` işareti, geçmeli modların atlanması, Windows satır sonları), mod seçimi, komut oluşturma, ekran adı güvenliği, gerçek `posix_spawnp` ile komut çalıştırma (`echo`, `false`, olmayan program), ortam değişkenleri, kalıcılık kaydının okunup yazılması ve bozuk kayıtların reddedilmesi, ekran seçimi (ad, sıra numarası, birincil), sahte bir X11 masaüstüyle **uçtan uca** değiştir → tekrar değiştir → geri al → yeniden başlat → geri al senaryoları, başka ekranın kaydı, zaman aşımı, dosya tanımlayıcısı sızıntısı ve CI'daki sanal masaüstünde **gerçek `xrandr`** çıktısının okunması (`ReadsTheRealXrandrOutput`; X sunucusu yoksa atlanır).

**Kapsam:** Yeni modül yerelde `gcov` ile ölçüldü: **549/564 satır (%97,3)**. Bu yerel bir ölçümdür, CI çıktısı değildir. Kalan 15 satır `pipe2`, `poll`, `waitpid` gibi sistem çağrılarının hata dalları ve bilinmeyen bir enum değeri gibi tetiklenemeyen savunma dallarıdır. Sunshine'ın `AGENTS.md` dosyası değişen kod için %100'ü hedefler; bu hedefe ulaşılmadı. `src/display_device.cpp` içindeki Linux dalı da birim testle değil, yalnızca derleme ve tam test takımıyla doğrulanır.

<a id="s5"></a>

## 5. 🔗 Commit serisi

| # | Commit | İçerik |
|---|---|---|
| 1 | `feat(linux): match the display mode to the client with xrandr, wlr-randr or kscreen-doctor` | S1 + S3, yapılandırma ve belgeler |
| 2 | `feat(web): show the display device options on Linux` | S2 |
| 3 | `feat(web): preview prep commands with example stream values` | S4 |
| 4 | `feat(web): export and import the configuration as a backup file` | S5 |

Her commit tek başına tutarlıdır (ör. yeni ayar, ilk commit'te kod, belge, varsayılan değer ve İngilizce metinle birlikte gelir; projenin "ayarlar her dosyada var mı" testi bunu ister). Commit mesajları projenin kurallarına uygun İngilizce conventional commits biçimindedir ve yapay zekâ desteği her commit'te `Co-Authored-By` satırıyla belirtilmiştir. Sunshine'ın `AGENTS.md` dosyası yapay zekâ ile yazılan PR ve issue'larda ayrıca açıklamada ajanın, modelin ve düşünme düzeyinin yazılmasını ve bunun ayrı bir yorumda tekrarlanmasını ister; upstream'e PR açılırsa bu yapılmalıdır.

<a id="s6"></a>

## 6. ⚠️ Sınırlar ve şeffaflık

- **Gerçek bir masaüstünde Moonlight akışıyla canlı deneme yapılmadı.** Araç çıktıları belgelerdeki ve issue'lardaki gerçek çıktı biçimleriyle, mod değiştirme ise sahte bir masaüstüyle test edildi. CI'daki sanal X11 masaüstünde yalnızca gerçek `xrandr` çıktısının okunması ve ekranların listelenmesi denenir (CI'da geçti: sanal ekran `screen` 1024x768 olarak okundu); sanal ekranda mod değiştirilmez.
- **GNOME desteklenmez.** GNOME, mod değişikliği için komut satırı aracı sunmaz (Mutter D-Bus API'si gerekir); bu durumda Sunshine GNOME'a özel bir hata mesajı yazar.
- **Sayıyla ekran seçimi** (`output_name = 0`), aracın listesindeki bağlı ekranların sırasını kullanır. Bu sıra çok ekranlı sistemlerde yakalama kodunun sırasından farklı olabilir; ekranı adıyla (`DP-1`) seçmek önerilir.
- **HDR, kapalı ekranı açma ve ekran topolojisi** (birincil yapma, diğer ekranları kapatma) Linux'ta uygulanmaz. Bu seçenekler Linux'ta arayüzde gösterilmez; ayar dosyasında yine de seçilirse uyarı yazılır ve yalnızca mod değiştirilir.
- **S3 ayrı bir commit değildir:** S1 ile aynı modülün parçasıdır, ama ayrı bir algoritma ve ayrı testlerle (`FallsBackToTheClosestAspectRatioAndSize`) doğrulanır.
- **Upstream'e PR açılmadı.** Değişiklikler fork'ta ve CI'da doğrulandı. PR açılırsa `AGENTS.md`'nin istediği yapay zekâ açıklaması PR metnine eklenmelidir.
- **Bağımsız inceleme:** İlk sürüm ayrı bir yapay zekâ incelemesinden geçti (78/100). Bulunan üç hata (başka ekranın kaydı, zaman aşımı yokluğu, Linux'ta çalışmayan "kapalı ekranı aç" seçeneği) ve rapordaki yanlış ifadeler v2'de düzeltildi.
- Çalışma yapay zekâ desteğiyle (Claude) yapıldı; her commit'te belirtilmiştir.

<a id="s7"></a>

## 7. ▶️ Yeniden üretme

```bash
git clone https://github.com/SunshineStream/Sunshine && cd Sunshine   # Upstream'i indir
git checkout 3c65730a2bc9bd43eadefb50f72baff948c91644                # Temel commit'e geç
curl -sL https://github.com/umutbudun94/Sunshine/compare/3c65730a2bc9bd43eadefb50f72baff948c91644...odev-yenilikler-v2.patch | git am   # Dört commit'i uygula
npm ci --ignore-scripts && npm test                                    # Web testleri (Vitest)
./scripts/linux_build.sh --skip-cleanup --skip-package                 # Linux derlemesi
cd build/tests && ./test_sunshine --gtest_filter='LinuxDisplaySettings*'   # Yeni C++ testleri
```

Ya da doğrudan fork'taki dal: `git clone -b odev-yenilikler-v2 https://github.com/umutbudun94/Sunshine`.
