<!-- Old headings. Do not remove or links may break. -->

<a id="treating-smart-pointers-like-regular-references-with-the-deref-trait"></a>
<a id="treating-smart-pointers-like-regular-references-with-deref"></a>

## Smart Pointer'ları Normal Reference'lar Gibi Ele Alma {#treating-smart-pointers-like-regular-references}

`Deref` trait'ini implement etmek, _dereference operator_ `*` operatörünün davranışını özelleştirmenize olanak tanır (çarpma ya da glob operatörüyle karıştırılmamalıdır). `Deref`'i, bir smart pointer normal bir reference gibi ele alınabilecek şekilde implement ederek, reference'lar üzerinde çalışan kod yazabilir ve bu kodu smart pointer'larla da kullanabilirsiniz.

Önce dereference operator'ün normal reference'larla nasıl çalıştığına bakalım. Ardından `Box<T>` gibi davranan özel bir tür tanımlamayı deneyecek ve dereference operator'ün neden yeni tanımladığımız türde bir reference gibi çalışmadığını göreceğiz. `Deref` trait'ini implement etmenin, smart pointer'ların reference'lara benzer şekillerde çalışmasını nasıl mümkün kıldığını inceleyeceğiz. Sonra Rust'ın deref coercion özelliğine ve bunun reference'larla ya da smart pointer'larla çalışmamıza nasıl imkân verdiğine bakacağız.

<!-- Old headings. Do not remove or links may break. -->

<a id="following-the-pointer-to-the-value-with-the-dereference-operator"></a>
<a id="following-the-pointer-to-the-value"></a>

### Referansı Değere Kadar Takip Etmek {#following-the-reference-to-the-value}

Normal bir referans bir tür pointer'dır ve pointer'ı, başka bir yerde saklanan bir değere işaret eden bir ok olarak düşünmenin bir yolu vardır. Listing 15-6'da bir `i32` değerine bir referans oluştururuz ve ardından referansı değere kadar takip etmek için dereference operatörünü kullanırız.

<Listing number="15-6" file-name="src/main.rs" caption="Bir `i32` değerine referansı takip etmek için dereference operatörünü kullanma">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-06/src/main.rs}}
```

</Listing>

`x` değişkeni `5` `i32` değerini tutar. `y`'yi `x`'e bir referansa eşitleriz. `x`'in `5`'e eşit olduğunu doğrulayabiliriz. Ancak `y`'deki değer hakkında bir doğrulama yapmak istersek, derleyicinin gerçek değeri karşılaştırabilmesi için `*y` kullanarak referansı işaret ettiği değere kadar takip etmemiz gerekir (bu nedenle _dereference_) . `y`'nin dereference'ını yaptığımızda, `y`'nin işaret ettiği ve `5` ile karşılaştırabileceğimiz tam sayı değerine erişimimiz olur.

Bunun yerine `assert_eq!(5, y);` yazmayı deneseydik şu derleme hatasını alırdık:

```console
{{#include ../listings/ch15-smart-pointers/output-only-01-comparing-to-reference/output.txt}}
```

Bir sayı ile sayıya referansı karşılaştırmak farklı türler oldukları için izin verilmez. İşaret ettiği değere referansı takip etmek için dereference operatörünü kullanmalıyız.

### `Box<T>`'yi Bir Reference Gibi Kullanma {#using-boxt-like-a-reference}

Listing 15-6'daki kodu, bir reference yerine `Box<T>` kullanacak şekilde yeniden yazabiliriz; Listing 15-7'de `Box<T>` üzerinde kullanılan dereference operatörü, Listing 15-6'daki reference üzerinde kullanılan dereference operatörüyle aynı şekilde çalışır.

<Listing number="15-7" file-name="src/main.rs" caption="Bir `Box<i32>` üzerinde dereference operatörünü kullanma">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-07/src/main.rs}}
```

</Listing>

Listing 15-7 ile Listing 15-6 arasındaki temel fark, burada `y`'yi `x`'in değerine işaret eden bir reference yerine, `x`'in kopyalanmış değerine işaret eden bir box örneği olarak ayarlamamızdır. Son assertion'da, `y` bir reference olduğunda yaptığımız gibi, box'ın pointer'ını takip etmek için dereference operatörünü kullanabiliriz. Sonraki adımda, kendi box türümüzü tanımlayarak `Box<T>`'yi özel kılan ve dereference operatörünü kullanmamızı sağlayan şeyi inceleyeceğiz.

### Kendi Smart Pointer'ımızı Tanımlama {#defining-our-own-smart-pointer}

Standart kütüphane tarafından sağlanan `Box<T>` türüne benzer bir sarmalayıcı tür oluşturalım ve smart pointer türlerinin varsayılan olarak reference'lardan nasıl farklı davrandığını deneyimleyelim. Ardından dereference operatörünü kullanma yeteneğini nasıl ekleyeceğimize bakacağız.

> Not: Oluşturmak üzere olduğumuz `MyBox<T>` türü ile gerçek `Box<T>` arasında büyük bir fark vardır: Bizim sürümümüz verisini heap'te saklamayacaktır. Bu örneği `Deref` üzerine odaklıyoruz; dolayısıyla verinin gerçekte nerede saklandığı, pointer benzeri davranıştan daha az önemlidir.

`Box<T>` türü sonuçta tek öğeli bir tuple struct olarak tanımlanır; bu nedenle Listeleme 15-8 de aynı şekilde bir `MyBox<T>` türü tanımlar. Ayrıca `Box<T>` üzerinde tanımlı `new` fonksiyonuyla eşleşen bir `new` fonksiyonu tanımlayacağız.

<Listing number="15-8" file-name="src/main.rs" caption="Bir `MyBox<T>` türü tanımlama">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-08/src/main.rs:here}}
```

</Listing>

`MyBox` adında bir struct tanımlıyor ve herhangi bir türdeki değerleri tutmasını istediğimiz için `T` adında bir generic parametre bildiriyoruz. `MyBox` türü, `T` türünde tek öğeye sahip bir tuple struct'tır. `MyBox::new` fonksiyonu `T` türünde bir parametre alır ve kendisine geçirilen değeri tutan bir `MyBox` örneği döndürür.

Listeleme 15-7'deki `main` fonksiyonunu Listeleme 15-8'e eklemeyi ve `Box<T>` yerine tanımladığımız `MyBox<T>` türünü kullanacak şekilde değiştirmeyi deneyelim. Listeleme 15-9'daki kod derlenmeyecektir çünkü Rust, `MyBox` üzerinde dereference işleminin nasıl yapılacağını bilmez.

<Listing number="15-9" file-name="src/main.rs" caption="`MyBox<T>` türünü, reference'ları ve `Box<T>`'yi kullandığımız şekilde kullanmaya çalışma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-09/src/main.rs:here}}
```

</Listing>

Ortaya çıkan derleme hatası şöyledir:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-09/output.txt}}
```

`MyBox<T>` türümüz üzerinde bu yeteneği implement etmediğimiz için dereference edilemez. `*` operatörüyle dereference'ı etkinleştirmek için `Deref` trait'ini implement ederiz.

<!-- Old headings. Do not remove or links may break. -->

<a id="treating-a-type-like-a-reference-by-implementing-the-deref-trait"></a>

### `Deref` Trait'ini Uygulamak {#implementing-the-deref-trait}

Bölüm 10'da [“Bir Türe Trait Uygulamak”][impl-trait]<!-- ignore --> kısmında tartıştığımız gibi, bir trait'i uygulamak için trait'in gerektirdiği metotların implementasyonlarını sağlamamız gerekir. Standart kütüphane tarafından sağlanan `Deref` trait'i, `self`'i ödünç alan ve iç veriye bir reference döndüren `deref` adlı tek bir metodu uygulamamızı gerektirir. Listing 15-10, `MyBox<T>` tanımına ekleyeceğiniz `Deref` implementasyonunu içermektedir.

<Listing number="15-10" file-name="src/main.rs" caption="`MyBox<T>` Üzerinde `Deref` Uygulamak">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-10/src/main.rs:here}}
```

</Listing>

`type Target = T;` sözdizimi, `Deref` trait'inin kullanacağı bir associated type tanımlar. Associated type'lar, generic parametre bildirmenin biraz farklı bir yoludur, ancak şimdilik bunlar için endişelenmenize gerek yok; 20. Bölüm'de bunları daha ayrıntılı ele alacağız.

`deref` metodunun gövdesini `&self.0` ile dolduruyoruz; böylece `deref`, `*` operatörüyle erişmek istediğimiz değere bir reference döndürür. Bölüm 5'teki [“Tuple Struct'lar ile Farklı Türler Oluşturmak”][tuple-structs]<!--
ignore --> kısmından hatırlayacağınız gibi `.0`, bir tuple struct içindeki ilk değere erişir. Listing 15-9'daki, `MyBox<T>` değeri üzerinde `*` çağıran `main` fonksiyonu artık derleniyor ve assertion'lar geçiyor!

`Deref` trait'i olmadan derleyici yalnızca `&` reference'larını dereference edebilir. `deref` metodu, derleyiciye `Deref` implement eden herhangi bir türden bir değer alıp `deref` metodunu çağırarak nasıl dereference edeceğini bildiği bir reference elde etme yeteneği verir.

Listing 15-9'da `*y` yazdığımızda, Rust kapalı kapılar ardında aslında şu kodu çalıştırdı:

```rust,ignore
*(y.deref())
```

Rust, `*` operatörünü `deref` metoduna yapılan bir çağrı ve ardından düz bir dereference ile değiştirir; böylece `deref` metodunu çağırmamız gerekip gerekmediğini düşünmek zorunda kalmayız. Rust'ın bu özelliği, ister sıradan bir reference'a ister `Deref` implement eden bir türe sahip olalım, aynı şekilde çalışan kod yazmamıza olanak tanır.

`deref` metodunun bir değere reference döndürmesinin ve `*(y.deref())` içindeki parantezlerin dışında kalan düz dereference'ın hâlâ gerekli olmasının nedeni sahiplik sistemiyle ilgilidir. Eğer `deref` metodu, değere bir reference yerine doğrudan değerin kendisini döndürseydi, değer `self`'ten move edilmiş olurdu. Bu durumda ya da dereference operatörünü kullandığımız çoğu durumda `MyBox<T>` içindeki iç değerin sahipliğini almak istemeyiz.

Kodumuzda her `*` kullandığımızda, `*` operatörünün yerine yalnızca bir kez `deref` metoduna bir çağrı ve ardından `*` operatörüne bir çağrı konur. `*` operatörünün yerine koyma işlemi sonsuz biçimde öz yinelemeli olmadığından, elimizde Listing 15-9'daki `assert_eq!` içindeki `5` ile eşleşen `i32` türünde veri kalır.

<!-- Old headings. Do not remove or links may break. -->

<a id="implicit-deref-coercions-with-functions-and-methods"></a>
<a id="using-deref-coercions-in-functions-and-methods"></a>

### Fonksiyonlarda ve Metotlarda Deref Coercion Kullanma {#using-deref-coercion-in-functions-and-methods}

_Deref coercion_, `Deref` trait'ini implemente eden bir türe ait reference'ı başka bir türe ait reference'a dönüştürür. Örneğin, deref coercion `&String`'i `&str`'e dönüştürebilir; çünkü `String`, `&str` döndürecek şekilde `Deref` trait'ini implemente eder. Deref coercion, Rust'ın fonksiyon ve metot argümanları üzerinde gerçekleştirdiği bir kolaylıktır ve yalnızca `Deref` trait'ini implemente eden türlerde çalışır. Belirli bir türün değerine ait bir reference'ı, fonksiyon veya metot tanımındaki parametre türüyle eşleşmeyen bir fonksiyona ya da metoda argüman olarak geçirdiğimizde otomatik olarak gerçekleşir. Bir dizi `deref` metodu çağrısı, sağladığımız türü parametrenin ihtiyaç duyduğu türe dönüştürür.

Deref coercion, fonksiyon ve metot çağrıları yazan programcıların `&` ve `*` ile o kadar çok açık reference ve dereference eklemesine gerek kalmaması için Rust'a eklenmiştir. Deref coercion özelliği ayrıca hem reference'lar hem de smart pointer'lar için çalışabilecek daha fazla kod yazmamıza olanak tanır.

Deref coercion'ı iş başında görmek için Listing 15-8'de tanımladığımız `MyBox<T>` türünü ve Listing 15-10'da eklediğimiz `Deref` implementasyonunu kullanalım. Listing 15-11, string slice parametresine sahip bir fonksiyonun tanımını gösterir.

<Listing number="15-11" file-name="src/main.rs" caption="`&str` türünde `name` parametresine sahip bir `hello` fonksiyonu">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-11/src/main.rs:here}}
```

</Listing>

Örneğin `hello("Rust");` gibi bir string slice'ı argüman olarak `hello` fonksiyonuna geçirebiliriz. Deref coercion, Listing 15-12'de gösterildiği gibi, `hello` fonksiyonunu `MyBox<String>` türündeki bir değere reference ile çağırmayı mümkün kılar.

<Listing number="15-12" file-name="src/main.rs" caption="`MyBox<String>` değerine bir reference ile `hello` çağırma; bu, deref coercion sayesinde çalışır">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-12/src/main.rs:here}}
```

</Listing>

Burada `hello` fonksiyonunu `&m` argümanıyla çağırıyoruz; bu, bir `MyBox<String>` değerine reference'tır. Listing 15-10'da `MyBox<T>` üzerinde `Deref` trait'ini implemente ettiğimiz için Rust, `deref`'i çağırarak `&MyBox<String>`'i `&String`'e dönüştürebilir. Standart kütüphane, `String` üzerinde string slice döndüren bir `Deref` implementasyonu sağlar ve bu, `Deref` için API belgelerinde yer alır. Rust, `&String`'i `hello` fonksiyonunun tanımıyla eşleşen `&str`'e dönüştürmek için `deref`'i tekrar çağırır.

Rust deref coercion'ı implemente etmeseydi, `&MyBox<String>` türünde bir değerle `hello`'yu çağırmak için Listing 15-12'deki kod yerine Listing 15-13'teki kodu yazmamız gerekirdi.

<Listing number="15-13" file-name="src/main.rs" caption="Rust'ta deref coercion olmasaydı yazmamız gerekecek kod">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-13/src/main.rs:here}}
```

</Listing>

`(*m)`, `MyBox<String>`'i `String`'e dereference eder. Ardından `&` ve `[..]`, `hello`'nun imzasıyla eşleşmek için tüm string'e eşit olan `String`'in bir string slice'ını alır. Deref coercion'lar olmadan bu kod, tüm bu sembollerle birlikte okumak, yazmak ve anlamak daha zordur. Deref coercion, Rust'ın bu dönüşümleri bizim için otomatik olarak ele almasını sağlar.

İlgili türler için `Deref` trait'i tanımlandığında Rust, türleri analiz eder ve parametrenin türüyle eşleşen bir reference elde etmek için gerektiği kadar çok kez `Deref::deref` kullanır. `Deref::deref`'in kaç kez eklenmesi gerektiği derleme zamanında çözülür, bu nedenle deref coercion'dan yararlanmanın çalışma zamanı cezası yoktur!

<!-- Old headings. Do not remove or links may break. -->

<a id="how-deref-coercion-interacts-with-mutability"></a>

### Değiştirilebilir Referanslarla Deref Coercion'ı Ele Almak {#handling-deref-coercion-with-mutable-references}

Değiştirilemez referanslarda `*` operatörünü geçersiz kılmak için `Deref` trait'ini kullandığınıza benzer şekilde, değiştirilebilir referanslarda `*` operatörünü geçersiz kılmak için `DerefMut` trait'ini kullanabilirsiniz.

Rust, aşağıdaki üç durumda türleri ve trait implementasyonlarını bulduğunda deref coercion uygular:

1. `T: Deref<Target=U>` olduğunda `&T`'den `&U`'ya
2. `T: DerefMut<Target=U>` olduğunda `&mut T`'den `&mut U`'ya
3. `T: Deref<Target=U>` olduğunda `&mut T`'den `&U`'ya

İlk iki durum, ikincisi değiştirilebilirliği uygulaması dışında aynıdır. İlk durum, bir `&T`'niz varsa ve `T`, `Deref`'i bir `U` türüne implement ediyorsa şeffaf biçimde bir `&U` elde edebileceğinizi belirtir. İkinci durum ise aynı deref coercion'ın değiştirilebilir referanslar için de gerçekleştiğini belirtir.

Üçüncü durum daha çetrefillidir: Rust ayrıca değiştirilebilir bir referansı değiştirilemez bir referansa da zorlayacaktır (coerce). Ancak bunun tersi _mümkün değildir_: Değiştirilemez referanslar asla değiştirilebilir referanslara zorlanmaz. Ödünç alma kuralları nedeniyle, bir değiştirilebilir referansınız varsa bu değiştirilebilir referans o veriye yönelik tek referans olmalıdır (aksi halde program derlenmez). Bir değiştirilebilir referansı bir değiştirilemez referansa dönüştürmek ödünç alma kurallarını asla ihlal etmeyecektir. Bir değiştirilemez referansı değiştirilebilir bir referansa dönüştürmek ise başlangıçtaki değiştirilemez referansın o veriye yönelik tek değiştirilemez referans olmasını gerektirir, ancak ödünç alma kuralları bunu garanti etmez. Dolayısıyla Rust, bir değiştirilemez referansı değiştirilebilir bir referansa dönüştürmenin mümkün olduğu varsayımında bulunamaz.

[impl-trait]: ch10-02-traits.html#implementing-a-trait-on-a-type
[tuple-structs]: ch05-01-defining-structs.html#creating-different-types-with-tuple-structs
