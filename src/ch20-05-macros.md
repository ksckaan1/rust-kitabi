## Macro'lar {#macros}

Bu kitap boyunca `println!` gibi macro'lar kullandık, ancak bir macro'nun ne olduğunu ve nasıl çalıştığını henüz tam olarak incelemedik. _Macro_ terimi Rust'ta bir özellikler ailesine işaret eder—`macro_rules!` ile bildirimsel macro'lar ve üç tür procedural macro:

- Struct ve enum'lar üzerinde kullanılan `derive` attribute'u ile eklenen kodu belirten özel `#[derive]` macro'ları
- Herhangi bir öğe üzerinde kullanılabilen özel attribute'lar tanımlayan attribute benzeri macro'lar
- Fonksiyon çağrılarına benzeyen ancak argüman olarak belirtilen token'lar üzerinde çalışan function benzeri macro'lar

Bunların her birini sırayla ele alacağız, ancak önce zaten fonksiyonlarımız varken neden macro'lara ihtiyaç duyduğumuza bakalım.

### Macro'lar ile Fonksiyonlar Arasındaki Fark {#the-difference-between-macros-and-functions}

Temel olarak macro'lar, başka kodlar yazan kod yazmanın bir yoludur; buna _metaprogramming_ denir. Ek C'de, sizin için çeşitli trait implementasyonları oluşturan `derive` attribute'unu ele alıyoruz. Ayrıca kitap boyunca `println!` ve `vec!` macro'larını kullandık. Bu macro'ların tümü, elle yazdığınız koddan daha fazla kod üretmek üzere _genişler_.

Metaprogramming, yazmanız ve bakımını yapmanız gereken kod miktarını azaltmak için kullanışlıdır; bu aynı zamanda fonksiyonların rollerinden biridir. Ancak macro'ların fonksiyonlarda olmayan bazı ek güçleri vardır.

Bir fonksiyon imzası, fonksiyonun sahip olduğu parametrelerin sayısını ve türünü belirtmelidir. Macro'lar ise değişken sayıda parametre alabilir: `println!("hello")` ifadesini tek argümanla veya `println!("hello {}", name)` ifadesini iki argümanla çağırabiliriz. Ayrıca macro'lar, derleyici kodun anlamını yorumlamadan önce genişletilir; dolayısıyla bir macro, örneğin belirli bir tür üzerinde bir trait implement edebilir. Bir fonksiyon bunu yapamaz, çünkü çalışma zamanında çağrılır ve bir trait'in derleme zamanında implement edilmesi gerekir.

Bir fonksiyon yerine macro tanımlamanın dezavantajı, macro tanımlarının fonksiyon tanımlarından daha karmaşık olmasıdır; çünkü Rust kodu yazan Rust kodu yazıyorsunuz. Bu dolaylılık nedeniyle macro tanımları genellikle fonksiyon tanımlarından okunması, anlaşılması ve bakımı daha zor olur.

Macro'lar ile fonksiyonlar arasındaki bir diğer önemli fark, bir dosyada çağırmadan _önce_ macro'ları tanımlamanız veya kapsama almanız gerekmesidir; fonksiyonları ise herhangi bir yerde tanımlayıp herhangi bir yerde çağırabilirsiniz.

<!-- Old headings. Do not remove or links may break. -->

<a id="declarative-macros-with-macro_rules-for-general-metaprogramming"></a>

### Genel Metaprogramlama için Bildirimsel Macro'lar {#declarative-macros-for-general-metaprogramming}

Rust'ta en yaygın kullanılan macro biçimi _bildirimsel macro_'dur. Bunlara bazen “örneğe dayalı macro'lar,” “`macro_rules!` macro'ları” ya da kısaca “macro'lar” da denir. Temelde bildirimsel macro'lar, bir Rust `match` ifadesine benzer bir şey yazmanıza olanak tanır. Bölüm 6'da ele alındığı gibi, `match` ifadeleri bir ifade alan, ifadenin sonuç değerini desenlerle karşılaştıran ve ardından eşleşen desenle ilişkili kodu çalıştıran kontrol yapılarıdır. Macro'lar da bir değeri belirli kodlarla ilişkili desenlerle karşılaştırır: Bu durumda değer, macro'ya geçirilen birebir Rust kaynak kodudur; desenler bu kaynak kodun yapısıyla karşılaştırılır ve her desenle ilişkili kod, eşleştiğinde macro'ya geçirilen kodun yerini alır. Tüm bunlar derleme sırasında gerçekleşir.

Bir macro tanımlamak için `macro_rules!` yapısını kullanırsınız. Gelin `vec!` macro'sunun nasıl tanımlandığına bakarak `macro_rules!` kullanımını inceleyelim. Bölüm 8, belirli değerlerle yeni bir vector oluşturmak için `vec!` macro'sunu nasıl kullanabileceğimizi ele almıştı. Örneğin, aşağıdaki macro üç tamsayı içeren yeni bir vector oluşturur:

```rust
let v: Vec<u32> = vec![1, 2, 3];
```

`vec!` macro'sunu iki tamsayıdan oluşan bir vector ya da beş string slice'tan oluşan bir vector yapmak için de kullanabilirdik. Aynı şeyi bir fonksiyonla yapamazdık çünkü değerlerin sayısını veya türünü baştan bilemezdik.

Liste 20-35, `vec!` macro'sunun biraz basitleştirilmiş bir tanımını gösterir.

<Listing number="20-35" file-name="src/lib.rs" caption="`vec!` macro tanımının basitleştirilmiş bir sürümü">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-35/src/lib.rs}}
```

</Listing>

> Not: Standart kütüphanedeki `vec!` macro'sunun gerçek tanımı, doğru miktarda belleği önceden ayırmak için kod içerir. Bu kod, örneği daha basit hale getirmek için burada dahil etmediğimiz bir optimizasyondur.

`#[macro_export]` annotation'ı, bu macro'nun tanımlandığı crate kapsama getirildiğinde kullanılabilir hale getirilmesi gerektiğini belirtir. Bu annotation olmadan macro kapsama getirilemez.

Ardından macro tanımına `macro_rules!` ve tanımladığımız macro'nun _ünlem işareti olmadan_ adıyla başlarız. Bu durumda `vec` olan adın ardından, macro tanımının gövdesini belirten süslü parantezler gelir.

`vec!` gövdesindeki yapı, bir `match` ifadesinin yapısına benzer. Burada `( $( $x:expr ),* )` desenine sahip tek bir kolumuz vardır; bunu `=>` ve bu desenle ilişkili kod bloğu izler. Desen eşleşirse ilişkili kod bloğu üretilir. Bu macro'daki tek desen bu olduğundan, eşleşmenin yalnızca bir geçerli yolu vardır; başka herhangi bir desen bir hatayla sonuçlanır. Daha karmaşık macro'lar birden fazla kola sahip olacaktır.

Macro tanımlarındaki geçerli desen sözdizimi, Bölüm 19'da ele alınan desen sözdiziminden farklıdır; çünkü macro desenleri değerlerle değil, Rust kod yapısıyla karşılaştırılır. Gelin Liste 20-29'daki desen parçalarının ne anlama geldiğini adım adım inceleyelim; macro desen sözdiziminin tamamı için [Rust Reference][ref] kaynağına bakın.

İlk olarak, tüm deseni kapsamak için bir çift parantez kullanırız. Macro sisteminde desenle eşleşen Rust kodunu içerecek bir değişken bildirmek için bir dolar işareti (`$`) kullanırız. Dolar işareti, bunun sıradan bir Rust değişkeni değil, bir macro değişkeni olduğunu açıkça gösterir. Ardından, değiştirme kodunda kullanılmak üzere parantezler içindeki desenle eşleşen değerleri yakalayan bir çift parantez gelir. `$()` içinde, herhangi bir Rust ifadesiyle eşleşen ve bu ifadeye `$x` adını veren `$x:expr` bulunur.

`$()` ifadesini izleyen virgül, `$()` içindeki kodla eşleşen kodun her bir örneği arasında birebir virgül ayırıcı karakterinin bulunması gerektiğini belirtir. `*`, desenin `*` işaretinden önce gelen şeyin sıfır veya daha fazla örneğiyle eşleştiğini belirtir.

Bu macro'yu `vec![1, 2, 3];` ile çağırdığımızda, `$x` deseni `1`, `2` ve `3` olmak üzere üç ifadeyle üç kez eşleşir.

Şimdi bu kolla ilişkili kodun gövdesindeki desene bakalım: `$()*` içindeki `temp_vec.push()`, desendeki `$()` ile eşleşen her parça için, desenin eşleştiği sayıya bağlı olarak sıfır veya daha fazla kez üretilir. `$x`, eşleşen her ifadeyle değiştirilir. Bu macro'yu `vec![1, 2, 3];` ile çağırdığımızda, bu macro çağrısının yerine üretilen kod aşağıdaki gibi olur:

```rust,ignore
{
    let mut temp_vec = Vec::new();
    temp_vec.push(1);
    temp_vec.push(2);
    temp_vec.push(3);
    temp_vec
}
```

Herhangi bir türden herhangi bir sayıda argüman alabilen ve belirtilen öğeleri içeren bir vector oluşturmak için kod üretebilen bir macro tanımladık.

Macro yazma hakkında daha fazla bilgi edinmek için çevrimiçi belgelere ya da Daniel Keep tarafından başlatılan ve Lukas Wirth tarafından sürdürülen [“The Little Book of Rust Macros”][tlborm] gibi diğer kaynaklara başvurun.

### Özniteliklerden Kod Üretmek için Prosedürel Macrolar {#procedural-macros-for-generating-code-from-attributes}

Macroların ikinci biçimi, daha çok bir fonksiyon gibi davranan (ve bir tür prosedür olan) prosedürel macrodur. _Prosedürel macrolar_ girdi olarak bir miktar kod alır, bu kod üzerinde işlem yapar ve çıktı olarak bir miktar kod üretir; bildirimsel macroların yaptığı gibi desenlerle eşleştirip kodu başka kodlarla değiştirmez. Üç tür prosedürel macro vardır: özel `derive`, attribute benzeri ve fonksiyon benzeri; hepsi de benzer biçimde çalışır.

Prosedürel macro oluştururken tanımların, özel bir crate türüne sahip kendi crate'lerinde bulunması gerekir. Bu, gelecekte ortadan kaldırmayı umduğumuz karmaşık teknik nedenlerden kaynaklanır. Listing 20-36'da, `some_attribute` değerinin belirli bir macro türünü kullanmak için bir yer tutucu olduğu bir prosedürel macro tanımlamayı gösteriyoruz.

<Listing number="20-36" file-name="src/lib.rs" caption="Bir prosedürel macro tanımlama örneği">

```rust,ignore
use proc_macro::TokenStream;

#[some_attribute]
pub fn some_name(input: TokenStream) -> TokenStream {
}
```

</Listing>

Bir prosedürel macroyu tanımlayan fonksiyon, girdi olarak bir `TokenStream` alır ve çıktı olarak bir `TokenStream` üretir. `TokenStream` türü, Rust ile birlikte gelen `proc_macro` crate'i tarafından tanımlanır ve bir token dizisini temsil eder. Bu, macronun özüdür: Macronun üzerinde işlem yaptığı kaynak kod girdi `TokenStream`'ini oluşturur, macronun ürettiği kod ise çıktı `TokenStream`'idir. Fonksiyona ayrıca, oluşturduğumuz prosedürel macro türünü belirten bir attribute eklenmiştir. Aynı crate içinde birden çok türde prosedürel macro bulundurabiliriz.

Şimdi farklı prosedürel macro türlerine bakalım. Özel bir `derive` macro ile başlayıp, diğer biçimleri farklı kılan küçük farklılıkları açıklayacağız.

<!-- Old headings. Do not remove or links may break. -->

<a id="how-to-write-a-custom-derive-macro"></a>

### Özel `derive` Macro'ları {#custom-derive-macros}

`hello_macro` adında bir crate oluşturalım; bu crate, `hello_macro` adında tek bir ilişkili fonksiyona sahip `HelloMacro` adlı bir trait tanımlasın. Kullanıcılarımızın her türü için `HelloMacro` trait'ini implement etmesini sağlamak yerine, bir procedural macro sunacağız; böylece kullanıcılar türlerini `#[derive(HelloMacro)]` ile işaretleyerek `hello_macro` fonksiyonunun varsayılan bir implementasyonunu elde edebilecekler. Varsayılan implementasyon `Hello, Macro! My name is TypeName!` yazdıracak; burada `TypeName`, bu trait'in tanımlandığı türün adıdır. Bir başka deyişle, başka bir programcının bizim crate'imizi kullanarak Listing 20-37'deki gibi kod yazmasını mümkün kılan bir crate yazacağız.

<Listing number="20-37" file-name="src/main.rs" caption="Crate'imizin bir kullanıcısının procedural macro'muzu kullanırken yazabileceği kod">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-37/src/main.rs}}
```

</Listing>

İşi bitirdiğimizde bu kod `Hello, Macro! My name is Pancakes!` yazdıracak. İlk adım, aşağıdaki gibi yeni bir library crate oluşturmaktır:

```console
$ cargo new hello_macro --lib
```

Sonra, Listing 20-38'de `HelloMacro` trait'ini ve ilişkili fonksiyonunu tanımlayacağız.

<Listing file-name="src/lib.rs" number="20-38" caption="`derive` macro'suyla kullanacağımız basit bir trait">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-38/hello_macro/src/lib.rs}}
```

</Listing>

Bir trait'imiz ve fonksiyonu var. Bu noktada crate kullanıcımız, Listing 20-39'da olduğu gibi trait'i implement ederek istediği işlevselliğe ulaşabilirdi.

<Listing number="20-39" file-name="src/main.rs" caption="Kullanıcılar `HelloMacro` trait'ini elle implement etseydi nasıl görünürdü">

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-39/pancakes/src/main.rs}}
```

</Listing>

Ancak `hello_macro` ile kullanmak istedikleri her tür için implementation bloğunu yazmaları gerekirdi; biz onları bu işi yapmaktan kurtarmak istiyoruz.

Ek olarak, `hello_macro` fonksiyonuna trait'in implement edildiği türün adını yazdıracak varsayılan bir implementasyon henüz veremeyiz: Rust'ın reflection yetenekleri yoktur, dolayısıyla türün adını çalışma zamanında bulamaz. Derleme zamanında kod üretmek için bir macro'ya ihtiyacımız var.

Sonraki adım procedural macro'yu tanımlamaktır. Bu metnin yazıldığı sırada procedural macro'ların kendi crate'lerinde bulunması gerekir. Zamanla bu kısıtlama kaldırılabilir. Crate'leri ve macro crate'lerini yapılandırma geleneği şöyledir: `foo` adlı bir crate için özel bir `derive` procedural macro crate'i `foo_derive` olarak adlandırılır. Şimdi `hello_macro` projemizin içinde `hello_macro_derive` adlı yeni bir crate başlatalım:

```console
$ cargo new hello_macro_derive --lib
```

İki crate'imiz sıkı biçimde ilişkilidir, bu yüzden procedural macro crate'ini `hello_macro` crate'imizin dizini içinde oluşturuyoruz. `hello_macro` içindeki trait tanımını değiştirirsek, `hello_macro_derive` içindeki procedural macro implementasyonunu da değiştirmemiz gerekecek. İki crate'in ayrı ayrı yayımlanması gerekecek ve bu crate'leri kullanan programcıların ikisini de bağımlılık olarak ekleyip ikisini de kapsama getirmesi gerekecek. Bunun yerine `hello_macro` crate'inin `hello_macro_derive`'ı bağımlılık olarak kullanmasını ve procedural macro kodunu yeniden ihraç etmesini sağlayabilirdik. Ancak projeyi yapılandırma biçimimiz, programcıların `derive` işlevselliğini istemeseler bile `hello_macro`'yu kullanabilmesini mümkün kılar.

`hello_macro_derive` crate'ini procedural macro crate'i olarak bildirmemiz gerekiyor. Birazdan göreceğiniz gibi `syn` ve `quote` crate'lerinin işlevselliğine de ihtiyacımız olacak, bu yüzden bunları bağımlılık olarak eklememiz gerekiyor. `hello_macro_derive` için _Cargo.toml_ dosyasına aşağıdakileri ekleyin:

<Listing file-name="hello_macro_derive/Cargo.toml">

```toml
{{#include ../listings/ch20-advanced-features/listing-20-40/hello_macro/hello_macro_derive/Cargo.toml:6:12}}
```

</Listing>

Procedural macro'yu tanımlamaya başlamak için Listing 20-40'taki kodu `hello_macro_derive` crate'inizin _src/lib.rs_ dosyasına yerleştirin. Bu kodun, `impl_hello_macro` fonksiyonu için bir tanım ekleyene kadar derlenmeyeceğini unutmayın.

<Listing number="20-40" file-name="hello_macro_derive/src/lib.rs" caption="Çoğu procedural macro crate'inin Rust kodunu işlemek için gereksinim duyacağı kod">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-40/hello_macro/hello_macro_derive/src/lib.rs}}
```

</Listing>

Kodu, `TokenStream`'i ayrıştırmaktan sorumlu `hello_macro_derive` fonksiyonu ile sözdizimi ağacını dönüştürmekten sorumlu `impl_hello_macro` fonksiyonuna böldüğümüze dikkat edin: Bu, procedural macro yazmayı daha kolay hale getirir. Dış fonksiyondaki kod (bu durumda `hello_macro_derive`) gördüğünüz ya da oluşturduğunuz neredeyse her procedural macro crate'inde aynı olacaktır. İç fonksiyonun gövdesinde belirttiğiniz kod (bu durumda `impl_hello_macro`) ise procedural macro'nuzun amacına göre farklılık gösterecektir.

Üç yeni crate tanıttık: `proc_macro`, [`syn`][syn]<!-- ignore --> ve [`quote`][quote]<!-- ignore -->. `proc_macro` crate'i Rust ile birlikte gelir, bu yüzden onu _Cargo.toml_ içindeki bağımlılıklara eklememiz gerekmedi. `proc_macro` crate'i, kendi kodumuzdan Rust kodunu okumamıza ve değiştirmemize olanak tanıyan derleyici API'sidir.

`syn` crate'i, Rust kodunu bir string'den alıp üzerinde işlem yapabileceğimiz bir veri yapısına ayrıştırır. `quote` crate'i ise `syn` veri yapılarını tekrar Rust koduna çevirir. Bu crate'ler, işlemek isteyebileceğimiz her tür Rust kodunu ayrıştırmayı çok daha basit hale getirir: Rust kodu için eksiksiz bir ayrıştırıcı yazmak kolay bir iş değildir.

`hello_macro_derive` fonksiyonu, kütüphanemizin bir kullanıcısı bir tür üzerinde `#[derive(HelloMacro)]` belirttiğinde çağrılacaktır. Bu mümkündür çünkü burada `hello_macro_derive` fonksiyonunu `proc_macro_derive` ile işaretledik ve trait adımızla eşleşen `HelloMacro` adını belirttik; bu, çoğu procedural macro'nun izlediği gelenektir.

`hello_macro_derive` fonksiyonu ilk olarak `input`'u bir `TokenStream`'den, yorumlayıp üzerinde işlem yapabileceğimiz bir veri yapısına dönüştürür. İşte burada `syn` devreye girer. `syn` içindeki `parse` fonksiyonu bir `TokenStream` alır ve ayrıştırılmış Rust kodunu temsil eden bir `DeriveInput` struct'ı döndürür. Listing 20-41, `struct Pancakes;` string'ini ayrıştırdığımızda elde ettiğimiz `DeriveInput` struct'ının ilgili kısımlarını gösterir.

<Listing number="20-41" caption="Listing 20-37'de macro'nun attribute'una sahip kodu ayrıştırdığımızda elde ettiğimiz `DeriveInput` örneği">

```rust,ignore
DeriveInput {
    // --kısaltıldı--

    ident: Ident {
        ident: "Pancakes",
        span: #0 bytes(95..103)
    },
    data: Struct(
        DataStruct {
            struct_token: Struct,
            fields: Unit,
            semi_token: Some(
                Semi
            )
        }
    )
}
```

</Listing>

Bu struct'ın alanları, ayrıştırdığımız Rust kodunun, `ident` değeri (_identifier_, yani ad) `Pancakes` olan bir unit struct olduğunu gösterir. Bu struct'ta her türlü Rust kodunu tanımlamak için daha fazla alan vardır; daha fazla bilgi için [`syn` belgelerindeki `DeriveInput`][syn-docs] bölümüne bakın.

Yakında, eklemek istediğimiz yeni Rust kodunu oluşturacağımız `impl_hello_macro` fonksiyonunu tanımlayacağız. Ancak bunu yapmadan önce, `derive` macro'muzun çıktısının da bir `TokenStream` olduğunu unutmayın. Döndürülen `TokenStream`, crate kullanıcılarımızın yazdığı koda eklenir; böylece kendi crate'lerini derlediklerinde, değiştirilmiş `TokenStream` içinde sağladığımız ek işlevselliği elde ederler.

Burada `syn::parse` fonksiyonuna yapılan çağrı başarısız olursa `hello_macro_derive` fonksiyonunun panic oluşturması için `unwrap` çağırdığımızı fark etmiş olabilirsiniz. Procedural macro'muzun hatalarda panic oluşturması gereklidir, çünkü `proc_macro_derive` fonksiyonları procedural macro API'sine uymak için `Result` yerine `TokenStream` döndürmelidir. Bu örneği `unwrap` kullanarak basitleştirdik; üretim kodunda nelerin yanlış gittiğine dair daha spesifik hata mesajları sağlamak için `panic!` veya `expect` kullanmalısınız.

Artık açıklama eklenmiş Rust kodunu bir `TokenStream`'den `DeriveInput` örneğine dönüştüren koda sahip olduğumuza göre, Listing 20-42'de gösterildiği gibi açıklama eklenmiş tür üzerinde `HelloMacro` trait'ini uygulayan kodu oluşturalım.

<Listing number="20-42" file-name="hello_macro_derive/src/lib.rs" caption="Ayrıştırılmış Rust kodunu kullanarak `HelloMacro` trait'ini uygulama">

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-42/hello_macro/hello_macro_derive/src/lib.rs:here}}
```

</Listing>

`ast.ident` kullanarak açıklama eklenmiş türün adını (identifier) içeren bir `Ident` struct örneği elde ederiz. Listing 20-41'deki struct, Listing 20-37'deki kod üzerinde `impl_hello_macro` fonksiyonunu çalıştırdığımızda elde ettiğimiz `ident` değerinin, `ident` alanı `"Pancakes"` değerine sahip olacağını gösterir. Dolayısıyla Listing 20-42'deki `name` değişkeni, yazdırıldığında Listing 20-37'deki struct'ın adı olan `"Pancakes"` string'ini verecek bir `Ident` struct örneği içerecektir.

`quote!` macro'su, döndürmek istediğimiz Rust kodunu tanımlamamıza olanak tanır. Derleyici, `quote!` macro'sunun yürütülmesinin doğrudan sonucundan farklı bir şey bekler; bu nedenle onu bir `TokenStream`'e dönüştürmemiz gerekir. Bunu, bu ara gösterimi tüketen ve gereken `TokenStream` türünde bir değer döndüren `into` yöntemini çağırarak yaparız.

`quote!` macro'su ayrıca çok hoş şablonlama mekanizmaları sunar: `#name` yazabiliriz ve `quote!` bunu `name` değişkenindeki değerle değiştirir. Normal macroların çalışma biçimine benzer şekilde tekrarlama bile yapabilirsiniz. Ayrıntılı bir giriş için [`quote` crate'inin belgelerine][quote-docs] göz atın.

Procedural macro'muzun, kullanıcının açıklama eklediği tür için `HelloMacro` trait'imizin bir uygulamasını oluşturmasını istiyoruz; bunu `#name` kullanarak elde edebiliriz. Trait uygulamasında, gövdesi sağlamak istediğimiz işlevselliği içeren tek bir `hello_macro` fonksiyonu vardır: `Hello, Macro! My name is` yazdırmak ve ardından açıklama eklenmiş türün adını yazdırmak.

Burada kullanılan `stringify!` macro'su Rust'a yerleşiktir. `1 + 2` gibi bir Rust ifadesini alır ve derleme sırasında ifadeyi `"1 + 2"` gibi bir string literal'e dönüştürür. Bu, ifadeyi değerlendirip ardından sonucu bir `String`'e dönüştüren `format!` veya `println!` macrolarından farklıdır. `#name` girdisinin birebir yazdırılacak bir ifade olma olasılığı vardır, bu nedenle `stringify!` kullanırız. `stringify!` kullanmak ayrıca `#name` değerini derleme sırasında bir string literal'e dönüştürerek bir bellek tahsisinden tasarruf sağlar.

Bu noktada `cargo build`, hem `hello_macro` hem de `hello_macro_derive` için başarıyla tamamlanmalıdır. Procedural macro'yu iş başında görmek için bu crate'leri Listing 20-37'deki koda bağlayalım! `cargo new pancakes` kullanarak _projects_ dizininizde yeni bir binary proje oluşturun. `hello_macro` ve `hello_macro_derive` crate'lerini `pancakes` crate'inin _Cargo.toml_ dosyasına bağımlılık olarak eklememiz gerekir. `hello_macro` ve `hello_macro_derive` sürümlerinizi [crates.io](https://crates.io/)<!-- ignore --> üzerinde yayımlıyorsanız, bunlar normal bağımlılıklar olur; yayımlamıyorsanız, bunları aşağıdaki gibi `path` bağımlılıkları olarak belirtebilirsiniz:

```toml
{{#include ../listings/ch20-advanced-features/no-listing-21-pancakes/pancakes/Cargo.toml:6:8}}
```

Listing 20-37'deki kodu _src/main.rs_ dosyasına koyun ve `cargo run` çalıştırın: `Hello, Macro! My name is Pancakes!` yazdırmalıdır. Procedural macro'dan gelen `HelloMacro` trait uygulaması, `pancakes` crate'inin bunu uygulamasına gerek kalmadan dahil edildi; `#[derive(HelloMacro)]` trait uygulamasını ekledi.

Şimdi, diğer procedural macro türlerinin özel `derive` macrolarından nasıl farklı olduğunu inceleyelim.

### Attribute Benzeri Macro'lar {#attribute-like-macros}

Attribute benzeri macro'lar, özel `derive` macro'larına benzer; ancak `derive` attribute'u için kod üretmek yerine yeni attribute'lar oluşturmanıza olanak tanır. Ayrıca daha esnektirler: `derive` yalnızca struct ve enum'lar için çalışırken, attribute'lar fonksiyonlar gibi diğer öğelere de uygulanabilir. İşte attribute benzeri bir macro kullanımına bir örnek. Bir web uygulaması framework'ü kullanırken fonksiyonları işaretleyen `route` adında bir attribute'unuz olduğunu varsayalım:

```rust,ignore
#[route(GET, "/")]
fn index() {
```

Bu `#[route]` attribute'u framework tarafından bir procedural macro olarak tanımlanır. Macro tanım fonksiyonunun imzası şöyle görünür:

```rust,ignore
#[proc_macro_attribute]
pub fn route(attr: TokenStream, item: TokenStream) -> TokenStream {
```

Burada `TokenStream` türünde iki parametremiz var. Birincisi attribute'un içeriği için: `GET, "/"` kısmı. İkincisi ise attribute'un eklendiği öğenin gövdesi için: bu durumda `fn index() {}` ve fonksiyonun gövdesinin geri kalanı.

Bunun dışında attribute benzeri macro'lar, özel `derive` macro'larıyla aynı şekilde çalışır: `proc-macro` crate türüne sahip bir crate oluşturur ve istediğiniz kodu üreten bir fonksiyonu impl edersiniz!

### İşlev Benzeri Macro'lar {#function-like-macros}

İşlev benzeri macro'lar, işlev çağrılarına benzeyen macro'lar tanımlar. `macro_rules!` macro'larına benzer şekilde, işlevlerden daha esnektirler; örneğin bilinmeyen sayıda argüman alabilirler. Ancak `macro_rules!` macro'ları yalnızca daha önce [“Genel Metaprogramlama için Bildirimsel Macro'lar”][decl]<!-- ignore --> bölümünde ele aldığımız match benzeri sözdizimi kullanılarak tanımlanabilir. İşlev benzeri macro'lar bir `TokenStream` parametresi alır ve tanımları, diğer iki tür prosedürel macro'nun yaptığı gibi Rust kodu kullanarak bu `TokenStream`'i manipüle eder. İşlev benzeri bir macro'ya örnek olarak aşağıdaki gibi çağrılabilen bir `sql!` macro'su gösterilebilir:

```rust,ignore
let sql = sql!(SELECT * FROM posts WHERE id=1);
```

Bu macro, içindeki SQL ifadesini ayrıştırıp sözdizimsel olarak doğru olduğunu kontrol ederdi; bu, bir `macro_rules!` macro'sunun yapabileceğinden çok daha karmaşık bir işlemedir. `sql!` macro'su şu şekilde tanımlanırdı:

```rust,ignore
#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream {
```

Bu tanım, özel `derive` macro'sunun imzasına benzer: Parantezlerin içindeki token'ları alır ve üretmek istediğimiz kodu döndürürüz.

## Özet {#summary}

Vay be! Artık araç kutunuzda, büyük olasılıkla sık kullanmayacağınız ancak çok özel durumlarda kullanılabilir olduklarını bileceğiniz bazı Rust özellikleri var. Birkaç karmaşık konuyu ele aldık; böylece hata mesajı önerilerinde ya da başkalarının kodunda bunlarla karşılaştığınızda bu kavramları ve sözdizimini tanıyabileceksiniz. Bu bölümü, çözümlere ulaşmanızda size yol gösterecek bir başvuru kaynağı olarak kullanın.

Şimdi, kitap boyunca ele aldığımız her şeyi pratiğe dökecek ve bir proje daha yapacağız!

[ref]: ../reference/macros-by-example.html
[tlborm]: https://veykril.github.io/tlborm/
[syn]: https://crates.io/crates/syn
[quote]: https://crates.io/crates/quote
[syn-docs]: https://docs.rs/syn/2.0/syn/struct.DeriveInput.html
[quote-docs]: https://docs.rs/quote
[decl]: #declarative-macros-with-macro_rules-for-general-metaprogramming
