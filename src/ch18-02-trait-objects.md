<!-- Old headings. Do not remove or links may break. -->

<a id="using-trait-objects-that-allow-for-values-of-different-types"></a>

## Ortak Davranışı Soyutlamak için Trait Object'lerini Kullanma {#using-trait-objects-to-abstract-over-shared-behavior}

8. Bölüm'de, vector'lerin bir sınırlamasının yalnızca tek bir türden öğeler saklayabilmeleri olduğundan bahsetmiştik. Kod Listesi 8-9'da, integer, float ve metin değerlerini tutacak varyantlara sahip bir `SpreadsheetCell` enum'u tanımladığımız bir geçici çözüm oluşturmuştuk. Bu, birbiriyle değiştirilebilir öğelerimiz kodumuz derlendiğinde bildiğimiz sabit bir tür kümesi olduğunda tamamen iyi bir çözümdür.

Ancak bazen kütüphane kullanıcımızın belirli bir durumda geçerli olan tür kümesini genişletebilmesini isteriz. Bunu nasıl başarabileceğimizi göstermek için, bir öğe listesi üzerinde yineleyen ve her biri üzerinde onu ekrana çizmek için bir `draw` method'unu çağıran örnek bir grafik kullanıcı arayüzü (GUI) aracı oluşturacağız—GUI araçları için yaygın bir tekniktir. `gui` adlı, bir GUI kütüphanesinin yapısını içeren bir library crate oluşturacağız. Bu crate, insanların kullanması için `Button` veya `TextField` gibi bazı türler içerebilir. Ek olarak, `gui` kullanıcıları çizilebilen kendi türlerini oluşturmak isteyecektir: Örneğin, bir programcı bir `Image` ekleyebilir, bir başkası ise bir `SelectBox` ekleyebilir.

Kütüphaneyi yazarken, diğer programcıların oluşturmak isteyebileceği tüm türleri bilemeyiz ve tanımlayamayız. Ancak `gui`'in farklı türlerden birçok değeri takip etmesi gerektiğini ve bu farklı türdeki değerlerin her birinde bir `draw` method'unu çağırması gerektiğini biliyoruz. `draw` method'unu çağırdığımızda tam olarak ne olacağını bilmesi gerekmez; yalnızca değerin o method'u çağırmamız için kullanılabilir halde bulundurması gerekir.

Bunu kalıtımı olan bir dilde yapmak için, üzerinde `draw` adlı bir method'a sahip `Component` adlı bir class tanımlayabiliriz. `Button`, `Image` ve `SelectBox` gibi diğer class'lar `Component`'den kalıtım alır ve böylece `draw` method'unu da kalıtır. Her biri kendi özel davranışını tanımlamak için `draw` method'unu override edebilir, ancak framework tüm türleri `Component` instance'larıymış gibi ele alıp üzerlerinde `draw` method'unu çağırabilir. Ancak Rust'ta kalıtım olmadığı için, kullanıcıların kütüphaneyle uyumlu yeni türler oluşturmasına izin vermek üzere `gui` kütüphanesini yapılandırmanın başka bir yoluna ihtiyacımız var.

### Ortak Davranış için Bir Trait Tanımlamak {#defining-a-trait-for-common-behavior}

`gui`'in sahip olmasını istediğimiz davranışı uygulamak için, `draw` adında tek bir metodu olan `Draw` adlı bir trait tanımlayacağız. Ardından, bir trait object tutan bir vector tanımlayabiliriz. Bir _trait object_, belirttiğimiz trait'i uygulayan bir türün örneğine ve çalışma zamanında o tür üzerindeki trait metotlarını aramak için kullanılan bir tabloya işaret eder. Bir trait object'i, bir reference ya da `Box<T>` smart pointer gibi bir tür pointer belirterek, ardından `dyn` anahtar kelimesini ve sonra da ilgili trait'i belirterek oluştururuz. (Trait object'lerin neden bir pointer kullanması gerektiğini 20. Bölüm'deki [“Dinamik Olarak Boyutlandırılmış Türler ve `Sized` Trait”][dynamically-sized]<!-- ignore --> kısmında ele alacağız.) Trait object'leri generic ya da concrete bir türün yerine kullanabiliriz. Bir trait object kullandığımız her yerde Rust'ın tür sistemi, o bağlamda kullanılan herhangi bir değerin trait object'in trait'ini uygulayacağını derleme zamanında garanti eder. Sonuç olarak, derleme zamanında tüm olası türleri bilmemize gerek yoktur.

Rust'ta struct ve enum'lara, diğer dillerdeki nesnelerden ayırt etmek için “nesne” demekten kaçındığımızı belirtmiştik. Bir struct veya enum'da, struct alanlarındaki veri ile `impl` bloklarındaki davranış birbirinden ayrıdır; oysa diğer dillerde tek bir kavram altında birleştirilen veri ve davranış çoğunlukla bir nesne olarak adlandırılır. Trait object'ler diğer dillerdeki nesnelerden, bir trait object'e veri ekleyemememiz bakımından ayrılır. Trait object'ler diğer dillerdeki nesneler kadar genel amaçlı kullanışlı değildir: Özel amaçları, ortak davranışlar arasında soyutlama yapmaya izin vermektir.

Listing 18-3, `draw` adında tek bir metoda sahip `Draw` adlı bir trait'in nasıl tanımlanacağını gösterir.

<Listing number="18-3" file-name="src/lib.rs" caption="`Draw` trait'inin tanımı">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-03/src/lib.rs}}
```

</Listing>

Bu sözdizimi, 10. Bölüm'de trait'lerin nasıl tanımlanacağına dair tartışmalarımızdan tanıdık gelmelidir. Ardından yeni bir sözdizimi geliyor: Listing 18-4, `components` adlı bir vector tutan `Screen` adında bir struct tanımlar. Bu vector, `Box<dyn Draw>` türündedir; bu bir trait object'tir; `Box` içinde `Draw` trait'ini uygulayan herhangi bir türün yerine geçer.

<Listing number="18-4" file-name="src/lib.rs" caption="`components` alanı `Draw` trait'ini uygulayan trait object'lerden oluşan bir vector tutan `Screen` struct'ının tanımı">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-04/src/lib.rs:here}}
```

</Listing>

`Screen` struct'ı üzerinde, Listing 18-5'te gösterildiği gibi, `components` öğelerinin her birinde `draw` metodunu çağıracak `run` adlı bir metot tanımlayacağız.

<Listing number="18-5" file-name="src/lib.rs" caption="Her bileşende `draw` metodunu çağıran `Screen` üzerindeki bir `run` metodu">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-05/src/lib.rs:here}}
```

</Listing>

Bu, trait bound'lu generic bir tür parametresi kullanan bir struct tanımlamaktan farklı çalışır. Bir generic tür parametresi aynı anda yalnızca tek bir concrete tür ile değiştirilebilir; oysa trait object'ler çalışma zamanında trait object'in yerine birden fazla concrete türün geçmesine izin verir. Örneğin, Listing 18-6'da olduğu gibi `Screen` struct'ını generic bir tür ve bir trait bound kullanarak tanımlayabilirdik.

<Listing number="18-6" file-name="src/lib.rs" caption="Generics ve trait bound'lar kullanılarak `Screen` struct'ının ve `run` metodunun alternatif bir uygulaması">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-06/src/lib.rs:here}}
```

</Listing>

Bu bizi, bileşenlerinin tümü `Button` türünde ya da tümü `TextField` türünde olan bir `Screen` örneğiyle sınırlar. Eğer her zaman yalnızca homojen koleksiyonlara sahip olacaksanız, tanımlar derleme zamanında concrete türleri kullanacak şekilde monomorphize edileceğinden generics ve trait bound kullanmak tercih edilir.

Öte yandan, trait object kullanan metotla, tek bir `Screen` örneği, bir `Box<Button>` ve ayrıca bir `Box<TextField>` içeren bir `Vec<T>` tutabilir. Bunun nasıl çalıştığına bakalım; ardından çalışma zamanı performansı üzerindeki etkilerinden söz edeceğiz.

### Trait'i Uygulamak {#implementing-the-trait}

Şimdi `Draw` trait'ini uygulayan bazı türler ekleyeceğiz. `Button` türünü sağlayacağız. Yine de, gerçek anlamda bir GUI kütüphanesi uygulamak bu kitabın kapsamı dışındadır, dolayısıyla `draw` metodunun gövdesinde işe yarar bir uygulama olmayacaktır. Uygulamanın nasıl görünebileceğini hayal etmek için `Button` struct'ının `width`, `height` ve `label` için alanlar içerebileceğini düşünebilirsiniz; Listing 18-7'de gösterildiği gibi.

<Listing number="18-7" file-name="src/lib.rs" caption="`Draw` trait'ini uygulayan bir `Button` struct'ı">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-07/src/lib.rs:here}}
```

</Listing>

`Button` üzerindeki `width`, `height` ve `label` alanları diğer bileşenlerdeki alanlardan farklı olacaktır; örneğin bir `TextField` türü bu aynı alanlara ek olarak bir `placeholder` alanına sahip olabilir. Ekranda çizmek istediğimiz türlerin her biri `Draw` trait'ini uygulayacak, ancak o belirli türün nasıl çizileceğini tanımlamak için `draw` metodunda farklı kod kullanacaktır; tıpkı `Button` türünün burada yaptığı gibi (belirtildiği üzere gerçek GUI kodu olmadan). Örneğin `Button` türü, kullanıcı düğmeye tıkladığında ne olduğuyla ilgili metotları içeren ek bir `impl` bloğuna sahip olabilir. Bu tür metotlar `TextField` gibi türler için geçerli olmayacaktır.

Kütüphanemizi kullanan biri `width`, `height` ve `options` alanlarına sahip bir `SelectBox` struct'ı uygulamaya karar verirse, Listing 18-8'de gösterildiği gibi `SelectBox` türü üzerinde `Draw` trait'ini de uygulayacaktır.

<Listing number="18-8" file-name="src/main.rs" caption="`gui` kullanan ve bir `SelectBox` struct'ı üzerinde `Draw` trait'ini uygulayan başka bir crate">

```rust,ignore
{{#rustdoc_include ../listings/ch18-oop/listing-18-08/src/main.rs:here}}
```

</Listing>

Kütüphanemizin kullanıcısı artık bir `Screen` örneği oluşturmak için kendi `main` fonksiyonunu yazabilir. `Screen` örneğine, her birini bir `Box<T>` içine koyarak trait object haline gelecek şekilde bir `SelectBox` ve bir `Button` ekleyebilir. Ardından `Screen` örneği üzerinde `run` metodunu çağırabilir; bu da her bir bileşen üzerinde `draw` metodunu çağıracaktır. Listing 18-9 bu uygulamayı gösterir.

<Listing number="18-9" file-name="src/main.rs" caption="Aynı trait'i uygulayan farklı türlerin değerlerini saklamak için trait object'lerin kullanılması">

```rust,ignore
{{#rustdoc_include ../listings/ch18-oop/listing-18-09/src/main.rs:here}}
```

</Listing>

Kütüphaneyi yazdığımızda birinin `SelectBox` türünü ekleyebileceğini bilmiyorduk, ancak `Screen` uygulamamız yeni tür üzerinde çalışabildi ve onu çizebildi; çünkü `SelectBox`, `Draw` trait'ini uygular, bu da `draw` metodunu uyguladığı anlamına gelir.

Bir değerin somut türünden ziyade yalnızca yanıt verdiği mesajlarla ilgilenme kavramı, dinamik olarak tiplenmiş dillerdeki _duck typing_ kavramına benzer: Bir şey ördek gibi yürüyor ve ördek gibi ötüyorsa, o zaman bir ördek olmalıdır! Listing 18-5'te `Screen` üzerinde `run` uygulamasında, `run` her bir bileşenin somut türünün ne olduğunu bilmek zorunda değildir. Bir bileşenin `Button` veya `SelectBox` örneği olup olmadığını denetlemez; yalnızca bileşen üzerinde `draw` metodunu çağırır. `components` vektöründeki değerlerin türü olarak `Box<dyn Draw>` belirterek, `Screen`'yi `draw` metodunu çağırabildiğimiz değerlere ihtiyaç duyacak şekilde tanımlamış olduk.

Duck typing kullanan koda benzer kod yazmak için trait object'leri ve Rust'ın tür sistemini kullanmanın avantajı, bir değerin belirli bir metodu çalışma zamanında uygulayıp uygulamadığını denetlemek zorunda kalmamamız veya bir değer bir metodu uygulamıyorsa ama biz yine de onu çağırırsak hata almaktan endişelenmememizdir. Değerler, trait object'lerin ihtiyaç duyduğu trait'leri uygulamıyorsa Rust kodumuzu derlemez.

Örneğin Listing 18-10, bir bileşen olarak `String` kullanarak bir `Screen` oluşturmaya çalışırsak neler olduğunu gösterir.

<Listing number="18-10" file-name="src/main.rs" caption="Trait object'in trait'ini uygulamayan bir türü kullanmaya çalışma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch18-oop/listing-18-10/src/main.rs}}
```

</Listing>

`String`, `Draw` trait'ini uygulamadığı için bu hatayı alacağız:

```console
{{#include ../listings/ch18-oop/listing-18-10/output.txt}}
```

Bu hata bize ya `Screen`'e geçirmeyi amaçlamadığımız bir şeyi geçirdiğimizi ve dolayısıyla farklı bir tür geçirmemiz gerektiğini ya da `String` üzerinde `Draw` trait'ini uygulamamız gerektiğini, böylece `Screen`'ün onun üzerinde `draw` metodunu çağırabileceğini bildirir.

<!-- Old headings. Do not remove or links may break. -->

<a id="trait-objects-perform-dynamic-dispatch"></a>

### Dinamik Dispatch Gerçekleştirme {#performing-dynamic-dispatch}

10. Bölüm'deki [“Generics Kullanan Kodun Performansı”][performance-of-code-using-generics]<!-- ignore --> başlığı altında, derleyicinin generics üzerinde gerçekleştirdiği monomorfizasyon sürecine ilişkin tartışmamızı hatırlayın: Derleyici, generic bir tür parametresinin yerine kullandığımız her somut tür için fonksiyonların ve metotların generic olmayan implementasyonlarını üretir. Monomorfizasyondan ortaya çıkan kod _statik dispatch_ yapar; yani derleyici, hangi metodu çağırdığınızı derleme zamanında bilir. Bu, derleyicinin derleme zamanında hangi metodu çağırdığınızı söyleyemediği _dinamik dispatch_ ile çelişir. Dinamik dispatch durumlarında derleyici, çalışma zamanında hangi metodu çağıracağını bilecek kod üretir.

Trait object'leri kullandığımızda Rust dinamik dispatch kullanmak zorundadır. Derleyici, trait object'lerini kullanan kodla birlikte kullanılabilecek tüm türleri bilmez; dolayısıyla hangi tür üzerinde implement edilmiş hangi metodu çağıracağını da bilmez. Bunun yerine Rust, çalışma zamanında hangi metodu çağıracağını bilmek için trait object'in içindeki pointer'ları kullanır. Bu arama, statik dispatch'te ortaya çıkmayan bir çalışma zamanı maliyeti doğurur. Dinamik dispatch ayrıca derleyicinin bir metodun kodunu inline etmeyi seçmesini engeller; bu da bazı optimizasyonları engeller. Rust'ın, dinamik dispatch'i nerede kullanabileceğinize ve nerede kullanamayacağınıza dair _dyn uyumluluğu_ adı verilen bazı kuralları vardır. Bu kurallar bu tartışmanın kapsamı dışındadır, ancak onlar hakkında daha fazlasını [referansta][dyn-compatibility]<!-- ignore --> okuyabilirsiniz. Bununla birlikte, Listing 18-5'te yazdığımız kodda fazladan esneklik elde ettik ve Listing 18-9'da destekleyebildik; yani bu, göz önünde bulundurulması gereken bir ödünleşimdir.

[performance-of-code-using-generics]: ch10-01-syntax.html#performance-of-code-using-generics
[dynamically-sized]: ch20-03-advanced-types.html#dynamically-sized-types-and-the-sized-trait
[dyn-compatibility]: https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility
