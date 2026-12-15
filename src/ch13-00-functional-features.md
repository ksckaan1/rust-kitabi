# Fonksiyonel Dil Özellikleri: Iterator'lar ve Closure'lar {#functional-language-features-iterators-and-closures}

Rust'ın tasarımı birçok mevcut dilden ve teknikten ilham almıştır ve bunların önemli bir etkisi de _fonksiyonel programlama_dır. Fonksiyonel tarzda programlama, çoğu zaman fonksiyonları değer olarak kullanmayı içerir: onları argüman olarak aktarmak, başka fonksiyonlardan döndürmek, daha sonra çalıştırılmak üzere değişkenlere atamak ve benzeri.

Bu bölümde fonksiyonel programlamanın ne olup ne olmadığı tartışmasına girmeyeceğiz; bunun yerine Rust'ın, sıklıkla fonksiyonel olarak anılan birçok dildeki özelliklere benzeyen bazı özelliklerini ele alacağız.

Daha spesifik olarak şunları kapsayacağız:

- Bir değişkende saklayabileceğiniz fonksiyon benzeri bir yapı olan _closure_'lar
- Bir dizi elemanı işlemenin bir yolu olan _iterator_'lar
- Bölüm 12'deki I/O projesini iyileştirmek için closure'ların ve iterator'ların nasıl kullanılacağı
- Closure'ların ve iterator'ların performansı (spoiler uyarısı: Düşünebileceğinizden daha hızlıdırlar!)

Pattern matching ve enum'lar gibi, fonksiyonel stilden etkilenen başka bazı Rust özelliklerini zaten ele almıştık. Closure'larda ve iterator'larda ustalaşmak, hızlı ve idiomatik Rust kodu yazmanın önemli bir parçası olduğundan, bu bölümün tamamını onlara ayıracağız.
