## Ortam Değişkenleriyle Çalışmak {#working-with-environment-variables}

`minigrep` binary'sini ekstra bir özellik ekleyerek geliştireceğiz: kullanıcının bir ortam değişkeni aracılığıyla açabileceği büyük/küçük harfe duyarsız arama seçeneği. Bu özelliği bir komut satırı seçeneği yapabilir ve kullanıcıların her uygulamak istediklerinde onu girmesini zorunlu kılabilirdik; ancak bunun yerine onu bir ortam değişkeni yaparak kullanıcılarımızın ortam değişkenini bir kez ayarlamasına ve o terminal oturumundaki tüm aramalarının büyük/küçük harfe duyarsız olmasına olanak tanıyoruz.

<!-- Old headings. Do not remove or links may break. -->
<a id="writing-a-failing-test-for-the-case-insensitive-search-function"></a>

### Büyük/Küçük Harfe Duyarsız Arama İçin Başarısız Bir Test Yazmak {#writing-a-failing-test-for-case-insensitive-search}

Önce `minigrep` kütüphanesine, ortam değişkeninin bir değeri olduğunda çağrılacak yeni bir `search_case_insensitive` fonksiyonu ekliyoruz. TDD sürecini izlemeye devam edeceğiz, dolayısıyla ilk adım yine başarısız olan bir test yazmak. Listing 12-20'de gösterildiği gibi, yeni `search_case_insensitive` fonksiyonu için yeni bir test ekleyeceğiz ve iki test arasındaki farkları netleştirmek için eski testimizin adını `one_result` yerine `case_sensitive` olarak değiştireceğiz.

<Listing number="12-20" file-name="src/lib.rs" caption="Eklemek üzere olduğumuz büyük/küçük harfe duyarsız fonksiyon için yeni bir başarısız test ekleme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-20/src/lib.rs:here}}
```

</Listing>

Eski testin `contents` değerini de düzenlediğimizi unutmayın. `"Duct tape."` metnini içeren yeni bir satır ekledik; burada büyük _D_ harfi, büyük/küçük harfe duyarlı biçimde arama yaparken `"duct"` sorgusuyla eşleşmemelidir. Eski testi bu şekilde değiştirmek, halihazırda implemente ettiğimiz büyük/küçük harfe duyarlı arama işlevselliğini yanlışlıkla bozmadığımızdan emin olmamıza yardımcı olur. Bu test artık geçmeli ve büyük/küçük harfe duyarsız arama üzerinde çalışırken de geçmeye devam etmelidir.

Büyük/küçük harfe _duyarsız_ arama için yeni test, sorgusu olarak `"rUsT"` değerini kullanır. Eklemek üzere olduğumuz `search_case_insensitive` fonksiyonunda `"rUsT"` sorgusu, büyük _R_ içeren `"Rust:"` satırıyla eşleşmeli ve her ikisi de sorgudan farklı büyük/küçük harf kullanımına sahip olsa bile `"Trust me."` satırıyla da eşleşmelidir. Bu bizim başarısız testimizdir ve `search_case_insensitive` fonksiyonunu henüz tanımlamadığımız için derlenemeyecektir. Testin derlendiğini ve başarısız olduğunu görmek için Listing 12-16'da `search` fonksiyonu için yaptığımıza benzer şekilde, her zaman boş bir vector döndüren bir iskelet implementasyon eklemekten çekinmeyin.

### `search_case_insensitive` Fonksiyonunu Uygulamak {#implementing-the-search_case_insensitive-function}

Listing 12-21'de gösterilen `search_case_insensitive` fonksiyonu, `search` fonksiyonuyla neredeyse aynı olacak. Tek fark, `query` ve her bir `line` için küçük harfe dönüştürme yapmamız; böylece girdi argümanlarının harf durumu ne olursa olsun, satırın query'yi içerip içermediğini kontrol ettiğimizde aynı harf durumunda olacaklar.

<Listing number="12-21" file-name="src/lib.rs" caption="Karşılaştırmadan önce query'yi ve line'ı küçük harfe dönüştürmek için `search_case_insensitive` fonksiyonunu tanımlama">

```rust,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-21/src/lib.rs:here}}
```

</Listing>

İlk olarak, `query` string'ini küçük harfe dönüştürür ve aynı adlı yeni bir değişkende saklarız; bu, orijinal `query`'yi gölgeler. Kullanıcının query'si `"rust"`, `"RUST"`, `"Rust"` ya da `"rUsT"` olsun, query'yi `"rust"` gibi ele alıp harf durumuna duyarsız olmamız için query üzerinde `to_lowercase` çağırmak gereklidir. `to_lowercase` temel Unicode'u işleyecek olsa da yüzde 100 doğru olmayacaktır. Gerçek bir uygulama yazıyor olsaydık burada biraz daha fazla iş yapmak isterdik, ancak bu bölüm ortam değişkenleriyle ilgili, Unicode ile değil, bu yüzden burada bununla yetineceğiz.

Artık `query`'nin bir string slice değil, bir `String` olduğuna dikkat edin; çünkü `to_lowercase` çağırmak mevcut veriye referans vermek yerine yeni veri oluşturur. Örneğin query `"rUsT"` olsun: Bu string slice, kullanabileceğimiz küçük harfli bir `u` ya da `t` içermez; bu yüzden `"rust"` içeren yeni bir `String` ayırmamız gerekir. Artık `query`'yi `contains` metoduna argüman olarak geçirdiğimizde bir ampersand eklememiz gerekir; çünkü `contains`'in imzası bir string slice alacak şekilde tanımlanmıştır.

Ardından, tüm karakterleri küçük harfe dönüştürmek için her bir `line` üzerinde `to_lowercase` çağrısı ekleriz. Artık `line` ve `query`'yi küçük harfe dönüştürdüğümüze göre, query'nin harf durumu ne olursa olsun eşleşmeleri bulacağız.

Bu uygulamanın testleri geçip geçmediğine bakalım:

```console
{{#include ../listings/ch12-an-io-project/listing-12-21/output.txt}}
```

Harika! Geçtiler. Şimdi yeni `search_case_insensitive` fonksiyonunu `run` fonksiyonundan çağıralım. Önce, büyük/küçük harfe duyarlı ve duyarsız arama arasında geçiş yapmak için `Config` struct'ına bir yapılandırma seçeneği ekleriz. Bu alanı eklemek derleyici hatalarına yol açacaktır; çünkü bu alanı henüz hiçbir yerde başlatmıyoruz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-22/src/main.rs:here}}
```

Boolean tutan `ignore_case` alanını ekledik. Ardından, Listing 12-22'de gösterildiği gibi, `run` fonksiyonunun `ignore_case` alanının değerini kontrol etmesine ve buna dayanarak `search` fonksiyonunu mu yoksa `search_case_insensitive` fonksiyonunu mu çağıracağına karar vermesine ihtiyacımız var. Bu hâlâ derlenmeyecektir.

<Listing number="12-22" file-name="src/main.rs" caption="`config.ignore_case` içindeki değere göre ya `search` ya da `search_case_insensitive` çağırma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-22/src/main.rs:there}}
```

</Listing>

Son olarak, ortam değişkenini kontrol etmemiz gerekir. Ortam değişkenleriyle çalışma fonksiyonları, standart kütüphanedeki `env` modülündedir ve _src/main.rs_ dosyasının en üstünde zaten kapsam içindedir. Listing 12-23'te gösterildiği gibi, `IGNORE_CASE` adlı bir ortam değişkeni için herhangi bir değerin ayarlanıp ayarlanmadığını kontrol etmek üzere `env` modülündeki `var` fonksiyonunu kullanacağız.

<Listing number="12-23" file-name="src/main.rs" caption="`IGNORE_CASE` adlı bir ortam değişkeninde herhangi bir değer olup olmadığını kontrol etme">

```rust,ignore,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-23/src/main.rs:here}}
```

</Listing>

Burada yeni bir değişken olan `ignore_case`'i oluştururuz. Değerini ayarlamak için `env::var` fonksiyonunu çağırır ve ona `IGNORE_CASE` ortam değişkeninin adını geçiririz. `env::var` fonksiyonu bir `Result` döndürür; ortam değişkeni herhangi bir değere ayarlanmışsa, ortam değişkeninin değerini içeren başarılı `Ok` varyantı olur. Ortam değişkeni ayarlanmamışsa `Err` varyantını döndürür.

Ortam değişkeninin ayarlanıp ayarlanmadığını kontrol etmek için `Result` üzerindeki `is_ok` metodunu kullanıyoruz; bu, programın büyük/küçük harfe duyarsız bir arama yapması gerektiği anlamına gelir. `IGNORE_CASE` ortam değişkeni hiçbir şeye ayarlanmamışsa, `is_ok` `false` döndürür ve program büyük/küçük harfe duyarlı bir arama yapar. Ortam değişkeninin _değeri_ umurumuzda değil, yalnızca ayarlanmış mı yoksa ayarlanmamış mı olduğu önemli; bu yüzden `unwrap`, `expect` ya da `Result` üzerinde gördüğümüz diğer metodlardan herhangi birini kullanmak yerine `is_ok`'u kontrol ediyoruz.

`ignore_case` değişkenindeki değeri `Config` örneğine geçiririz; böylece `run` fonksiyonu bu değeri okuyabilir ve Listing 12-22'de uyguladığımız gibi `search_case_insensitive` mi yoksa `search` mi çağıracağına karar verebilir.

Hadi deneyelim! Önce, ortam değişkeni ayarlanmadan ve `to` query'siyle programımızı çalıştıracağız; bu, _to_ kelimesini tamamen küçük harfle içeren her satırla eşleşmelidir:

```console
{{#include ../listings/ch12-an-io-project/listing-12-23/output.txt}}
```

Görünüşe göre bu hâlâ çalışıyor! Şimdi, `IGNORE_CASE` `1`'e ayarlanmış hâlde ama aynı `to` query'siyle programı çalıştıralım:

```console
$ IGNORE_CASE=1 cargo run -- to poem.txt
```

PowerShell kullanıyorsanız, ortam değişkenini ayarlamayı ve programı çalıştırmayı ayrı komutlar olarak yapmanız gerekir:

```console
PS> $Env:IGNORE_CASE=1; cargo run -- to poem.txt
```

Bu, `IGNORE_CASE`'in kabuk oturumunuzun geri kalanı boyunca kalıcı olmasını sağlar. `Remove-Item` cmdlet'i ile ayarı kaldırılabilir:

```console
PS> Remove-Item Env:IGNORE_CASE
```

_to_ içeren ve büyük harf içerebilecek satırları almalıyız:

<!-- manual-regeneration
cd listings/ch12-an-io-project/listing-12-23
IGNORE_CASE=1 cargo run -- to poem.txt
can't extract because of the environment variable
-->

```console
Are you nobody, too?
How dreary to be somebody!
To tell your name the livelong day
To an admiring bog!
```

Harika, _To_ içeren satırları da elde ettik! `minigrep` programımız artık bir ortam değişkeniyle denetlenen büyük/küçük harf duyarsız arama yapabiliyor. Artık komut satırı argümanları ya da ortam değişkenleri kullanılarak ayarlanan seçeneklerin nasıl yönetileceğini biliyorsunuz.

Bazı programlar aynı yapılandırma için hem argümanlara _hem de_ ortam değişkenlerine izin verir. Bu durumlarda programlar hangisinin öncelikli olacağına karar verir. Kendi başınıza yapabileceğiniz bir başka alıştırma için büyük/küçük harf duyarlılığını ya bir komut satırı argümanı ya da bir ortam değişkeni aracılığıyla denetlemeyi deneyin. Program biri büyük/küçük harf duyarlı diğeri büyük/küçük harf duyarsız olacak şekilde ayarlanmış iki değerle çalıştırıldığında komut satırı argümanının mı yoksa ortam değişkeninin mi öncelikli olması gerektiğine karar verin.

`std::env` modülü ortam değişkenleriyle ilgilenmek için çok daha fazla kullanışlı özellik içerir: Neler sunulduğunu görmek için belgelerine göz atın.
