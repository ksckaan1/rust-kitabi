## Test Organizasyonu {#test-organization}

Bölümün başında da belirtildiği gibi, test etmek karmaşık bir disiplindir ve farklı insanlar farklı terminolojiler ve organizasyonlar kullanır. Rust topluluğu testleri iki ana kategori açısından ele alır: birim testleri ve entegrasyon testleri. _Birim testleri_ küçüktür ve daha odaklıdır; bir seferde tek bir modülü izole olarak test eder ve özel arayüzleri test edebilir. _Entegrasyon testleri_ kütüphanenizin tamamen dışındadır ve kodunuzu, başka herhangi bir harici kodun kullanacağı şekilde, yalnızca herkese açık arayüzü kullanarak ve her testte potansiyel olarak birden fazla modülü çalıştırarak kullanır.

Kütüphanenizin parçalarının ayrı ayrı ve birlikte beklediğiniz gibi çalıştığından emin olmak için her iki tür testi de yazmak önemlidir.

### Birim Testleri {#unit-tests}

Birim testlerinin amacı, kodun nerede beklendiği gibi çalışıp nerede çalışmadığını hızlıca tespit edebilmek için her bir kod birimini kodun geri kalanından izole olarak test etmektir. Birim testlerini, test ettikleri kodla birlikte her dosyada _src_ dizinine koyarsınız. Gelenek, test fonksiyonlarını içermek üzere her dosyada `tests` adında bir modül oluşturmak ve modülü `cfg(test)` ile işaretlemektir.

#### `tests` Modülü ve `#[cfg(test)]` {#the-tests-module-and-cfgtest}

`tests` modülü üzerindeki `#[cfg(test)]` annotation'ı, Rust'a test kodunu yalnızca `cargo test` çalıştırdığınızda derleyip çalıştırmasını, `cargo build` çalıştırdığınızda ise çalıştırmamasını söyler. Bu, yalnızca kütüphaneyi derlemek istediğinizde derleme süresinden tasarruf sağlar ve testler dahil edilmediği için ortaya çıkan derlenmiş artifact'te yer tasarrufu sağlar. Entegrasyon testleri farklı bir dizinde yer aldığından `#[cfg(test)]` annotation'ına ihtiyaç duymadıklarını göreceksiniz. Ancak birim testleri kodla aynı dosyalarda yer aldığından, derlenmiş sonuca dahil edilmemeleri gerektiğini belirtmek için `#[cfg(test)]` kullanacaksınız.

Bu bölümün ilk kısmında yeni `adder` projesini oluşturduğumuzda Cargo'nun bizim için şu kodu ürettiğini hatırlayın:

<span class="filename">Dosya adı: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-01/src/lib.rs}}
```

Otomatik olarak oluşturulan `tests` modülünde `cfg` attribute'u _configuration_ (yapılandırma) anlamına gelir ve Rust'a takip eden öğenin yalnızca belirli bir yapılandırma seçeneği verildiğinde dahil edilmesi gerektiğini söyler. Bu durumda yapılandırma seçeneği, Rust tarafından testleri derlemek ve çalıştırmak için sağlanan `test`'tir. `cfg` attribute'unu kullanarak Cargo, test kodumuzu yalnızca testleri `cargo test` ile etkin biçimde çalıştırdığımızda derler. Bu, `#[test]` ile annotate edilmiş fonksiyonlara ek olarak, bu modül içinde yer alabilecek herhangi bir yardımcı fonksiyonu da kapsar.

<!-- Old headings. Do not remove or links may break. -->

<a id="testing-private-functions"></a>

#### Özel Fonksiyon Testleri {#private-function-tests}

Test topluluğu içinde, özel fonksiyonların doğrudan test edilip edilmemesi gerektiğine dair bir tartışma vardır ve diğer diller özel fonksiyonları test etmeyi zor ya da imkânsız hale getirir. Hangi test ideolojisine bağlı olursanız olun, Rust'ın gizlilik kuralları özel fonksiyonları test etmenize izin verir. `internal_adder` adlı özel fonksiyonu içeren Listing 11-12'deki kodu ele alalım.

<Listing number="11-12" file-name="src/lib.rs" caption="Özel bir fonksiyonu test etme">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-12/src/lib.rs}}
```

</Listing>

`internal_adder` fonksiyonunun `pub` olarak işaretlenmediğine dikkat edin. Testler de yalnızca Rust kodudur ve `tests` modülü de yalnızca başka bir modüldür. [“Modül Ağacındaki Bir Öğeye Başvurmak için Path'ler”][paths]<!-- ignore --> bölümünde ele aldığımız gibi, alt modüllerdeki öğeler üst modüllerindeki öğeleri kullanabilir. Bu testte `tests` modülünün ebeveynine ait tüm öğeleri `use super::*` ile kapsama getiririz ve test ardından `internal_adder` fonksiyonunu çağırabilir. Özel fonksiyonların test edilmemesi gerektiğini düşünüyorsanız, sizi bunu yapmaya zorlayacak hiçbir şey Rust'ta yoktur.

### Entegrasyon Testleri {#integration-tests}

Rust'ta entegrasyon testleri kitaplığınızın tamamen dışındadır. Kitaplığınızı diğer herhangi bir kodun kullanacağı şekilde kullanırlar; bu da yalnızca kitaplığınızın genel API'sinin parçası olan fonksiyonları çağırabilecekleri anlamına gelir. Amaçları, kitaplığınızın birçok parçasının birlikte doğru çalışıp çalışmadığını test etmektir. Kendi başına doğru çalışan kod birimleri entegre edildiğinde sorun yaşayabilir, bu nedenle entegre kodun test kapsamı da önemlidir. Entegrasyon testleri oluşturmak için önce bir _tests_ dizinine ihtiyacınız vardır.

#### _tests_ Dizini {#the-tests-directory}

Proje dizinimizin en üst seviyesinde, _src_ dizininin yanında bir _tests_ dizini oluştururuz. Cargo, entegrasyon test dosyalarını bu dizinde arayacağını bilir. Ardından istediğimiz kadar test dosyası oluşturabiliriz ve Cargo her dosyayı ayrı bir crate olarak derler.

Bir entegrasyon testi oluşturalım. Listing 11-12'deki kod hâlâ _src/lib.rs_ dosyasındayken bir _tests_ dizini oluşturun ve _tests/integration_test.rs_ adında yeni bir dosya yaratın. Dizin yapınız şöyle görünmelidir:

```text
adder
├── Cargo.lock
├── Cargo.toml
├── src
│   └── lib.rs
└── tests
    └── integration_test.rs
```

Listing 11-13'teki kodu _tests/integration_test.rs_ dosyasına girin.

<Listing number="11-13" file-name="tests/integration_test.rs" caption="`adder` crate'inde bir fonksiyonun entegrasyon testi">

```rust,ignore
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-13/tests/integration_test.rs}}
```

</Listing>

_tests_ dizinindeki her dosya ayrı bir crate'tir, dolayısıyla kitaplığımızı her test crate'inin kapsamına getirmemiz gerekir. Bu nedenle, birim testlerinde ihtiyaç duymadığımız `use adder::add_two;` ifadesini kodun en üstüne ekleriz.

_tests/integration_test.rs_ içindeki herhangi bir kodu `#[cfg(test)]` ile işaretlememiz gerekmez. Cargo, _tests_ dizinine özel davranır ve bu dizindeki dosyaları yalnızca `cargo test` çalıştırdığımızda derler. Şimdi `cargo test` çalıştırın:

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-13/output.txt}}
```

Çıktının üç bölümü birim testlerini, entegrasyon testini ve doküman testlerini içerir. Bir bölümdeki herhangi bir test başarısız olursa sonraki bölümlerin çalıştırılmayacağını unutmayın. Örneğin, bir birim testi başarısız olursa entegrasyon ve doküman testleri için çıktı olmayacaktır, çünkü bu testler yalnızca tüm birim testleri geçtiğinde çalıştırılır.

Birim testleri için ilk bölüm gördüğümüzle aynıdır: her birim testi için bir satır (Listing 11-12'de eklediğimiz `internal` adlı test) ve ardından birim testleri için bir özet satırı.

Entegrasyon testleri bölümü `Running tests/integration_test.rs` satırıyla başlar. Ardından, bu entegrasyon testindeki her test fonksiyonu için bir satır ve `Doc-tests adder` bölümü başlamadan hemen önce entegrasyon testinin sonuçları için bir özet satırı gelir.

Her entegrasyon test dosyasının kendi bölümü vardır; dolayısıyla _tests_ dizinine daha fazla dosya eklersek daha fazla entegrasyon testi bölümü olacaktır.

Belirli bir entegrasyon test fonksiyonunu, test fonksiyonunun adını `cargo test` için bağımsız değişken olarak belirterek yine çalıştırabiliriz. Belirli bir entegrasyon test dosyasındaki tüm testleri çalıştırmak için `cargo test` komutunun `--test` bağımsız değişkenini ve ardından dosyanın adını kullanın:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-05-single-integration/output.txt}}
```

Bu komut yalnızca _tests/integration_test.rs_ dosyasındaki testleri çalıştırır.

#### Entegrasyon Testlerinde Alt Modüller {#submodules-in-integration-tests}

Daha fazla entegrasyon testi ekledikçe, bunları düzenlemeye yardımcı olması için _tests_ dizininde daha fazla dosya oluşturmak isteyebilirsiniz; örneğin, test fonksiyonlarını test ettikleri işlevselliğe göre gruplayabilirsiniz. Daha önce de belirtildiği gibi, _tests_ dizinindeki her dosya kendi ayrı crate'i olarak derlenir; bu, son kullanıcıların crate'inizi kullanma biçimini daha yakından taklit etmek için ayrı kapsamlar oluşturmak açısından kullanışlıdır. Ancak bu, Bölüm 7'de kodun modüllere ve dosyalara nasıl ayrılacağına ilişkin öğrendiğiniz gibi, _tests_ dizinindeki dosyaların _src_ içindekilerle aynı davranışı paylaşmadığı anlamına gelir.

_tests_ dizini dosyalarının farklı davranışı, birden fazla entegrasyon test dosyasında kullanmak üzere bir dizi yardımcı fonksiyonunuz olduğunda ve bunları ortak bir modüle çıkarmak için Bölüm 7'nin [“Modülleri Farklı Dosyalara Ayırma”][separating-modules-into-files]<!-- ignore --> bölümündeki adımları izlemeye çalıştığınızda en belirgin şekilde fark edilir. Örneğin, _tests/common.rs_ dosyasını oluşturup içine `setup` adlı bir fonksiyon koyarsak, `setup` içine birden fazla test dosyasındaki birden fazla test fonksiyonundan çağırmak istediğimiz bazı kodlar ekleyebiliriz:

<span class="filename">Dosya adı: tests/common.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-12-shared-test-code-problem/tests/common.rs}}
```

Testleri yeniden çalıştırdığımızda, bu dosya herhangi bir test fonksiyonu içermese ve `setup` fonksiyonunu hiçbir yerden çağırmamış olsak bile, test çıktısında _common.rs_ dosyası için yeni bir bölüm göreceğiz:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-12-shared-test-code-problem/output.txt}}
```

Test sonuçlarında `common` öğesinin görünmesi ve onun için `running 0 tests` gösterilmesi istediğimiz şey değildi. Biz yalnızca diğer entegrasyon test dosyalarıyla bir miktar kod paylaşmak istiyorduk. `common` öğesinin test çıktısında görünmesini önlemek için _tests/common.rs_ oluşturmak yerine _tests/common/mod.rs_ oluşturacağız. Proje dizini artık şöyle görünür:

```text
├── Cargo.lock
├── Cargo.toml
├── src
│   └── lib.rs
└── tests
    ├── common
    │   └── mod.rs
    └── integration_test.rs
```

Bu, Bölüm 7'de [“Alternatif Dosya Yolları”][alt-paths]<!-- ignore --> bölümünde bahsettiğimiz, Rust'ın da anladığı eski adlandırma kuralıdır. Dosyayı bu şekilde adlandırmak Rust'a `common` modülünü bir entegrasyon test dosyası olarak ele almamasını söyler. `setup` fonksiyon kodunu _tests/common/mod.rs_ içine taşıyıp _tests/common.rs_ dosyasını sildiğimizde, test çıktısındaki bölüm artık görünmeyecektir. _tests_ dizininin alt dizinlerindeki dosyalar ayrı crate'ler olarak derlenmez veya test çıktısında bölümlere sahip olmaz.

_tests/common/mod.rs_ dosyasını oluşturduktan sonra, onu herhangi bir entegrasyon test dosyasından bir modül olarak kullanabiliriz. İşte _tests/integration_test.rs_ içindeki `it_adds_two` testinden `setup` fonksiyonunu çağırmaya bir örnek:

<span class="filename">Dosya adı: tests/integration_test.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-13-fix-shared-test-code-problem/tests/integration_test.rs}}
```

`mod common;` bildiriminin, Listing 7-21'de gösterdiğimiz modül bildirimiyle aynı olduğunu unutmayın. Ardından, test fonksiyonu içinde `common::setup()` fonksiyonunu çağırabiliriz.

#### Binary Crate'ler için Integration Test'ler {#integration-tests-for-binary-crates}

Projemiz yalnızca bir _src/main.rs_ dosyası içeren ve bir _src/lib.rs_ dosyası bulunmayan bir binary crate ise, _tests_ dizininde integration test'ler oluşturamayız ve _src/main.rs_ dosyasında tanımlanan fonksiyonları bir `use` ifadesiyle kapsama getiremeyiz. Yalnızca library crate'ler diğer crate'lerin kullanabileceği fonksiyonları dışa açar; binary crate'ler kendi başlarına çalıştırılmak üzere tasarlanmıştır.

Bir binary sağlayan Rust projelerinin, _src/lib.rs_ dosyasında yaşayan mantığı çağıran düz bir _src/main.rs_ dosyasına sahip olmasının nedenlerinden biri budur. Bu yapıyı kullanarak integration test'ler, önemli işlevselliği kullanılabilir kılmak için `use` ile library crate'i test _edebilir_. Önemli işlevsellik çalışıyorsa, _src/main.rs_ dosyasındaki küçük miktardaki kod da çalışacaktır ve bu küçük miktardaki kodun test edilmesine gerek yoktur.

## Özet {#summary}

Rust'ın test özellikleri, kodun nasıl davranması gerektiğini belirtmenin bir yolunu sunar; böylece değişiklikler yapsanız bile kodun beklediğiniz gibi çalışmaya devam etmesini sağlarsınız. Unit test'ler bir library'nin farklı parçalarını ayrı ayrı çalıştırır ve özel uygulama ayrıntılarını test edebilir. Integration test'ler library'nin birçok parçasının birlikte doğru şekilde çalıştığını kontrol eder ve kodu harici kodun kullanacağı biçimde test etmek için library'nin public API'sini kullanır. Rust'ın tür sistemi ve sahiplik kuralları bazı hata türlerini önlemeye yardımcı olsa da, kodunuzun beklenen davranışıyla ilgili mantık hatalarını azaltmak için test'ler hâlâ önemlidir.

Haydi, bu bölümde ve önceki bölümlerde öğrendiğiniz bilgileri birleştirerek bir proje üzerinde çalışalım!

[paths]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
[separating-modules-into-files]: ch07-05-separating-modules-into-different-files.html
[alt-paths]: ch07-05-separating-modules-into-different-files.html#alternate-file-paths
