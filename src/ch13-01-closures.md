<!-- Old headings. Do not remove or links may break. -->

<a id="closures-anonymous-functions-that-can-capture-their-environment"></a>
<a id="closures-anonymous-functions-that-capture-their-environment"></a>

## Closure'lar {#closures}

Rust'ın closure'ları, bir değişkende saklayabileceğiniz ya da başka fonksiyonlara argüman olarak geçirebileceğiniz anonim fonksiyonlardır. Closure'ı bir yerde oluşturup daha sonra başka bir yerde çağırarak onu farklı bir bağlamda değerlendirebilirsiniz. Fonksiyonların aksine closure'lar, tanımlandıkları kapsamdaki değerleri yakalayabilir. Bu closure özelliklerinin kod yeniden kullanımına ve davranış özelleştirmesine nasıl olanak sağladığını göstereceğiz.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-an-abstraction-of-behavior-with-closures"></a>
<a id="refactoring-using-functions"></a>
<a id="refactoring-with-closures-to-store-code"></a>
<a id="capturing-the-environment-with-closures"></a>

### Ortamı Yakalama {#capturing-the-environment}

İlk olarak, tanımlandıkları ortamdaki değerleri daha sonra kullanmak üzere yakalamak için closure'ları nasıl kullanabileceğimizi inceleyeceğiz. Senaryo şu: Tişört şirketimiz zaman zaman bir promosyon olarak e-posta listemizdeki birine özel, sınırlı üretim bir tişört hediye eder. E-posta listesindeki kişiler isterlerse profillerine favori renklerini ekleyebilir. Ücretsiz tişört için seçilen kişi favori rengini belirlemişse, o renkte tişörtü alır. Kişi favori rengini belirtmemişse, şirketin şu anda en çok hangi renkten stokta varsa o renk tişörtü alır.

Bunu uygulamanın birçok yolu vardır. Bu örnek için `Red` ve `Blue` varyantlarına sahip `ShirtColor` adında bir enum kullanacağız (basitlik için mevcut renk sayısını sınırlıyoruz). Şirketin envanterini, stokta bulunan tişört renklerini temsil eden `Vec<ShirtColor>` içeren `shirts` adlı bir alana sahip `Inventory` struct'ı ile temsil ediyoruz. `Inventory` üzerinde tanımlanan `giveaway` method'u, ücretsiz tişört kazananın isteğe bağlı tişört rengi tercihini alır ve kişinin alacağı tişört rengini döndürür. Bu kurulum Listing 13-1'de gösterilmiştir.

<Listing number="13-1" file-name="src/main.rs" caption="Tişört şirketi çekiliş durumu">

```rust,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-01/src/main.rs}}
```

</Listing>

`main` içinde tanımlanan `store`, bu sınırlı üretim promosyonu için dağıtılacak iki mavi ve bir kırmızı tişört kalmış durumdadır. Kırmızı tişört tercihi olan bir kullanıcı ve hiçbir tercihi olmayan bir kullanıcı için `giveaway` method'unu çağırıyoruz.

Yine, bu kod birçok şekilde uygulanabilir ve burada closure'lara odaklanmak için, closure kullanan `giveaway` method'unun gövdesi dışında, şimdiye kadar öğrendiğiniz kavramlara bağlı kaldık. `giveaway` method'unda kullanıcı tercihini `Option<ShirtColor>` türünde bir parametre olarak alıyoruz ve `user_preference` üzerinde `unwrap_or_else` method'unu çağırıyoruz. `Option<T>` üzerindeki [`unwrap_or_else` method'u][unwrap-or-else]<!-- ignore --> standart kütüphane tarafından tanımlanır. Bir argüman alır: hiçbir argüman almayan ve bir `T` değeri döndüren bir closure (`Option<T>`'nin `Some` varyantında saklanan türle aynı tür, bu durumda `ShirtColor`). `Option<T>` `Some` varyantıysa, `unwrap_or_else` `Some` içindeki değeri döndürür. `Option<T>` `None` varyantıysa, `unwrap_or_else` closure'ı çağırır ve closure tarafından döndürülen değeri döndürür.

`unwrap_or_else`'e argüman olarak `|| self.most_stocked()` closure ifadesini belirtiyoruz. Bu, kendisi hiç parametre almayan bir closure'dır (closure'ın parametreleri olsaydı, iki dikey çubuk arasında görünürdü). Closure'ın gövdesi `self.most_stocked()` çağrısını yapar. Closure'ı burada tanımlıyoruz ve `unwrap_or_else` uygulaması sonuç gerektiğinde closure'ı daha sonra değerlendirecektir.

Bu kodu çalıştırmak aşağıdakileri yazdırır:

```console
{{#include ../listings/ch13-functional-features/listing-13-01/output.txt}}
```

Buradaki ilginç bir yön, mevcut `Inventory` örneği üzerinde `self.most_stocked()` çağıran bir closure aktarmış olmamızdır. Standart kütüphanenin, tanımladığımız `Inventory` veya `ShirtColor` türleri ya da bu senaryoda kullanmak istediğimiz mantık hakkında hiçbir şey bilmesine gerek yoktu. Closure, `self` `Inventory` örneğine değiştirilemez bir reference yakalar ve belirttiğimiz kodla birlikte `unwrap_or_else` method'una iletir. Öte yandan fonksiyonlar, ortamlarını bu şekilde yakalayamazlar.

<!-- Old headings. Do not remove or links may break. -->

<a id="closure-type-inference-and-annotation"></a>

### Closure Türlerini Çıkarsama ve Açıklama {#inferring-and-annotating-closure-types}

Fonksiyonlar ve closure'lar arasında daha fazla fark vardır. Closure'lar, `fn` fonksiyonlarının yaptığı gibi genellikle parametrelerin veya dönüş değerinin türlerini açıklamanızı gerektirmez. Fonksiyonlarda tür açıklamaları gereklidir çünkü türler, kullanıcılarınıza açılan açık bir arayüzün parçasıdır. Bu arayüzü katı bir şekilde tanımlamak, herkesin bir fonksiyonun hangi tür değerleri kullandığı ve döndürdüğü konusunda hemfikir olmasını sağlamak için önemlidir. Öte yandan closure'lar böyle açık bir arayüzde kullanılmaz: Değişkenlerde saklanırlar ve kütüphanemizin kullanıcılarına adlandırılıp açılmadan kullanılırlar.

Closure'lar genellikle kısadır ve herhangi bir rastgele senaryodan ziyade yalnızca dar bir bağlam içinde anlamlıdır. Bu sınırlı bağlamlarda derleyici, çoğu değişkenin türünü çıkarabildiğine benzer şekilde parametrelerin türlerini ve dönüş türünü çıkarabilir (derleyicinin closure tür açıklamalarına da ihtiyaç duyduğu nadir durumlar vardır).

Değişkenlerde olduğu gibi, kesinlikle gerekli olandan daha ayrıntılı olma pahasına açıklığı ve netliği artırmak istiyorsak tür açıklamaları ekleyebiliriz. Bir closure için türleri açıklamak, Listing 13-2'de gösterilen tanım gibi görünür. Bu örnekte, Listing 13-1'de yaptığımız gibi closure'ı argüman olarak geçirdiğimiz noktada tanımlamak yerine bir closure tanımlıyor ve onu bir değişkende saklıyoruz.

<Listing number="13-2" file-name="src/main.rs" caption="Closure'daki parametre ve dönüş değeri türlerine isteğe bağlı tür açıklamaları ekleme">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-02/src/main.rs:here}}
```

</Listing>

Tür açıklamaları eklendiğinde closure'ların sözdizimi fonksiyonların sözdizimine daha çok benzer. Burada karşılaştırma için parametresine 1 ekleyen bir fonksiyon ve aynı davranışa sahip bir closure tanımlıyoruz. İlgili kısımları hizalamak için biraz boşluk ekledik. Bu, pipe kullanımı ve isteğe bağlı olan sözdizimi miktarı dışında closure sözdiziminin fonksiyon sözdizimine nasıl benzediğini gösterir:

```rust,ignore
fn  add_one_v1   (x: u32) -> u32 { x + 1 }
let add_one_v2 = |x: u32| -> u32 { x + 1 };
let add_one_v3 = |x|             { x + 1 };
let add_one_v4 = |x|               x + 1  ;
```

İlk satır bir fonksiyon tanımını, ikinci satır ise tamamen açıklanmış bir closure tanımını gösterir. Üçüncü satırda closure tanımından tür açıklamalarını kaldırıyoruz. Dördüncü satırda, closure gövdesi yalnızca bir ifade içerdiğinden isteğe bağlı olan parantezleri kaldırıyoruz. Bunların hepsi çağrıldıklarında aynı davranışı üretecek geçerli tanımlardır. `add_one_v3` ve `add_one_v4` satırları, türler kullanımlarından çıkarılacağından derlenebilmeleri için closure'ların değerlendirilmesini gerektirir. Bu, `let v = Vec::new();` ifadesinin, Rust'ın türü çıkarabilmesi için ya tür açıklamalarına ya da `Vec` içine bir türden değerlerin eklenmesine ihtiyaç duymasına benzer.

Closure tanımları için derleyici, parametrelerinin her biri ve dönüş değeri için somut bir tür çıkarır. Örneğin Listing 13-3, parametre olarak aldığı değeri yalnızca geri döndüren kısa bir closure tanımını gösterir. Bu closure, bu örneğin amacı dışında pek yararlı değildir. Tanıma herhangi bir tür açıklaması eklemediğimizi unutmayın. Tür açıklaması olmadığından closure'ı herhangi bir türle çağırabiliriz; burada ilk seferinde `String` ile bunu yaptık. Ardından `example_closure`'ı bir tamsayı ile çağırmayı denersek bir hata alırız.

<Listing number="13-3" file-name="src/main.rs" caption="Türleri çıkarılan bir closure'ı iki farklı türle çağırmayı deneme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-03/src/main.rs:here}}
```

</Listing>

Derleyici bize bu hatayı verir:

```console
{{#include ../listings/ch13-functional-features/listing-13-03/output.txt}}
```

`example_closure`'ı `String` değeriyle ilk çağırdığımızda derleyici, `x`'in türünü ve closure'ın dönüş türünü `String` olarak çıkarır. Bu türler daha sonra `example_closure` içindeki closure'a kilitlenir ve bir sonraki sefer aynı closure ile farklı bir tür kullanmayı denediğimizde bir tür hatası alırız.

### Referansları Yakalama veya Sahipliği Taşıma {#capturing-references-or-moving-ownership}

Closure'lar, ortamlarından değerleri üç şekilde yakalayabilir; bu üç yol, bir fonksiyonun parametre alabilme biçimleriyle doğrudan örtüşür: değiştirilemez ödünç alma, değiştirilebilir ödünç alma ve sahipliği alma. Closure, yakaladığı değerlerle fonksiyon gövdesinin ne yaptığına bağlı olarak bu yollardan hangisini kullanacağına karar verir.

Listing 13-4'te, `list` adlı vektöre değiştirilemez bir referans yakalayan bir closure tanımlıyoruz, çünkü değeri yazdırmak için yalnızca değiştirilemez bir referansa ihtiyaç duyuyor.

<Listing number="13-4" file-name="src/main.rs" caption="Değiştirilemez bir referans yakalayan bir closure tanımlama ve çağırma">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-04/src/main.rs}}
```

</Listing>

Bu örnek ayrıca bir değişkenin bir closure tanımına bağlanabileceğini ve daha sonra closure'ı, değişken adı bir fonksiyon adıymış gibi değişken adını ve parantezleri kullanarak çağırabileceğimizi gösterir.

`list` için aynı anda birden fazla değiştirilemez referans bulunabildiğinden, `list`'e closure tanımından önceki kodda, closure tanımından sonra ancak closure çağrılmadan önce ve closure çağrıldıktan sonra hâlâ erişilebilir. Bu kod derlenir, çalışır ve şunu yazdırır:

```console
{{#include ../listings/ch13-functional-features/listing-13-04/output.txt}}
```

Ardından, Listing 13-5'te closure gövdesini `list` vektörüne bir öğe ekleyecek şekilde değiştiriyoruz. Closure artık değiştirilebilir bir referans yakalıyor.

<Listing number="13-5" file-name="src/main.rs" caption="Değiştirilebilir bir referans yakalayan bir closure tanımlama ve çağırma">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-05/src/main.rs}}
```

</Listing>

Bu kod derlenir, çalışır ve şunu yazdırır:

```console
{{#include ../listings/ch13-functional-features/listing-13-05/output.txt}}
```

`borrows_mutably` closure'ının tanımı ile çağrısı arasında artık bir `println!` olmadığına dikkat edin: `borrows_mutably` tanımlandığında, `list`'e değiştirilebilir bir referans yakalar. Closure çağrıldıktan sonra closure'ı tekrar kullanmayız, dolayısıyla değiştirilebilir ödünç alma biter. Closure tanımı ile closure çağrısı arasında yazdırma amaçlı değiştirilemez bir ödünç almaya izin verilmez, çünkü değiştirilebilir bir ödünç alma varken başka ödünç almalara izin verilmez. Oraya bir `println!` ekleyip hangi hata mesajını aldığınızı görmeyi deneyin!

Closure gövdesi kesin olarak sahipliğe ihtiyaç duymasa bile closure'ı ortamda kullandığı değerlerin sahipliğini almaya zorlamak istiyorsanız, parametre listesinden önce `move` anahtar kelimesini kullanabilirsiniz.

Bu teknik çoğunlukla bir closure'ı yeni bir thread'e aktarırken verinin yeni thread'e ait olması için veriyi taşımak amacıyla kullanılır. Thread'leri ve bunları neden kullanmak isteyebileceğinizi 16. Bölüm'de eşzamanlılıktan bahsederken ayrıntılı olarak ele alacağız, ancak şimdilik `move` anahtar kelimesine ihtiyaç duyan bir closure kullanarak yeni bir thread başlatmayı kısaca inceleyelim. Listing 13-6, vektörü ana thread yerine yeni bir thread'de yazdırmak için değiştirilmiş Listing 13-4'ü gösterir.

<Listing number="13-6" file-name="src/main.rs" caption="Thread için closure'ı `list`'in sahipliğini almaya zorlamak üzere `move` kullanma">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-06/src/main.rs}}
```

</Listing>

Yeni bir thread başlatıyoruz ve thread'e çalıştırması için argüman olarak bir closure veriyoruz. Closure gövdesi listeyi yazdırır. Listing 13-4'te closure, `list`'i yalnızca değiştirilemez bir referansla yakalamıştı, çünkü onu yazdırmak için `list`'e gereken en az erişim buydu. Bu örnekte, closure gövdesi hâlâ yalnızca değiştirilemez bir referansa ihtiyaç duysa da, closure tanımının başına `move` anahtar kelimesini koyarak `list`'in closure'a taşınması gerektiğini belirtmemiz gerekir. Ana thread, yeni thread üzerinde `join` çağırmadan önce daha fazla işlem yapsaydı, yeni thread ana thread'in geri kalanı bitmeden önce bitebilir ya da ana thread önce bitebilirdi. Ana thread `list`'in sahipliğini koruyup yeni thread'den önce sonlanır ve `list`'i drop ederse, thread'deki değiştirilemez referans geçersiz olurdu. Bu nedenle derleyici, referansın geçerli olması için `list`'in yeni thread'e verilen closure'a taşınmasını gerektirir. `move` anahtar kelimesini kaldırmayı ya da closure tanımlandıktan sonra ana thread'de `list`'i kullanmayı deneyip hangi derleyici hatalarını aldığınızı görün!

<!-- Old headings. Do not remove or links may break. -->

<a id="storing-closures-using-generic-parameters-and-the-fn-traits"></a>
<a id="limitations-of-the-cacher-implementation"></a>
<a id="moving-captured-values-out-of-the-closure-and-the-fn-traits"></a>
<a id="moving-captured-values-out-of-closures-and-the-fn-traits"></a>

### Yakalanan Değerleri Closure'lardan Dışarı Taşıma {#moving-captured-values-out-of-closures}

Bir closure, tanımlandığı ortamdan bir reference yakaladığında veya bir değerin sahipliğini yakaladığında (böylece closure'a _içeri_ neyin, varsa, taşındığını etkiler), closure gövdesindeki kod, closure daha sonra değerlendirildiğinde reference'lara veya değerlere ne olacağını tanımlar (böylece closure'dan _dışarı_ neyin, varsa, taşındığını etkiler).

Bir closure gövdesi aşağıdakilerden herhangi birini yapabilir: Yakalanan bir değeri closure'dan dışarı taşımak, yakalanan değeri mutate etmek, değeri ne taşımak ne de mutate etmek veya başlangıçta ortamdan hiçbir şey yakalamamak.

Bir closure'ın ortamdan değerleri yakalama ve işleme biçimi, closure'ın hangi trait'leri implement ettiğini etkiler; trait'ler de fonksiyonların ve struct'ların ne tür closure'lar kullanabileceklerini belirtme biçimidir. Closure'lar, closure gövdesinin değerleri nasıl işlediğine bağlı olarak bu `Fn` trait'lerinden birini, ikisini veya üçünü de eklemeli bir biçimde otomatik olarak implement eder:

* `FnOnce`, yalnızca bir kez çağrılabilen closure'lar için geçerlidir. Tüm closure'lar en azından bu trait'i implement eder çünkü tüm closure'lar çağrılabilir. Yakalanan değerleri gövdesinden dışarı taşıyan bir closure yalnızca `FnOnce` implement eder ve diğer `Fn` trait'lerinden hiçbirini implement etmez, çünkü yalnızca bir kez çağrılabilir.
* `FnMut`, yakalanan değerleri gövdesinden dışarı taşımayan ancak yakalanan değerleri mutate edebilen closure'lar için geçerlidir. Bu closure'lar birden fazla kez çağrılabilir.
* `Fn`, yakalanan değerleri gövdesinden dışarı taşımayan ve yakalanan değerleri mutate etmeyen closure'lar ile ortamından hiçbir şey yakalamayan closure'lar için geçerlidir. Bu closure'lar ortamlarını mutate etmeden birden fazla kez çağrılabilir; bu, bir closure'ı eşzamanlı olarak birden fazla kez çağırmak gibi durumlarda önemlidir.

Listing 13-1'de kullandığımız `Option<T>` üzerindeki `unwrap_or_else` metodunun tanımına bakalım:

```rust,ignore
impl<T> Option<T> {
    pub fn unwrap_or_else<F>(self, f: F) -> T
    where
        F: FnOnce() -> T
    {
        match self {
            Some(x) => x,
            None => f(),
        }
    }
}
```

`T`'nin, bir `Option`'ın `Some` variant'ındaki değerin türünü temsil eden generic tür olduğunu hatırlayın. Bu `T` türü aynı zamanda `unwrap_or_else` fonksiyonunun dönüş türüdür: Örneğin bir `Option<String>` üzerinde `unwrap_or_else` çağıran kod bir `String` alır.

Ardından, `unwrap_or_else` fonksiyonunun ek bir generic tür parametresi olan `F`'ye sahip olduğuna dikkat edin. `F` türü, `unwrap_or_else` çağırırken sağladığımız closure olan `f` adlı parametrenin türüdür.

`F` generic türü üzerinde belirtilen trait bound `FnOnce() -> T`'dir; bu, `F`'nin bir kez çağrılabilmesi, hiç argüman almaması ve bir `T` döndürmesi gerektiği anlamına gelir. Trait bound'da `FnOnce` kullanmak, `unwrap_or_else`'in `f`'yi birden fazla kez çağırmayacağı kısıtını ifade eder. `unwrap_or_else` gövdesinde, `Option` `Some` ise `f`'nin çağrılmayacağını görebiliriz. `Option` `None` ise `f` bir kez çağrılır. Tüm closure'lar `FnOnce` implement ettiğinden, `unwrap_or_else` üç tür closure'ı da kabul eder ve olabildiğince esnektir.

> Not: Yapmak istediğimiz şey ortamdan bir değer yakalamayı gerektirmiyorsa, `Fn` trait'lerinden birini implement eden bir şeye ihtiyaç duyduğumuz yerde closure yerine bir fonksiyonun adını kullanabiliriz. Örneğin, bir `Option<Vec<T>>` değeri üzerinde, değer `None` ise yeni, boş bir vector elde etmek için `unwrap_or_else(Vec::new)` çağırabiliriz. Derleyici, bir fonksiyon tanımı için uygulanabilir olan `Fn` trait'ini otomatik olarak implement eder.

Şimdi, slice'lar üzerinde tanımlı standart kütüphane metodu `sort_by_key`'e bakalım; bunun `unwrap_or_else`'ten nasıl farklı olduğunu ve `sort_by_key`'in trait bound için neden `FnOnce` yerine `FnMut` kullandığını görelim. Closure, ele alınan slice'taki geçerli öğeye bir reference biçiminde tek argüman alır ve sıralanabilen `K` türünde bir değer döndürür. Bu fonksiyon, bir slice'ı her öğenin belirli bir attribute'una göre sıralamak istediğinizde kullanışlıdır. Listing 13-7'de bir `Rectangle` örneği listemiz var ve bunları `width` attribute'larına göre düşükten yükseğe sıralamak için `sort_by_key` kullanıyoruz.

<Listing number="13-7" file-name="src/main.rs" caption="`sort_by_key` kullanarak dikdörtgenleri genişliğe göre sıralama">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-07/src/main.rs}}
```

</Listing>

Bu kod şunu yazdırır:

```console
{{#include ../listings/ch13-functional-features/listing-13-07/output.txt}}
```

`sort_by_key`'in bir `FnMut` closure alacak şekilde tanımlanmasının nedeni, closure'ı birden fazla kez çağırmasıdır: slice'taki her öğe için bir kez. `|r| r.width` closure'ı ortamından hiçbir şey yakalamaz, mutate etmez veya dışarı taşımaz; bu nedenle trait bound gereksinimlerini karşılar.

Buna karşılık Listing 13-8, ortamdan bir değer dışarı taşıdığı için yalnızca `FnOnce` trait'ini implement eden bir closure örneği gösterir. Derleyici bu closure'ı `sort_by_key` ile kullanmamıza izin vermez.

<Listing number="13-8" file-name="src/main.rs" caption="`sort_by_key` ile bir `FnOnce` closure kullanmayı deneme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-08/src/main.rs}}
```

</Listing>

Bu, `list` sıralanırken `sort_by_key`'in closure'ı kaç kez çağırdığını saymaya çalışan zorlama ve dolambaçlı bir yoldur (işe yaramaz). Bu kod, bu sayımı closure'ın ortamından bir `String` olan `value`'yu `sort_operations` vector'üne push ederek yapmaya çalışır. Closure `value`'yu yakalar ve ardından `value`'nun sahipliğini `sort_operations` vector'üne aktararak `value`'yu closure'dan dışarı taşır. Bu closure bir kez çağrılabilir; ikinci kez çağırmayı denemek işe yaramazdı çünkü `value` artık `sort_operations`'a tekrar push edilmek üzere ortamda olmayacaktı! Bu nedenle bu closure yalnızca `FnOnce` implement eder. Bu kodu derlemeye çalıştığımızda, closure `FnMut` implement etmesi gerektiğinden `value`'nun closure'dan dışarı taşınamayacağına dair şu hatayı alırız:

```console
{{#include ../listings/ch13-functional-features/listing-13-08/output.txt}}
```

Hata, closure gövdesinde `value`'yu ortamdan dışarı taşıyan satırı işaret eder. Bunu düzeltmek için closure gövdesini, değerleri ortamdan dışarı taşımayacak şekilde değiştirmemiz gerekir. Ortamda bir sayaç tutmak ve değerini closure gövdesinde artırmak, closure'ın kaç kez çağrıldığını saymanın daha basit bir yoludur. Listing 13-9'daki closure `sort_by_key` ile çalışır çünkü yalnızca `num_sort_operations` sayacına mutable bir reference yakalar ve bu nedenle birden fazla kez çağrılabilir.

<Listing number="13-9" file-name="src/main.rs" caption="`sort_by_key` ile bir `FnMut` closure kullanmaya izin verilir.">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-09/src/main.rs}}
```

</Listing>

`Fn` trait'leri, closure'ları kullanan fonksiyonlar veya türler tanımlarken ya da bunları kullanırken önemlidir. Sonraki bölümde iterator'ları ele alacağız. Birçok iterator metodunun argümanı closure olduğundan, ilerlerken bu closure ayrıntılarını aklınızda tutun!

[unwrap-or-else]: ../std/option/enum.Option.html#method.unwrap_or_else
