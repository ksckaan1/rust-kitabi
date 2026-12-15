<!-- Old headings. Do not remove or links may break. -->
<a id="developing-the-librarys-functionality-with-test-driven-development"></a>

## Test-Driven Development ile İşlevsellik Ekleme {#adding-functionality-with-test-driven-development}

Artık arama mantığını `main` fonksiyonundan ayrı olarak _src/lib.rs_ içinde tuttuğumuza göre, kodumuzun temel işlevselliği için test yazmak çok daha kolay. Binary’mizi komut satırından çağırmak zorunda kalmadan çeşitli argümanlarla doğrudan fonksiyonları çağırıp dönüş değerlerini kontrol edebiliriz.

Bu bölümde, `minigrep` programına arama mantığını test-driven development (TDD) sürecini kullanarak şu adımlarla ekleyeceğiz:

1. Başarısız olan bir test yazın ve beklediğiniz nedenle başarısız olduğundan emin olmak için çalıştırın.
2. Yeni testin geçmesini sağlayacak kadar kod yazın veya değiştirin.
3. Yeni eklediğiniz veya değiştirdiğiniz kodu refactor edin ve testlerin geçmeye devam ettiğinden emin olun.
4. 1. adımdan itibaren tekrarlayın!

Yazılım yazmanın birçok yolundan yalnızca biri olsa da TDD, kod tasarımına yön vermeye yardımcı olabilir. Testi geçirecek kodu yazmadan önce testi yazmak, süreç boyunca yüksek test coverage düzeyini korumaya yardımcı olur.

Dosya içeriğinde query string’i arayacak ve query ile eşleşen satırların bir listesini üretecek işlevselliğin uygulamasını test-driven olarak geliştireceğiz. Bu işlevselliği `search` adlı bir fonksiyona ekleyeceğiz.

### Başarısız Bir Test Yazmak {#writing-a-failing-test}

_src/lib.rs_ içinde, [11. Bölüm][ch11-anatomy]<!-- ignore -->'de yaptığımız gibi bir test fonksiyonu içeren bir `tests` modülü ekleyeceğiz. Test fonksiyonu, `search` fonksiyonunun sahip olmasını istediğimiz davranışı belirtir: Bir sorgu ve aranacak metni alacak ve metinden yalnızca sorguyu içeren satırları döndürecektir. Listing 12-15 bu testi gösterir.

<Listing number="12-15" file-name="src/lib.rs" caption="Sahip olmak istediğimiz işlevsellik için `search` fonksiyonuna yönelik başarısız bir test oluşturma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-15/src/lib.rs:here}}
```

</Listing>

Bu test `"duct"` string'ini arar. Aradığımız metin üç satırdır ve bunlardan yalnızca biri `"duct"` içerir (açılı çift tırnaktan sonraki ters eğik çizginin Rust'a, bu string literal'in içeriğinin başında yeni satır karakteri koymamasını söylediğine dikkat edin). `search` fonksiyonundan dönen değerin yalnızca beklediğimiz satırı içerdiğini doğrularız.

Bu testi çalıştırırsak şu anda başarısız olacaktır çünkü `unimplemented!` macro'su “not implemented” mesajıyla panic yapar. TDD ilkelerine uygun olarak, Listing 12-16'da gösterildiği gibi `search` fonksiyonunu her zaman boş bir vector döndürecek şekilde tanımlayarak, fonksiyonu çağırırken testin panic yapmaması için yalnızca yeterli kodu ekleme yönünde küçük bir adım atacağız. Ardından test derlenmeli ve başarısız olmalıdır çünkü boş bir vector, `"safe, fast, productive."` satırını içeren bir vector ile eşleşmez.

<Listing number="12-16" file-name="src/lib.rs" caption="Çağrıldığında panic yapmaması için `search` fonksiyonunun yalnızca yeterli kısmını tanımlama">

```rust,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-16/src/lib.rs:here}}
```

</Listing>

Şimdi `search` imzasında neden açık bir `'a` lifetime'ı tanımlamamız ve bu lifetime'ı `contents` argümanı ve dönüş değeriyle kullanmamız gerektiğini tartışalım. [10. Bölüm][ch10-lifetimes]<!-- ignore -->'de hatırlayın ki lifetime parametreleri, hangi argümanın lifetime'ının dönüş değerinin lifetime'ına bağlı olduğunu belirtir. Bu durumda, döndürülen vector'ın, `query` argümanının değil, `contents` argümanının slice'larına referans veren string slice'ları içermesi gerektiğini belirtiyoruz.

Başka bir deyişle, Rust'a `search` fonksiyonundan dönen verinin, `search` fonksiyonuna `contents` argümanıyla aktarılan veri kadar uzun yaşayacağını söylüyoruz. Bu önemlidir! Bir slice'ın referans verdiği verinin, referansın geçerli olması için geçerli olması gerekir; derleyici `contents` yerine `query`'nin string slice'larını yaptığımızı varsayarsa güvenlik denetimini yanlış yapar.

Lifetime ek açıklamalarını unutur ve bu fonksiyonu derlemeye çalışırsak şu hatayı alırız:

```console
{{#include ../listings/ch12-an-io-project/output-only-02-missing-lifetimes/output.txt}}
```

Rust, çıktı için iki parametreden hangisine ihtiyacımız olduğunu bilemez, bu yüzden bunu ona açıkça söylememiz gerekir. Yardım metninin tüm parametreler ve çıktı türü için aynı lifetime parametresini belirtmeyi önerdiğine dikkat edin, ki bu yanlıştır! `contents`, tüm metnimizi içeren parametre olduğundan ve bu metnin eşleşen kısımlarını döndürmek istediğimizden, `contents`'in lifetime sözdizimi kullanılarak dönüş değerine bağlanması gereken tek parametre olduğunu biliyoruz.

Diğer programlama dilleri imzada argümanları dönüş değerlerine bağlamanızı gerektirmez, ancak bu uygulama zamanla kolaylaşacaktır. Bu örneği 10. Bölüm'deki [“Lifetime'larla Referansları Doğrulamak”][validating-references-with-lifetimes]<!-- ignore --> bölümündeki örneklerle karşılaştırmak isteyebilirsiniz.

### Testi Geçecek Kodu Yazmak {#writing-code-to-pass-the-test}

Şu anda testimiz başarısız oluyor çünkü her zaman boş bir vector döndürüyoruz. Bunu düzeltmek ve `search` işlevini uygulamak için programımızın şu adımları izlemesi gerekir:

1. İçeriğin her satırı üzerinde iterasyon yapın.
2. Satırın sorgu string'imizi içerip içermediğini kontrol edin.
3. İçeriyorsa, döndürdüğümüz değerler listesine ekleyin.
4. İçermiyorsa hiçbir şey yapmayın.
5. Eşleşen sonuçların listesini döndürün.

Satırlar üzerinde iterasyon yapmakla başlayarak her adımı ele alalım.

#### `lines` Metoduyla Satırlarda İterasyon Yapma {#iterating-through-lines-with-the-lines-method}

Rust, string'lerin satır satır iterasyonunu ele almak için kullanışlı bir metoda sahiptir; buna uygun olarak `lines` adı verilmiştir ve Listing 12-17'de gösterildiği gibi çalışır. Bunun henüz derlenmeyeceğini unutmayın.

<Listing number="12-17" file-name="src/lib.rs" caption="`contents` içindeki her satırda iterasyon yapma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-17/src/lib.rs:here}}
```

</Listing>

`lines` metodu bir iterator döndürür. Iterator'ları [13. Bölüm][ch13-iterators]<!-- ignore -->'de ayrıntılı olarak ele alacağız. Ancak bir koleksiyondaki her öğe üzerinde bir miktar kod çalıştırmak için bir iterator ile `for` döngüsü kullandığımız [Listing 3-5][ch3-iter]<!-- ignore -->'te bir iterator'ı bu şekilde kullandığınızı hatırlayın.

#### Her Satırda Sorguyu Arama {#searching-each-line-for-the-query}

Sırada, geçerli satırın sorgu string'imizi içerip içermediğini kontrol edeceğiz.
Neyse ki string'lerin bunu bizim için yapan `contains` adlı kullanışlı bir metodu var! Listing 12-18'de gösterildiği gibi `search` fonksiyonunda `contains` metoduna bir çağrı ekleyin. Bunun henüz derlenmeyeceğini unutmayın.

<Listing number="12-18" file-name="src/lib.rs" caption="Satırın `query` içindeki string'i içerip içermediğini görmek için işlevsellik ekleme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-18/src/lib.rs:here}}
```

</Listing>

Şu anda işlevselliği adım adım oluşturuyoruz. Kodun derlenmesi için, fonksiyon imzasında belirttiğimiz gibi gövdeden bir değer döndürmemiz gerekiyor.

#### Eşleşen Satırları Saklama {#storing-matching-lines}

Bu fonksiyonu tamamlamak için döndürmek istediğimiz eşleşen satırları saklamanın bir yoluna ihtiyacımız var. Bunun için `for` döngüsünden önce mutable bir vector oluşturup `push` metodunu çağırarak vector'e bir `line` kaydedebiliriz. `for` döngüsünden sonra, Listing 12-19'da gösterildiği gibi vector'ü döndürürüz.

<Listing number="12-19" file-name="src/lib.rs" caption="Eşleşen satırları, döndürebilmek üzere saklama">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-19/src/lib.rs:here}}
```

</Listing>

Artık `search` fonksiyonu yalnızca `query` içeren satırları döndürmeli ve testimiz geçmeli. Testi çalıştıralım:

```console
{{#include ../listings/ch12-an-io-project/listing-12-19/output.txt}}
```

Testimiz geçti, yani çalıştığını biliyoruz!

Bu noktada, aynı işlevselliği korumak için testler geçmeye devam ederken search fonksiyonunun uygulamasını refactor etme fırsatlarını değerlendirebiliriz. search fonksiyonundaki kod o kadar da kötü değil, ancak iterator'ların bazı kullanışlı özelliklerinden yararlanmıyor. Bu örneğe [Bölüm 13][ch13-iterators]<!-- ignore -->'te geri döneceğiz; orada iterator'ları ayrıntılı olarak inceleyip nasıl iyileştirebileceğimize bakacağız.

Artık programın tamamı çalışmalı! Hadi deneyelim; önce Emily Dickinson şiirinden tam olarak bir satır döndürmesi gereken bir kelimeyle: _frog_.

```console
{{#include ../listings/ch12-an-io-project/no-listing-02-using-search-in-run/output.txt}}
```

Harika! Şimdi birden çok satırla eşleşecek bir kelime deneyelim, mesela _body_:

```console
{{#include ../listings/ch12-an-io-project/output-only-03-multiple-matches/output.txt}}
```

Ve son olarak, şiirin hiçbir yerinde bulunmayan bir kelime aradığımızda hiç satır almamayı sağlayalım, örneğin _monomorphization_:

```console
{{#include ../listings/ch12-an-io-project/output-only-04-no-matches/output.txt}}
```

Mükemmel! Klasik bir aracın kendi mini sürümümüzü yaptık ve uygulamaların nasıl yapılandırılacağı hakkında çok şey öğrendik. Ayrıca dosya girişi ve çıkışı, lifetime'lar, test etme ve komut satırı ayrıştırma hakkında biraz bilgi edindik.

Bu projeyi tamamlamak için, komut satırı programları yazarken ikisi de faydalı olan ortam değişkenleriyle çalışmayı ve standart hataya yazdırmayı kısaca göstereceğiz.

[validating-references-with-lifetimes]: ch10-03-lifetime-syntax.html#validating-references-with-lifetimes
[ch11-anatomy]: ch11-01-writing-tests.html#the-anatomy-of-a-test-function
[ch10-lifetimes]: ch10-03-lifetime-syntax.html
[ch3-iter]: ch03-05-control-flow.html#looping-through-a-collection-with-for
[ch13-iterators]: ch13-02-iterators.html
