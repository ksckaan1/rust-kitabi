## Test Nasıl Yazılır {#how-to-write-tests}

_Testler_, test kodu olmayan kodun beklenen şekilde çalıştığını doğrulayan Rust fonksiyonlarıdır. Test fonksiyonlarının gövdeleri tipik olarak şu üç eylemi gerçekleştirir:

- Gerekli verileri veya durumu hazırlar.
- Test etmek istediğiniz kodu çalıştırır.
- Sonuçların beklediğiniz gibi olduğunu doğrular.

Bu eylemleri gerçekleştiren testler yazmak için Rust'ın özellikle sunduğu özelliklere bakalım; bunlar arasında `test` attribute'u, birkaç macro ve `should_panic` attribute'u bulunur.

<!-- Old headings. Do not remove or links may break. -->

<a id="the-anatomy-of-a-test-function"></a>

### Test Fonksiyonlarını Yapılandırmak {#structuring-test-functions}

En basit haliyle Rust'ta bir test, `test` attribute'u ile işaretlenmiş bir fonksiyondur. Attribute'lar, Rust kodunun parçaları hakkındaki üst verilerdir; örneklerden biri, 5. Bölümde struct'larla kullandığımız `derive` attribute'udur. Bir fonksiyonu test fonksiyonuna dönüştürmek için `fn` satırının öncesine `#[test]` ekleyin. Testlerinizi `cargo test` komutuyla çalıştırdığınızda Rust, işaretlenmiş fonksiyonları çalıştıran ve her test fonksiyonunun geçip geçmediğini veya başarısız olup olmadığını bildiren bir test runner binary'si derler.

Cargo ile yeni bir library projesi oluşturduğumuzda, içinde bir test fonksiyonu bulunan bir test modülü otomatik olarak bizim için oluşturulur. Bu modül, yeni bir projeye her başladığınızda tam yapıyı ve söz dizimini aramak zorunda kalmamanız için size testlerinizi yazabileceğiniz bir şablon sunar. İstediğiniz kadar ek test fonksiyonu ve istediğiniz kadar test modülü ekleyebilirsiniz!

Herhangi bir kodu gerçekten test etmeden önce, şablon testi deneyerek testlerin nasıl çalıştığının bazı yönlerini inceleyeceğiz. Ardından, yazdığımız kodu çağıran ve davranışının doğru olduğunu doğrulayan gerçek dünya testleri yazacağız.

İki sayıyı toplayacak `adder` adında yeni bir library projesi oluşturalım:

```console
$ cargo new adder --lib
     Created library `adder` project
$ cd adder
```

`adder` library'nizdeki _src/lib.rs_ dosyasının içeriği Listing 11-1'deki gibi görünmelidir.

<Listing number="11-1" file-name="src/lib.rs" caption="`cargo new` tarafından otomatik olarak oluşturulan kod">

<!-- manual-regeneration
cd listings/ch11-writing-automated-tests
rm -rf listing-11-01
cargo new listing-11-01 --lib --name adder
cd listing-11-01
echo "$ cargo test" > output.txt
RUSTFLAGS="-A unused_variables -A dead_code" RUST_TEST_THREADS=1 cargo test >> output.txt 2>&1
git diff output.txt # commit any relevant changes; discard irrelevant ones
cd ../../..
-->

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-01/src/lib.rs}}
```

</Listing>

Dosya, test edecek bir şeyimiz olsun diye örnek bir `add` fonksiyonuyla başlar.

Şimdilik yalnızca `it_works` fonksiyonuna odaklanalım. `#[test]` işaretlemesine dikkat edin: Bu attribute, bunun bir test fonksiyonu olduğunu belirtir, böylece test runner bu fonksiyonu bir test olarak ele alması gerektiğini bilir. Ortak senaryoları hazırlamak veya ortak işlemleri gerçekleştirmek için `tests` modülünde test olmayan fonksiyonlar da bulundurabiliriz, bu yüzden hangi fonksiyonların test olduğunu her zaman belirtmemiz gerekir.

Örnek fonksiyon gövdesi, `add` fonksiyonunun 2 ve 2 ile çağrılmasının sonucunu içeren `result` değerinin 4'e eşit olduğunu doğrulamak için `assert_eq!` macro'sunu kullanır. Bu doğrulama, tipik bir testin biçimine örnek teşkil eder. Bu testin geçtiğini görmek için çalıştıralım.

`cargo test` komutu, Listing 11-2'de gösterildiği gibi projemizdeki tüm testleri çalıştırır.

<Listing number="11-2" caption="Otomatik olarak oluşturulan testi çalıştırmanın çıktısı">

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-01/output.txt}}
```

</Listing>

Cargo testi derledi ve çalıştırdı. `running 1 test` satırını görüyoruz. Sonraki satır, oluşturulan test fonksiyonunun adını, yani `tests::it_works` adını ve o testin çalıştırılmasının sonucunun `ok` olduğunu gösterir. `test result: ok.` şeklindeki genel özet, tüm testlerin geçtiği anlamına gelir; `1 passed; 0 failed` kısmı ise geçen veya başarısız olan testlerin sayısını toplar.

Bir testi, belirli bir durumda çalışmaması için ignored olarak işaretlemek mümkündür; bunu bu bölümün ilerleyen kısmında [“Özellikle İstenmedikçe Testleri Yok Saymak”][ignoring]<!-- ignore --> bölümünde ele alacağız. Burada bunu yapmadığımız için özet `0 ignored` gösteriyor. Ayrıca, `cargo test` komutuna yalnızca adı belirli bir string ile eşleşen testleri çalıştırmasını söyleyen bir argüman da geçirebiliriz; buna _filtreleme_ denir ve bunu [“Testlerin Bir Alt Kümesini Ada Göre Çalıştırmak”][subset]<!-- ignore --> bölümünde ele alacağız. Burada çalıştırılan testleri filtrelemedik, dolayısıyla özetin sonu `0 filtered out` gösteriyor.

`0 measured` istatistiği, performansı ölçen benchmark testleri içindir. Bu yazının yazıldığı sırada benchmark testleri yalnızca nightly Rust'ta mevcuttur. Daha fazlasını öğrenmek için [benchmark testleri hakkındaki belgelere][bench] bakın.

`Doc-tests adder` ile başlayan test çıktısının sonraki kısmı, varsa documentation testlerinin sonuçları içindir. Henüz hiç documentation testi yok, ancak Rust, API belgelerimizde görünen herhangi bir kod örneğini derleyebilir. Bu özellik, belgeleriniz ile kodunuzu uyumlu tutmaya yardımcı olur! Documentation testlerinin nasıl yazılacağını 14. Bölümün [“Test Olarak Documentation Yorumları”][doc-comments]<!-- ignore --> bölümünde ele alacağız. Şimdilik `Doc-tests` çıktısını yok sayacağız.

Testi kendi ihtiyaçlarımıza göre özelleştirmeye başlayalım. Önce, `it_works` fonksiyonunun adını `exploration` gibi farklı bir adla değiştirin:

<span class="filename">Dosya adı: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-01-changing-test-name/src/lib.rs}}
```

Ardından `cargo test` komutunu yeniden çalıştırın. Çıktı artık `it_works` yerine `exploration` gösteriyor:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-01-changing-test-name/output.txt}}
```

Şimdi bir test daha ekleyeceğiz, ancak bu sefer başarısız olan bir test yapacağız! Test fonksiyonundaki bir şey panic yaptığında testler başarısız olur. Her test yeni bir thread içinde çalıştırılır ve main thread bir test thread'inin öldüğünü gördüğünde, test başarısız olarak işaretlenir. 9. Bölüm'de, panic yapmanın en basit yolunun `panic!` macro'sunu çağırmak olduğundan bahsetmiştik. Yeni testi `another` adlı bir fonksiyon olarak girin, böylece _src/lib.rs_ dosyanız Listing 11-3 gibi görünür.

<Listing number="11-3" file-name="src/lib.rs" caption="`panic!` macro'sunu çağırdığımız için başarısız olacak ikinci bir test ekleme">

```rust,panics,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-03/src/lib.rs}}
```

</Listing>

Testleri `cargo test` kullanarak tekrar çalıştırın. Çıktı, `exploration` testimizin geçtiğini ve `another` testinin başarısız olduğunu gösteren Listing 11-4 gibi görünmelidir.

<Listing number="11-4" caption="Bir test geçtiğinde ve bir test başarısız olduğunda test sonuçları">

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-03/output.txt}}
```

</Listing>

<!-- manual-regeneration
rg panicked listings/ch11-writing-automated-tests/listing-11-03/output.txt
check the line number of the panic matches the line number in the following paragraph
 -->

`ok` yerine, `test tests::another` satırı `FAILED` gösterir. Bireysel sonuçlar ile özet arasında iki yeni bölüm belirir: İlki her test başarısızlığının ayrıntılı nedenini görüntüler. Bu durumda, `tests::another` testinin _src/lib.rs_ dosyasındaki 17. satırda `Make this test fail` mesajıyla panic yaptığı için başarısız olduğu ayrıntılarını alırız. Sonraki bölüm yalnızca tüm başarısız testlerin adlarını listeler; bu, çok sayıda test ve çok sayıda ayrıntılı başarısız test çıktısı olduğunda kullanışlıdır. Daha kolay debug yapmak için yalnızca o testi çalıştırmak üzere başarısız bir testin adını kullanabiliriz; testleri çalıştırma yolları hakkında daha fazlasını [“Testlerin Nasıl Çalıştırılacağının Kontrolü”][controlling-how-tests-are-run]<!-- ignore --> bölümünde konuşacağız.

Özet satırı sonda görüntülenir: Genel olarak test sonucumuz `FAILED` şeklindedir. Bir testimiz geçti ve bir testimiz başarısız oldu.

Farklı senaryolarda test sonuçlarının nasıl göründüğünü gördüğünüze göre, şimdi testlerde faydalı olan `panic!` dışındaki bazı macro'lara bakalım.

<!-- Old headings. Do not remove or links may break. -->

<a id="checking-results-with-the-assert-macro"></a>

### Sonuçları `assert!` ile Kontrol Etme {#checking-results-with-assert}

Standart kütüphane tarafından sağlanan `assert!` macro'su, bir testteki bir koşulun `true` olarak değerlendirildiğinden emin olmak istediğinizde kullanışlıdır. `assert!` macro'suna Boolean olarak değerlendirilen bir argüman veririz. Değer `true` ise hiçbir şey olmaz ve test geçer. Değer `false` ise `assert!` macro'su `panic!` çağırarak testin başarısız olmasına neden olur. `assert!` macro'sunu kullanmak, kodumuzun amaçladığımız şekilde çalıştığını kontrol etmemize yardımcı olur.

Bölüm 5'te, Listing 5-15'te bir `Rectangle` struct'ı ve bir `can_hold` metodu kullanmıştık; bunlar burada Listing 11-5'te tekrarlanmaktadır. Bu kodu _src/lib.rs_ dosyasına koyalım, ardından `assert!` macro'sunu kullanarak onun için birkaç test yazalım.

<Listing number="11-5" file-name="src/lib.rs" caption="Bölüm 5'teki `Rectangle` struct'ı ve `can_hold` metodu">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-05/src/lib.rs}}
```

</Listing>

`can_hold` metodu bir Boolean döndürür; bu da onun `assert!` macro'su için mükemmel bir kullanım durumu olduğu anlamına gelir. Listing 11-6'da, genişliği 8 ve yüksekliği 7 olan bir `Rectangle` örneği oluşturup bunun genişliği 5 ve yüksekliği 1 olan başka bir `Rectangle` örneğini tutabildiğini assert ederek `can_hold` metodunu sınayan bir test yazarız.

<Listing number="11-6" file-name="src/lib.rs" caption="Daha büyük bir dikdörtgenin gerçekten daha küçük bir dikdörtgeni tutup tutamadığını kontrol eden bir `can_hold` testi">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-06/src/lib.rs:here}}
```

</Listing>

`tests` modülü içindeki `use super::*;` satırına dikkat edin. `tests` modülü, Bölüm 7'de [“Modül Ağacındaki Bir Öğeye Referans Verme Yolları”][paths-for-referring-to-an-item-in-the-module-tree]<!-- ignore --> bölümünde ele aldığımız olağan görünürlük kurallarını izleyen sıradan bir modüldür. `tests` modülü bir iç modül olduğundan, dış modüldeki test edilen kodu iç modülün kapsamına getirmemiz gerekir. Burada bir glob kullanırız; böylece dış modülde tanımladığımız her şey bu `tests` modülü için kullanılabilir olur.

Testimize `larger_can_hold_smaller` adını verdik ve ihtiyacımız olan iki `Rectangle` örneğini oluşturduk. Ardından `assert!` macro'sunu çağırdık ve ona `larger.can_hold(&smaller)` çağrısının sonucunu verdik. Bu ifadenin `true` döndürmesi beklenir, dolayısıyla testimiz geçmelidir. Bakalım!

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-06/output.txt}}
```

Gerçekten de geçti! Bu kez daha küçük bir dikdörtgenin daha büyük bir dikdörtgeni tutamayacağını assert eden başka bir test daha ekleyelim:

<span class="filename">Dosya adı: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-02-adding-another-rectangle-test/src/lib.rs:here}}
```

Bu durumda `can_hold` fonksiyonunun doğru sonucu `false` olduğundan, bu sonucu `assert!` macro'suna geçirmeden önce olumsuzlamamız gerekir. Sonuç olarak, `can_hold` `false` döndürürse testimiz geçecektir:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-02-adding-another-rectangle-test/output.txt}}
```

İki test de geçti! Şimdi kodumuza bir hata eklediğimizde test sonuçlarımızın ne olacağını görelim. Genişlikleri karşılaştırırken büyüktür işaretini (`>`) küçüktür işaretiyle (`<`) değiştirerek `can_hold` metodunun implementasyonunu değiştireceğiz:

```rust,not_desired_behavior,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-03-introducing-a-bug/src/lib.rs:here}}
```

Testleri şimdi çalıştırmak aşağıdaki sonucu üretir:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-03-introducing-a-bug/output.txt}}
```

Testlerimiz hatayı yakaladı! `larger.width` `8` ve `smaller.width` `5` olduğundan, `can_hold` içindeki genişlik karşılaştırması artık `false` döndürür: 8, 5'ten küçük değildir.

<!-- Old headings. Do not remove or links may break. -->

<a id="testing-equality-with-the-assert_eq-and-assert_ne-macros"></a>

### `assert_eq!` ve `assert_ne!` ile Eşitliği Test Etmek {#testing-equality-with-assert_eq-and-assert_ne}

Bir işlevselliği doğrulamanın yaygın bir yolu, test edilen kodun sonucu ile kodun döndürmesini beklediğiniz değer arasındaki eşitliği test etmektir. Bunu, `assert!` macro'sunu kullanarak ve ona `==` operatörünü içeren bir ifade geçirerek yapabilirsiniz. Ancak bu o kadar yaygın bir testtir ki standart kütüphane, bu testi daha kolay gerçekleştirmek için bir çift macro sağlar: `assert_eq!` ve `assert_ne!`. Bu macro'lar sırasıyla iki argümanı eşitlik veya eşitsizlik açısından karşılaştırır. Ayrıca assertion başarısız olursa iki değeri de yazdırırlar; bu da testin _neden_ başarısız olduğunu görmeyi kolaylaştırır. Buna karşılık `assert!` macro'su yalnızca `==` ifadesi için `false` değeri aldığını belirtir, `false` değerine yol açan değerleri yazdırmaz.

Listing 11-7'de, parametresine `2` ekleyen `add_two` adlı bir fonksiyon yazıyoruz ve ardından bu fonksiyonu `assert_eq!` macro'sunu kullanarak test ediyoruz.

<Listing number="11-7" file-name="src/lib.rs" caption="`add_two` fonksiyonunu `assert_eq!` macro'sunu kullanarak test etme">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-07/src/lib.rs}}
```

</Listing>

Geçtiğini kontrol edelim!

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-07/output.txt}}
```

`add_two(2)` çağrısının sonucunu tutan `result` adlı bir değişken oluşturuyoruz. Ardından `result` ve `4`'ü `assert_eq!` macro'suna argüman olarak geçiriyoruz. Bu testin çıktı satırı `test tests::it_adds_two ... ok` şeklindedir ve `ok` metni testimizin geçtiğini gösterir!

`assert_eq!` başarısız olduğunda nasıl göründüğünü görmek için kodumuza bir hata sokalım. `add_two` fonksiyonunun uygulamasını bunun yerine `3` ekleyecek şekilde değiştirin:

```rust,not_desired_behavior,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-04-bug-in-add-two/src/lib.rs:here}}
```

Testleri yeniden çalıştırın:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-04-bug-in-add-two/output.txt}}
```

Testimiz hatayı yakaladı! `tests::it_adds_two` testi başarısız oldu ve mesaj, başarısız olan assertion'ın `left == right` olduğunu ve `left` ile `right` değerlerinin ne olduğunu bize söylüyor. Bu mesaj hata ayıklamaya başlamamıza yardımcı olur: `add_two(2)` çağrısının sonucunu tuttuğumuz `left` argümanı `5` idi, ancak `right` argümanı `4` idi. Çok sayıda testin çalıştığı durumlarda bunun özellikle yararlı olacağını hayal edebilirsiniz.

Bazı dillerde ve test framework'lerinde eşitlik assertion fonksiyonlarının parametrelerine `expected` ve `actual` denir ve argümanları belirtme sırası önemlidir. Ancak Rust'ta bunlara `left` ve `right` denir ve beklediğimiz değer ile kodun ürettiği değeri belirtme sırası önemli değildir. Bu testteki assertion'ı `assert_eq!(4, result)` olarak yazabilirdik; bu da `` assertion `left == right` failed `` şeklinde aynı başarısızlık mesajını üretirdi.

`assert_ne!` macro'su, ona verdiğimiz iki değer eşit değilse geçer ve eşitse başarısız olur. Bu macro, bir değerin _ne olacağından_ emin olmadığımız ancak değerin kesinlikle _ne olmaması gerektiğini_ bildiğimiz durumlarda en yararlıdır. Örneğin, girdisini bir şekilde değiştireceği garanti edilen bir fonksiyonu test ediyorsak ancak girdinin değiştirilme şekli testlerimizi çalıştırdığımız haftanın gününe bağlıysa, assert etmek için en iyi şey fonksiyonun çıktısının girdiye eşit olmadığı olabilir.

Arka planda `assert_eq!` ve `assert_ne!` macro'ları sırasıyla `==` ve `!=` operatörlerini kullanır. Assertion'lar başarısız olduğunda bu macro'lar argümanlarını debug formatlaması kullanarak yazdırır; bu da karşılaştırılan değerlerin `PartialEq` ve `Debug` trait'lerini implement etmesi gerektiği anlamına gelir. Tüm primitive türler ve standart kütüphane türlerinin çoğu bu trait'leri implement eder. Kendi tanımladığınız struct ve enum'lar için bu türlerin eşitliğini assert etmek üzere `PartialEq` implement etmeniz gerekecektir. Assertion başarısız olduğunda değerleri yazdırmak için `Debug`'ı da implement etmeniz gerekecektir. Her iki trait de Bölüm 5'teki Listing 5-12'de bahsedildiği gibi türetilebilir trait'ler olduğundan, bu genellikle struct veya enum tanımınıza `#[derive(PartialEq, Debug)]` annotation'ını eklemek kadar basittir. Bu ve diğer türetilebilir trait'ler hakkında daha fazla ayrıntı için Ek C, [“Türetilebilir Trait'ler,”][derivable-traits]<!-- ignore --> bölümüne bakın.

### Özel Hata Mesajları Ekleme {#adding-custom-failure-messages}

`assert!`, `assert_eq!` ve `assert_ne!` macro'larına isteğe bağlı argümanlar olarak hata mesajıyla birlikte yazdırılacak özel bir mesaj da ekleyebilirsiniz. Zorunlu argümanlardan sonra belirtilen her argüman `format!` macro'suna (8. Bölüm'deki [“`+` ile Birleştirme ya da `format!`”][concatenating]<!--
ignore --> kısmında ele alınmıştır) aktarılır; dolayısıyla `{}` yer tutucuları içeren bir format string ve bu yer tutuculara konacak değerleri geçirebilirsiniz. Özel mesajlar, bir assertion'ın ne anlama geldiğini belgelemek için faydalıdır; bir test başarısız olduğunda, kodda sorunun ne olduğuna dair daha iyi bir fikre sahip olursunuz.

Örneğin, insanları adlarıyla selamlayan bir fonksiyonumuz olduğunu ve fonksiyona geçirdiğimiz adın çıktıda göründüğünü test etmek istediğimizi varsayalım:

<span class="filename">Dosya adı: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-05-greeter/src/lib.rs}}
```

Bu programın gereksinimleri henüz üzerinde anlaşmaya varılmamıştır ve selamlamanın başındaki `Hello` metninin değişeceğinden oldukça eminiz. Gereksinimler değiştiğinde testi güncellemek zorunda kalmamaya karar verdik; bu yüzden `greeting` fonksiyonundan dönen değerle tam eşitliği kontrol etmek yerine, yalnızca çıktının girdi parametresinin metnini içerdiğini doğrulayacağız.

Şimdi varsayılan test hatasının nasıl göründüğünü görmek için `greeting` fonksiyonunu `name`'i hariç tutacak şekilde değiştirerek bu koda bir hata ekleyelim:

```rust,not_desired_behavior,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-06-greeter-with-bug/src/lib.rs:here}}
```

Bu testi çalıştırmak aşağıdaki sonucu üretir:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-06-greeter-with-bug/output.txt}}
```

Bu sonuç yalnızca assertion'ın başarısız olduğunu ve assertion'ın hangi satırda olduğunu gösterir. Daha faydalı bir hata mesajı, `greeting` fonksiyonundan gelen değeri yazdırırdı. `greeting` fonksiyonundan aldığımız gerçek değerle doldurulmuş bir yer tutucu içeren bir format string'ten oluşan özel bir hata mesajı ekleyelim:

```rust,ignore
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-07-custom-failure-message/src/lib.rs:here}}
```

Şimdi testi çalıştırdığımızda daha bilgilendirici bir hata mesajı elde ederiz:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-07-custom-failure-message/output.txt}}
```

Test çıktısında gerçekte elde ettiğimiz değeri görebiliriz; bu da beklediğimiz şeyin yerine ne olduğunu ayıklamamıza yardımcı olur.

### `should_panic` ile Panic Kontrolü {#checking-for-panics-with-should_panic}

Dönüş değerlerini kontrol etmeye ek olarak, kodumuzun hata durumlarını beklediğimiz gibi ele aldığını kontrol etmek de önemlidir. Örneğin, Bölüm 9'da, Listing 9-13'te oluşturduğumuz `Guess` türünü ele alalım. `Guess` kullanan diğer kodlar, `Guess` örneklerinin yalnızca 1 ile 100 arasındaki değerleri içereceği garantisine dayanır. Bu aralığın dışındaki bir değerle bir `Guess` örneği oluşturmaya çalışmanın panic'e yol açmasını sağlayan bir test yazabiliriz.

Bunu, test fonksiyonumuza `should_panic` attribute'unu ekleyerek yaparız. Fonksiyon içindeki kod panic'e yol açarsa test geçer; fonksiyon içindeki kod panic'e yol açmazsa test başarısız olur.

Listing 11-8, `Guess::new` fonksiyonunun hata durumlarının beklediğimizde gerçekleştiğini kontrol eden bir testi gösterir.

<Listing number="11-8" file-name="src/lib.rs" caption="Bir koşulun `panic!` tetikleyeceğini test etme">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-08/src/lib.rs}}
```

</Listing>

`#[should_panic]` attribute'unu `#[test]` attribute'undan sonra ve uygulandığı test fonksiyonundan önce yerleştiririz. Bu test geçtiğinde sonuca bakalım:

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-08/output.txt}}
```

Güzel görünüyor! Şimdi kodumuza bir hata yerleştirelim; `new` fonksiyonunun değer 100'den büyük olduğunda panic'e yol açacağı koşulu kaldıralım:

```rust,not_desired_behavior,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-08-guess-with-bug/src/lib.rs:here}}
```

Listing 11-8'deki testi çalıştırdığımızda başarısız olacaktır:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-08-guess-with-bug/output.txt}}
```

Bu durumda çok da yardımcı bir mesaj almıyoruz, ancak test fonksiyonuna baktığımızda `#[should_panic]` ile işaretlendiğini görüyoruz. Aldığımız başarısızlık, test fonksiyonundaki kodun bir panic'e yol açmadığı anlamına gelir.

`should_panic` kullanan testler kesin olmayabilir. Bir `should_panic` testi, beklediğimizden farklı bir nedenle panic'e yol açsa bile geçer. `should_panic` testlerini daha kesin hale getirmek için `should_panic` attribute'una isteğe bağlı bir `expected` parametresi ekleyebiliriz. Test harness, hata mesajının sağlanan metni içerdiğinden emin olacaktır. Örneğin, Listing 11-9'da `Guess` için değiştirilmiş kodu ele alalım; burada `new` fonksiyonu, değerin çok küçük ya da çok büyük olmasına bağlı olarak farklı mesajlarla panic'e yol açar.

<Listing number="11-9" file-name="src/lib.rs" caption="Belirli bir alt dizeyi içeren bir panic mesajıyla `panic!` test etme">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-09/src/lib.rs:here}}
```

</Listing>

Bu test geçecektir çünkü `should_panic` attribute'unun `expected` parametresine koyduğumuz değer, `Guess::new` fonksiyonunun panic'e yol açtığı mesajın bir alt dizesidir. Beklediğimiz panic mesajının tamamını da belirtebilirdik; bu durumda bu mesaj `Guess value must be less than or equal to 100, got 200` olurdu. Neyi belirteceğiniz, panic mesajının ne kadarının benzersiz ya da dinamik olduğuna ve testinizin ne kadar kesin olmasını istediğinize bağlıdır. Bu durumda, panic mesajının bir alt dizesi, test fonksiyonundaki kodun `else if value > 100` durumunu çalıştırdığından emin olmak için yeterlidir.

`expected` mesajlı bir `should_panic` testi başarısız olduğunda ne olacağını görmek için, bu kez `if value < 1` ve `else if value > 100` bloklarının gövdelerini değiştirerek kodumuza tekrar bir hata yerleştirelim:

```rust,ignore,not_desired_behavior
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-09-guess-with-panic-msg-bug/src/lib.rs:here}}
```

Bu kez `should_panic` testini çalıştırdığımızda başarısız olacaktır:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-09-guess-with-panic-msg-bug/output.txt}}
```

Başarısızlık mesajı, bu testin gerçekten de beklediğimiz gibi panic'e yol açtığını, ancak panic mesajının beklenen `less than or equal to 100` dizesini içermediğini belirtir. Bu durumda aldığımız panic mesajı `Guess value must be greater than or equal to 1, got 200` idi. Şimdi hatamızın nerede olduğunu bulmaya başlayabiliriz!

### Testlerde `Result<T, E>` Kullanmak {#using-resultt-e-in-tests}

Şimdiye kadarki tüm testlerimiz başarısız olduklarında panic'liyor. Ayrıca `Result<T, E>` kullanan testler de yazabiliriz! İşte Listing 11-1'deki testin `Result<T, E>` kullanacak ve panic'lemek yerine bir `Err` döndürecek şekilde yeniden yazılmış hali:

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-10-result-in-tests/src/lib.rs:here}}
```

`it_works` fonksiyonu artık `Result<(), String>` dönüş türüne sahip. Fonksiyonun gövdesinde `assert_eq!` macro'sunu çağırmak yerine, test geçtiğinde `Ok(())`, test başarısız olduğunda ise içinde bir `String` bulunan bir `Err` döndürüyoruz.

Testleri `Result<T, E>` döndürecek şekilde yazmak, testlerin gövdesinde soru işareti operatörünü kullanmanıza olanak tanır; bu da içlerindeki herhangi bir işlem bir `Err` varyantı döndürürse başarısız olması gereken testler yazmanın kullanışlı bir yolu olabilir.

`Result<T, E>` kullanan testlerde `#[should_panic]` annotation'ını kullanamazsınız. Bir işlemin `Err` varyantı döndürdüğünü doğrulamak için `Result<T, E>` değeri üzerinde soru işareti operatörünü _kullanmayın_. Bunun yerine `assert!(value.is_err())` kullanın.

Artık test yazmanın birkaç yolunu bildiğinize göre, testlerimizi çalıştırdığımızda neler olup bittiğine bakalım ve `cargo test` ile kullanabileceğimiz farklı seçenekleri keşfedelim.

[concatenating]: ch08-02-strings.html#concatenating-with--or-format
[bench]: ../unstable-book/library-features/test.html
[ignoring]: ch11-02-running-tests.html#ignoring-tests-unless-specifically-requested
[subset]: ch11-02-running-tests.html#running-a-subset-of-tests-by-name
[controlling-how-tests-are-run]: ch11-02-running-tests.html#controlling-how-tests-are-run
[derivable-traits]: appendix-03-derivable-traits.html
[doc-comments]: ch14-02-publishing-to-crates-io.html#documentation-comments-as-tests
[paths-for-referring-to-an-item-in-the-module-tree]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
