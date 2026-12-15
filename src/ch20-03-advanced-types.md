## Gelişmiş Türler {#advanced-types}

Rust tür sistemi, şimdiye kadar bahsettiğimiz ancak henüz tartışmadığımız bazı özelliklere sahiptir. Önce newtype'ları genel olarak ele alıp tür olarak neden faydalı olduklarını inceleyeceğiz. Ardından, newtype'lara benzer ancak biraz farklı semantiğe sahip bir özellik olan type alias'lara geçeceğiz. Ayrıca `!` türünü ve dinamik boyutlu türleri de ele alacağız.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-the-newtype-pattern-for-type-safety-and-abstraction"></a>

### Newtype Pattern ile Tür Güvenliği ve Soyutlama {#type-safety-and-abstraction-with-the-newtype-pattern}

Bu bölüm, daha önceki [“Newtype Pattern ile Harici Trait'leri Uygulama”][newtype]<!-- ignore --> bölümünü okuduğunuzu varsayar. Newtype pattern, şimdiye kadar tartıştıklarımızın ötesindeki görevler için de faydalıdır; bunlar arasında değerlerin asla karıştırılmamasını statik olarak zorunlu kılmak ve bir değerin birimlerini belirtmek yer alır. Listing 20-16'da birimleri belirtmek için newtype kullanımına dair bir örnek görmüştünüz: Hatırlayın, `Millimeters` ve `Meters` adlı struct'lar `u32` değerlerini bir newtype içinde sarmalıyordu. Parametresi `Millimeters` türünde olan bir fonksiyon yazsaydık, yanlışlıkla bu fonksiyonu `Meters` türünde bir değerle veya düz bir `u32` ile çağırmaya çalışan bir programı derleyemezdik.

Newtype pattern'ı bir türün bazı uygulama ayrıntılarını soyutlamak için de kullanabiliriz: Yeni tür, private iç türün API'sinden farklı bir public API sunabilir.

Newtype'lar iç uygulamayı da gizleyebilir. Örneğin, bir kişinin adıyla ilişkilendirilmiş ID'sini saklayan bir `HashMap<i32, String>`'i sarmalamak için bir `People` türü sunabiliriz. `People` kullanan kod, yalnızca sağladığımız public API ile etkileşime girer; örneğin `People` koleksiyonuna bir ad string'i ekleyen bir metot gibi; bu kod, adlara dahili olarak bir `i32` ID atadığımızı bilmek zorunda kalmaz. Newtype pattern, uygulama ayrıntılarını gizlemek için kapsülleme elde etmenin hafif bir yoludur; bundan 18. Bölüm'deki [“Uygulama Ayrıntılarını Gizleyen Kapsülleme”][encapsulation-that-hides-implementation-details]<!-- ignore --> kısmında bahsetmiştik.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-type-synonyms-with-type-aliases"></a>

### Tür Eşanlamlıları ve Tür Takma Adları {#type-synonyms-and-type-aliases}

Rust, mevcut bir türe başka bir ad vermek için bir _tür takma adı_ bildirme yeteneği sunar. Bunun için `type` anahtar kelimesini kullanırız. Örneğin, `i32` için `Kilometers` adlı takma adı şu şekilde oluşturabiliriz:

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-04-kilometers-alias/src/main.rs:here}}
```

Artık `Kilometers` takma adı `i32` için bir _eşanlamlıdır_; 20-16 numaralı Listing'de oluşturduğumuz `Millimeters` ve `Meters` türlerinin aksine, `Kilometers` ayrı, yeni bir tür değildir. `Kilometers` türündeki değerler, `i32` türündeki değerlerle aynı şekilde ele alınır:

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-04-kilometers-alias/src/main.rs:there}}
```

`Kilometers` ve `i32` aynı tür olduğundan, her iki türdeki değerleri toplayabilir ve `Kilometers` değerlerini `i32` parametresi alan fonksiyonlara geçirebiliriz. Ancak bu yöntemi kullanarak daha önce ele aldığımız newtype pattern'inden elde ettiğimiz tür denetimi avantajlarını elde edemeyiz. Başka bir deyişle, `Kilometers` ve `i32` değerlerini bir yerde karıştırırsak derleyici bize hata vermez.

Tür eşanlamlılarının ana kullanım durumu tekrarı azaltmaktır. Örneğin, şöyle uzun bir türümüz olabilir:

```rust,ignore
Box<dyn Fn() + Send + 'static>
```

Bu uzun türü fonksiyon imzalarında ve kodun her yerinde tür belirtimi olarak yazmak yorucu ve hataya açık olabilir. 20-25 numaralı Listing'deki gibi kodlarla dolu bir projeniz olduğunu düşünün.

<Listing number="20-25" caption="Uzun bir türü birçok yerde kullanma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-25/src/main.rs:here}}
```

</Listing>

Bir tür takma adı, tekrarı azaltarak bu kodu daha yönetilebilir hale getirir. 20-26 numaralı Listing'de, ayrıntılı tür için `Thunk` adlı bir takma ad ekledik ve bu türün tüm kullanımlarını daha kısa olan `Thunk` takma adıyla değiştirebiliriz.

<Listing number="20-26" caption="Tekrarı azaltmak için `Thunk` adlı bir tür takma adı ekleme">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-26/src/main.rs:here}}
```

</Listing>

Bu kodun okunması ve yazılması çok daha kolay! Bir tür takma adı için anlamlı bir ad seçmek, amacınızı iletmeye de yardımcı olabilir (_thunk_, daha sonra değerlendirilecek kod için kullanılan bir sözcüktür; dolayısıyla saklanan bir closure için uygun bir addır).

Tür takma adları, tekrarı azaltmak için `Result<T, E>` türüyle de yaygın olarak kullanılır. Standart kütüphanedeki `std::io` modülünü ele alalım. I/O işlemleri, işlemlerin başarısız olduğu durumları ele almak için sıklıkla bir `Result<T, E>` döndürür. Bu kütüphanede olası tüm I/O hatalarını temsil eden bir `std::io::Error` struct'ı vardır. `std::io` içindeki birçok fonksiyon, `E`'nin `std::io::Error` olduğu `Result<T, E>` döndürür; `Write` trait'indeki şu fonksiyonlar gibi:

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-05-write-trait/src/lib.rs}}
```

`Result<..., Error>` çok sık tekrarlanır. Bu nedenle `std::io` şu tür takma adı bildirimine sahiptir:

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-06-result-alias/src/lib.rs:here}}
```

Bu bildirim `std::io` modülünde olduğundan, tam nitelikli `std::io::Result<T>` takma adını kullanabiliriz; yani `E`'si `std::io::Error` olarak doldurulmuş bir `Result<T, E>`. `Write` trait'inin fonksiyon imzaları sonunda şöyle görünür:

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-06-result-alias/src/lib.rs:there}}
```

Tür takma adı iki şekilde yardımcı olur: Kodu yazmayı kolaylaştırır _ve_ `std::io` genelinde tutarlı bir arayüz sağlar. Bir takma ad olduğu için yalnızca başka bir `Result<T, E>`'dir; bu da `Result<T, E>` üzerinde çalışan herhangi bir metodu ve `?` operatörü gibi özel sözdizimini onunla kullanabileceğimiz anlamına gelir.

### Asla Geri Dönmeyen Never Türü {#the-never-type-that-never-returns}

Rust'ta, tür teorisi jargonunda _empty type_ olarak bilinen `!` adında özel bir tür vardır, çünkü hiçbir değeri yoktur. Biz ona _never type_ demeyi tercih ediyoruz, çünkü bir fonksiyon asla geri dönmeyecekse dönüş türünün yerini alır. İşte bir örnek:

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-07-never-type/src/lib.rs:here}}
```

Bu kod, “`bar` fonksiyonu asla dönmez” şeklinde okunur. Asla dönmeyen fonksiyonlara _diverging functions_ denir. `!` türünde değerler oluşturamayız, dolayısıyla `bar` hiçbir şekilde geri dönemez.

Ancak hiçbir zaman değer oluşturamadığınız bir türün ne faydası olabilir? Sayı tahmin oyununun bir parçası olan Listing 2-5'teki kodu hatırlayın; bunun bir kısmını burada Listing 20-27'de yeniden ürettik.

<Listing number="20-27" caption="Sonu `continue` ile biten bir kolu olan `match`">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-05/src/main.rs:ch19}}
```

</Listing>

O sırada bu koddaki bazı ayrıntıları atlamıştık. Bölüm 6'daki [“`match` Kontrol Akışı Yapısı”][the-match-control-flow-construct]<!-- ignore --> bölümünde, `match` kollarının tümünün aynı türü döndürmesi gerektiğini tartışmıştık. Dolayısıyla, örneğin aşağıdaki kod çalışmaz:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-08-match-arms-different-types/src/main.rs:here}}
```

Bu koddaki `guess` değişkeninin türü hem bir tamsayı _ve_ bir string olmak zorunda kalırdı; oysa Rust, `guess` değişkeninin yalnızca tek bir türe sahip olmasını gerektirir. Peki `continue` ne döndürür? Listing 20-27'de bir koldan `u32` döndürmemize ve sonu `continue` ile biten başka bir kola sahip olmamıza nasıl izin verildi?

Tahmin edebileceğiniz gibi, `continue` bir `!` değerine sahiptir. Yani Rust, `guess` değişkeninin türünü hesaplarken her iki match koluna da bakar: ilki `u32` değerine, ikincisi ise `!` değerine sahiptir. `!` hiçbir zaman bir değere sahip olamayacağından Rust, `guess` değişkeninin türünün `u32` olduğuna karar verir.

Bu davranışı resmi olarak açıklama biçimi, `!` türündeki ifadelerin başka herhangi bir türe coerce edilebilmesidir. Bu `match` kolunu `continue` ile bitirmemize izin verilir, çünkü `continue` bir değer döndürmez; bunun yerine kontrolü döngünün başına geri taşır; böylece `Err` durumunda `guess` değişkenine hiçbir zaman bir değer atamayız.

Never türü, `panic!` macro'suyla da kullanışlıdır. Bir değer üretmek ya da panic'e yol açmak için `Option<T>` değerleri üzerinde çağırdığımız `unwrap` fonksiyonunu şu tanımla hatırlayın:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-09-unwrap-definition/src/lib.rs:here}}
```

Bu kodda, Listing 20-27'deki `match` ifadesindekine benzer bir şey olur: Rust, `val` değişkeninin `T` türüne ve `panic!` ifadesinin `!` türüne sahip olduğunu görür; dolayısıyla genel `match` ifadesinin sonucu `T` olur. Bu kod çalışır çünkü `panic!` bir değer üretmez; programı sonlandırır. `None` durumunda `unwrap` fonksiyonundan bir değer döndürmeyeceğiz, bu nedenle bu kod geçerlidir.

Son olarak, `!` türüne sahip bir ifade de bir döngüdür:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-10-loop-returns-never/src/main.rs:here}}
```

Burada döngü asla sona ermez, dolayısıyla ifadenin türü `!` olur. Ancak bir `break` ekleseydik bu doğru olmazdı, çünkü döngü `break` ifadesine ulaştığında sonlanırdı.

### Dinamik Boyutlu Türler ve `Sized` Trait'i {#dynamically-sized-types-and-the-sized-trait}

Rust, türleri hakkında belirli ayrıntıları bilmek zorundadır; örneğin belirli bir türdeki bir değer için ne kadar alan ayıracağını. Bu durum, tür sisteminin bir köşesini ilk başta biraz kafa karıştırıcı bırakır: _dinamik boyutlu türler_ kavramı. Bazen _DST_ ya da _boyutsuz türler_ olarak da adlandırılan bu türler, boyutunu yalnızca çalışma zamanında bilebileceğimiz değerlerle kod yazmamıza olanak tanır.

Kitap boyunca kullandığımız `str` adlı dinamik boyutlu türün ayrıntılarına inelim. Doğru duydunuz: `&str` değil, `str`'nin kendisi bir DST'dir. Pek çok durumda, örneğin kullanıcının girdiği metni saklarken, string'in ne kadar uzun olduğunu çalışma zamanına kadar bilemeyiz. Bu da `str` türünde bir değişken oluşturamayacağımız ve `str` türünde bir argüman alamayacağımız anlamına gelir. Çalışmayan aşağıdaki kodu ele alalım:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-11-cant-create-str/src/main.rs:here}}
```

Rust, belirli bir türdeki her değer için ne kadar bellek ayıracağını bilmek zorundadır ve bir türün tüm değerleri aynı miktarda bellek kullanmalıdır. Rust bu kodu yazmamıza izin verseydi, bu iki `str` değerinin aynı miktarda alan kaplaması gerekirdi. Ancak farklı uzunluktadırlar: `s1` 12 bayt depolama alanına, `s2` ise 15 bayta ihtiyaç duyar. Dinamik boyutlu bir tür barındıran bir değişken oluşturmanın mümkün olmamasının nedeni budur.

Peki ne yapıyoruz? Bu durumda yanıtı zaten biliyorsunuz: `s1` ve `s2`'nin türünü `str` yerine string slice (`&str`) yapıyoruz. Bölüm 4'teki ["String Slice'ları"][string-slices]<!-- ignore --> kısmından, slice veri yapısının yalnızca slice'ın başlangıç konumunu ve uzunluğunu sakladığını hatırlayın. Dolayısıyla, `&T` `T`'nin bulunduğu bellek adresini saklayan tek bir değer olsa da, bir string slice _iki_ değerdir: `str`'nin adresi ve uzunluğu. Bu sayede bir string slice değerinin boyutunu derleme zamanında bilebiliriz: Bu, bir `usize`'ın uzunluğunun iki katıdır. Yani, işaret ettiği string ne kadar uzun olursa olsun, bir string slice'ın boyutunu her zaman biliriz. Genel olarak, dinamik boyutlu türler Rust'ta bu şekilde kullanılır: Dinamik bilginin boyutunu saklayan ek bir meta veri parçasına sahiptirler. Dinamik boyutlu türlerin altın kuralı, bu türdeki değerleri her zaman bir tür pointer'ın arkasına yerleştirmemiz gerektiğidir.

`str`'yi her türlü pointer ile birleştirebiliriz: örneğin `Box<str>` ya da `Rc<str>`. Aslında bunu daha önce görmüştünüz, ancak farklı bir dinamik boyutlu türle: trait'ler. Her trait, adını kullanarak başvurabileceğimiz dinamik boyutlu bir türdür. Bölüm 18'deki ["Ortak Davranışı Soyutlamak için Trait Object'lerini Kullanma"][using-trait-objects-to-abstract-over-shared-behavior]<!--
ignore --> kısmında, trait'leri trait object olarak kullanmak için onları bir pointer'ın arkasına koymamız gerektiğinden söz etmiştik; örneğin `&dyn Trait` ya da `Box<dyn Trait>` (`Rc<dyn Trait>` de çalışırdı).

DST'lerle çalışmak için Rust, bir türün boyutunun derleme zamanında bilinip bilinmediğini belirlemeye yarayan `Sized` trait'ini sağlar. Bu trait, boyutu derleme zamanında bilinen her şey için otomatik olarak implement edilir. Ek olarak, Rust her generic fonksiyona örtük olarak `Sized` üzerinde bir bound ekler. Yani, aşağıdaki gibi bir generic fonksiyon tanımı:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-12-generic-fn-definition/src/lib.rs}}
```

aslında şöyle yazmışız gibi ele alınır:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-13-generic-implicit-sized-bound/src/lib.rs}}
```

Varsayılan olarak generic fonksiyonlar yalnızca boyutu derleme zamanında bilinen türlerle çalışır. Ancak bu kısıtlamayı gevşetmek için aşağıdaki özel sözdizimini kullanabilirsiniz:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-14-generic-maybe-sized/src/lib.rs}}
```

`?Sized` üzerindeki bir trait bound, "`T` `Sized` olabilir ya da olmayabilir" anlamına gelir ve bu gösterim, generic türlerin derleme zamanında bilinen bir boyuta sahip olması gerektiğine dair varsayılanı geçersiz kılar. Bu anlamdaki `?Trait` sözdizimi yalnızca `Sized` için kullanılabilir, başka hiçbir trait için değil.

Ayrıca `t` parametresinin türünü `T`'den `&T`'ye çevirdiğimize dikkat edin. Tür `Sized` olmayabileceği için onu bir tür pointer'ın arkasında kullanmamız gerekir. Bu durumda bir reference seçtik.

Şimdi fonksiyonlar ve closure'lardan söz edeceğiz!

[encapsulation-that-hides-implementation-details]: ch18-01-what-is-oo.html#encapsulation-that-hides-implementation-details
[string-slices]: ch04-03-slices.html#string-slices
[the-match-control-flow-construct]: ch06-02-match.html#the-match-control-flow-construct
[using-trait-objects-to-abstract-over-shared-behavior]: ch18-02-trait-objects.html#using-trait-objects-to-abstract-over-shared-behavior
[newtype]: ch20-02-advanced-traits.html#implementing-external-traits-with-the-newtype-pattern
