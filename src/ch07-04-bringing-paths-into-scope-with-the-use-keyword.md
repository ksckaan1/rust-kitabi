## `use` Anahtar Kelimesiyle Yolları Kapsama Dahil Etme {#bringing-paths-into-scope-with-the-use-keyword}

Fonksiyonları çağırmak için yolları yazmak zorunda kalmak zahmetli ve tekrar eden bir iş gibi gelebilir. Listing 7-7'de, `add_to_waitlist` fonksiyonuna mutlak ya da göreli yolu seçmiş olalım, `add_to_waitlist` fonksiyonunu her çağırmak istediğimizde `front_of_house` ve `hosting`'i de belirtmek zorundaydık. Neyse ki bu süreci basitleştirmenin bir yolu var: Bir kapsamda bir yola `use` anahtar kelimesiyle bir kez kısayol oluşturabilir, ardından kapsamdaki diğer her yerde daha kısa adı kullanabiliriz.

Listing 7-11'de, `crate::front_of_house::hosting` modülünü `eat_at_restaurant` fonksiyonunun kapsamına getiriyoruz; böylece `eat_at_restaurant` içinde `add_to_waitlist` fonksiyonunu çağırmak için yalnızca `hosting::add_to_waitlist` belirtmemiz yeterli oluyor.

<Listing number="7-11" file-name="src/lib.rs" caption="`use` ile bir modülü kapsama dahil etme">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-11/src/lib.rs}}
```

</Listing>

Bir kapsama `use` ve bir yol eklemek, dosya sisteminde sembolik bağlantı oluşturmaya benzer. Crate köküne `use crate::front_of_house::hosting` ekleyerek `hosting`, tıpkı `hosting` modülü crate kökünde tanımlanmış gibi, artık o kapsamda geçerli bir ad olur. `use` ile kapsama getirilen yollar da diğer tüm yollar gibi gizliliği kontrol eder.

`use` yalnızca `use` ifadesinin ortaya çıktığı belirli kapsam için kısayol oluşturur. Listing 7-12, `eat_at_restaurant` fonksiyonunu `customer` adlı yeni bir alt modüle taşır; bu modül artık `use` ifadesinden farklı bir kapsamdır, bu nedenle fonksiyon gövdesi derlenmez.

<Listing number="7-12" file-name="src/lib.rs" caption="Bir `use` ifadesi yalnızca bulunduğu kapsamda geçerlidir.">

```rust,noplayground,test_harness,does_not_compile,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-12/src/lib.rs}}
```

</Listing>

Derleyici hatası, kısayolun artık `customer` modülü içinde geçerli olmadığını gösterir:

```console
{{#include ../listings/ch07-managing-growing-projects/listing-07-12/output.txt}}
```

Ayrıca `use` ifadesinin kendi kapsamında artık kullanılmadığına dair bir uyarı da olduğuna dikkat edin! Bu sorunu düzeltmek için `use` ifadesini `customer` modülü içine de taşıyın ya da alt `customer` modülü içinde `super::hosting` ile üst modüldeki kısayola başvurun.

### İdiomatik `use` Yolları Oluşturma {#creating-idiomatic-use-paths}

Listing 7-11'de, Listing 7-13'te olduğu gibi aynı sonucu elde etmek için `use` yolunu `add_to_waitlist` fonksiyonuna kadar belirtmek yerine neden `use crate::front_of_house::hosting` belirtip `eat_at_restaurant` içinde `hosting::add_to_waitlist` çağırdığımızı merak etmiş olabilirsiniz.

<Listing number="7-13" file-name="src/lib.rs" caption="`add_to_waitlist` fonksiyonunu `use` ile kapsama getirmek; bu kullanım idiomatik değildir">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-13/src/lib.rs}}
```

</Listing>

Listing 7-11 ve Listing 7-13 aynı görevi yerine getirse de, Listing 7-11 bir fonksiyonu `use` ile kapsama getirmenin idiomatik yoludur. Fonksiyonun üst modülünü `use` ile kapsama getirmek, fonksiyonu çağırırken üst modülü belirtmemiz gerektiği anlamına gelir. Fonksiyonu çağırırken üst modülü belirtmek, tam yolun tekrarını en aza indirirken fonksiyonun yerel olarak tanımlanmadığını netleştirir. Listing 7-13'teki kod, `add_to_waitlist` fonksiyonunun nerede tanımlandığı konusunda belirsizdir.

Öte yandan struct, enum ve diğer öğeleri `use` ile kapsama getirirken tam yolu belirtmek idiomatiktir. Listing 7-14, standart kütüphanenin `HashMap` struct'ını bir binary crate'in kapsamına getirmenin idiomatik yolunu gösterir.

<Listing number="7-14" file-name="src/main.rs" caption="`HashMap`’i kapsama idiomatik bir biçimde getirmek">

```rust
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-14/src/main.rs}}
```

</Listing>

Bu idiomun arkasında güçlü bir neden yoktur: Bu yalnızca zamanla ortaya çıkmış bir gelenektir ve insanlar Rust kodunu bu şekilde okumaya ve yazmaya alışmıştır.

Bu idiomun istisnası, `use` ifadeleriyle aynı ada sahip iki öğeyi kapsama getirmemiz durumudur; çünkü Rust buna izin vermez. Listing 7-15, aynı ada ancak farklı üst modüllere sahip iki `Result` türünü kapsama getirmeyi ve bunlara nasıl başvurulacağını gösterir.

<Listing number="7-15" file-name="src/lib.rs" caption="Aynı ada sahip iki türü aynı kapsama getirmek, üst modüllerini kullanmayı gerektirir.">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-15/src/lib.rs:here}}
```

</Listing>

Gördüğünüz gibi, üst modülleri kullanmak iki `Result` türünü birbirinden ayırır. Bunun yerine `use std::fmt::Result` ve `use std::io::Result` belirtseydik, aynı kapsamda iki `Result` türümüz olurdu ve Rust, `Result` kullandığımızda hangisini kastettiğimizi bilemezdi.

### `as` Anahtar Kelimesiyle Yeni Adlar Sağlamak {#providing-new-names-with-the-as-keyword}

Aynı ada sahip iki türü `use` ile aynı kapsama getirme sorununa bir başka çözüm daha vardır: Yolun ardından `as` ve tür için yeni bir yerel ad, ya da _takma ad_, belirtebiliriz. Listing 7-16, Listing 7-15'teki kodu iki `Result` türünden birini `as` kullanarak yeniden adlandırmanın başka bir yolunu gösterir.

<Listing number="7-16" file-name="src/lib.rs" caption="`as` anahtar kelimesiyle kapsama getirilen bir türü yeniden adlandırma">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-16/src/lib.rs:here}}
```

</Listing>

İkinci `use` ifadesinde `std::io::Result` türü için `IoResult` adını seçtik; bu, aynı zamanda kapsama getirdiğimiz `std::fmt` içindeki `Result` ile çakışmayacaktır. Listing 7-15 ve Listing 7-16 idiomatik kabul edilir, dolayısıyla seçim size kalmış!

### `pub use` ile Adları Yeniden Dışa Aktarma {#re-exporting-names-with-pub-use}

Bir adı `use` anahtar kelimesiyle kapsama getirdiğimizde, bu ad onu içe aktardığımız kapsama özeldir. Bu kapsamın dışındaki kodun, o addan sanki o kapsamda tanımlanmış gibi söz edebilmesini sağlamak için `pub` ve `use` ifadelerini birleştirebiliriz. Bu tekniğe _yeniden dışa aktarma_ denir; çünkü bir öğeyi kapsama getirirken aynı zamanda o öğeyi başkalarının da kendi kapsamlarına getirebilmesi için kullanılabilir hale getiririz.

Listing 7-17, Listing 7-11'deki kodu kök modüldeki `use` ifadesi `pub use` olarak değiştirilmiş haliyle gösterir.

<Listing number="7-17" file-name="src/lib.rs" caption="`pub use` ile bir adı herhangi bir kodun yeni bir kapsamdan kullanabilmesi için kullanılabilir hale getirme">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-17/src/lib.rs}}
```

</Listing>

Bu değişiklikten önce dış kod, `add_to_waitlist` fonksiyonunu `restaurant::front_of_house::hosting::add_to_waitlist()` yoluyla çağırmak zorundaydı; bu da `front_of_house` modülünün `pub` olarak işaretlenmesini gerektiriyordu. Artık bu `pub use`, `hosting` modülünü kök modülden yeniden dışa aktardığına göre dış kod bunun yerine `restaurant::hosting::add_to_waitlist()` yolunu kullanabilir.

Yeniden dışa aktarma, kodunuzun iç yapısı, kodunuzu çağıran programcıların alanı nasıl düşüneceğinden farklı olduğunda yararlıdır. Örneğin bu restoran mecazında restoranı işleten kişiler "ön taraf" ve "arka taraf" diye düşünür. Ancak bir restorana gelen müşteriler restoranın bölümlerini muhtemelen bu terimlerle düşünmeyecektir. `pub use` ile kodumuzu bir yapıyla yazabilir, ancak farklı bir yapıyı dışa aktarabiliriz. Bunu yapmak, kütüphanemizi hem kütüphane üzerinde çalışan programcılar hem de kütüphaneyi çağıran programcılar için iyi düzenlenmiş hale getirir. Bölüm 14'te [`pub use` konusunun ve crate'inizin belgelerini nasıl etkilediğinin][ch14-pub-use]<!-- ignore --> başka bir örneğine bakacağız.

### Harici Paketleri Kullanmak {#using-external-packages}

Bölüm 2'de, rastgele sayılar elde etmek için `rand` adlı harici bir paket kullanan bir tahmin oyunu projesi programlamıştık. Projemizde `rand` kullanmak için _Cargo.toml_ dosyasına şu satırı ekledik:

<!-- When updating the version of `rand` used, also update the version of
`rand` used in these files so they all match:

* ch01-01-installation.md
* ch02-00-guessing-game-tutorial.md
* ch14-03-cargo-workspaces.md
-->

<Listing file-name="Cargo.toml">

```toml
{{#include ../listings/ch02-guessing-game-tutorial/listing-02-02/Cargo.toml:9:}}
```

</Listing>

`rand`'i _Cargo.toml_ içinde bağımlılık olarak eklemek, Cargo'ya `rand` paketini ve tüm bağımlılıklarını [crates.io](https://crates.io/) adresinden indirmesini ve `rand`'i projemizde kullanılabilir hale getirmesini söyler.

Ardından, `rand` tanımlarını paketimizin kapsamına getirmek için crate'in adı olan `rand` ile başlayan bir `use` satırı ekledik ve kapsama getirmek istediğimiz öğeleri listeledik. Bölüm 2'deki [“Rastgele Bir Sayı Oluşturma”][rand]<!-- ignore --> bölümünde `rand::prelude` modülündeki öğeleri kapsama getirdiğimizi ve `rand::rng` fonksiyonunu çağırdığımızı hatırlayın:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-03/src/main.rs:ch07-04}}
```

Rust topluluğu üyeleri [crates.io](https://crates.io/) adresinde birçok paketi kullanıma sunmuştur ve bunlardan herhangi birini paketinize dahil etmek aynı adımları içerir: bunları paketinizin _Cargo.toml_ dosyasında listelemek ve crate'lerindeki öğeleri kapsama getirmek için `use` kullanmak.

Standart `std` kütüphanesinin de paketimize harici bir crate olduğunu unutmayın. Standart kütüphane Rust diliyle birlikte geldiği için `std`'yi dahil etmek üzere _Cargo.toml_ dosyasını değiştirmemize gerek yoktur. Ancak oradaki öğeleri paketimizin kapsamına getirmek için `use` ile ona başvurmamız gerekir. Örneğin, `HashMap` için şu satırı kullanırız:

```rust
use std::collections::HashMap;
```

Bu, standart kütüphane crate'inin adı olan `std` ile başlayan mutlak bir yoldur.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-nested-paths-to-clean-up-large-use-lists"></a>

### `use` Listelerini Temizlemek için İç İçe Yollar Kullanmak {#using-nested-paths-to-clean-up-use-lists}

Aynı crate veya aynı modülde tanımlanmış birden fazla öğeyi kullanıyorsak, her öğeyi kendi satırında listelemek dosyalarımızda çok fazla dikey alan kaplayabilir. Örneğin, Listing 2-4'teki tahmin oyununda bulunan şu iki `use` ifadesi `std` içinden öğeleri kapsama getirir:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/no-listing-01-use-std-unnested/src/main.rs:here}}
```

</Listing>

Bunun yerine, aynı öğeleri tek satırda kapsama getirmek için iç içe yollar kullanabiliriz. Bunu, yolun ortak kısmını belirtip ardından iki iki nokta üst üste ve farklılık gösteren yol parçalarının listesini süslü parantezler içine alarak yaparız; Listing 7-18'de gösterildiği gibi.

<Listing number="7-18" file-name="src/main.rs" caption="Aynı öneke sahip birden fazla öğeyi kapsama getirmek için iç içe bir yol belirtmek">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-18/src/main.rs:here}}
```

</Listing>

Daha büyük programlarda, aynı crate veya modülden birçok öğeyi iç içe yollar kullanarak kapsama getirmek, gereken ayrı `use` ifadesi sayısını çok büyük ölçüde azaltabilir!

Bir yolun herhangi bir seviyesinde iç içe yol kullanabiliriz; bu, aynı alt yolu paylaşan iki `use` ifadesini birleştirirken kullanışlıdır. Örneğin, Listing 7-19 iki `use` ifadesini gösterir: biri `std::io`'yu, diğeri `std::io::Write`'i kapsama getirir.

<Listing number="7-19" file-name="src/lib.rs" caption="Birinin diğerinin alt yolu olduğu iki `use` ifadesi">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-19/src/lib.rs}}
```

</Listing>

Bu iki yolun ortak kısmı `std::io`'dur ve bu, ilk yolun tamamıdır. Bu iki yolu tek bir `use` ifadesinde birleştirmek için, Listing 7-20'de gösterildiği gibi iç içe yolda `self` kullanabiliriz.

<Listing number="7-20" file-name="src/lib.rs" caption="Listing 7-19'daki yolları tek bir `use` ifadesinde birleştirmek">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-20/src/lib.rs}}
```

</Listing>

Bu satır `std::io` ve `std::io::Write` öğelerini kapsama getirir.

<!-- Old headings. Do not remove or links may break. -->

<a id="the-glob-operator"></a>

### Glob Operatörüyle Öğeleri İçe Aktarma {#importing-items-with-the-glob-operator}

Bir yolda tanımlanmış _tüm_ public öğeleri kapsama getirmek istiyorsak, o yolu
ardından `*` glob operatörünü belirtebiliriz:

```rust
use std::collections::*;
```

Bu `use` ifadesi, `std::collections` içinde tanımlanmış tüm public öğeleri
geçerli kapsama getirir. Glob operatörünü kullanırken dikkatli olun! Glob,
hangi adların kapsamda olduğunu ve programınızda kullanılan bir adın nerede
tanımlandığını anlamayı zorlaştırabilir. Ayrıca, bağımlılık kendi tanımlarını
değiştirirse içe aktardıklarınız da değişir; bu da örneğin bağımlılık, aynı
kapsamda sizinkilerle aynı ada sahip bir tanım eklediğinde bağımlılığı
yükselttiğinizde derleyici hatalarına yol açabilir.

Glob operatörü, test sırasında test edilen her şeyi `tests` modülüne getirmek
için sıklıkla kullanılır; bundan 11. Bölüm'de [“Testler Nasıl
Yazılır”][writing-tests]<!-- ignore --> başlığı altında söz edeceğiz. Glob
operatörü bazen prelude deseninin bir parçası olarak da kullanılır: Bu desen
hakkında daha fazla bilgi için [standart kütüphane
belgelerine](../std/prelude/index.html#other-preludes)<!-- ignore --> bakın.

[ch14-pub-use]: ch14-02-publishing-to-crates-io.html#exporting-a-convenient-public-api
[rand]: ch02-00-guessing-game-tutorial.html#generating-a-random-number
[writing-tests]: ch11-01-writing-tests.html#how-to-write-tests
