# Bir G/Ç Projesi: Komut Satırı Programı Oluşturma {#an-io-project-building-a-command-line-program}

Bu bölüm, şimdiye kadar öğrendiğiniz birçok becerinin bir özeti ve standart kütüphanenin birkaç özelliğinin daha keşfidir. Artık cebinizde olan bazı Rust kavramlarını pratik etmek için dosya ve komut satırı girdisi/çıktısıyla etkileşime giren bir komut satırı aracı oluşturacağız.

Rust'ın hızı, güvenliği, tek ikili çıktısı ve platformlar arası desteği, onu komut satırı araçları oluşturmak için ideal bir dil yapar; bu nedenle projemizde klasik komut satırı arama aracı `grep`'in (**g**lobally search a **r**egular **e**xpression and **p**rint) kendi sürümümüzü yapacağız. En basit kullanım durumunda `grep`, belirtilen bir dosyada belirtilen bir string'i arar. Bunu yapmak için `grep`, argüman olarak bir dosya yolu ve bir string alır. Ardından dosyayı okur, o dosyada string argümanını içeren satırları bulur ve bu satırları yazdırır.

Bu süreçte, komut satırı aracımızın birçok başka komut satırı aracının kullandığı terminal özelliklerini nasıl kullanacağını göstereceğiz. Kullanıcının aracımızın davranışını yapılandırabilmesi için bir ortam değişkeninin değerini okuyacağız. Ayrıca hata mesajlarını standart çıktı (`stdout`) yerine standart hata konsol akışına (`stderr`) yazdıracağız; böylece örneğin kullanıcı başarılı çıktıyı bir dosyaya yönlendirebilirken hata mesajlarını ekranda görmeye devam edebilir.

Rust topluluğunun bir üyesi olan Andrew Gallant, `ripgrep` adında tam özellikli, çok hızlı bir `grep` sürümü zaten oluşturdu. Karşılaştırıldığında bizim sürümümüz oldukça basit olacak, ancak bu bölüm, `ripgrep` gibi gerçek dünyadan bir projeyi anlamak için ihtiyaç duyduğunuz bazı arka plan bilgilerini size verecektir.

`grep` projemiz şimdiye kadar öğrendiğiniz bir dizi kavramı birleştirecek:

- Kodu organize etme ([Bölüm 7][ch7]<!-- ignore -->)
- Vektörleri ve string'leri kullanma ([Bölüm 8][ch8]<!-- ignore -->)
- Hataları ele alma ([Bölüm 9][ch9]<!-- ignore -->)
- Uygun yerlerde trait'leri ve lifetime'ları kullanma ([Bölüm 10][ch10]<!-- ignore -->)
- Test yazma ([Bölüm 11][ch11]<!-- ignore -->)

Ayrıca [Bölüm 13][ch13]<!-- ignore --> ve [Bölüm 18][ch18]<!-- ignore -->'in ayrıntılı olarak ele alacağı closure'lar, iterator'lar ve trait nesnelerine de kısaca değineceğiz.

[ch7]: ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
[ch8]: ch08-00-common-collections.html
[ch9]: ch09-00-error-handling.html
[ch10]: ch10-00-generics.html
[ch11]: ch11-00-testing.html
[ch13]: ch13-00-functional-features.html
[ch18]: ch18-00-oop.html
