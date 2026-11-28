# Umay Hesap Makinesi

Windows için Rust, eframe/egui ve meval ile hazırlanmış hafif, modern hesap makinesi.
Pencere büyütme ve tam ekran kapalıdır. Uygulama tek bir Windows EXE dosyası olarak çalışır.

## Özellikler

- Standart ve bilimsel hesaplama modları.
- Trigonometrik ve ters trigonometrik fonksiyonlar, karekök, kuvvet, logaritma, faktöriyel ve yüzde.
- Derece/radyan (DEG/RAD) seçimi.
- Koyu ve açık tema, anlık sonuç önizlemesi.
- Son 50 işlemi gösteren ve sonuçları tekrar seçmeye izin veren geçmiş.
- Hafıza işlemleri: MC, MR, MS, M+, M−.
- Klavye: sayılar ve işlemler, Enter (=), Backspace/Delete, Esc (temizle).
- Uygulama ve Windows EXE ikonları assets/ klasöründe.

## İndirme

GitHub deposunun Releases bölümünden Umay-Hesap-Makinesi.exe indirip doğrudan
çalıştırabilirsiniz. Bu sürüm için ayrıca kurulum gerekmiyor.

## Kaynak koddan derleme

Windows üzerinde Rust ve Visual Studio Build Tools / Desktop development with C++
(Windows SDK dahil) kurulu olmalıdır. MSVC araç zinciriyle:

    cargo +stable-x86_64-pc-windows-msvc test
    cargo +stable-x86_64-pc-windows-msvc build --release

Derlenen dosya: target/release/nova-calculator.exe.
Umay-Hesap-Makinesi.exe yayımlanan dosyanın adıdır; Cargo paket adı
geriye uyumluluk için nova-calculator olarak bırakılmıştır.

## Güncelleme ve sürüm yayımlama

Kaynak kodu güncelledikten sonra v0.1.0, v0.2.0 gibi bir sürüm etiketi (tag)
oluşturulduğunda .github/workflows/windows-release.yml Windows üzerinde
testleri çalıştırır, EXE'yi derler ve GitHub Releases'a ekler.
Etiket kullanılmadan GitHub Actions'tan manuel derleme de başlatılabilir;
bu durumda EXE Actions Artifacts bölümünde bulunur.

İleride Umay Market entegrasyonunda sürümler GitHub Releases üzerinden kontrol
edilebilir. Market entegrasyonu ve uygulama içinden otomatik güncelleme
henüz eklenmemiştir.

## Proje yapısı

- src/main.rs — uygulama arayüzü ve hesaplama mantığı
- assets/ — pencere ve EXE ikonları
- build.rs — Windows simge kaynak derleme adımı
- Cargo.toml, Cargo.lock — Rust bağımlılıkları
- .github/workflows/windows-release.yml — Windows derleme ve sürüm yayımlama

target/, yerel EXE dosyaları ve geçici dosyalar .gitignore ile depoya
alınmaz; GitHub Releases'daki EXE dosyaları ayrı yayımlanır.
