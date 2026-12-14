# herdr — Açık Kaynak Katkı Çalışması

> 📁 **Ödevin tamamı (herdr, Zig, pi, Sunshine) tek depoda toplandı: [umutbudun94/acik-kaynak-odevi](https://github.com/umutbudun94/acik-kaynak-odevi).** Bu klasör aynı raporların ilk yayımlandığı yerdir.

### 38 hata düzeltmesi · 8 yeni özellik · 76 yeni otomatik test (herdr) · Zig ve pi'ye 12 yenilik (32 test) · Sunshine'a 5 yenilik (57 test) · tamamı CI ile doğrulandı

| | |
|---|---|
| **Hazırlayan** | Umut Büdün — Ankara Üniversitesi, Yapay Zeka ve Veri Mühendisliği |
| **Upstream proje** | [herdrdev/herdr](https://github.com/herdrdev/herdr) — yapay zekâ kodlama ajanlarını (Claude Code, Codex, Cursor…) tek terminalde yöneten Rust uygulaması |
| **Fork** | [umutbudun94/herdr](https://github.com/umutbudun94/herdr) |
| **Tarih** | Aralık 2026 |

> **Yönetici özeti.** herdr'ın açık issue'ları tarandı; Linux'ta yeniden üretilebilen ve testle kanıtlanabilen **38 hata** kök nedenleriyle düzeltildi. Düzeltmeler sırasında görülen eksiklerden **8 yeni komut ve seçenek** geliştirildi; bunların öne çıkanları, elle yapılan kural yazma işini otomatikleştiren `agent suggest-rule`, algılama kurallarının doğruluğunu karışıklık matrisi ve kesinlik/duyarlılık ile **ölçen** `agent eval` ve yapay zekâ ajanlarını aynı görevde yarıştıran `agent race`'tir. 38 düzeltmenin 36'sına test eklendi; bu testlerin hatayı yakaladığı CI'da düzeltme geri alınarak ölçüldü (bkz. [6. bölüm](#bolum-6)): testli 36 `fix:` commit'inin 22'sinde düzeltmesiz kırmızı, 11'inde düzeltmesiz derlenmiyor, 1'inde (#5934) yakalamıyor, 2'si ölçülemedi (issue bazında 23 / 10 / 1 / 2); tüm değişiklikler projenin kendi CI kontrollerinden (lint, tüm test takımı, doküman testleri) geçti. Sonuç, upstream'e `git am` ile uygulanabilen **46 commit'lik bir yama serisi**dir.

## 📑 İçindekiler

1. [Bir bakışta](#bolum-1)
2. [Amaç ve kapsam](#bolum-2)
3. [Yöntem](#bolum-3)
4. [Hata düzeltmeleri](#bolum-4)
5. [Yeni özellikler](#bolum-5)
6. [Test ve doğrulama](#bolum-6)
7. [Commit serisi](#bolum-7)
8. [İncelenip kapsam dışı bırakılanlar](#bolum-8)
9. [Sınırlar ve şeffaflık](#bolum-9)
10. [Öğrenilenler](#bolum-10)
11. [Yeniden üretme](#bolum-11)
12. [Diğer projelere yenilikler: Zig ve pi](#bolum-12)
13. [Sunshine: Linux'ta çözünürlük eşleştirme ve arayüz](#bolum-13)

<a id="bolum-1"></a>

## 1. 📊 Bir bakışta

| Ölçüt | Değer |
|---|---|
| ✅ Düzeltilen hata (kod değişikliğiyle) | **38** |
| ✨ Yeni komut satırı özelliği (komut/seçenek) | **8** |
| 🧪 Eklenen otomatik test | **76** (72 Rust + 4 Bun/TypeScript) |
| 🔁 Master'da çözülmüş hatalara regresyon testi | 2 |
| 📝 Dokümantasyon düzeltmesi | 1 |
| 📦 Commit / değişen dosya | 46 commit · 105 dosya · +4.565 / −212 satır |
| 🎯 Algılama regresyon kontrolü (`agent eval`, Devin örnek kümesi, 7 ekran) | **%100** (7/7; kurallar bu ekranlarla yazıldığı için genelleme değil regresyon ölçüsüdür) — [CI çalıştırması](https://github.com/umutbudun94/herdr/actions/runs/48296820378) |
| 🔖 Son doğrulanan sürüm | `herdr-fixes-v19` başı `ecc55405da7f` · tüm takımda **4.223 test geçti** (17 atlandı) — [CI çalıştırması](https://github.com/umutbudun94/herdr/actions/runs/48296820378) · aynı kod ağacı (`ee1a40b`); commit mesajlarına `Co-Authored-By` satırı eklenince SHA'lar değişti ([48301159856](https://github.com/umutbudun94/herdr/actions/runs/48301159856)) · sonra yalnızca test dosyasını değiştiren [`54fb443`](https://github.com/umutbudun94/herdr/commit/54fb443107e63de00d31e9965d5f638e1b8037a2) eklendi (macOS'ta socket yolu 104 bayt sınırını aşıyordu, [hata veren çalıştırma](https://github.com/umutbudun94/herdr/actions/runs/47709791385)); dal başı artık `54fb443`, bu commit tüm takımla henüz CI'da çalıştırılmadı |
| 🌍 Doküman dilleri | İngilizce, Japonca, Çince (çeviri eşliği CI'da kontrol edildi) |
| 🔍 İncelenip gerekçesiyle bırakılan | 20 issue + 3 grup |
| 🌐 Diğer projelere yenilik (Zig, pi) | **12** (Zig 4, pi 8; [ayrıntı](yenilikler/README.md)) |
| ☀️ Sunshine yeniliği (hocanın istediği çözünürlük + arayüz, 3 ek) | **5** · 57 yeni test ([ayrıntı](sunshine/README.md)) |

### Teslim edilenler

| Ne | Nerede |
|---|---|
| 📄 Bu rapor | [`odev/README.md`](README.md) |
| 📊 Excel tablosu (düzeltmeler, yeni özellikler, özet) | [`odev/herdr-odev-duzeltmeler.xlsx`](herdr-odev-duzeltmeler.xlsx) |
| 🌿 Kod (temiz commit serisi) | [`herdr-fixes-v19` dalı](https://github.com/umutbudun94/herdr/tree/herdr-fixes-v19) |
| 🩹 Yama dosyası + Excel | [Release `herdr-fixes-v19`](https://github.com/umutbudun94/herdr/releases/tag/herdr-fixes-v19) (ilk 45 commit; 46. commit olan macOS test düzeltmesi yalnızca dalda) |
| ⚙️ CI çalıştırmaları | herdr: [48296820378](https://github.com/umutbudun94/herdr/actions/runs/48296820378) · Zig/pi: [48298227159](https://github.com/umutbudun94/herdr/actions/runs/48298227159) · yayın: [48299615334](https://github.com/umutbudun94/herdr/actions/runs/48299615334), [48301159856](https://github.com/umutbudun94/herdr/actions/runs/48301159856). Actions geçmişindeki başarısız çalışmalar ara denemelerdir; geçerli kanıt bu çalışmalardır. |
| ☀️ Sunshine yenilikleri (rapor + fork) | [`odev/sunshine/`](sunshine/README.md) · [umutbudun94/Sunshine `odev-yenilikler-v2`](https://github.com/umutbudun94/Sunshine/tree/odev-yenilikler-v2) |
| 🌐 Zig ve pi yenilikleri (rapor + 2 yama serisi) | [`odev/yenilikler/`](yenilikler/README.md) · [Release `diger-projeler-v4`](https://github.com/umutbudun94/herdr/releases/tag/diger-projeler-v4) |

<a id="bolum-2"></a>

## 2. 🎯 Amaç ve kapsam

Ödev, gerçek bir açık kaynak projeye **katkı yapmak**: hataları düzeltmek, yenilik getirmek ve sonucu bir yama (patch) olarak yayımlamaktı. Seçilen proje herdr; Rust ile yazılmış, yapay zekâ kodlama ajanlarını terminal panellerinde çalıştıran, her ajanın o an **çalışıyor / bekliyor (bloke) / boşta / bitti** durumunu ekranını okuyarak algılayan bir araç.

**Kapsam kuralları:**

- ✅ Linux'ta yeniden üretilebilen ve otomatik testle kanıtlanabilen issue'lar
- ✅ En küçük, geriye uyumlu değişiklik; upstream'in kod stiline ve commit kurallarına uyum (algılama testleri, CHANGELOG ve yapay zekâ ortak yazar satırı hariç; bkz. [§9](#bolum-9))
- ❌ macOS/Windows'a özel, donanım isteyen (FIDO2, IBus) veya bakımcı kararı gerektiren konular (gerekçeleri [8. bölümde](#bolum-8))

<a id="bolum-3"></a>

## 3. 🛠️ Yöntem

```mermaid
flowchart LR
    A["Açık issue"] --> B{"Linux'ta üretilebilir<br/>ve test edilebilir mi?"}
    B -- Hayır --> X["Gerekçesiyle<br/>kapsam dışı"]
    B -- Evet --> C["Kök neden analizi"]
    C --> D["Önce hatayı yakalayan<br/>regresyon testi"]
    D --> E["En küçük düzeltme"]
    E --> F["CI: lint + tüm testler<br/>+ doküman kontrolleri"]
    F -- Geçti --> G["Tek konulu commit<br/>refs issue"]
    F -- Kaldı --> C
```

1. **Seçim:** Issue Linux'ta yeniden üretilebiliyor ve testle kanıtlanabiliyorsa seçildi.
2. **Kök neden:** Belirti kodda izlendi; düzeltme belirtiyi değil nedeni hedefledi.
3. **Önce test:** Hatayı yakalayan test yazıldı; testin düzeltmesiz kırmızı olup olmadığı her commit için CI'da ölçüldü ([6. bölüm](#bolum-6), [`kanit/failbefore.json`](kanit/failbefore.json)).
4. **En küçük değişiklik:** Davranış yalnızca hatalı durumda değişti; algılama kuralı değişen ajanların manifest sürümü yükseltildi ki kurulu kopyalar da güncellensin.
5. **Doğrulama:** Upstream'in kendi CI tarifleri çalıştırıldı (bkz. [6. bölüm](#bolum-6)).
6. **Commit kuralı:** Her düzeltme commit'i tek bir konuyu kapsar, `refs #<issue>` ile issue'ya bağlanır ve açıklayıcı bir gövde içerir (aynı kodu değiştiren iki issue çifti birer commit'te birleştirildi; bkz. [7. bölüm](#bolum-7)).

<a id="bolum-4"></a>

## 4. ✅ Hata düzeltmeleri

### Kategorilere göre dağılım

| Kategori | Sayı | Issue'lar |
|---|---|---|
| 🤖 Ajan algılama (ekran kuralları ve ajan tanıma) | 12 | [#6360](https://github.com/herdrdev/herdr/issues/6360), [#5775](https://github.com/herdrdev/herdr/issues/5775), [#5648](https://github.com/herdrdev/herdr/issues/5648), [#5934](https://github.com/herdrdev/herdr/issues/5934), [#5667](https://github.com/herdrdev/herdr/issues/5667), [#5888](https://github.com/herdrdev/herdr/issues/5888), [#6141](https://github.com/herdrdev/herdr/issues/6141), [#6133](https://github.com/herdrdev/herdr/issues/6133), [#6063](https://github.com/herdrdev/herdr/issues/6063), [#6104](https://github.com/herdrdev/herdr/issues/6104), [#5890](https://github.com/herdrdev/herdr/issues/5890), [#5924](https://github.com/herdrdev/herdr/issues/5924) |
| 💻 Komut satırı (CLI) davranışı | 9 | [#5778](https://github.com/herdrdev/herdr/issues/5778), [#5777](https://github.com/herdrdev/herdr/issues/5777), [#6129](https://github.com/herdrdev/herdr/issues/6129), [#6269](https://github.com/herdrdev/herdr/issues/6269), [#6270](https://github.com/herdrdev/herdr/issues/6270), [#5834](https://github.com/herdrdev/herdr/issues/5834), [#5744](https://github.com/herdrdev/herdr/issues/5744), [#5627](https://github.com/herdrdev/herdr/issues/5627), [#6276](https://github.com/herdrdev/herdr/issues/6276) |
| 🔌 Ajan entegrasyonları (hook/eklenti) | 7 | [#5970](https://github.com/herdrdev/herdr/issues/5970), [#6146](https://github.com/herdrdev/herdr/issues/6146), [#6145](https://github.com/herdrdev/herdr/issues/6145), [#6209](https://github.com/herdrdev/herdr/issues/6209), [#6208](https://github.com/herdrdev/herdr/issues/6208), [#5607](https://github.com/herdrdev/herdr/issues/5607), [#5570](https://github.com/herdrdev/herdr/issues/5570) |
| ⚙️ Sunucu, performans ve kaynak yönetimi | 6 | [#6234](https://github.com/herdrdev/herdr/issues/6234), [#6259](https://github.com/herdrdev/herdr/issues/6259), [#6351](https://github.com/herdrdev/herdr/issues/6351), [#5994](https://github.com/herdrdev/herdr/issues/5994), [#6291](https://github.com/herdrdev/herdr/issues/6291), [#5767](https://github.com/herdrdev/herdr/issues/5767) |
| 🎨 Yapılandırma ve arayüz | 4 | [#6309](https://github.com/herdrdev/herdr/issues/6309), [#5675](https://github.com/herdrdev/herdr/issues/5675), [#5659](https://github.com/herdrdev/herdr/issues/5659), [#5786](https://github.com/herdrdev/herdr/issues/5786) |
| **Toplam** | **38** | |

### Tüm düzeltmeler

Her satırda: issue bağlantısı, sorunun kısa tanımı, yapılan değişiklik ve kanıt. 39–41. satırlar kod düzeltmesi değil, doküman ve regresyon testi katkılarıdır.

| # | Issue | Konu | Yapılan değişiklik | Test / kanıt |
|---|---|---|---|---|
| 1 | [#5970](https://github.com/herdrdev/herdr/issues/5970) | Python 3.6'da hook'ların çökmesi | time_ns yoksa time.time()*1e9 ile yedek hesaplama; Devin'de Optional ve stdout/stderr pipe; 13 entegrasyonun sürümü artırıldı. | Python 3.6 taklidiyle 13 hook eski kodda çöktü, yeni kodda rapor gönderdi; Rust testi korumasız time_ns çağrısını yakalıyor. |
| 2 | [#6309](https://github.com/herdrdev/herdr/issues/6309) | Yorumlu [ui.sound] başlığı config.toml'u bozuyor | Yorumu (tırnak dışındaysa) ve boşlukları temizleyip başlık adını çıkaran ortak yardımcı fonksiyon. | 7 yeni test: eski kodda 6'sı başarısız, yenisinde ilgili 12 testin tamamı geçti. |
| 3 | [#6276](https://github.com/herdrdev/herdr/issues/6276) | process-info boş argümanları atıyor | Sadece son NUL sonlandırıcı atılıyor, boş argümanlar korunuyor; ayrıştırma test edilebilir fonksiyona taşındı. | 3 yeni test (biri canlı süreçle): elle ölçümde eski ayrıştırmayla 2'si başarısız, yenisinde 3/3. CI'daki otomatik geri almada test, düzeltmenin eklediği fonksiyonu kullandığı için derlenmiyor. |
| 4 | [#5607](https://github.com/herdrdev/herdr/issues/5607) | Codex kurulumu tırnaklı ["features"] başlığını görmüyor | TOML anahtar adları bölümlere ayrılıp tırnaklı/tırnaksız biçimler eşit kabul ediliyor. | 3 yeni test; tüm çıktılar Python tomllib ile geçerli TOML. |
| 5 | [#5570](https://github.com/herdrdev/herdr/issues/5570) | Tırnaksız eski Codex hook kaydı kalıyor | Yol kabuk açısından güvenliyse tırnaksız biçim de tanınan biçimlere eklendi. | Issue'daki hooks.json ile benzetim: eski kodda 2 kayıt, yenisinde 1 kayıt. |
| 6 | [#5778](https://github.com/herdrdev/herdr/issues/5778) | server reload-config hata olsa da 0 ile çıkıyor | status 'failed' ise çıkış kodu 1; davranış 3 dilde dokümana eklendi. | Birim testi: failed → 1, applied/partial → 0. |
| 7 | [#5777](https://github.com/herdrdev/herdr/issues/5777) | config check geçersiz default_shell'i görmüyor | config check, yolu ya da PATH'teki adı kontrol edip bulunamazsa uyarı veriyor ve 1 ile çıkıyor. | Birim testi: boş, PATH'te olan, tam yol, eksik yol ve klasör durumları. |
| 8 | [#6146](https://github.com/herdrdev/herdr/issues/6146) | OpenCode tool.execute olayları ölü kod | İki hook doğru yere kaydedildi, alt oturum koruması paylaşıldı, ölü kod silindi; sürüm 14. | Bun testi: eski kodda başarısız, yenisinde geçti (12/12). |
| 9 | [#6145](https://github.com/herdrdev/herdr/issues/6145) | OpenCode childSessions haritası büyüyor | Sadece session.* olayları ekleniyor; session.deleted ilgili kaydı siliyor. | 2 Bun testi: eski kodda başarısız, yenisinde geçti. |
| 10 | [#6129](https://github.com/herdrdev/herdr/issues/6129) | agent rename --clear interactive_ready'i siliyor | Sadece görünen adı temizleyen yeni fonksiyon eklendi ve rename --clear'da kullanıldı. | Birim testi: ad temizlendikten sonra ajan hazır kalıyor. |
| 11 | [#6234](https://github.com/herdrdev/herdr/issues/6234) | Son panel kapanınca workspace.closed olayı gelmiyor | Çıkıştan önce alanın görüntüsü alınıyor; çıkıştan sonra alan yoksa elle kapatmadaki sırayla pane.closed ve workspace.closed yayınlanıyor. | 2 birim testi: tek panelin çıkışı 3 olayı doğru sırayla üretiyor; alan yaşıyorsa ek olay yok. |
| 12 | [#6259](https://github.com/herdrdev/herdr/issues/6259) | Yavaş ekran çizen programda geçmiş kesik okunuyor | Sessizlik en üst sayılmadan önce bu okumada görülen en yavaş çizimin 2 katı (en az 360, en çok 880 ms) kadar bir kez daha bekleniyor. | 2 birim testi: 130 ms geç çizim tırmanmayı sürdürüyor; gerçekten en üstteyse bekleme sonrası okuma bitiyor. |
| 13 | [#6351](https://github.com/herdrdev/herdr/issues/6351) | Panel kapanırken diğer istekler bekliyor | Kapatılan panellerin sinyal bekleme işi ayrı bir iş parçacığına alındı; sunucu kapanırken bu iş parçacıkları beklenir, hiçbir süreç sunucudan uzun yaşamaz. | Birim testi: HUP ve TERM'i yok sayan süreçte kapatma 200 ms'den kısa sürede dönüyor, süreç yine SIGKILL ile sonlanıyor. |
| 14 | [#5994](https://github.com/herdrdev/herdr/issues/5994) | İstemcisiz sunucu saniyede ~16 kez uyanıyor | Unix'te döngü soket okunabilir olunca uyanıyor; yedek uyanma 250 ms yerine 1 sn. Soket kaydedilemezse eski yönteme dönülüyor. | Birim testi: boş soket 500 ms boyunca döngüyü uyandırmıyor, bağlantı gelince 250 ms'den kısa sürede uyandırıyor. |
| 15 | [#6291](https://github.com/herdrdev/herdr/issues/6291) | Uzak CLI /tmp'de herdr-ssh-* klasör ve soket bırakıyor | Her yeni uzak çağrı, aynı kullanıcıya ait ve süreci artık çalışmayan herdr-ssh-*/herdr-api-ssh-* kayıtlarını siliyor; canlı süreçlerin, başka kullanıcıların kayıtları ve sembolik bağlar korunuyor. | 2 birim testi: isim ayrıştırma (benzer isimler eşleşmiyor) ve süpürme (yalnızca ölü sürecin klasörü ve soketi siliniyor). |
| 16 | [#6360](https://github.com/herdrdev/herdr/issues/6360) | Devin güven sorusunda 'bloke' görünmüyor | Sondaki boşluk kaldırıldı; kurulu kopyaların da güncellenmesi için manifest sürümü yükseltildi (2026.12.07.1). | Birim testi: issue'daki gerçek ekran metni Devin için 'Blocked' olarak algılanıyor. |
| 17 | [#6269](https://github.com/herdrdev/herdr/issues/6269) | machine rename etiketteki boşlukları saklıyor | Yeniden adlandırmada etiketin başındaki ve sonundaki boşluklar kırpılıyor. | Birim testi: '  Release \t' etiketi 'Release' olarak kaydediliyor. |
| 18 | [#6270](https://github.com/herdrdev/herdr/issues/6270) | machine rename aynı etiketi iki makineye veriyor | Başka makinenin kullandığı etiket reddediliyor; makinenin kendi etiketini koruması serbest, eski kayıtlar yüklenmeye devam ediyor. | 17. satırdaki birim testi: başka makinenin etiketi 'already exists' hatası veriyor, eski etiket değişmiyor. |
| 19 | [#5775](https://github.com/herdrdev/herdr/issues/5775) | Codex model seçici 'boşta' görünüyor | 'Press enter to confirm or esc to go back' de engelleyici olarak eklendi; manifest sürümü yükseltildi (2026.12.07.1). | Birim testi: issue'daki seçici ekranı Codex için 'Blocked' algılanıyor. |
| 20 | [#5648](https://github.com/herdrdev/herdr/issues/5648) | Devin'in yeni alt bilgi satırları tanınmıyor | thinking/running tools ('esc twice to interrupt' dahil) ve kuyruk satırı 'çalışıyor', soru seçici 'bloke' olarak eklendi; sürüm 2026.12.07.2. | Birim testi: 5 alt bilgi satırının her biri doğru duruma eşleniyor. |
| 21 | [#5934](https://github.com/herdrdev/herdr/issues/5934) | Muse paneli istemde beklerken hiç 'boşta' olmuyor | Boşta kuralı iki işareti de ([⟩❯]) kabul ediyor; manifest sürümü 2026.12.07.1. | Birim testi: iki istem işaretinde de Muse paneli 'Idle' algılanıyor. CI ölçümü: test düzeltmesiz de geçiyor, yani bu hatayı tek başına yakalamıyor (bilinen eksik). |
| 22 | [#5667](https://github.com/herdrdev/herdr/issues/5667) | Claude izin penceresi 'boşta' görünüyor | Yalnızca son ─ satırının altına bakan 'generic_permission_prompt' önceliği 960'a çıkarıldı; manifest sürümü 2026.12.07.1. | Birim testi: başıboş ─ satırının altındaki izin penceresi 'Blocked' algılanıyor. |
| 23 | [#5834](https://github.com/herdrdev/herdr/issues/5834) | Başka adla kurulu ajana agent prompt gönderilemiyor | Ön plandaki iş tanınmıyorsa: hook beklenen ajanı bildirmişse ve ön planda panelin kendi kabuğu değil başka bir iş varsa kabul ediliyor. Kabuğa dönülünce yine reddediliyor. | 4 birim testi: yeniden adlandırılmış ajan kabul, kabuk/rapor yok/yanlış ajan reddediliyor. |
| 24 | [#5744](https://github.com/herdrdev/herdr/issues/5744) | brush kabuğunda agent start paneli 'meşgul' sayıyor | brush ile ash, yash, oksh POSIX kabukları listeye eklendi (POSIX tırnaklama kullanıyorlar). | Birim testi: brush, /usr/bin/brush, ash, yash, oksh kabuk olarak tanınıyor; vim/cargo vb. tanınmıyor. |
| 25 | [#5675](https://github.com/herdrdev/herdr/issues/5675) | Fedora/Arch'ta bildirim sesi sessiz çalıyor | PATH'teki paplay pacat'a çözülüyorsa atlanıyor, sebebi hata listesine yazılıyor; pw-play/ffplay/mpg123/mpv deneniyor. | Birim testi: pacat'a sembolik bağlantı tanınıyor, gerçek dosya tanınmıyor. |
| 26 | [#5627](https://github.com/herdrdev/herdr/issues/5627) | agent start ile açılan ajan adını kaybediyor | Süre dolduğunda beklenen ajan çalışıyorsa ad korunuyor, ajan süresiz olarak boşta olmayı bekliyor. Ajan hiç görünmezse ad yine siliniyor. | Birim testi: süre aşımında 'worker' adı kalıyor, ajan boşta olunca hazır sayılıyor. |
| 27 | [#5767](https://github.com/herdrdev/herdr/issues/5767) | Geri yüklenen Claude oturumu yanlış klasörde açılıyor | Panelde devam ettirilebilir bir ajan çalışıyorsa, ön plandaki ajan sürecinin klasörü kaydediliyor. | Birim testi: ajan klasörü kabuk klasörüne tercih ediliyor; ajan yoksa veya yol göreliyse kabuk klasörü kalıyor. |
| 28 | [#5888](https://github.com/herdrdev/herdr/issues/5888) | Ajanın ilk açılış ekranları 'boşta' görünüyor | Her ekran kendi iki satırıyla tanınıp 'bloke' raporlanıyor; Claude ve Codex manifest sürümleri 2026.12.07.2. | Birim testi: dört ilk açılış ekranı da 'Blocked' algılanıyor. |
| 29 | [#6208](https://github.com/herdrdev/herdr/issues/6208) | Devin'de değişen oturum kaydedilmiyor | Devin'in son oturum raporu eskisinin yerine geçiyor (antigravity ile aynı kural). | Birim testi: session-a'dan sonra gelen session-b kaydediliyor. |
| 30 | [#5659](https://github.com/herdrdev/herdr/issues/5659) | Çalışma alanı değişince ajan listesi kaydırılmıyor | Çalışma alanı değişince liste, o alanın (önce aktif sekmesindeki) ajanını gösterecek kadar kaydırılıyor. | Birim testi: aktif sekmedeki ajan tercih ediliyor, yoksa ilk ajan, alan yoksa hiçbiri. |
| 31 | [#5786](https://github.com/herdrdev/herdr/issues/5786) | Önek tuşuna basınca ekranda kaçış dizisi görünüyor | Diziler yalnızca kurulumda kitty protokolünü doğrulayan terminallere gönderiliyor. | Mevcut klavye protokolü testleri CI'da geçiyor (fonksiyon doğrudan stdout'a yazdığı için ayrı birim testi yok). |
| 32 | [#6141](https://github.com/herdrdev/herdr/issues/6141) | agy dosya izin diyalogları 'boşta' görünüyor | Yeni file_permission_prompt kuralı 'Navigate · f full diff' ipucu satırını 'esc to cancel' ile birlikte görünce paneli bloke sayıyor. | Birim testi: issue'daki üç diyalog da 'Blocked' algılanıyor. |
| 33 | [#6133](https://github.com/herdrdev/herdr/issues/6133) | Kimi güven ekranı ve Grok giriş ekranı 'boşta' görünüyor | Kimi'nin eski ve yeni güven diyaloğu ile Grok'un tarayıcı onayı ekranı için 'blocked' kuralları; metinler Kimi Code kaynak kodundan doğrulandı. | 2 birim testi: üç Kimi ekranı ve Grok giriş ekranı 'Blocked' algılanıyor. |
| 34 | [#6209](https://github.com/herdrdev/herdr/issues/6209) | omp sıkıştırma sırasında 'boşta' görünüyor | Entegrasyon sıkıştırma olaylarını izliyor; iptal, olayın abort sinyaliyle yakalanıyor. | Bun testi: başlangıçta 'working', bitişte ve iptalde 'idle'. |
| 35 | [#5924](https://github.com/herdrdev/herdr/issues/5924) | Qoder CN CLI (Windows) hiç ajan olarak algılanmıyor | Sürümlü ikili adları (qoderclicn-1.1.85.exe, qodercli-<sürüm>) Qoder olarak tanınıyor; Muse'daki muse-bin-<sürüm> yaklaşımıyla aynı. | Birim testi: sürümlü adlar ve Windows yolu tanınıyor; qodercli-helper gibi adlar tanınmıyor. |
| 36 | [#6063](https://github.com/herdrdev/herdr/issues/6063) | Claude --name oturumunda izin diyaloğu 'done' görünüyor | Yeni prompt_box_numbered_dialog kuralı (öncelik 955) giriş kutusu bölgesindeki '❯ 1. Yes' / '2. Yes\|No' listesini bloke sayıyor. | Birim testi: issue'daki WebFetch diyaloğu adlandırılmış oturumda 'Blocked'. |
| 37 | [#6104](https://github.com/herdrdev/herdr/issues/6104) | Dar panelde kısaltılmış oturum adı Claude giriş kutusunu gizliyor | '…' ile kesilmiş başlıkla başlayıp tirelerle biten satır da yatay çizgi sayılıyor; giriş kutusu bölgesi yeniden bulunuyor. | Birim testi: kesilmiş başlık satırı çizgi sayılıyor, giriş kutusu gövdesi '❯' döndürüyor; 'Thinking…' çizgi sayılmıyor. |
| 38 | [#5890](https://github.com/herdrdev/herdr/issues/5890) | Cursor güven modali 'boşta' görünüyor, ilk prompt kayboluyor | Yeni workspace_trust_prompt kuralı 'Do you trust the contents of this directory?' modalını bloke sayıyor. | Birim testi: issue'daki modal 'Blocked' algılanıyor. |
| 39 | [#5968](https://github.com/herdrdev/herdr/issues/5968) | Terminal zili (bell) davranışı dokümante değil | Koddan doğrulanan davranış İngilizce, Japonca ve Çince dokümana eklendi. | Doküman testleri ve çeviri başlık eşleşmesi kontrolü geçti. |
| 40 | [#6344](https://github.com/herdrdev/herdr/issues/6344) | agent prompt -- işaretini hedef sanıyor | Beklenen davranışı sabitleyen regresyon testleri eklendi. | Testler güncel kodda geçti: hata master'da zaten çözülmüş. |
| 41 | [#6255](https://github.com/herdrdev/herdr/issues/6255) | Seçenek argümandan önce yazılınca hata | Beklenen davranışı sabitleyen regresyon testleri eklendi (pane ve plugin komutları). | Testler güncel kodda geçti: hata master'da zaten çözülmüş. |

<a id="bolum-5"></a>

## 5. ✨ Yeni özellikler

Hataları düzeltirken `herdr agent` komutlarında tekrar eden ihtiyaçlar fark edildi ve **7 yeni komut ile 1 yeni seçenek** (`agent list --status`) eklendi. Hepsi **istemci tarafında**, mevcut API üzerine kuruldu: sunucu protokolü değişmedi, bu yüzden eski sunucularla da çalışırlar. Her biri birim testli, üç dilde dokümanlı ve CI'da doğrulandı.

| # | Komut | Ne işe yarar | Zorluk | Test / kanıt |
|---|---|---|---|---|
| 1 | `herdr agent list --status blocked` | Ajanları duruma göre süzer; seni bekleyenleri tek komutla gösterir | 🟢 | Ayrıştırma, geçersiz durum reddi, süzme sonucu |
| 2 | `herdr agent summary [--json]` | Tek satır özet: `1 blocked · 2 working · 3 idle`; kabuk istemine konabilir | 🟢 | Sıralama, sayılar, JSON, boş liste |
| 3 | `herdr agent top [--once]` | 📊 `htop` benzeri **canlı ajan panosu**; bekleyen ajanlar en üstte | 🟢 | Sıralama, uzun ad kısaltma, odak işareti, seçenekler |
| 4 | `herdr agent wait-all [--until …]` | Birden çok ajanın hepsi bitene kadar bekler (betikler için) | 🟡 | "Hepsi hazır" koşulu, seçenekler |
| 5 | `herdr agent check-manifest DOSYA` | Kendi yazdığın algılama kuralı dosyasını kurmadan doğrular | 🟡 | Gerçek manifest geçer; bilinmeyen id uyarı; bozuk dosya red |
| 6 | `herdr agent race A B … --prompt METİN` | 🏁 **Ajan yarışı**: aynı görevi birden çok yapay zekâya verip bitiş sürelerine göre sıralar | 🟡 | Sıralama, bloke/zaman aşımı/kapanan ajan, hızlı bitiren ajan |
| 7 | `herdr agent suggest-rule --file EKRAN --agent AJAN` | ⭐ Kayıtlı ekrandan **algılama kuralı taslağı üretir** ve taslağın aynı ekranla eşleştiğini kontrol eder (başka ekranlara etkisini `agent eval` ölçer) | 🔴 | Doğru satır seçimi, sayaç eleme, taslağın eşleşmesi |
| 8 | `herdr agent eval KLASÖR --agent AJAN` | 🎯 Etiketli ekran kümesinde algılama kurallarının **doğruluğunu ölçer**: doğruluk, karışıklık matrisi, durum başına kesinlik ve duyarlılık, yanlış sınıflanan her ekran ve onu eşleyen kural | 🔴 | Matris ve metrikler, tanımsız kesinlik (`-`), klasör düzeni, CRLF, hatalı etiket → çıkış kodu 1, 7 ekranlık örnek küme %100 |

### ⭐ Öne çıkan 1: elle yapılan işi otomatikleştiren `suggest-rule`

38 düzeltmenin 11'i ekran algılama kuralıydı ve hepsinde aynı dört adım elle tekrarlandı:

```
1. Hatalı ekranı oku
2. O ekrana özgü, ayırt edici cümleyi bul   ("Do you trust the contents of this directory?")
3. TOML kuralı yaz                         (state = "blocked", contains = [...])
4. Önceliği, bugün eşleşen kuralın üstüne koy
```

`herdr agent suggest-rule` 2–4. adımları otomatikleştirir:

| Adım | Ne yapıyor? |
|---|---|
| Aday seçimi | Ekranın alttaki 12 dolu satırını alır; çerçeveleri ve süre/sayaç gibi her karede değişen satırları eler |
| Puanlama (özellik seçimi) | Soru işareti ve istem kelimeleri (`allow`, `trust`, `press enter`, `esc`…) içeren satırlara yüksek puan verir; en ayırt edici 2 satırı seçer |
| Öncelik | Ekranı mevcut kurallarla sınıflandırır; eşleşen kuralın önceliğinin 5 fazlasını verir |
| Doğrulama | Taslağı gerçek algılama motoruyla derler ve aynı ekranda eşleştiğini kontrol eder |

```
$ herdr agent suggest-rule --file ekran.txt --agent cursor
agent: cursor
detected today: <bugünkü durum ve eşleşen kural>
suggested rule (matches this screen):

[[rules]]
id = "suggested_blocked"
state = "blocked"
priority = <eşleşen kuralın önceliği + 5, eşleşme yoksa 300>
region = "bottom_non_empty_lines(12)"
visible_blocker = true
contains = ["connect to the remote sandbox", "press enter to connect, esc to skip"]
```

Araç kesin kural değil **taslak** önerir; son karar insanda kalır.

### 🏁 Öne çıkan 2: yapay zekâ ajanlarını yarıştıran `agent race`

Aynı görevi birden çok ajana (örneğin Claude Code ve Codex) aynı anda verir ve hangisinin daha önce bitirdiğini ölçer.

```
$ herdr agent race claude-pane codex-pane --prompt "add tests for the parser"
race: add tests for the parser

1.  claude-pane          claude       done       42.3s  winner
2.  codex-pane           codex        done       58.1s
```

*(Süreler örnektir; çıktı biçimi birim testleriyle sabitlenmiştir. Yarış yalnızca **bitiş süresini** ölçer, cevabın doğruluğunu ya da kalitesini değil.)*

| Durum | Nasıl ele alınıyor? |
|---|---|
| Yarış öncesi | Her ajan boşta ya da bitmiş olmalı; çalışan/bekleyen ajan varsa yarış başlamaz (adil başlangıç) |
| Bitiş | Ajan "çalışıyor"dan sonra boşta/bitti durumuna dönünce; çok hızlı bitip "çalışıyor" hiç görünmezse 5 sn sonra |
| Adil zamanlama | Her ajanın saati **kendi istemi kabul edildiği anda** başlar; istemler sırayla gönderildiği için sonraki ajanlar öncekilerin gönderim süresiyle cezalandırılmaz (ayrı `fix:` commit'i ve birim testi) |
| İzin isteyen ajan | Sıralamaya girmez, `blocked · needs you` olarak listelenir |
| Kapanan ajan / süre aşımı | `gone` / `timeout` olarak, sırasız listelenir |
| Betik kullanımı | `--json` ile her ajan için `rank`, `outcome`, `seconds` |

### 🎯 Öne çıkan 3: algılama kurallarını ölçen `agent eval`

38 düzeltmenin 11'i, tek bir ekrana bakılarak yazılmış algılama kuralıdır; `suggest-rule` da taslağı yalnızca geldiği ekranla dener. Bir kuralın **başka ekranları bozup bozmadığını** ölçen bir araç yoktu. `agent eval`, makine öğrenmesindeki değerlendirme yöntemini algılama kurallarına uygular: her klasör adı beklenen durumdur (`KLASÖR/<durum>/*.txt`), her ekran kurulu kurallarla sınıflanır.

```
$ herdr agent eval tests/fixtures/detection-corpus/devin --agent devin
agent: devin · 7 screens · accuracy 100.0% (7/7)

expected \ detected      idle  working  blocked
idle                        1        0        0
working                     0        4        0
blocked                     0        0        2

state       precision   recall  screens
idle           100.0%   100.0%        1
working        100.0%   100.0%        4
blocked        100.0%   100.0%        2

every screen matches its folder
```

*(Gerçek çıktı: [CI çalıştırması](https://github.com/umutbudun94/herdr/actions/runs/48296820378). Örnek küme, Devin algılama testlerindeki ekranlardan oluşur.)*

| Ölçüt | Tanım |
|---|---|
| Doğruluk | doğru sınıflanan ekran / tüm ekranlar |
| Kesinlik (precision) | X diye algılananlardan gerçekten X olanların oranı; hiç X algılanmadıysa tanımsızdır ve `-` yazılır (NaN değil) |
| Duyarlılık (recall) | gerçekte X olanlardan X diye algılananların oranı |

Yanlış sınıflanan her ekran, onu eşleyen kuralın adı ve önceliğiyle listelenir; tek bir hata bile varsa çıkış kodu 1 olur, böylece bir ekran kümesi CI'da manifest değişikliklerini korur. CI'da kasıtlı olarak **yanlış etiketlenmiş** bir küme de denendi (bir çalışma alanı güven istemi ekranı `idle` klasörüne kondu). Komut 1 ile çıktı, hatalı ekranı ve onu eşleyen kuralı adıyla gösterdi; hiç beklenmeyen `blocked` durumunun duyarlılığı tanımsız olduğu için `-` yazıldı:

```
$ herdr agent eval yanlis-kume --agent devin      # çıkış kodu 1
agent: devin · 2 screens · accuracy 50.0% (1/2)

expected \ detected      idle  blocked
idle                        1        1

state       precision   recall  screens
idle           100.0%    50.0%        2
blocked          0.0%        -        0

misclassified:
  idle/workspace-trust.txt: expected idle, detected blocked (rule workspace_trust_prompt, priority 300)
```

### 📊 `agent top` — canlı ajan panosu

```
herdr agents · 1 blocked · 1 working · 1 idle

STATE     AGENT         NAME                      PANE
blocked   cursor        migration                 p3
working   claude        api refactor              p2 *
idle      codex         docs                      p1
```

Bekleyen ajanlar her zaman en üstte; `*` odaktaki paneli gösterir. Varsayılan olarak her saniye yenilenir, `--once` tek kare basar.

<a id="bolum-6"></a>

## 6. 🧪 Test ve doğrulama

Her teslim, `apply-fixes` dalındaki bir GitHub Actions iş akışında **temiz bir Ubuntu makinesinde** şu adımlardan geçti; adımlardan biri başarısız olsaydı hiçbir şey yayımlanmazdı:

| Adım | Komut | Ne kontrol ediyor? |
|---|---|---|
| Yama bütünlüğü | `sha256sum -c` + `git am` + ağaç karşılaştırması | Yayımlanan kod, test edilen kodla birebir aynı |
| Biçim ve lint | `just lint` (`cargo fmt --check`, `cargo clippy -D warnings`) | Stil ve uyarısız derleme |
| Tüm testler | `cargo nextest run` | Projenin tüm Rust test takımı + eklenen 72 test |
| Algılama doğruluğu | `herdr agent eval` örnek küme + hatalı etiketli küme | Gerçek binary ile %100 sonuç; hatalı kümede çıkış kodu 1 |
| Bakım testleri | `just maintenance-test`, `just ui-hot-path-architecture-test` | Mimari kurallar |
| Entegrasyon | `just integration-assets-test` (Bun) | Ajan eklentileri; eklenen 4 TypeScript testi |
| Doküman | `just docs-contract-test` + çeviri eşliği | Doküman sözleşmesi, 3 dilde başlık uyumu |

**Test ilkesi:** Her düzeltmenin testi, hatanın senaryosunu doğrudan kodlar. Bunun gerçekten hatayı yakaladığı **CI'da ölçüldü** ([çalıştırma 48378845512](https://github.com/umutbudun94/herdr/actions/runs/48378845512)): her `fix:` commit'inde yeni testler önce düzeltmeyle, sonra yalnızca düzeltme geri alınmışken çalıştırıldı (testler aynen kaldı; geri alınan: kural `.toml`'ları, hook betikleri ve Rust dosyalarında test modülü dışındaki değişiklikler). Sonuç (38 commit): **22** commit'te test düzeltmesiz kırmızı, düzeltmeyle yeşil; 11 commit'te test, düzeltmenin eklediği koda dayandığı için düzeltmesiz derlenmiyor; 1 commit'te test düzeltmesiz de geçiyor (yani hatayı tek başına yakalamıyor); 2 commit ölçülemedi (geri alma testi de kaldırdı); 2 commit'te yeni test yok (mevcut test güncellendi). Issue bazında (Excel L sütunu) sayılar 23 / 10 / 1 / 2 / 2'dir; fark, #5970'in iki commit'e bölünmesi, #6146+#6145 ve #6269+#6270'in birer commit olması ve issue'su olmayan `agent race` düzeltmesinden gelir. Ayrıntı aşağıdaki tabloda; ham sonuçlar: [`kanit/failbefore.json`](kanit/failbefore.json).

<details><summary>🔬 Düzeltmesiz test sonuçları (38 commit)</summary>

| Commit | Düzeltme | Sonuç | Düzeltmesiz test çıktısı |
|---|---|---|---|
| [`61bcd69`](https://github.com/umutbudun94/herdr/commit/61bcd697f9ee8e551ebda060c2e3ba0e7b829a87) | report claude sessions on python without time.time_ns | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`7b21aff`](https://github.com/umutbudun94/herdr/commit/7b21afffcb3d0f42ce64caacf16d9ee2859e8ab0) | edit commented config section headers in place | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 7 run, 1 passed, 6 failed |
| [`1f3b3c0`](https://github.com/umutbudun94/herdr/commit/1f3b3c0a985f4cb97253522d3066199ca5d222eb) | keep empty arguments in linux process argv | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`04de487`](https://github.com/umutbudun94/herdr/commit/04de4873110f54ac9c7c7db2612db151093d91d5) | merge codex hooks flag into quoted features table | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 3 run, 1 passed, 2 failed |
| [`b9d97fd`](https://github.com/umutbudun94/herdr/commit/b9d97fdbbb77768c82d8bc3c1d890fe7548abb9a) | treat unquoted bash hook commands as herdr-owned | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 2 run, 0 passed, 2 failed |
| [`4aea754`](https://github.com/umutbudun94/herdr/commit/4aea7542c354f560174f3771d3c6f707f5a45427) | run every python hook on python without time.time_ns | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`716859e`](https://github.com/umutbudun94/herdr/commit/716859e0b9459f9e8856af7d10e64f0e45fcda15) | exit non-zero when server reload-config fails | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`7ae90da`](https://github.com/umutbudun94/herdr/commit/7ae90daf22cc8049e26f9797b2e771f6324703fe) | report an unusable default_shell in config check | ❔ ölçülemedi (geri alma, testi de kaldırdı) |  |
| [`2c2cca5`](https://github.com/umutbudun94/herdr/commit/2c2cca5396af50f2a537fd2b8f23e0e5012ad2fd) | report opencode tool calls and prune its child session map | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 3 fail |
| [`26b674f`](https://github.com/umutbudun94/herdr/commit/26b674faa423362c96db963838f2492db5bf4ba2) | keep a managed agent ready after agent rename --clear | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`dbf587c`](https://github.com/umutbudun94/herdr/commit/dbf587c460e54ffd47ab67cab6c90b2abf0ddbf1) | emit workspace.closed when the last pane exits | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 2 run, 1 passed, 1 failed |
| [`8980de6`](https://github.com/umutbudun94/herdr/commit/8980de6278d874fe358ff63f455041375089ba5b) | don't end an alternate-screen read at the first slow redraw | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`c7db658`](https://github.com/umutbudun94/herdr/commit/c7db65869bb09967c07000189180e4b65525b76c) | stop a closing pane from holding up other requests | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`f45afd1`](https://github.com/umutbudun94/herdr/commit/f45afd1df35ffb52675efad5f7f064877a8ab8a5) | wake the idle server on client connections instead of polling | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`ccdeffa`](https://github.com/umutbudun94/herdr/commit/ccdeffa72ab1cf60682ced0da93c0ea9b081d7b8) | sweep ssh dirs and sockets left by exited remote CLI calls | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`40efbbe`](https://github.com/umutbudun94/herdr/commit/40efbbe700c68688059f242beec050319c6049c0) | detect devin's workspace trust prompt as blocked | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`daae371`](https://github.com/umutbudun94/herdr/commit/daae371c2d0981baea491b58ea55a02e2cca240b) | trim machine labels on rename and refuse taken labels | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`632451b`](https://github.com/umutbudun94/herdr/commit/632451bdc064be9ba15428e5552c3025aad29b07) | report codex pickers that end in esc to go back as blocked | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`e01cc28`](https://github.com/umutbudun94/herdr/commit/e01cc28818574bcd673066b56d9d171f69355c4f) | recognize the current devin thinking, queued and question footers | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`afe9e41`](https://github.com/umutbudun94/herdr/commit/afe9e4123bc847bcafd8144bf04d8de06b22e688) | read muse panes at the ❯ prompt as idle | ⚪ düzeltmesiz de yeşil (test hatayı yakalamıyor) |  |
| [`da79ff0`](https://github.com/umutbudun94/herdr/commit/da79ff0f3ca36eff2e77ec69b19f7ca340dbf4a8) | keep claude permission dialogs blocked below a stray rule | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`3bb042e`](https://github.com/umutbudun94/herdr/commit/3bb042e9b2c4e92fe87fe7d5509392c795143cf5) | let agent prompt reach a reported agent under another binary name | ❔ ölçülemedi (geri alma, testi de kaldırdı) |  |
| [`d67b5da`](https://github.com/umutbudun94/herdr/commit/d67b5da1fe63870310eeb64f0ea96e82452f21bd) | accept brush and other POSIX shells as available pane shells | — yeni test yok (mevcut test güncellendi) |  |
| [`c2b4827`](https://github.com/umutbudun94/herdr/commit/c2b48276c102e6a1e2c1b4bd9e6e337fd258f737) | skip a paplay that is pacat when playing linux sounds | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`2e7376e`](https://github.com/umutbudun94/herdr/commit/2e7376e5ec1e0b15965cf441c1ac8d8ce983b340) | keep an agent's name when its first turn outlasts agent start | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`ef71300`](https://github.com/umutbudun94/herdr/commit/ef7130016f29f55b478dd3445aa9a815c827da41) | restore a resumed agent in the directory it ran in | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`1b886cc`](https://github.com/umutbudun94/herdr/commit/1b886ccd7cd0b157ce901e62dc0f95d410a5d0e7) | report claude and codex first-run screens as blocked | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`74d2a33`](https://github.com/umutbudun94/herdr/commit/74d2a33b1c3d5fb9cf318348d20290c0fdc1ed0a) | let a devin session switched in-process replace the stored one | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`13d07fb`](https://github.com/umutbudun94/herdr/commit/13d07fb3db7c71fea8b5a3497ea2b135e012d303) | reveal the focused workspace's agents after a workspace switch | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |
| [`c939955`](https://github.com/umutbudun94/herdr/commit/c939955ef52b318cbb7b646710e5f96937951b88) | send kitty keyboard stack changes only to hosts that support them | — yeni test yok (mevcut test güncellendi) |  |
| [`239a260`](https://github.com/umutbudun94/herdr/commit/239a260c72129b83a2f4d1819753abe84620b385) | block agy file create and edit permission dialogs | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`74f9947`](https://github.com/umutbudun94/herdr/commit/74f9947cfa568b1a9bb7132abe4f3435ab5af452) | block kimi folder trust and grok sign-in screens | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 2 run, 0 passed, 2 failed |
| [`2bd160e`](https://github.com/umutbudun94/herdr/commit/2bd160e5a4adbbabcdb761ce7e925574d1f97d40) | report omp as working while it compacts the context | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 fail |
| [`151a885`](https://github.com/umutbudun94/herdr/commit/151a88581262e31b99e108cfaf84bc8b62aff547) | identify qoder's versioned cli binaries | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`515a041`](https://github.com/umutbudun94/herdr/commit/515a041f4d5c7f23a53775052c502c840ebf726d) | block claude permission dialogs in named sessions | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`c65bf54`](https://github.com/umutbudun94/herdr/commit/c65bf54791a2a1f5fa357795dd586b9b55aea6a6) | find claude's prompt box under a truncated session name | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`412d412`](https://github.com/umutbudun94/herdr/commit/412d41269355f9cf43f102dba882b295169abe07) | block cursor's workspace trust modal | 🔴→🟢 düzeltmesiz kırmızı, düzeltmeyle yeşil | 1 run, 0 passed, 1 failed |
| [`1fe28d1`](https://github.com/umutbudun94/herdr/commit/1fe28d112ef62eb001c5970a21ed4142b496b931) | time each agent race racer from its own prompt | 🧱 test, düzeltmenin eklediği koda dayanıyor (düzeltmesiz derlenmez) |  |

</details>

<a id="bolum-7"></a>

## 7. 🔗 Commit serisi

**Katkılar ile commit'lerin eşleşmesi (toplam 46):**

| Katkı | Commit | Not |
|---|---|---|
| 38 hata düzeltmesi | 37 `fix:` | #5970 iki commit'e bölündü (önce Claude hook'u, sonra tüm hook'lar); #6146/#6145 ve #6269/#6270 aynı kodu değiştirdiği için birer commit'te birleştirildi |
| 2 regresyon testi (#6344, #6255) | 1 `test:` | İki issue aynı komut satırı ayrıştırıcısını sınıyor |
| 1 doküman düzeltmesi (#5968) | 1 `docs:` | |
| 8 yeni komut/seçenek | 4 `feat:` | list --status/summary/wait-all/check-manifest · suggest-rule · top/race · eval |
| `agent race` adil zamanlama | 1 `fix:` | Her yarışçının süresi kendi isteminden ölçülür |
| macOS test kararlılığı | 1 `test:` | `claude_session_hook_reports_on_python_without_time_ns` testi socket'i kısa bir yolda açar; macOS'ta 104 baytlık `SUN_LEN` sınırı aşılmaz |
| Değişiklik günlüğü | 1 `docs:` | `CHANGELOG.md`'ye her düzeltme için kullanıcıya dönük bir `Fixed` satırı (issue numarasıyla). ⚠️ Yalnızca ders için tutuldu; upstream'de bu girdileri sürüm öncesi bakımcı yazar (bkz. [§9](#bolum-9)) |
| **Toplam** | **46** | 37 + 1 (race) `fix:` + 2 `test:` + 2 `docs:` + 4 `feat:` |

Aşağıdaki liste CI tarafından `herdr-fixes-v19` dalından otomatik üretilmiştir; her satır GitHub'daki commit'e bağlantıdır.

| # | Commit | Açıklama |
|---|---|---|
| 1 | [`61bcd69`](https://github.com/umutbudun94/herdr/commit/61bcd697f9ee8e551ebda060c2e3ba0e7b829a87) | fix: report claude sessions on python without time.time_ns |
| 2 | [`7b21aff`](https://github.com/umutbudun94/herdr/commit/7b21afffcb3d0f42ce64caacf16d9ee2859e8ab0) | fix: edit commented config section headers in place |
| 3 | [`1f3b3c0`](https://github.com/umutbudun94/herdr/commit/1f3b3c0a985f4cb97253522d3066199ca5d222eb) | fix: keep empty arguments in linux process argv |
| 4 | [`04de487`](https://github.com/umutbudun94/herdr/commit/04de4873110f54ac9c7c7db2612db151093d91d5) | fix: merge codex hooks flag into quoted features table |
| 5 | [`b9d97fd`](https://github.com/umutbudun94/herdr/commit/b9d97fdbbb77768c82d8bc3c1d890fe7548abb9a) | fix: treat unquoted bash hook commands as herdr-owned |
| 6 | [`1666a46`](https://github.com/umutbudun94/herdr/commit/1666a46727ff5f5be06ca19783ef6867d1c12a06) | docs: describe terminal bell forwarding |
| 7 | [`5a22590`](https://github.com/umutbudun94/herdr/commit/5a225903d1b9e4811019ff108f3e2237d4642b64) | test: cover cli option order from #6344 and #6255 |
| 8 | [`4aea754`](https://github.com/umutbudun94/herdr/commit/4aea7542c354f560174f3771d3c6f707f5a45427) | fix: run every python hook on python without time.time_ns |
| 9 | [`716859e`](https://github.com/umutbudun94/herdr/commit/716859e0b9459f9e8856af7d10e64f0e45fcda15) | fix: exit non-zero when server reload-config fails |
| 10 | [`7ae90da`](https://github.com/umutbudun94/herdr/commit/7ae90daf22cc8049e26f9797b2e771f6324703fe) | fix: report an unusable default_shell in config check |
| 11 | [`2c2cca5`](https://github.com/umutbudun94/herdr/commit/2c2cca5396af50f2a537fd2b8f23e0e5012ad2fd) | fix: report opencode tool calls and prune its child session map |
| 12 | [`26b674f`](https://github.com/umutbudun94/herdr/commit/26b674faa423362c96db963838f2492db5bf4ba2) | fix: keep a managed agent ready after agent rename --clear |
| 13 | [`dbf587c`](https://github.com/umutbudun94/herdr/commit/dbf587c460e54ffd47ab67cab6c90b2abf0ddbf1) | fix: emit workspace.closed when the last pane exits |
| 14 | [`8980de6`](https://github.com/umutbudun94/herdr/commit/8980de6278d874fe358ff63f455041375089ba5b) | fix: don't end an alternate-screen read at the first slow redraw |
| 15 | [`c7db658`](https://github.com/umutbudun94/herdr/commit/c7db65869bb09967c07000189180e4b65525b76c) | fix: stop a closing pane from holding up other requests |
| 16 | [`f45afd1`](https://github.com/umutbudun94/herdr/commit/f45afd1df35ffb52675efad5f7f064877a8ab8a5) | fix: wake the idle server on client connections instead of polling |
| 17 | [`ccdeffa`](https://github.com/umutbudun94/herdr/commit/ccdeffa72ab1cf60682ced0da93c0ea9b081d7b8) | fix: sweep ssh dirs and sockets left by exited remote CLI calls |
| 18 | [`40efbbe`](https://github.com/umutbudun94/herdr/commit/40efbbe700c68688059f242beec050319c6049c0) | fix: detect devin's workspace trust prompt as blocked |
| 19 | [`daae371`](https://github.com/umutbudun94/herdr/commit/daae371c2d0981baea491b58ea55a02e2cca240b) | fix: trim machine labels on rename and refuse taken labels |
| 20 | [`632451b`](https://github.com/umutbudun94/herdr/commit/632451bdc064be9ba15428e5552c3025aad29b07) | fix: report codex pickers that end in esc to go back as blocked |
| 21 | [`e01cc28`](https://github.com/umutbudun94/herdr/commit/e01cc28818574bcd673066b56d9d171f69355c4f) | fix: recognize the current devin thinking, queued and question footers |
| 22 | [`afe9e41`](https://github.com/umutbudun94/herdr/commit/afe9e4123bc847bcafd8144bf04d8de06b22e688) | fix: read muse panes at the ❯ prompt as idle |
| 23 | [`da79ff0`](https://github.com/umutbudun94/herdr/commit/da79ff0f3ca36eff2e77ec69b19f7ca340dbf4a8) | fix: keep claude permission dialogs blocked below a stray rule |
| 24 | [`3bb042e`](https://github.com/umutbudun94/herdr/commit/3bb042e9b2c4e92fe87fe7d5509392c795143cf5) | fix: let agent prompt reach a reported agent under another binary name |
| 25 | [`d67b5da`](https://github.com/umutbudun94/herdr/commit/d67b5da1fe63870310eeb64f0ea96e82452f21bd) | fix: accept brush and other POSIX shells as available pane shells |
| 26 | [`c2b4827`](https://github.com/umutbudun94/herdr/commit/c2b48276c102e6a1e2c1b4bd9e6e337fd258f737) | fix: skip a paplay that is pacat when playing linux sounds |
| 27 | [`2e7376e`](https://github.com/umutbudun94/herdr/commit/2e7376e5ec1e0b15965cf441c1ac8d8ce983b340) | fix: keep an agent's name when its first turn outlasts agent start |
| 28 | [`ef71300`](https://github.com/umutbudun94/herdr/commit/ef7130016f29f55b478dd3445aa9a815c827da41) | fix: restore a resumed agent in the directory it ran in |
| 29 | [`1b886cc`](https://github.com/umutbudun94/herdr/commit/1b886ccd7cd0b157ce901e62dc0f95d410a5d0e7) | fix: report claude and codex first-run screens as blocked |
| 30 | [`74d2a33`](https://github.com/umutbudun94/herdr/commit/74d2a33b1c3d5fb9cf318348d20290c0fdc1ed0a) | fix: let a devin session switched in-process replace the stored one |
| 31 | [`13d07fb`](https://github.com/umutbudun94/herdr/commit/13d07fb3db7c71fea8b5a3497ea2b135e012d303) | fix: reveal the focused workspace's agents after a workspace switch |
| 32 | [`c939955`](https://github.com/umutbudun94/herdr/commit/c939955ef52b318cbb7b646710e5f96937951b88) | fix: send kitty keyboard stack changes only to hosts that support them |
| 33 | [`239a260`](https://github.com/umutbudun94/herdr/commit/239a260c72129b83a2f4d1819753abe84620b385) | fix: block agy file create and edit permission dialogs |
| 34 | [`74f9947`](https://github.com/umutbudun94/herdr/commit/74f9947cfa568b1a9bb7132abe4f3435ab5af452) | fix: block kimi folder trust and grok sign-in screens |
| 35 | [`2bd160e`](https://github.com/umutbudun94/herdr/commit/2bd160e5a4adbbabcdb761ce7e925574d1f97d40) | fix: report omp as working while it compacts the context |
| 36 | [`151a885`](https://github.com/umutbudun94/herdr/commit/151a88581262e31b99e108cfaf84bc8b62aff547) | fix: identify qoder's versioned cli binaries |
| 37 | [`515a041`](https://github.com/umutbudun94/herdr/commit/515a041f4d5c7f23a53775052c502c840ebf726d) | fix: block claude permission dialogs in named sessions |
| 38 | [`c65bf54`](https://github.com/umutbudun94/herdr/commit/c65bf54791a2a1f5fa357795dd586b9b55aea6a6) | fix: find claude's prompt box under a truncated session name |
| 39 | [`412d412`](https://github.com/umutbudun94/herdr/commit/412d41269355f9cf43f102dba882b295169abe07) | fix: block cursor's workspace trust modal |
| 40 | [`ffb7080`](https://github.com/umutbudun94/herdr/commit/ffb7080d46586d2a3cf35285b90695742c31fd76) | feat: add agent status filter, summary, wait-all and manifest check |
| 41 | [`03843ee`](https://github.com/umutbudun94/herdr/commit/03843eebf1172067b4dd2990293efcdd5f4b64c0) | feat: draft detection rules from a saved screen with agent suggest-rule |
| 42 | [`09ce821`](https://github.com/umutbudun94/herdr/commit/09ce821069fa8666ce6c09ac22e06b473a725b4f) | feat: add agent top dashboard and agent race |
| 43 | [`09bc0f7`](https://github.com/umutbudun94/herdr/commit/09bc0f769e486cb3e273b0c0d65f8708ee75ad0b) | docs: list every fix in the changelog |
| 44 | [`1fe28d1`](https://github.com/umutbudun94/herdr/commit/1fe28d112ef62eb001c5970a21ed4142b496b931) | fix: time each agent race racer from its own prompt |
| 45 | [`ecc5540`](https://github.com/umutbudun94/herdr/commit/ecc55405da7fef45987b97e2ed35da55995a3d27) | feat: measure detection accuracy with agent eval |
| 46 | [`54fb443`](https://github.com/umutbudun94/herdr/commit/54fb443107e63de00d31e9965d5f638e1b8037a2) | test: keep the python hook socket path under the macOS limit |

<a id="bolum-8"></a>

## 8. 🔍 İncelenip kapsam dışı bırakılanlar

Tekil issue'lar kod düzeyinde incelendi (ilgili dosyalar gerekçede belirtilmiştir); güvenli ve testle kanıtlanabilir bir düzeltme bu ortamda mümkün olmadığı için gerekçesiyle bırakıldı. Son üç satır, aynı nedenle grup halinde elenen issue'ları özetler.

| Issue | Konu | Gerekçe |
|---|---|---|
| #6069 | New Worktree seçili dalı kullanmıyor | Kod bilerek yeni worktree'yi deponun ana dalından başlatıyor (linked_worktree_source fonksiyonu). Davranışı değiştirmek proje ekibinin tasarım kararı. |
| #6271 | IBus ile Çince yazınca 'big5-0' çıkıyor | Gerçek X11 masaüstü ve IBus giriş yöntemi gerekiyor; burada yeniden üretilemiyor ve testle kanıtlanamıyor. |
| #5933 | Eklenti komutları göreli betik yolunu bulamıyor | Kod komutları zaten eklenti klasöründe (current_dir) çalıştırıyor. 'os error 2' bir başlatma hatası (program veya klasör yok); raporlayanın ortamına bağlı. |
| #5676 | Yapılandırma yeniden yüklenince ses kesiliyor | Kod analizi: istemci yeniden yüklemesi (client/config_reload.rs) sound_config'i tümüyle değiştiriyor; kabuk tarafı sound_enabled'ı yeniliyor (shell/config.rs); sunucu yalnızca 'enabled' ve ajan ayarına bakıyor (config/sound.rs: allows); oynatıcı geçersiz yolda gömülü sese düşüyor (sound.rs: play). Sesi kalıcı kapatan bir durum yok; hata yeniden üretilmeden kök neden kanıtlanamıyor. |
| #6246 | Bluefin'de geri yüklenen Claude devam etmiyor | Komut kabuk açılır açılmaz yazılıyor, karşılama betiği yazılanı yutuyor. Çözüm, olay döngüsüne 'kabuk istemi hazır olunca gönder' mekanizması eklemeyi gerektiriyor; Bluefin olmadan test edilemiyor. |
| #5724 | Yeni sekme menüsünden açılan ajan PATH'i eksik | Issue'da anlatılan 'sh -c ... exec $SHELL' başlatıcısı ve menü kodu güncel master'da yok; bu kod üzerinde düzeltilecek bir yer bulunamadı. |
| #6183 | Claude ekip modunda başlık 'çalışıyor' takılı kalıyor | Kök neden Claude Code'un eski 'meşgul' başlığını bırakması. Herdr'da düzeltmek algılama motoruna kural içi bölge desteği eklemeyi gerektiriyor ve normal turlarda 'çalışıyor' algısını bozma riski var. |
| #5688 | pi, Ctrl+G editöründen sonra durum bildirmiyor | Hook bildirimlerini bastıran yaşam döngüsü mantığında; yeniden üretmeden değiştirmek riskli. |
| #5791 | terminal attach girişi kuyruk dolunca kayboluyor | Çözüm için geri basınç tasarımı (okuma döngüsünü bekletme veya istemciye yeni hata mesajı) gerekiyor; küçük ve güvenli bir düzeltme değil. |
| #5787 | agent read 'recent' kaynağı tutarsız pencere döndürüyor | Issue bir hata raporundan çok bakımcıya soru ('recent çalışırken geçmişi içermeli mi?'). Alternatif ekran geçmişini okuma (server/alt_screen_read.rs) tasarımına bağlı; beklenen davranış tanımlanmadan değiştirmek doğru değil. |
| #5842 | WezTerm'de 'rgb:' renk yanıtları istemde görünüyor | Renk yanıtı filtreleme zaten var; raporlayan tetikleyiciyi bulamamış, burada yeniden üretilemiyor. |
| #5619 | Eklenti açılır penceresinde Textual fare tıklaması çalışmıyor | Kod analizi: istemci açılır pencerede basma/bırakmayı iletiyor (shell/mouse.rs, mouse_reporting jesti), sunucu olayları açılır pencere terminaline yazıyor (server/pane_input.rs); açılır pencere varken yüzey her seferinde tam gönderildiği için fare modu bayrağı bayatlamıyor. Kopukluk bulunamadı; Textual kurulamadığı (ağ kapalı) için yeniden üretilemedi. |
| #6213 | Yeni worktree seçilince ajan paneli boş | Kod analizi: agent start mevcut panelde çalışıyor (app/agents.rs), arka plan çalışma alanı panelleri normal boyutta açılıyor (creation.rs: new_pane_size). Boyut/sekme kaynaklı bir neden bulunamadı; Pi'nin yeniden çizim davranışına bağlı olabilir, yöneticinin kullandığı komut dizisi olmadan yeniden üretilemiyor. |
| #6179 | Wayland'da Ctrl+tıklanan link tarayıcıyı öne getirmiyor | Kod analizi: linki terminal içindeki istemci 'xdg-open' ile açıyor (platform/linux.rs: open_url). Wayland'da pencereyi öne almak bileşikleyiciden xdg-activation jetonu ister; terminal içinde çalışan bir süreç bu jetonu alamaz (terminalin kendi Ctrl+Shift+tık'ı alabilir). Platform kısıtı; herdr kodunda güvenli bir düzeltme yok. |
| #5881 | herdr-app boşta %16-30 CPU kullanıyor | herdr-app (wgpu GUI) bu depoda değil (crates/ yalnızca ghostty-vt içeriyor); düzeltilecek kod burada bulunmuyor. |
| #5877 | ssh FIDO2 istemlerinde çıktı üst üste biniyor | FIDO2 güvenlik anahtarı ve iki ssh sunucusu gerekiyor; PTY tek akış olduğu için sıralama hatası ancak gerçek oturumla yeniden üretilip incelenebilir. |
| #6283 | Kök /llms.txt yanlış dokümana yönlendiriyor | Dosya herdr.dev web sitesinde; bu depoda llms.txt yok, buradan düzeltilemez. |
| #6096 | Sarılmış URL'nin ilk satırı kesik açılıyor | Mevcut testler (ilk satırdan tıklama dahil) geçiyor; hata gerçek terminal + tıklama ile yeniden üretilmeli, burada GUI yok. |
| #5900, #6319 | Kurulum PATH uyarısı, AltGr önek tuşu | Bu issue'lar için ayrı bir çalışma yürütüldüğünden, çakışmamak adına bu seriye dahil edilmedi. |
| macOS / Windows | Bu platformlara özel issue'lar (ör. #5599, #6087, #6046) | Linux test ortamında yeniden üretilemiyor ve testle kanıtlanamıyor. |
| Diğer ajan algılama | Yukarıda düzeltilenler dışındaki Claude, Codex, Pi, Cursor vb. ekran algılama sorunları | Ekran örneği issue'da verilmeyenler, ilgili ajan programı kurulu olmadan doğrulanamıyor. |
| maintainer-needed | Bakımcı kararı bekleyen issue'lar | Ürün yönü ve tasarım kararı gerektiriyor. |

<a id="bolum-9"></a>

## 9. ⚠️ Sınırlar ve şeffaflık

- **Upstream'e birleştirme:** Değişiklikler fork'ta ve yama dosyası olarak yayımlandı; upstream bakımcılarının kabulü bu çalışmanın kapsamı dışındadır.
- **Upstream'in `AGENTS.md` kurallarıyla çelişenler:** Seri, upstream'e gönderilecek hâlinde üç noktada proje kurallarına aykırıdır; bunlar yalnızca ders kanıtı ve şeffaflık için tutuldu:
  - *Algılama testleri:* `AGENTS.md`, gerçek ya da uydurma ekranları paketli kurallara karşı sınıflayan testler eklenmesini istemez ve ajan davranışının canlı smoke testiyle doğrulanmasını ister. Algılama düzeltmelerinin testleri (ve `agent eval` örnek kümesi) bu türdendir; canlı smoke testi ajan hesapları gerektirdiği için yapılmadı. Upstream bu testleri kabul etmez.
  - *CHANGELOG:* Değişiklik günlüğü girdileri sürüm öncesi bakımcı tarafından elle yazılır; seride yalnızca ders için tutuldu, upstream'e gönderilecek sürümde çıkarılmalıdır.
  - *Yapay zekâ ortak yazar satırı:* `AGENTS.md` commit'lerde bu satırı istemez; ders için şeffaflık amacıyla her commit'te bırakıldı, upstream'e gönderilecek sürümde çıkarılmalıdır.
- **Testin hatayı yakalaması:** CI ölçümünde #5934 (Muse) testi düzeltmesiz de geçti; bu test hatayı tek başına yakalamıyor. İki commit'te ise geri alma testi de kaldırdığı için ölçüm yapılamadı (bkz. [6. bölüm](#bolum-6)).
- **Platform:** Tüm testler Linux'ta yapıldı; macOS/Windows'a özel davranışlar doğrulanmadı.
- **Ekran örnekleri:** Algılama düzeltmeleri issue'lardaki gerçek ekran metinleriyle test edildi; ilgili ajan programları kurulu değildi.
- **Yeni özellikler:** `agent race` ve `agent top` çalışan bir herdr sunucusu ister; canlı ajanlarla değil, saf fonksiyonlar üzerinden birim testleriyle doğrulandı; `suggest-rule` kesin kural değil taslak üretir. `agent eval` ise gerçek binary ile CI'da çalıştırıldı; örnek kümesi tek ajanın 7 ekranıdır ve kurallar bu ekranlarla yazıldığı için sonucu bir **regresyon kontrolüdür**, farklı ekranlara genelleme ölçüsü değildir.
- **Yapay zekâ desteği:** Analiz ve kod yazımında yapay zekâ asistanı (Claude) kullanıldı; bu, 46 commit'in **hepsinde** `Co-Authored-By` satırıyla belirtildi. İlk 13 commit'te eksik olan satır sonradan eklendi; bu sırada kod ağacının değişmediği CI'da kontrol edildi ([48301159856](https://github.com/umutbudun94/herdr/actions/runs/48301159856)). Issue seçimi, kapsam dışı kararları ve her değişikliğin incelenip kabulü tarafımdan yapıldı; doğruluk projenin kendi CI'ı ile kontrol edildi.

<a id="bolum-10"></a>

## 10. 📚 Öğrenilenler

- **Önce test, sonra düzeltme:** Hatayı yakalayan testi önce yazmak, düzeltmenin gerçekten işe yaradığını kanıtlamanın en güvenilir yolu.
- **Kök neden ≠ belirti:** Örneğin #6259'da sorun "kesik okuma" görünüyordu; kök neden sessizliğin yanlışlıkla "ekranın en üstü" sayılmasıydı.
- **Kural tabanlı algılamanın sınırı:** 11 ekran algılama hatası aynı kalıbı tekrarladı; bu gözlem `suggest-rule` aracına dönüştü. Elle tekrarlanan işi otomatikleştirmek en değerli katkılardan biri oldu.
- **Geriye uyumluluk:** Yeni özellikleri istemci tarafında tutmak, sunucu protokolünü değiştirmeden değer katmayı sağladı.
- **Açık kaynak disiplini:** Tek konulu commit'ler, issue bağlantıları, üç dilde doküman ve projenin kendi CI'ı; katkının kabul edilebilir olması için kod kadar önemli.

<a id="bolum-11"></a>

## 11. ▶️ Yeniden üretme

```bash
git clone https://github.com/umutbudun94/herdr && cd herdr                                        # fork'u indir
git checkout herdr-fixes-v19                                     # 46 commit'lik seriyi içeren dal
cargo nextest run                                                # Rust testleri (eklenen 72 test dahil); 4 Bun testi için: just integration-assets-test
cargo run -- agent check-manifest src/detect/manifests/claude.toml   # sunucu gerektirmeyen yeni özelliği dene
```

Yamayı temiz bir upstream kopyasına uygulamak için (yama, `herdr-fixes-v19` dalının tabanı olan upstream commit'ine göre üretilmiştir):

```bash
git clone https://github.com/herdrdev/herdr && cd herdr
git checkout fc0f99a5c54e                                       # serinin tabanı olan upstream commit'i
curl -LO https://github.com/umutbudun94/herdr/releases/download/herdr-fixes-v19/herdr-fixes.patch
git -c user.name="Ad" -c user.email="e@posta" am herdr-fixes.patch
```

### 🌿 Dal yapısı

| Dal | Amaç |
|---|---|
| `master` | Upstream `master` + bu rapor ve Excel (`odev/`) |
| `herdr-fixes-v19` | Tüm değişiklikler: upstream `master` üzerine temiz, 46 commit'lik seri; her commit'te `Co-Authored-By` satırı var |
| `herdr-fixes` | Aynı kod ağacı (`ee1a40b`), önceki commit mesajlarıyla; geçmiş korunsun diye değiştirilmedi |
| `apply-fixes` | Teslim/CI dalı: yamaların uygulanıp test edildiği iş akışları |

<a id="bolum-12"></a>

## 12. 🌐 Diğer projelere yenilikler: Zig ve pi

Ders kapsamında verilen diğer iki projeye ([Zig](https://codeberg.org/ziglang/zig), [pi](https://pi.dev/)) toplam **12 yenilik** getirildi: Zig'e 4, pi'ye 8. Hepsi CI'da doğrulandı: pi'de projenin kendi kontrolleri ve tüm `coding-agent` test takımı, Zig'de değişen std testleri ve `zig build` uçtan uca senaryoları ([CI çalıştırması](https://github.com/umutbudun94/herdr/actions/runs/48298227159)). Ayrıntılı açıklama, kanıt tabloları ve yamalar [`odev/yenilikler/`](yenilikler/README.md) klasöründe.

12 yenilik üç türe ayrılır; aynı fikrin tekrarı olanlar tek tek değil, **bir motorun kullanım yeri** olarak sayılmalıdır:

| Tür | Yenilikler | Not |
|---|---|---|
| 🔤 Ortak "did you mean" öneri motoru | Z1–Z3, P1, P3, P6, P7 | Her dilde **bir** algoritma (Levenshtein), 7 farklı arayüzde |
| 📄 Oturum dışa aktarma ve profil | P2, P4, P5, P8 | Markdown transkript, istatistik tablosu, komut satırı, zaman/önbellek profili |
| 🧮 Sayısal/algoritmik | Z4, P8 | Welford + Chan (sayısal kararlılık), en yakın sıra yüzdelik dilimi |

| # | Proje | Yenilik | Örnek |
|---|---|---|---|
| Z1 | Zig | `zig build` yanlış adım adına öneri + `std.ascii` düzenleme uzaklığı fonksiyonları | `zig build tset` → `did you mean 'test'?` |
| Z2 | Zig | Yanlış yazılmış `-D` seçeneğine öneri | `-Denable-tsets` → `did you mean "enable-tests"?` |
| Z3 | Zig | `zig build` seçeneklerinin yanlış yazılmış değerine öneri (comptime aday listesi) | `--summary failure` → `did you mean "failures"?` |
| Z4 | Zig | 🧮 `std.math.RunningStats`: sayısal olarak kararlı akış ortalaması/varyansı (Welford) ve paralel birleştirme (Chan) | `1e9 + {4,7,13,16}` için varyans 22,5 (ders kitabı formülü f64'te 0 verir) |
| P1 | pi | Yanlış yazılmış slash komutu modele gönderilmez, en yakın komut önerilir | `/setings` → `Did you mean /settings?` |
| P2 | pi | `/export oturum.md` ile Markdown transkript | Kullanıcı, yanıt, araç çağrısı ve sonucu |
| P3 | pi | Bilinmeyen komut satırı seçeneğine öneri (yerleşik + eklenti seçenekleri) | `--mdoel` → `did you mean --model?` |
| P4 | pi | Markdown dışa aktarmada istatistik tablosu | Mesaj, araç çağrısı, hata, token, maliyet |
| P5 | pi | Komut satırından Markdown dışa aktarma | `pi --export oturum.jsonl oturum.md` |
| P6 | pi | Yanlış yazılmış model ve sağlayıcı adına öneri | `claude-sonet-4-5` → `Did you mean "claude-sonnet-4-5"?` |
| P7 | pi | `--thinking`, `--mode`, `--tui-mode` geçersiz değerine öneri | `medum` → `Did you mean "medium"?` |
| P8 | pi | 🧮 Zaman ve önbellek profili: model/araç süresi, en yavaş araçlar (p50, max), önbellek isabet oranı, çıktı hızı | `bash p50 1.2s · max 31.0s`, `hit rate 60.0%` |

⚠️ Zig'in davranış kuralları LLM ile üretilmiş içeriği açıkça yasaklar ([Code of Conduct](https://ziglang.org/code-of-conduct/)). Bu yüzden Zig yamaları ders çalışması olarak fork'ta kalır ve bu hâliyle upstream'e gönderilemez.

<a id="bolum-13"></a>

## 13. ☀️ Sunshine: Linux'ta çözünürlük eşleştirme ve arayüz

Hocanın eklediği üçüncü proje [SunshineStream/Sunshine](https://github.com/SunshineStream/Sunshine) için ayrı bir fork açıldı: [umutbudun94/Sunshine](https://github.com/umutbudun94/Sunshine), dal [`odev-yenilikler-v2`](https://github.com/umutbudun94/Sunshine/tree/odev-yenilikler-v2) (4 commit; bağımsız incelemeden sonraki düzeltilmiş sürüm). Hocanın belirttiği iki eksik (çözünürlük, arayüz) ve kendi seçtiğim üç ek yenilik yapıldı. **Ayrıntılı rapor: [`odev/sunshine/README.md`](sunshine/README.md).**

| # | Yenilik | Kaynak | Test |
|---|---|---|---|
| S1 | 🖥️ Linux'ta istemci çözünürlüğüne otomatik geçiş (`xrandr`, `wlr-randr`, `kscreen-doctor`) ve akıştan/çökmeden sonra eski moda dönüş. Önceden Linux'ta bu ayarlar hiçbir şey yapmıyordu | Hoca: çözünürlük | 35 C++ + 2 yapılandırma |
| S2 | 🧭 Web arayüzünde Linux ekran ayarları paneli ve ekran aracı seçimi | Hoca: GUI | 5 web |
| S3 | 🎯 Desteklenmeyen çözünürlükte en yakın en-boy oranı / boyut / yenileme hızı seçimi | Ek | S1 içinde |
| S4 | 🔍 Hazırlık komutlarının örnek istemci değerleriyle önizlenmesi | Ek | 5 web |
| S5 | 💾 Ayarların JSON yedeği olarak dışa/içe aktarılması | Ek | 10 web |

Doğrulama ([CI çalıştırması](https://github.com/umutbudun94/Sunshine/actions/runs/48558881955)): web arayüzü takımı **239/239**, `clang-format` temiz, Linux derlemesi ✅, yeni ve etkilenen C++ testleri **213/213** (gerçek `xrandr` testi dahil), tüm C++ takımı **1222/1228** (0 başarısız, 6 donanım testi atlandı).
