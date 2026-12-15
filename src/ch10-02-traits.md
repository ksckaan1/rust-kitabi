<!-- Old headings. Do not remove or links may break. -->

<a id="traits-defining-shared-behavior"></a>

## Trait'lerle Paylaşılan Davranışı Tanımlamak {#defining-shared-behavior-with-traits}

Bir _trait_, belirli bir türün sahip olduğu ve diğer türlerle paylaşabileceği işlevselliği tanımlar. Paylaşılan davranışı soyut bir şekilde tanımlamak için trait'leri kullanabiliriz. Bir generic türün, belirli davranışlara sahip herhangi bir tür olabileceğini belirtmek için _trait bound'larını_ kullanabiliriz.

> Not: Trait'ler, diğer dillerde sıklıkla _arayüzler_ olarak adlandırılan bir özelliğe benzer, ancak bazı farklılıkları vardır.

### Bir Trait Tanımlamak {#defining-a-trait}

Bir türün davranışı, o tür üzerinde çağırabileceğimiz metotlardan oluşur. Farklı türler, tüm bu türler üzerinde aynı metotları çağırabiliyorsak aynı davranışı paylaşırlar. Trait tanımları, bir amacı gerçekleştirmek için gerekli olan bir dizi davranışı tanımlamak üzere metot imzalarını bir araya gruplamanın bir yoludur.

Örneğin, çeşitli türlerde ve miktarlarda metin tutan birden fazla struct'ımız olduğunu varsayalım: belirli bir konumda kaydedilmiş bir haber hikâyesi tutan bir `NewsArticle` struct'ı ve en fazla 280 karaktere sahip olabilen, ayrıca yeni bir gönderi mi, yeniden paylaşım mı yoksa başka bir gönderiye yanıt mı olduğunu belirten metadata içeren bir `SocialPost`.

`NewsArticle` veya `SocialPost` örneğinde saklanabilecek verilerin özetlerini görüntüleyebilen `aggregator` adında bir medya toplayıcı kütüphane crate'i yapmak istiyoruz. Bunu yapmak için her türden bir özete ihtiyacımız var ve bir örnek üzerinde `summarize` metodunu çağırarak bu özeti isteyeceğiz. Liste 10-12, bu davranışı ifade eden public bir `Summary` trait'inin tanımını gösterir.

<Listing number="10-12" file-name="src/lib.rs" caption="`summarize` metodunun sağladığı davranıştan oluşan bir `Summary` trait'i">

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-12/src/lib.rs}}
```

</Listing>

Burada, `trait` anahtar kelimesini ve ardından trait'in adını, bu durumda `Summary` olan adı kullanarak bir trait tanımlıyoruz. Ayrıca trait'i `pub` olarak tanımlıyoruz; böylece bu crate'e bağlı olan crate'ler de birkaç örnekte göreceğimiz gibi bu trait'ten yararlanabilir. Süslü parantezlerin içinde, bu trait'i implement eden türlerin davranışlarını tanımlayan metot imzalarını tanımlıyoruz; bu durumda bu, `fn summarize(&self) -> String` şeklindedir.

Metot imzasından sonra, süslü parantezler içinde bir implementasyon sağlamak yerine noktalı virgül kullanıyoruz. Bu trait'i implement eden her tür, metodun gövdesi için kendi özel davranışını sağlamalıdır. Derleyici, `Summary` trait'ine sahip herhangi bir türün `summarize` metodunun tam olarak bu imzayla tanımlanmış olmasını zorunlu kılacaktır.

Bir trait, gövdesinde birden fazla metoda sahip olabilir: Metot imzaları her satırda bir tane olacak şekilde listelenir ve her satır noktalı virgülle biter.

### Bir Tür Üzerinde Trait Uygulamak {#implementing-a-trait-on-a-type}

Artık `Summary` trait'inin metotlarının istenen imzalarını tanımladığımıza göre, bunu medya toplayıcımızdaki türler üzerinde uygulayabiliriz. Listing 10-13, `NewsArticle` struct'ı üzerinde `Summary` trait'inin bir uygulamasını gösterir; bu uygulama `summarize` metodunun dönüş değerini oluşturmak için başlığı, yazarı ve konumu kullanır. `SocialPost` struct'ı için `summarize` metodunu, gönderinin içeriğinin zaten 280 karakterle sınırlı olduğunu varsayarak, kullanıcı adı ve ardından gönderinin tüm metni şeklinde tanımlarız.

<Listing number="10-13" file-name="src/lib.rs" caption="`NewsArticle` ve `SocialPost` türleri üzerinde `Summary` trait'ini uygulamak">

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-13/src/lib.rs:here}}
```

</Listing>

Bir trait'i bir tür üzerinde uygulamak, normal metotları uygulamaya benzer. Fark, `impl` sonrasında uygulamak istediğimiz trait adını koymamız, ardından `for` anahtar kelimesini kullanmamız ve sonra trait'i uygulamak istediğimiz türün adını belirtmemizdir. `impl` bloğunun içine trait tanımının tanımladığı metot imzalarını koyarız. Her imzadan sonra noktalı virgül eklemek yerine süslü parantezler kullanır ve metot gövdesini, trait metotlarının o belirli tür için sahip olmasını istediğimiz özel davranışla doldururuz.

Artık kütüphane `Summary` trait'ini `NewsArticle` ve `SocialPost` üzerinde uyguladığına göre, crate kullanıcıları trait metotlarını `NewsArticle` ve `SocialPost` örnekleri üzerinde, normal metotları çağırdığımız şekilde çağırabilir. Tek fark, kullanıcının türlerin yanı sıra trait'i de kapsama getirmesi gerekmesidir. İşte bir binary crate'in `aggregator` kütüphane crate'imizi nasıl kullanabileceğine dair bir örnek:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-01-calling-trait-method/src/main.rs}}
```

Bu kod şunu yazdırır: `1 new post: horse_ebooks: of course, as you probably already know, people`.

`aggregator` crate'ine bağımlı olan diğer crate'ler de kendi türleri üzerinde `Summary` uygulamak için `Summary` trait'ini kapsama getirebilir. Dikkat edilmesi gereken bir kısıtlama, bir trait'i bir tür üzerinde ancak trait veya tür ya da her ikisi birden crate'imize yerelse uygulayabilmemizdir. Örneğin, `SocialPost` türü `aggregator` crate'imize yerel olduğu için `aggregator` crate'imizin işlevselliğinin bir parçası olarak `Display` gibi standart kütüphane trait'lerini `SocialPost` gibi özel bir tür üzerinde uygulayabiliriz. `Summary` trait'i `aggregator` crate'imize yerel olduğu için `Summary`'yi `aggregator` crate'imizde `Vec<T>` üzerinde de uygulayabiliriz.

Ama dış trait'leri dış türler üzerinde uygulayamayız. Örneğin, `Display` ve `Vec<T>` her ikisi de standart kütüphanede tanımlandığından ve `aggregator` crate'imize yerel olmadığından, `aggregator` crate'imiz içinde `Vec<T>` üzerinde `Display` trait'ini uygulayamayız. Bu kısıtlama _coherence_ adı verilen bir özelliğin parçasıdır ve daha spesifik olarak _orphan rule_ olarak adlandırılır; bu ad, üst türün mevcut olmamasından gelir. Bu kural, başkalarının kodunun sizin kodunuzu bozmasını ve bunun tersini engeller. Kural olmasaydı, iki crate aynı trait'i aynı tür için uygulayabilir ve Rust hangi uygulamayı kullanacağını bilemezdi.

<!-- Old headings. Do not remove or links may break. -->

<a id="default-implementations"></a>

### Varsayılan Uygulamaları Kullanma {#using-default-implementations}

Bazen bir trait'teki yöntemlerin bir kısmı veya tamamı için varsayılan davranışa sahip olmak, her türde tüm yöntemler için uygulama gerektirmek yerine yararlı olur. Ardından, trait'i belirli bir tür üzerinde uygularken, her yöntemin varsayılan davranışını koruyabilir veya geçersiz kılabiliriz.

Listing 10-14'te, Listing 10-12'de yaptığımız gibi yalnızca yöntem imzasını tanımlamak yerine, `Summary` trait'inin `summarize` yöntemi için varsayılan bir string belirtiyoruz.

<Listing number="10-14" file-name="src/lib.rs" caption="`summarize` yönteminin varsayılan bir uygulamasıyla bir `Summary` trait'i tanımlama">

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-14/src/lib.rs:here}}
```

</Listing>

`NewsArticle` örneklerini özetlemek için varsayılan bir uygulamayı kullanmak üzere, `impl Summary for NewsArticle {}` ile boş bir `impl` bloğu belirtiyoruz.

Artık `NewsArticle` üzerinde `summarize` yöntemini doğrudan tanımlamıyor olsak da, varsayılan bir uygulama sağladık ve `NewsArticle`'ın `Summary` trait'ini uyguladığını belirttik. Sonuç olarak, bir `NewsArticle` örneği üzerinde `summarize` yöntemini hâlâ çağırabiliriz, şu şekilde:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-02-calling-default-impl/src/main.rs:here}}
```

Bu kod `New article available! (Read more...)` yazdırır.

Varsayılan bir uygulama oluşturmak, Listing 10-13'teki `SocialPost` üzerindeki `Summary` uygulamasında herhangi bir şeyi değiştirmemizi gerektirmez. Bunun nedeni, varsayılan bir uygulamayı geçersiz kılma sözdiziminin, varsayılan uygulaması olmayan bir trait yöntemini uygulama sözdizimiyle aynı olmasıdır.

Varsayılan uygulamalar, aynı trait'teki diğer yöntemleri çağırabilir, üstelik bu diğer yöntemlerin varsayılan bir uygulaması olmasa bile. Bu sayede bir trait, çok sayıda kullanışlı işlevsellik sağlayabilir ve uygulayıcıların yalnızca küçük bir kısmını belirtmesini gerektirebilir. Örneğin, `Summary` trait'ini, uygulanması zorunlu olan bir `summarize_author` yöntemine sahip olacak şekilde tanımlayabilir ve ardından `summarize_author` yöntemini çağıran varsayılan bir uygulamaya sahip bir `summarize` yöntemi tanımlayabiliriz:

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-03-default-impl-calls-other-methods/src/lib.rs:here}}
```

`Summary`'nin bu sürümünü kullanmak için, trait'i bir tür üzerinde uygularken yalnızca `summarize_author` yöntemini tanımlamamız gerekir:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-03-default-impl-calls-other-methods/src/lib.rs:impl}}
```

`summarize_author` yöntemini tanımladıktan sonra, `SocialPost` struct'ının örnekleri üzerinde `summarize` yöntemini çağırabiliriz ve `summarize` yönteminin varsayılan uygulaması, sağladığımız `summarize_author` tanımını çağıracaktır. `summarize_author` yöntemini uyguladığımız için, `Summary` trait'i bize `summarize` yönteminin davranışını, daha fazla kod yazmamızı gerektirmeden vermiştir. Bunun nasıl göründüğü şöyle:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-03-default-impl-calls-other-methods/src/main.rs:here}}
```

Bu kod `1 new post: (Read more from @horse_ebooks...)` yazdırır.

Aynı yöntemin geçersiz kılan bir uygulamasından varsayılan uygulamayı çağırmanın mümkün olmadığını unutmayın.

<!-- Old headings. Do not remove or links may break. -->

<a id="traits-as-parameters"></a>

### Trait'leri Parametre Olarak Kullanmak {#using-traits-as-parameters}

Artık trait'lerin nasıl tanımlanacağını ve implement edileceğini bildiğinize göre, farklı birçok türü kabul eden fonksiyonlar tanımlamak için trait'leri nasıl kullanacağımızı inceleyebiliriz. Listing 10-13'te `NewsArticle` ve `SocialPost` türleri üzerinde implement ettiğimiz `Summary` trait'ini, `Summary` trait'ini implement eden bir türden olan `item` parametresi üzerinde `summarize` metodunu çağıran bir `notify` fonksiyonu tanımlamak için kullanacağız. Bunun için `impl Trait` sözdizimini kullanırız, şöyle ki:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-04-traits-as-parameters/src/lib.rs:here}}
```

`item` parametresi için somut bir tür belirtmek yerine `impl` anahtar kelimesini ve trait adını belirtiriz. Bu parametre, belirtilen trait'i implement eden herhangi bir türü kabul eder. `notify` gövdesinde, `item` üzerinde `Summary` trait'inden gelen herhangi bir metodu, örneğin `summarize` metodunu çağırabiliriz. `notify`'ı çağırıp herhangi bir `NewsArticle` veya `SocialPost` örneğini geçirebiliriz. Fonksiyonu `String` veya `i32` gibi başka bir türle çağıran kod derlenmez, çünkü bu türler `Summary` trait'ini implement etmez.

<!-- Old headings. Do not remove or links may break. -->

<a id="fixing-the-largest-function-with-trait-bounds"></a>

#### Trait Bound Sözdizimi {#trait-bound-syntax}

`impl Trait` sözdizimi basit durumlarda çalışır, ancak aslında _trait bound_ olarak bilinen daha uzun bir biçimin sözdizimsel şekeridir; şöyle görünür:

```rust,ignore
pub fn notify<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}
```

Bu daha uzun biçim, önceki bölümdeki örnekle eşdeğerdir ancak daha ayrıntılıdır. Trait bound'ları generic tür parametresinin bildirimiyle birlikte, iki nokta üst üste sonrasında ve açılı parantezlerin içine yerleştiririz.

`impl Trait` sözdizimi kullanışlıdır ve basit durumlarda daha kısa kod yazmayı sağlar; daha eksiksiz olan trait bound sözdizimi ise diğer durumlarda daha fazla karmaşıklığı ifade edebilir. Örneğin, `Summary` implement eden iki parametremiz olabilir. Bunu `impl Trait` sözdizimiyle yapmak şöyle görünür:

```rust,ignore
pub fn notify(item1: &impl Summary, item2: &impl Summary) {
```

Bu fonksiyonun `item1` ve `item2` için farklı türlere izin vermesini istiyorsak `impl Trait` kullanmak uygundur (her iki tür de `Summary` implement ettiği sürece). Ancak her iki parametreyi de aynı türe sahip olmaya zorlamak istiyorsak, bunun gibi bir trait bound kullanmamız gerekir:

```rust,ignore
pub fn notify<T: Summary>(item1: &T, item2: &T) {
```

`item1` ve `item2` parametrelerinin türü olarak belirtilen generic tür `T`, `item1` ve `item2` için argüman olarak geçirilen değerlerin somut türünün aynı olmasını zorunlu kılacak biçimde fonksiyonu sınırlar.

<!-- Old headings. Do not remove or links may break. -->

<a id="specifying-multiple-trait-bounds-with-the--syntax"></a>

#### `+` Sözdizimiyle Birden Fazla Trait Bound {#multiple-trait-bounds-with-the--syntax}

Birden fazla trait bound da belirtebiliriz. Diyelim ki `notify` fonksiyonunun `item` üzerinde `summarize` ile birlikte display biçimlendirmesini de kullanmasını istiyoruz: `notify` tanımında `item`'ın hem `Display` hem de `Summary` trait'lerini implement etmesi gerektiğini belirtiriz. Bunu `+` sözdizimini kullanarak yapabiliriz:

```rust,ignore
pub fn notify(item: &(impl Summary + Display)) {
```

`+` sözdizimi generic türlerdeki trait bound'lar için de geçerlidir:

```rust,ignore
pub fn notify<T: Summary + Display>(item: &T) {
```

Belirtilen iki trait bound ile `notify`'nin gövdesi `summarize`'ı çağırabilir ve `item`'ı biçimlendirmek için `{}` kullanabilir.

#### `where` Cümlecikleriyle Daha Net Trait Bound'lar {#clearer-trait-bounds-with-where-clauses}

Çok fazla trait bound kullanmanın dezavantajları vardır. Her generic'in kendi trait bound'ları olduğundan, birden fazla generic tür parametresine sahip fonksiyonlar, fonksiyonun adı ile parametre listesi arasında çok miktarda trait bound bilgisi içerebilir ve bu da fonksiyon imzasını okumayı zorlaştırır. Bu nedenle Rust, trait bound'ları fonksiyon imzasından sonra bir `where` cümleciği içinde belirtmek için alternatif bir sözdizimine sahiptir. Dolayısıyla, şunu yazmak yerine:

```rust,ignore
fn some_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {
```

şöyle bir `where` cümleciği kullanabiliriz:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-07-where-clause/src/lib.rs:here}}
```

Bu fonksiyonun imzası daha az karmaşıktır: Fonksiyon adı, parametre listesi ve dönüş türü, çok fazla trait bound içermeyen bir fonksiyona benzer şekilde birbirine yakındır.

### Trait'leri Uygulayan Türleri Döndürme {#returning-types-that-implement-traits}

`impl Trait` sözdizimini dönüş konumunda da kullanarak, bir trait'i uygulayan
bir türden değer döndürebiliriz; aşağıda gösterildiği gibi:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-05-returning-impl-trait/src/lib.rs:here}}
```

Dönüş türü için `impl Summary` kullanarak, `returns_summarizable` fonksiyonunun
somut türü adlandırmadan, `Summary` trait'ini uygulayan bir tür döndürdüğünü
belirtmiş oluruz. Bu durumda `returns_summarizable` bir `SocialPost`
döndürür, ancak bu fonksiyonu çağıran kodun bunu bilmesi gerekmez.

Bir dönüş türünü yalnızca uyguladığı trait ile belirtebilme yeteneği, 13.
Bölüm'de ele aldığımız closure'lar ve iterator'lar bağlamında özellikle
faydalıdır. Closure'lar ve iterator'lar yalnızca derleyicinin bildiği türler ya
da belirtilmesi çok uzun olan türler oluşturur. `impl Trait` sözdizimi, çok
uzun bir tür yazmaya gerek kalmadan, bir fonksiyonun `Iterator` trait'ini
uygulayan bir tür döndürdüğünü kısa biçimde belirtmenizi sağlar.

Ancak `impl Trait`'i yalnızca tek bir tür döndürüyorsanız kullanabilirsiniz.
Örneğin, dönüş türü `impl Summary` olarak belirtilmişken `NewsArticle` ya da
`SocialPost` döndüren aşağıdaki kod çalışmaz:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-06-impl-trait-returns-one-type/src/lib.rs:here}}
```

`NewsArticle` ya da `SocialPost` döndürmeye, `impl Trait` sözdiziminin
derleyicide uygulanma biçimine ilişkin kısıtlamalar nedeniyle izin verilmez.
Bu davranışa sahip bir fonksiyonu nasıl yazacağınızı 18. Bölüm'ün [“Paylaşılan
Davranışları Soyutlamak için Trait Nesneleri Kullanma”][trait-objects]<!-- ignore -->
bölümünde ele alacağız.

### Trait Bound'larını Kullanarak Metotları Koşullu Olarak Implement Etmek {#using-trait-bounds-to-conditionally-implement-methods}

Generic tür parametreleri kullanan bir `impl` bloğuyla birlikte bir trait bound kullanarak, belirtilen trait'leri implement eden türler için metotları koşullu olarak implement edebiliriz. Örneğin, Listing 10-15'teki `Pair<T>` türü, yeni bir `Pair<T>` örneği döndürmek için her zaman `new` fonksiyonunu implement eder (5. Bölüm'ün [“Metot Sözdizimi”][methods]<!-- ignore --> bölümünden hatırlayın: `Self`, `impl` bloğunun türü için bir tür takma adıdır; bu durumda bu tür `Pair<T>`'dir). Ancak sonraki `impl` bloğunda, `Pair<T>` yalnızca iç türü `T`, karşılaştırmayı etkinleştiren `PartialOrd` trait'ini _ve_ yazdırmayı etkinleştiren `Display` trait'ini implement ediyorsa `cmp_display` metodunu implement eder.

<Listing number="10-15" file-name="src/lib.rs" caption="Trait bound'larına bağlı olarak bir generic tür üzerinde metotları koşullu olarak implement etme">

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-15/src/lib.rs}}
```

</Listing>

Başka bir trait'i implement eden herhangi bir tür için de koşullu olarak bir trait implement edebiliriz. Bir trait'in, trait bound'larını karşılayan herhangi bir tür üzerindeki implementasyonlarına _blanket implementation_ denir ve bunlar Rust standart kütüphanesinde yaygın olarak kullanılır. Örneğin, standart kütüphane `Display` trait'ini implement eden herhangi bir tür için `ToString` trait'ini implement eder. Standart kütüphanedeki `impl` bloğu bu koda benzer:

```rust,ignore
impl<T: Display> ToString for T {
    // --kısaltıldı--
}
```

Standart kütüphanede bu blanket implementation bulunduğundan, `Display` trait'ini implement eden herhangi bir türde `ToString` trait'i tarafından tanımlanan `to_string` metodunu çağırabiliriz. Örneğin, tamsayılar `Display` trait'ini implement ettiği için onları karşılık gelen `String` değerlerine şu şekilde dönüştürebiliriz:

```rust
let s = 3.to_string();
```

Blanket implementation'lar, trait'in dokümantasyonunda “Implementors” bölümünde görünür.

Trait'ler ve trait bound'ları, tekrarı azaltmak için generic tür parametreleri kullanan kod yazmamıza olanak tanırken aynı zamanda derleyiciye generic türün belirli bir davranışa sahip olmasını istediğimizi de belirtmemizi sağlar. Derleyici daha sonra trait bound bilgisini kullanarak kodumuzla birlikte kullanılan tüm somut türlerin doğru davranışı sağladığını kontrol edebilir. Dinamik türlenen dillerde, o metodu tanımlamayan bir tür üzerinde bir metodu çağırırsak çalışma zamanında bir hata alırdık. Ancak Rust bu hataları derleme zamanına taşır; böylece kodumuz çalışabilir hale gelmeden önce sorunları düzeltmeye zorlanırız. Ayrıca, derleme zamanında zaten kontrol ettiğimiz için çalışma zamanında davranışı kontrol eden kod yazmamız gerekmez. Bunu yapmak, generic'lerin esnekliğinden vazgeçmeden performansı iyileştirir.

[trait-objects]: ch18-02-trait-objects.html#using-trait-objects-to-abstract-over-shared-behavior
[methods]: ch05-03-method-syntax.html#method-syntax
