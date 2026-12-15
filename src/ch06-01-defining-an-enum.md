## Enum Tanımlama {#defining-an-enum}

Struct'lar, `width` ve `height` değerlerine sahip bir `Rectangle` gibi ilgili alanları ve verileri gruplamanın bir yolunu sunarken, enum'lar bir değerin olası bir değer kümesinden biri olduğunu söylemenin bir yolunu sunar. Örneğin, `Rectangle` değerinin `Circle` ve `Triangle` şekillerini de içeren olası şekiller kümesinden biri olduğunu söylemek isteyebiliriz. Bunu yapmak için Rust, bu olasılıkları bir enum olarak kodlamamıza izin verir.

Kodda ifade etmek isteyebileceğimiz bir duruma bakalım ve bu durumda enum'ların neden struct'lardan daha kullanışlı ve daha uygun olduğunu görelim. Diyelim ki IP adresleriyle çalışmamız gerekiyor. Şu anda IP adresleri için iki ana standart kullanılmaktadır: dördüncü sürüm ve altıncı sürüm. Programımızın karşılaşacağı bir IP adresi için tek olasılıklar bunlar olduğundan, tüm olası varyantları _numaralandırabiliriz_; enumeration adı da buradan gelir.

Herhangi bir IP adresi ya dördüncü sürüm ya da altıncı sürüm adresi olabilir, ancak aynı anda ikisi birden olamaz. IP adreslerinin bu özelliği, enum veri yapısını uygun kılar çünkü bir enum değeri yalnızca varyantlarından biri olabilir. Dördüncü sürüm ve altıncı sürüm adreslerinin her ikisi de temel olarak hâlâ IP adresleridir; dolayısıyla kod, her türlü IP adresine uygulanabilen durumları ele alırken bunlara aynı tür olarak muamele edilmelidir.

Bu kavramı kodda, bir `IpAddrKind` enumeration tanımlayarak ve bir IP adresinin olabileceği olası türleri, yani `V4` ve `V6` değerlerini listeleyerek ifade edebiliriz. Bunlar enum'un varyantlarıdır:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-01-defining-enums/src/main.rs:def}}
```

`IpAddrKind` artık kodumuzun başka yerlerinde kullanabileceğimiz özel bir veri türüdür.

### Enum Değerleri {#enum-values}

`IpAddrKind` enum'unun iki varyantının her birinin örneklerini şu şekilde oluşturabiliriz:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-01-defining-enums/src/main.rs:instance}}
```

Enum'un varyantlarının, tanımlayıcısının ad alanı altında olduğunu ve ikisini ayırmak için çift iki nokta üst üste kullandığımızı unutmayın. Bu kullanışlıdır çünkü artık hem `IpAddrKind::V4` hem de `IpAddrKind::V6` değerleri aynı türdendir: `IpAddrKind`. Örneğin, herhangi bir `IpAddrKind` alan bir fonksiyon tanımlayabiliriz:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-01-defining-enums/src/main.rs:fn}}
```

Ve bu fonksiyonu iki varyanttan biriyle çağırabiliriz:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-01-defining-enums/src/main.rs:fn_call}}
```

Enum kullanmanın daha da fazla avantajı vardır. IP adresi türümüz hakkında biraz daha düşünürsek, şu anda gerçek IP adresi _verisini_ saklayacak bir yolumuz yok; yalnızca _türünün_ ne olduğunu biliyoruz. 5. Bölüm'de struct'lar hakkında yeni bilgi edindiğiniz göz önüne alındığında, bu sorunu Liste 6-1'de gösterildiği gibi struct'larla ele almak isteyebilirsiniz.

<Listing number="6-1" caption="Bir IP adresinin verisini ve `IpAddrKind` varyantını bir `struct` kullanarak saklamak">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-01/src/main.rs:here}}
```

</Listing>

Burada, biri `IpAddrKind` türünde olan `kind` alanı (daha önce tanımladığımız enum) ve `String` türünde bir `address` alanı olmak üzere iki alana sahip `IpAddr` adlı bir struct tanımladık. Bu struct'tan iki örneğimiz var. İlki `home`; `kind` değeri olarak `IpAddrKind::V4` değerine ve `127.0.0.1` ilişkili adres verisine sahip. İkinci örnek `loopback`'tir. `kind` değeri olarak `IpAddrKind`'ın diğer varyantı olan `V6`'ya sahiptir ve kendisine `::1` adresi ilişkilendirilmiştir. `kind` ve `address` değerlerini bir araya toplamak için bir struct kullandık; böylece artık varyant, değerle ilişkilendirilmiş oluyor.

Ancak aynı kavramı yalnızca bir enum kullanarak temsil etmek daha kısadır: Bir struct içindeki enum yerine verileri doğrudan her enum varyantının içine koyabiliriz. `IpAddr` enum'unun bu yeni tanımı, hem `V4` hem de `V6` varyantlarının ilişkili `String` değerlerine sahip olacağını söyler:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-02-enum-with-data/src/main.rs:here}}
```

Verileri doğrudan enum'un her varyantına ekliyoruz, dolayısıyla ek bir struct'a gerek yok. Burada enum'ların nasıl çalıştığına dair başka bir ayrıntıyı görmek de daha kolaydır: Tanımladığımız her enum varyantının adı aynı zamanda enum'dan bir örnek oluşturan bir fonksiyon haline gelir. Yani `IpAddr::V4()`, bir `String` argümanı alan ve `IpAddr` türünden bir örnek döndüren bir fonksiyon çağrısıdır. Enum'u tanımlamamızın bir sonucu olarak bu kurucu fonksiyonu otomatik olarak elde ederiz.

Enum kullanmanın struct kullanmaya kıyasla başka bir avantajı daha vardır: Her varyant farklı türlerde ve miktarlarda ilişkili veriye sahip olabilir. Dördüncü sürüm IP adresleri her zaman 0 ile 255 arasında değerlere sahip dört sayısal bileşene sahip olacaktır. `V4` adreslerini dört `u8` değeri olarak saklamak ama yine de `V6` adreslerini tek bir `String` değeri olarak ifade etmek isteseydik, bunu bir struct ile yapamazdık. Enum'lar bu durumu kolaylıkla ele alır:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-03-variants-with-different-data/src/main.rs:here}}
```

Dördüncü ve altıncı sürüm IP adreslerini saklamak için veri yapıları tanımlamanın birkaç farklı yolunu gösterdik. Ancak görünen o ki, IP adreslerini saklamak ve hangi türden olduklarını kodlamak o kadar yaygındır ki [standart kütüphanenin kullanabileceğimiz bir tanımı var!][IpAddr]<!-- ignore --> Standart kütüphanenin `IpAddr`'ı nasıl tanımladığına bakalım. Tanımladığımız ve kullandığımız enum ve varyantların tam olarak aynısına sahiptir, ancak adres verisini varyantların içine her varyant için farklı şekilde tanımlanmış iki farklı struct biçiminde gömer:

```rust
struct Ipv4Addr {
    // --kısaltıldı--
}

struct Ipv6Addr {
    // --kısaltıldı--
}

enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}
```

Bu kod, bir enum varyantının içine her türden veri koyabileceğinizi gösterir: örneğin string'ler, sayısal türler veya struct'lar. Başka bir enum bile ekleyebilirsiniz! Ayrıca standart kütüphane türleri çoğunlukla sizin aklınıza gelebileceklerden çok daha karmaşık değildir.

Standart kütüphane `IpAddr` için bir tanım içerse bile, standart kütüphanenin tanımını kapsamımıza getirmediğimiz için kendi tanımımızı çakışma olmadan oluşturup kullanabiliriz. Türleri kapsama getirme hakkında 7. Bölüm'de daha fazla konuşacağız.

Liste 6-2'de başka bir enum örneğine bakalım: Bu enum'un varyantlarının içine çok çeşitli türler gömülmüştür.

<Listing number="6-2" caption="Varyantlarının her biri farklı miktarlarda ve türlerde değer saklayan bir `Message` enum'u">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-02/src/main.rs:here}}
```

</Listing>

Bu enum'un farklı türlere sahip dört varyantı vardır:

- `Quit`: Kendisiyle ilişkilendirilmiş hiçbir verisi yok
- `Move`: Bir struct'ın yaptığı gibi adlandırılmış alanlara sahip
- `Write`: Tek bir `String` içerir
- `ChangeColor`: Üç `i32` değeri içerir

Liste 6-2'dekiler gibi varyantlara sahip bir enum tanımlamak, farklı türde struct tanımları tanımlamaya benzer; tek fark enum'un `struct` anahtar kelimesini kullanmaması ve tüm varyantların `Message` türü altında gruplanmasıdır. Aşağıdaki struct'lar, önceki enum varyantlarının tuttuğu aynı verileri tutabilir:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-04-structs-similar-to-message-enum/src/main.rs:here}}
```

Ancak her biri kendi türüne sahip olan farklı struct'ları kullansaydık, Liste 6-2'de tanımlanan ve tek bir tür olan `Message` enum'uyla yapabildiğimiz gibi bu tür mesajlardan herhangi birini alan bir fonksiyonu o kadar kolay tanımlayamazdık.

Enum'lar ve struct'lar arasında bir benzerlik daha vardır: Tıpkı `impl` kullanarak struct'lar üzerinde method tanımlayabildiğimiz gibi, enum'lar üzerinde de method tanımlayabiliriz. İşte `Message` enum'ımız üzerinde tanımlayabileceğimiz `call` adında bir method:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-05-methods-on-enums/src/main.rs:here}}
```

Method'un gövdesi, üzerinde method çağırdığımız değeri almak için `self` kullanır. Bu örnekte, değeri `Message::Write(String::from("hello"))` olan `m` adında bir değişken oluşturduk ve `m.call()` çalıştığında `call` method'unun gövdesinde `self` bu değer olacaktır.

Standart kütüphanede çok yaygın ve kullanışlı olan başka bir enum'a bakalım: `Option`.

<!-- Old headings. Do not remove or links may break. -->

<a id="the-option-enum-and-its-advantages-over-null-values"></a>

### `Option` Enum'ı {#the-option-enum}

Bu bölüm, standart kütüphane tarafından tanımlanan başka bir enum olan `Option` üzerine bir vaka incelemesini ele alır. `Option` türü, bir değerin bir şey olabileceği ya da hiçbir şey olmayabileceği çok yaygın senaryoyu kodlar.

Örneğin, boş olmayan bir listedeki ilk öğeyi isterseniz bir değer alırsınız. Boş bir listedeki ilk öğeyi isterseniz hiçbir şey almazsınız. Bu kavramı tür sistemi açısından ifade etmek, derleyicinin ele almanız gereken tüm durumları ele alıp almadığınızı denetleyebileceği anlamına gelir; bu işlevsellik, diğer programlama dillerinde son derece yaygın olan hataları önleyebilir.

Programlama dili tasarımı genellikle hangi özellikleri dahil ettiğiniz açısından düşünülür, ancak dışladığınız özellikler de önemlidir. Rust, birçok başka dilin sahip olduğu null özelliğine sahip değildir. _Null_, orada bir değer olmadığı anlamına gelen bir değerdir. Null içeren dillerde değişkenler her zaman iki durumdan birinde olabilir: null veya not-null.

Null'un mucidi Tony Hoare, 2009 sunumu “Null References: The Billion Dollar Mistake”te şunları söylemiştir:

> Buna milyar dolarlık hatam diyorum. O zamanlar, nesne yönelimli bir dilde reference'lar için ilk kapsamlı tür sistemini tasarlıyordum. Amacım, reference'ların tüm kullanımlarının kesinlikle güvenli olmasını sağlamak ve denetimin derleyici tarafından otomatik olarak yapılmasını istemekti. Ancak bir null reference ekleme cazibesine karşı koyamadım, çünkü uygulaması çok kolaydı. Bu, sayısız hataya, güvenlik açığına ve sistem çökmelerine yol açtı; bunların da son kırk yılda muhtemelen bir milyar dolarlık acıya ve hasara neden olduğu düşünülüyor.

Null değerlerle ilgili sorun, bir null değeri not-null bir değer olarak kullanmaya çalışırsanız bir tür hata almanızdır. Bu null veya not-null özelliği her yere yayıldığından, bu tür bir hata yapmak son derece kolaydır.

Ancak null'un ifade etmeye çalıştığı kavram hâlâ yararlıdır: Null, bir nedenden dolayı şu anda geçersiz veya yok olan bir değerdir.

Sorun gerçekte kavramda değil, belirli uygulamadadır. Bu nedenle Rust'ta null'lar yoktur, ancak bir değerin mevcut veya yok olması kavramını kodlayabilen bir enum'u vardır. Bu enum `Option<T>`'dir ve [standart kütüphane tarafından tanımlanır][option]<!-- ignore -->; şu şekildedir:

```rust
enum Option<T> {
    None,
    Some(T),
}
```

`Option<T>` enum'u o kadar kullanışlıdır ki prelude'a bile dahil edilmiştir; onu açıkça kapsama getirmenize gerek yoktur. Varyantları da prelude'a dahildir: `Some` ve `None`'u `Option::` öneki olmadan doğrudan kullanabilirsiniz. `Option<T>` enum'u hâlâ yalnızca normal bir enum'dur ve `Some(T)` ile `None` hâlâ `Option<T>` türünün varyantlarıdır.

`<T>` sözdizimi henüz konuşmadığımız bir Rust özelliğidir. Bu bir generic tür parametresidir ve generic'leri 10. Bölüm'de daha ayrıntılı olarak ele alacağız. Şimdilik bilmeniz gereken tek şey, `<T>`'nin `Option` enum'unun `Some` varyantının herhangi bir türde tek bir veri parçası tutabileceği ve `T` yerine kullanılan her somut türün genel `Option<T>` türünü farklı bir tür yaptığıdır. İşte sayı türlerini ve char türlerini tutmak için `Option` değerlerini kullanmaya ilişkin bazı örnekler:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-06-option-examples/src/main.rs:here}}
```

`some_number`'ın türü `Option<i32>`'dir. `some_char`'ın türü ise farklı bir tür olan `Option<char>`'dır. Rust bu türleri çıkarabilir çünkü `Some` varyantının içinde bir değer belirttik. `absent_number` için Rust, genel `Option` türünü belirtmemizi gerektirir: Derleyici yalnızca bir `None` değerine bakarak karşılık gelen `Some` varyantının tutacağı türü çıkaramaz. Burada Rust'a `absent_number`'ın `Option<i32>` türünde olmasını istediğimizi söyleriz.

Bir `Some` değerimiz olduğunda, bir değerin mevcut olduğunu biliriz ve değer `Some` içinde tutulur. Bir `None` değerimiz olduğunda, bir anlamda bu null ile aynı anlama gelir: Geçerli bir değerimiz yoktur. Öyleyse, `Option<T>`'ye sahip olmak neden null'a sahip olmaktan daha iyidir?

Kısacası, `Option<T>` ile `T` (burada `T` herhangi bir tür olabilir) farklı türler olduğundan, derleyici bir `Option<T>` değerini kesinlikle geçerli bir değermiş gibi kullanmamıza izin vermez. Örneğin, bu kod derlenmez, çünkü bir `i8`'i bir `Option<i8>`'e eklemeye çalışıyor:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-07-cant-use-option-directly/src/main.rs:here}}
```

Bu kodu çalıştırırsak, şuna benzer bir hata mesajı alırız:

```console
{{#include ../listings/ch06-enums-and-pattern-matching/no-listing-07-cant-use-option-directly/output.txt}}
```

Etkileyici! Aslında bu hata mesajı, Rust'ın bir `i8` ile bir `Option<i8>`'i nasıl toplayacağını anlamadığı anlamına gelir, çünkü farklı türlerdir. Rust'ta `i8` gibi bir türde bir değerimiz olduğunda, derleyici her zaman geçerli bir değerimiz olduğundan emin olur. O değeri kullanmadan önce null olup olmadığını denetlemek zorunda kalmadan güvenle ilerleyebiliriz. Yalnızca bir `Option<i8>`'e (ya da üzerinde çalıştığımız değer hangi türdense ona) sahip olduğumuzda, bir değere sahip olmama olasılığından endişelenmemiz gerekir ve derleyici değeri kullanmadan önce bu durumu ele almamızı sağlar.

Başka bir deyişle, bir `Option<T>` üzerinde `T` işlemleri gerçekleştirmeden önce onu bir `T`'ye dönüştürmeniz gerekir. Genel olarak bu, null ile ilgili en yaygın sorunlardan birini yakalamaya yardımcı olur: bir şeyin aslında null olduğu halde null olmadığını varsaymak.

Yanlışlıkla not-null bir değer varsayma riskini ortadan kaldırmak, kodunuzda daha fazla güven duymanıza yardımcı olur. Null olma olasılığı bulunan bir değere sahip olmak için, o değerin türünü `Option<T>` yaparak açıkça bunu tercih etmelisiniz. Ardından, o değeri kullandığınızda, değerin null olduğu durumu açıkça ele almanız gerekir. Bir değerin türünün `Option<T>` olmadığı her yerde, değerin null olmadığını _güvenle_ varsayabilirsiniz. Bu, Rust'ın null'un her yere yayılmasını sınırlamak ve Rust kodunun güvenliğini artırmak için bilinçli bir tasarım kararıydı.

Peki, `Option<T>` türünde bir değeriniz olduğunda, bu değeri kullanabilmek için `Some` varyantının içindeki `T` değerini nasıl elde edersiniz? `Option<T>` enum'u, çeşitli durumlarda işinize yarayacak çok sayıda method içerir; bunlara [belgelerinden][docs]<!-- ignore --> göz atabilirsiniz. `Option<T>` üzerindeki method'lara aşina olmak, Rust yolculuğunuzda son derece faydalı olacaktır.

Genel olarak, bir `Option<T>` değerini kullanmak için her varyantı ele alacak kodunuzun olmasını istersiniz. Yalnızca bir `Some(T)` değeriniz olduğunda çalışacak ve bu kodun içteki `T` değerini kullanmasına izin verilecek bir kod istersiniz. Yalnızca bir `None` değeriniz olduğunda çalışacak ve elinde kullanılabilir bir `T` değeri olmayan başka bir kod da istersiniz. `match` ifadesi, enum'larla birlikte kullanıldığında tam da bunu yapan bir kontrol akışı yapısıdır: Enum'un hangi varyantına sahip olduğunuza bağlı olarak farklı kod çalıştırır ve bu kod, eşleşen değerin içindeki veriyi kullanabilir.

[IpAddr]: ../std/net/enum.IpAddr.html
[option]: ../std/option/enum.Option.html
[docs]: ../std/option/enum.Option.html
