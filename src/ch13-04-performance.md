<!-- Old headings. Do not remove or links may break. -->

<a id="comparing-performance-loops-vs-iterators"></a>

## Döngüler ve Iterator'lar Arasındaki Performans {#performance-in-loops-vs-iterators}

Döngü mü yoksa iterator mu kullanacağınıza karar vermek için hangi uygulamanın daha hızlı olduğunu bilmeniz gerekir: `search` fonksiyonunun açık bir `for` döngüsü kullanan sürümü mü, yoksa iterator'ları kullanan sürümü mü.

Sir Arthur Conan Doyle'un *Sherlock Holmes'un Maceraları* kitabının tüm içeriğini bir `String` içine yükleyip içerikte _the_ kelimesini arayarak bir benchmark çalıştırdık. Aşağıda, `search` fonksiyonunun `for` döngüsü kullanan sürümü ile iterator'ları kullanan sürümü üzerinde yapılan benchmark'ın sonuçlarını bulabilirsiniz:

```text
test bench_search_for  ... bench:  19,620,300 ns/iter (+/- 915,700)
test bench_search_iter ... bench:  19,234,900 ns/iter (+/- 657,200)
```

İki uygulamanın performansı birbirine benzer! Benchmark kodunu burada açıklamayacağız, çünkü buradaki amaç iki sürümün eşdeğer olduğunu kanıtlamak değil, bu iki uygulamanın performans açısından nasıl karşılaştığını genel hatlarıyla görmektir.

Daha kapsamlı bir benchmark için `contents` olarak farklı boyutlardaki çeşitli metinleri, `query` olarak farklı kelimeleri ve farklı uzunluktaki kelimeleri ve bunun gibi her türlü varyasyonu denemelisiniz. Buradaki asıl nokta şudur: Iterator'lar üst düzey bir soyutlama olsalar da, alt düzey kodu kendiniz yazmış olsaydınız elde edeceğiniz koda yaklaşık olarak aynı şekilde derlenirler. Iterator'lar Rust'ın _sıfır maliyetli soyutlamalarından_ biridir; bu da soyutlamayı kullanmanın ek bir çalışma zamanı yükü getirmediği anlamına gelir. Bu, C++'ın ilk tasarımcısı ve uygulayıcısı Bjarne Stroustrup'un 2012 ETAPS açılış konuşması olan "Foundations of C++"da sıfır ek yükü tanımlamasına benzer:

> Genel olarak C++ uygulamaları sıfır ek yük ilkesine uyar: Kullanmadığınız şeyin bedelini ödemezsiniz. Dahası: Kullandığınız şeyi elle daha iyi kodlayamazdınız.

Pek çok durumda iterator'ları kullanan Rust kodu, elle yazacağınız aynı assembly koduna derlenir. Döngü açma (loop unrolling) ve dizi erişimindeki sınır denetimini ortadan kaldırma gibi optimizasyonlar uygulanır ve ortaya çıkan kodu son derece verimli hale getirir. Bunu artık bildiğinize göre, iterator'ları ve closure'ları korkmadan kullanabilirsiniz! Kodun daha üst düzey görünmesini sağlarlar, ancak bunu yaparken çalışma zamanı performansına bir ceza uygulamazlar.

## Özet {#summary}

Closure'lar ve iterator'lar, fonksiyonel programlama dillerinin fikirlerinden esinlenilmiş Rust özellikleridir. Rust'ın üst düzey fikirleri düşük seviyeli performansla net biçimde ifade edebilme yeteneğine katkıda bulunurlar. Closure'ların ve iterator'ların implementasyonları öyle tasarlanmıştır ki çalışma zamanı performansı etkilenmez. Bu, Rust'ın zero-cost abstractions sunma çabasının bir parçasıdır.

I/O projemizin ifade gücünü artırdığımıza göre, şimdi projeyi dünyayla paylaşmamıza yardımcı olacak `cargo` özelliklerinden bazılarına bakalım.
