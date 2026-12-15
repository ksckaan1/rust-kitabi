## Gelişmiş Trait'ler {#advanced-traits}

Trait'leri ilk olarak 10. Bölümdeki [“Trait'lerle Paylaşılan Davranış Tanımlama”][traits]<!-- ignore --> bölümünde ele almıştık, ancak daha gelişmiş ayrıntılara değinmemiştik. Artık Rust hakkında daha fazla şey bildiğinize göre, ince ayrıntılara girebiliriz.

<!-- Old headings. Do not remove or links may break. -->

<a id="specifying-placeholder-types-in-trait-definitions-with-associated-types"></a>
<a id="associated-types"></a>

### İlişkili Türlerle Trait Tanımlama {#defining-traits-with-associated-types}

_İlişkili türler_ (associated types), bir tür yer tutucusunu bir trait'e bağlar; böylece trait metot tanımları bu yer tutucu türleri imzalarında kullanabilir. Bir trait'in uygulayıcısı, söz konusu uygulama için yer tutucu türün yerine kullanılacak somut türü belirtir. Bu sayede, trait uygulanana kadar bu türlerin tam olarak ne olduğunu bilmeye gerek kalmadan bazı türleri kullanan bir trait tanımlayabiliriz.

Bu bölümdeki gelişmiş özelliklerin çoğunu nadiren gerekli oldukları şeklinde tanımlamıştık. İlişkili türler bir yerde ortadadır: Kitabın geri kalanında açıklanan özelliklerden daha seyrek kullanılırlar, ancak bu bölümde ele alınan diğer birçok özellikten daha yaygındırlar.

İlişkili türe sahip bir trait'in bir örneği, standart kütüphanenin sağladığı `Iterator` trait'idir. İlişkili türün adı `Item`'dır ve `Iterator` trait'ini uygulayan türün üzerinde yinelediği değerlerin türünü temsil eder. `Iterator` trait'inin tanımı Liste 20-13'te gösterildiği gibidir.

<Listing number="20-13" caption="İlişkili türü `Item` olan `Iterator` trait'inin tanımı">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-13/src/lib.rs}}
```

</Listing>

`Item` türü bir yer tutucudur ve `next` metodunun tanımı, `Option<Self::Item>` türünde değerler döndüreceğini gösterir. `Iterator` trait'inin uygulayıcıları `Item` için somut türü belirtir ve `next` metodu bu somut türden bir değer içeren bir `Option` döndürür.

İlişkili türler, generiklere benzer bir kavram gibi görünebilir; generikler de hangi türleri işleyebileceğini belirtmeden bir fonksiyon tanımlamamıza izin verir. İki kavram arasındaki farkı incelemek için, `Item` türünü `u32` olarak belirten `Counter` adlı bir tür üzerinde `Iterator` trait'inin bir uygulamasına bakacağız:

<Listing file-name="src/lib.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-22-iterator-on-counter/src/lib.rs:ch19}}
```

</Listing>

Bu sözdizimi generiklerinkine benzeyebilir. Öyleyse, neden `Iterator` trait'ini Liste 20-14'te gösterildiği gibi generiklerle tanımlamıyoruz?

<Listing number="20-14" caption="`Iterator` trait'inin generikler kullanan varsayımsal bir tanımı">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-14/src/lib.rs}}
```

</Listing>

Fark şudur: Liste 20-14'te olduğu gibi generikleri kullanırken, her uygulamadaki türleri belirtmemiz gerekir; çünkü `Iterator<String> for Counter` veya başka bir türü de uygulayabildiğimizden, `Counter` için `Iterator`'ın birden fazla uygulamasına sahip olabiliriz. Başka bir deyişle, bir trait'in generik bir parametresi olduğunda, bir tür için birden fazla kez uygulanabilir ve her seferinde generik tür parametrelerinin somut türleri değişir. `Counter` üzerinde `next` metodunu kullandığımızda, hangi `Iterator` uygulamasını kullanmak istediğimizi belirtmek için tür anotasyonları sağlamamız gerekirdi.

İlişkili türlerle türleri belirtmemize gerek yoktur, çünkü bir trait'i bir türe birden fazla kez uygulayamayız. İlişkili türleri kullanan tanımın bulunduğu Liste 20-13'te, `Item`'ın türünün ne olacağını yalnızca bir kez seçebiliriz, çünkü yalnızca tek bir `impl Iterator for Counter` olabilir. `Counter` üzerinde `next` çağırdığımız her yerde `u32` değerlerinden oluşan bir iterator istediğimizi belirtmek zorunda kalmayız.

İlişkili türler ayrıca trait'in sözleşmesinin bir parçası hâline gelir: Trait'in uygulayıcıları, ilişkili tür yer tutucusunun yerine geçecek bir tür sağlamalıdır. İlişkili türler genellikle türün nasıl kullanılacağını açıklayan bir ada sahiptir ve ilişkili türü API dokümantasyonunda belgelemek iyi bir uygulamadır.

<!-- Old headings. Do not remove or links may break. -->

<a id="default-generic-type-parameters-and-operator-overloading"></a>

### Varsayılan Generic Parametrelerini ve Operatör Aşırı Yüklemeyi Kullanma {#using-default-generic-parameters-and-operator-overloading}

Generic tür parametrelerini kullandığımızda, generic tür için varsayılan bir somut tür belirtebiliriz. Bu, varsayılan tür işe yaradığında trait'i uygulayanların somut bir tür belirtmesine olan ihtiyacı ortadan kaldırır. Varsayılan bir türü, generic bir türü `<PlaceholderType=ConcreteType>` sözdizimiyle bildirirken belirtirsiniz.

Bu tekniğin faydalı olduğu bir duruma harika bir örnek, bir operatörün (örneğin `+`) davranışını belirli durumlarda özelleştirdiğiniz _operatör aşırı yükleme_ (operator overloading) durumudur.

Rust, kendi operatörlerinizi oluşturmanıza veya rastgele operatörleri aşırı yüklemenize izin vermez. Ancak `std::ops` içinde listelenen işlemleri ve karşılık gelen trait'leri, operatörle ilişkili trait'leri implement ederek aşırı yükleyebilirsiniz. Örneğin, Listing 20-15'te iki `Point` örneğini toplamak için `+` operatörünü aşırı yüklüyoruz. Bunu, bir `Point` struct'ı üzerinde `Add` trait'ini implement ederek yapıyoruz.

<Listing number="20-15" file-name="src/main.rs" caption="`Point` örnekleri için `+` operatörünü aşırı yüklemek üzere `Add` trait'ini implement etme">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-15/src/main.rs}}
```

</Listing>

`add` metodu, iki `Point` örneğinin `x` değerlerini ve iki `Point` örneğinin `y` değerlerini toplayarak yeni bir `Point` oluşturur. `Add` trait'inin, `add` metodundan döndürülen türü belirleyen `Output` adında bir associated type'ı vardır.

Bu koddaki varsayılan generic tür, `Add` trait'inin içindedir. Tanımı şöyledir:

```rust
trait Add<Rhs=Self> {
    type Output;

    fn add(self, rhs: Rhs) -> Self::Output;
}
```

Bu kod genel olarak tanıdık gelmelidir: bir metodu ve bir associated type'ı olan bir trait. Yeni olan kısım `Rhs=Self`: Bu sözdizimine _varsayılan tür parametreleri_ denir. `Rhs` generic tür parametresi ("right-hand side"ın kısaltması), `add` metodundaki `rhs` parametresinin türünü tanımlar. `Add` trait'ini implement ederken `Rhs` için somut bir tür belirtmezsek, `Rhs`'nin türü varsayılan olarak `Self` olur; bu da `Add`'i üzerinde implement ettiğimiz türdür.

`Add`'i `Point` için implement ederken, `Rhs` için varsayılanı kullandık çünkü iki `Point` örneğini toplamak istiyorduk. Şimdi varsayılanı kullanmak yerine `Rhs` türünü özelleştirmek istediğimiz bir `Add` trait'ini implement etme örneğine bakalım.

Farklı birimlerde değerler tutan `Millimeters` ve `Meters` adında iki struct'ımız var. Mevcut bir türün başka bir struct içinde bu şekilde ince sarmalanması, [“Newtype Pattern ile Harici Trait'leri Uygulama”][newtype]<!-- ignore --> bölümünde daha ayrıntılı açıkladığımız _newtype pattern_ olarak bilinir. Milimetre cinsinden değerleri metre cinsinden değerlere eklemek ve `Add` implementasyonunun dönüşümü doğru yapmasını istiyoruz. Listing 20-16'da gösterildiği gibi, `Rhs` olarak `Meters` ile `Add`'i `Millimeters` için implement edebiliriz.

<Listing number="20-16" file-name="src/lib.rs" caption="`Millimeters` ve `Meters` toplamak için `Add` trait'ini `Millimeters` üzerinde implement etme">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-16/src/lib.rs}}
```

</Listing>

`Millimeters` ve `Meters`'ı toplamak için, `Rhs` tür parametresinin değerini `Self` varsayılanını kullanmak yerine ayarlamak üzere `impl Add<Meters>` belirtiriz.

Varsayılan tür parametrelerini iki ana şekilde kullanırsınız:

1. Mevcut kodu bozmadan bir türü genişletmek için
2. Çoğu kullanıcının ihtiyaç duymayacağı belirli durumlarda özelleştirmeye izin vermek için

Standart kütüphanenin `Add` trait'i ikinci amacın bir örneğidir: Genellikle benzer iki türü toplarsınız, ancak `Add` trait'i bunun ötesinde özelleştirme yeteneği sağlar. `Add` trait tanımında varsayılan bir tür parametresi kullanmak, çoğu zaman ekstra parametreyi belirtmek zorunda kalmayacağınız anlamına gelir. Bir başka deyişle, bir miktar implementasyon şablon kodu gereksiz olur ve bu da trait'i kullanmayı kolaylaştırır.

İlk amaç ikinciye benzer ancak tersinedir: Mevcut bir trait'e bir tür parametresi eklemek istiyorsanız, mevcut implementasyon kodunu bozmadan trait'in işlevselliğini genişletmeye izin vermek için ona bir varsayılan verebilirsiniz.

<!-- Old headings. Do not remove or links may break. -->

<a id="fully-qualified-syntax-for-disambiguation-calling-methods-with-the-same-name"></a>
<a id="disambiguating-between-methods-with-the-same-name"></a>

### Aynı Ada Sahip Yöntemler Arasındaki Ayrımı Yapmak {#disambiguating-between-identically-named-methods}

Rust'ta hiçbir şey bir trait'in, başka bir trait'in yöntemiyle aynı ada sahip bir yönteme sahip olmasını engellemez; Rust sizi aynı tür üzerinde iki trait'i de implement etmekten de alıkoymaz. Ayrıca bir yöntemi doğrudan tür üzerinde, trait'lerden gelen yöntemlerle aynı adla implement etmek de mümkündür.

Aynı ada sahip yöntemleri çağırırken Rust'a hangisini kullanmak istediğinizi söylemeniz gerekir. Listing 20-17'deki kodu ele alalım; burada her ikisi de `fly` adlı bir yönteme sahip `Pilot` ve `Wizard` adlı iki trait tanımladık. Ardından her iki trait'i de üzerinde zaten `fly` adlı bir yöntem implement edilmiş olan `Human` türü üzerinde implement ediyoruz. Her `fly` yöntemi farklı bir şey yapar.

<Listing number="20-17" file-name="src/main.rs" caption="Her ikisinde de bir `fly` yöntemi olacak şekilde iki trait tanımlanır ve bunlar `Human` türü üzerinde implement edilir; ayrıca doğrudan `Human` üzerinde bir `fly` yöntemi implement edilir.">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-17/src/main.rs:here}}
```

</Listing>

Bir `Human` örneği üzerinde `fly` çağırdığımızda, Listing 20-18'de gösterildiği gibi derleyici varsayılan olarak doğrudan tür üzerinde implement edilen yöntemi çağırır.

<Listing number="20-18" file-name="src/main.rs" caption="Bir `Human` örneği üzerinde `fly` çağırmak">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-18/src/main.rs:here}}
```

</Listing>

Bu kodu çalıştırmak `*waving arms furiously*` yazdıracaktır; bu da Rust'ın doğrudan `Human` üzerinde implement edilen `fly` yöntemini çağırdığını gösterir.

`Pilot` trait'inden veya `Wizard` trait'inden `fly` yöntemlerini çağırmak için hangi `fly` yöntemini kastettiğimizi belirtmek üzere daha açık bir sözdizimi kullanmamız gerekir. Listing 20-19 bu sözdizimini gösterir.

<Listing number="20-19" file-name="src/main.rs" caption="Hangi trait'in `fly` yöntemini çağırmak istediğimizi belirtmek">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-19/src/main.rs:here}}
```

</Listing>

Trait adını yöntem adının önünde belirtmek, Rust'a `fly`ın hangi implementasyonunu çağırmak istediğimizi netleştirir. Listing 20-19'da kullandığımız `person.fly()` ile eşdeğer olan `Human::fly(&person)` yazımını da kullanabilirdik; ancak ayrım yapmamız gerekmiyorsa bunu yazmak biraz daha uzundur.

Bu kodu çalıştırmak aşağıdakini yazdırır:

```console
{{#include ../listings/ch20-advanced-features/listing-20-19/output.txt}}
```

`fly` yöntemi bir `self` parametresi aldığı için, aynı _trait_'i implement eden iki _tür_ümüz olsaydı Rust, `self`in türüne göre bir trait'in hangi implementasyonunu kullanacağını bulabilirdi.

Ancak yöntem olmayan ilişkili fonksiyonların bir `self` parametresi yoktur. Aynı fonksiyon adına sahip yöntem olmayan fonksiyonları tanımlayan birden fazla tür veya trait olduğunda, tam nitelikli sözdizimi (fully qualified syntax) kullanmadığınız sürece Rust hangi türü kastettiğinizi her zaman bilemez. Örneğin Listing 20-20'de, tüm yavru köpeklere Spot adını vermek isteyen bir hayvan barınağı için bir trait oluşturuyoruz. İlişkili bir yöntem olmayan `baby_name` fonksiyonuna sahip bir `Animal` trait'i yapıyoruz. `Animal` trait'i `Dog` struct'ı için implement edilir ve doğrudan onun üzerinde de ilişkili bir yöntem olmayan `baby_name` fonksiyonu sağlarız.

<Listing number="20-20" file-name="src/main.rs" caption="İlişkili bir fonksiyona sahip bir trait ve aynı adlı ilişkili bir fonksiyona sahip, ayrıca trait'i implement eden bir tür">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-20/src/main.rs}}
```

</Listing>

Tüm yavru köpeklere Spot adını verme kodunu, `Dog` üzerinde tanımlanan `baby_name` ilişkili fonksiyonunda implement ediyoruz. `Dog` türü ayrıca tüm hayvanların sahip olduğu özellikleri tanımlayan `Animal` trait'ini de implement eder. Yavru köpeklere puppy denir ve bu, `Dog` üzerinde `Animal` trait'inin implementasyonunda, `Animal` trait'ine ait `baby_name` fonksiyonu içinde ifade edilir.

`main` içinde, doğrudan `Dog` üzerinde tanımlanan ilişkili fonksiyonu çağıran `Dog::baby_name` fonksiyonunu çağırırız. Bu kod aşağıdakini yazdırır:

```console
{{#include ../listings/ch20-advanced-features/listing-20-20/output.txt}}
```

Bu çıktı istediğimiz şey değildir. `Dog` üzerinde implement ettiğimiz `Animal` trait'inin parçası olan `baby_name` fonksiyonunu çağırmak istiyoruz; böylece kod `A baby dog is called a puppy` yazdıracak. Listing 20-19'da kullandığımız trait adını belirtme tekniği burada işe yaramaz; `main`i Listing 20-21'deki kodla değiştirirsek bir derleme hatası alırız.

<Listing number="20-21" file-name="src/main.rs" caption="`Animal` trait'inden `baby_name` fonksiyonunu çağırmaya çalışmak, ancak Rust hangi implementasyonu kullanacağını bilmiyor">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-21/src/main.rs:here}}
```

</Listing>

`Animal::baby_name` bir `self` parametresine sahip olmadığından ve `Animal` trait'ini implement eden başka türler de olabileceğinden, Rust `Animal::baby_name`ın hangi implementasyonunu istediğimizi bulamaz. Şu derleyici hatasını alırız:

```console
{{#include ../listings/ch20-advanced-features/listing-20-21/output.txt}}
```

Ayrımı yapmak ve Rust'a `Animal`ın başka bir tür için implementasyonu yerine `Animal`ın `Dog` için implementasyonunu kullanmak istediğimizi söylemek için tam nitelikli sözdizimini kullanmamız gerekir. Listing 20-22 tam nitelikli sözdiziminin nasıl kullanılacağını gösterir.

<Listing number="20-22" file-name="src/main.rs" caption="`Animal` trait'inden `baby_name` fonksiyonunu `Dog` üzerinde implement edildiği şekilde çağırmak istediğimizi belirtmek için tam nitelikli sözdizimini kullanmak">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-22/src/main.rs:here}}
```

</Listing>

Rust'a açılı parantezler içinde bir tür belirteci sağlıyoruz; bu, bu fonksiyon çağrısı için `Dog` türünü bir `Animal` olarak ele almak istediğimizi söyleyerek `Animal` trait'inden `baby_name` yöntemini `Dog` üzerinde implement edildiği şekilde çağırmak istediğimizi belirtir. Bu kod artık istediğimizi yazdıracaktır:

```console
{{#include ../listings/ch20-advanced-features/listing-20-22/output.txt}}
```

Genel olarak tam nitelikli sözdizimi şu şekilde tanımlanır:

```rust,ignore
<Type as Trait>::function(receiver_if_method, next_arg, ...);
```

Metot olmayan ilişkili fonksiyonlarda bir `receiver` olmaz:
Yalnızca diğer argümanların listesi bulunur. Fonksiyon veya metot
çağırdığınız her yerde tam nitelikli sözdizimini kullanabilirsiniz. Ancak,
bu sözdiziminin Rust'ın programdaki diğer bilgilerden çıkarabildiği herhangi bir
bölümünü atlamanıza izin verilir. Bu daha ayrıntılı sözdizimini yalnızca aynı
adı kullanan birden fazla uygulama olduğunda ve Rust'ın hangi uygulamayı
çağırmak istediğinizi belirlemesine yardım etmesi gerektiğinde kullanmanız
gerekir.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-supertraits-to-require-one-traits-functionality-within-another-trait"></a>

### Supertrait'leri Kullanmak {#using-supertraits}

Bazen başka bir trait'e bağlı bir trait tanımı yazabilirsiniz: Bir türün ilk
trait'i uygulayabilmesi için o türün ikinci trait'i de uygulamasını
istersiniz. Bunu, trait tanımınız ikinci trait'in ilişkili öğelerinden
yararlanabilsin diye yaparsınız. Trait tanımınızın dayandığı trait'e,
trait'inizin _supertrait_'i denir.

Örneğin, `outline_print` metodu olan bir `OutlinePrint` trait'i yapmak
istediğimizi varsayalım; bu metot, verilen bir değeri yıldız işaretleriyle
çerçevelenecek şekilde biçimlendirerek yazdırsın. Yani, `(x, y)` sonucunu
verecek şekilde standart kütüphane trait'i `Display`'i uygulayan bir `Point`
struct'ı verildiğinde, `x` için `1` ve `y` için `3` değerine sahip bir `Point`
örneğinde `outline_print` çağırdığımızda şunu yazdırmalıdır:

```text
**********
*        *
* (1, 3) *
*        *
**********
```

`outline_print` metodunun uygulamasında `Display` trait'inin işlevselliğini
kullanmak istiyoruz. Bu nedenle, `OutlinePrint` trait'inin yalnızca `Display`'i
de uygulayan ve `OutlinePrint`'in ihtiyaç duyduğu işlevselliği sağlayan türler
için çalışacağını belirtmemiz gerekir. Bunu trait tanımında
`OutlinePrint: Display` belirterek yapabiliriz. Bu teknik, trait'e bir trait
sınırı eklemeye benzer. Listing 20-23, `OutlinePrint` trait'inin bir
uygulamasını gösterir.

<Listing number="20-23" file-name="src/main.rs" caption="`Display`'ten işlevselliği gerektiren `OutlinePrint` trait'ini uygulamak">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-23/src/main.rs:here}}
```

</Listing>

`OutlinePrint`'in `Display` trait'ini gerektirdiğini belirttiğimiz için,
`Display`'i uygulayan herhangi bir tür için otomatik olarak uygulanan
`to_string` fonksiyonunu kullanabiliriz. Trait adından sonra iki nokta üst üste
ekleyip `Display` trait'ini belirtmeden `to_string` kullanmaya çalışsaydık,
geçerli kapsamda `&Self` türü için `to_string` adlı bir metodun bulunamadığını
söyleyen bir hata alırdık.

`Display`'i uygulamayan bir türde, örneğin `Point` struct'ında, `OutlinePrint`'i
uygulamaya çalıştığımızda ne olacağını görelim:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-02-impl-outlineprint-for-point/src/main.rs:here}}
```

</Listing>

`Display`'in gerekli olduğu ancak uygulanmadığını söyleyen bir hata alırız:

```console
{{#include ../listings/ch20-advanced-features/no-listing-02-impl-outlineprint-for-point/output.txt}}
```

Bunu düzeltmek için `Point` üzerinde `Display`'i uygular ve `OutlinePrint`'in
gerektirdiği kısıtı karşılarız, şöyle ki:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-03-impl-display-for-point/src/main.rs:here}}
```

</Listing>

Ardından, `OutlinePrint` trait'ini `Point` üzerinde uygulamak başarıyla
derlenecek ve bir `Point` örneğinde `outline_print` çağırarak onu yıldız
işaretlerinden oluşan bir çerçeve içinde görüntüleyebiliriz.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-the-newtype-pattern-to-implement-external-traits-on-external-types"></a>
<a id="using-the-newtype-pattern-to-implement-external-traits"></a>

### Newtype Pattern ile Harici Trait'leri Uygulama {#implementing-external-traits-with-the-newtype-pattern}

Bölüm 10'daki [“Bir Tür Üzerinde Trait Uygulama”][implementing-a-trait-on-a-type]<!--
ignore --> bölümünde, yalnızca trait ya da tür, ya da her ikisi de crate'imize yerel olduğunda bir tür üzerinde trait uygulamamıza izin veren orphan kuralından bahsetmiştik. Bu kısıtlamayı, bir tuple struct içinde yeni bir tür oluşturmayı içeren newtype pattern kullanarak aşmak mümkündür. (Tuple struct'ları Bölüm 5'teki [“Tuple Struct'larla Farklı Türler Oluşturma”][tuple-structs]<!-- ignore --> bölümünde ele almıştık.) Tuple struct tek bir alana sahip olacak ve trait uygulamak istediğimiz türün etrafında ince bir sarmalayıcı görevi görecektir. Ardından, sarmalayıcı tür crate'imize yerel olur ve trait'i sarmalayıcı üzerinde uygulayabiliriz. _Newtype_ terimi Haskell programlama dilinden gelen bir terimdir. Bu pattern'i kullanmanın çalışma zamanı performans cezası yoktur ve sarmalayıcı tür derleme zamanında ortadan kaldırılır.

Örnek olarak, `Vec<T>` üzerinde `Display` uygulamak istediğimizi varsayalım; orphan kuralı bunu doğrudan yapmamızı engeller çünkü `Display` trait'i ve `Vec<T>` türü crate'imizin dışında tanımlanmıştır. Bir `Vec<T>` örneği tutan bir `Wrapper` struct'ı oluşturabiliriz; ardından, Listing 20-24'te gösterildiği gibi `Wrapper` üzerinde `Display` uygulayıp `Vec<T>` değerini kullanabiliriz.

<Listing number="20-24" file-name="src/main.rs" caption="`Display` uygulamak için `Vec<String>` etrafında bir `Wrapper` türü oluşturma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-24/src/main.rs}}
```

</Listing>

`Display` uygulaması, içteki `Vec<T>`'ye erişmek için `self.0` kullanır çünkü `Wrapper` bir tuple struct'tır ve `Vec<T>` tuple'daki 0 indeksindeki öğedir. Ardından, `Display` trait'inin işlevselliğini `Wrapper` üzerinde kullanabiliriz.

Bu tekniği kullanmanın dezavantajı, `Wrapper`'ın yeni bir tür olması, dolayısıyla tuttuğu değerin metotlarına sahip olmamasıdır. `Wrapper`'ı tam olarak bir `Vec<T>` gibi ele almamıza olanak tanıyacak şekilde, `Vec<T>`'nin tüm metotlarını doğrudan `Wrapper` üzerinde uygulamamız gerekir; öyle ki bu metotlar `self.0`'a delege eder. Yeni türün içteki türün sahip olduğu her metoda sahip olmasını isteseydik, içteki türü döndürmek için `Wrapper` üzerinde `Deref` trait'ini uygulamak bir çözüm olurdu (Bölüm 15'teki [“Smart Pointer'ları Normal Reference'lar Gibi Ele Alma”][smart-pointer-deref]<!-- ignore --> bölümünde `Deref` trait'ini uygulamayı ele almıştık). `Wrapper` türünün içteki türün tüm metotlarına sahip olmasını istemeseydik—örneğin, `Wrapper` türünün davranışını kısıtlamak için—yalnızca istediğimiz metotları elle uygulamamız gerekirdi.

Bu newtype pattern, trait'ler söz konusu olmasa bile faydalıdır. Şimdi odağımızı değiştirip Rust'ın tür sistemini kullanmanın bazı ileri düzey yollarına bakalım.

[newtype]: ch20-02-advanced-traits.html#implementing-external-traits-with-the-newtype-pattern
[implementing-a-trait-on-a-type]: ch10-02-traits.html#implementing-a-trait-on-a-type
[traits]: ch10-02-traits.html
[smart-pointer-deref]: ch15-02-deref.html#treating-smart-pointers-like-regular-references
[tuple-structs]: ch05-01-defining-structs.html#creating-different-types-with-tuple-structs
