## `Result` ile Kurtarılabilir Hatalar {#recoverable-errors-with-result}

Çoğu hata, programın tamamen durmasını gerektirecek kadar ciddi değildir.
Bazen bir fonksiyon başarısız olduğunda, bu durum kolayca yorumlayıp yanıt
verebileceğiniz bir nedenden kaynaklanır. Örneğin, bir dosyayı açmaya çalışırsanız
ve dosya mevcut olmadığı için bu işlem başarısız olursa, süreci sonlandırmak
yerine dosyayı oluşturmak isteyebilirsiniz.

Bölüm 2'deki [“`Result` ile Olası Başarısızlığı Ele Alma”][handle_failure]<!--
ignore --> bölümünden hatırlayacağınız gibi, `Result` enum'u aşağıdaki gibi
`Ok` ve `Err` olmak üzere iki varyantla tanımlanmıştır:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`T` ve `E` generic tür parametreleridir: Generic'leri Bölüm 10'da daha
ayrıntılı ele alacağız. Şu an bilmeniz gereken, `T`'nin `Ok` varyantı içinde
başarı durumunda döndürülecek değerin türünü, `E`'nin ise `Err` varyantı içinde
başarısızlık durumunda döndürülecek hatanın türünü temsil ettiğidir. `Result` bu
generic tür parametrelerine sahip olduğundan, döndürmek istediğimiz başarı
değeri ve hata değeri farklı olabilecek birçok farklı durumda `Result` türünü ve
üzerinde tanımlı fonksiyonları kullanabiliriz.

Başarısız olabileceği için `Result` değeri döndüren bir fonksiyonu çağıralım.
Listing 9-3'te bir dosyayı açmaya çalışıyoruz.

<Listing number="9-3" file-name="src/main.rs" caption="Bir dosyayı açma">

```rust
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-03/src/main.rs}}
```

</Listing>

`File::open` fonksiyonunun dönüş türü bir `Result<T, E>`'dir. Generic parametre
`T`, `File::open` uygulaması tarafından başarı değerinin türü olan
`std::fs::File` ile doldurulmuştur; bu bir dosya tanıtıcısıdır. Hata değerinde
kullanılan `E` türü `std::io::Error`'dur. Bu dönüş türü, `File::open` çağrısının
başarılı olabileceğini ve okuyabileceğimiz veya yazabileceğimiz bir dosya
tanıtıcısı döndürebileceğini gösterir. Fonksiyon çağrısı aynı zamanda başarısız
da olabilir: Örneğin dosya mevcut olmayabilir veya dosyaya erişim iznimiz
olmayabilir. `File::open` fonksiyonunun bize başarılı mı yoksa başarısız mı
olduğunu söylemesi ve aynı zamanda bize ya dosya tanıtıcısını ya da hata
bilgisini vermesi gerekir. Bu bilgi tam olarak `Result` enum'unun ilettiği
şeydir.

`File::open` başarılı olduğunda `greeting_file_result` değişkenindeki değer, bir
dosya tanıtıcısı içeren bir `Ok` örneği olacaktır. Başarısız olduğunda ise
`greeting_file_result` değişkenindeki değer, oluşan hatanın türü hakkında daha
fazla bilgi içeren bir `Err` örneği olacaktır.

`File::open` tarafından döndürülen değere bağlı olarak farklı eylemlerde
bulunmak için Listing 9-3'teki koda ekleme yapmamız gerekir. Listing 9-4,
Bölüm 6'da ele aldığımız temel bir araç olan `match` ifadesini kullanarak
`Result`'u ele almanın bir yolunu gösterir.

<Listing number="9-4" file-name="src/main.rs" caption="Döndürülebilecek `Result` varyantlarını ele almak için bir `match` ifadesi kullanma">

```rust,should_panic
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-04/src/main.rs}}
```

</Listing>

`Option` enum'u gibi `Result` enum'unun ve varyantlarının da prelude tarafından
kapsama getirildiğini unutmayın; bu nedenle `match` kollarında `Ok` ve `Err`
varyantlarından önce `Result::` belirtmemize gerek yoktur.

Sonuç `Ok` olduğunda bu kod, `Ok` varyantının içindeki `file` değerini
döndürecek ve ardından bu dosya tanıtıcısı değerini `greeting_file`
değişkenine atayacağız. `match` sonrasında dosya tanıtıcısını okuma veya yazma
için kullanabiliriz.

`match`'in diğer kolu, `File::open`'dan bir `Err` değeri aldığımız durumu ele
alır. Bu örnekte `panic!` macro'sunu çağırmayı seçtik. Geçerli dizinimizde
_hello.txt_ adlı bir dosya yoksa ve bu kodu çalıştırırsak, `panic!`
macro'sundan aşağıdaki çıktıyı görürüz:

```console
{{#include ../listings/ch09-error-handling/listing-09-04/output.txt}}
```

Her zamanki gibi bu çıktı, tam olarak neyin yanlış gittiğini bize söyler.

### Farklı Hatalarla Eşleştirme {#matching-on-different-errors}

Listing 9-4'teki kod, `File::open` neden başarısız olursa olsun `panic!` yapacaktır. Ancak farklı başarısızlık nedenleri için farklı eylemler gerçekleştirmek istiyoruz. `File::open` dosya mevcut olmadığı için başarısız olduysa dosyayı oluşturmak ve yeni dosyanın handle'ını döndürmek istiyoruz. `File::open` başka herhangi bir nedenle başarısız olduysa—örneğin, dosyayı açma iznimiz yoksa—kodun yine de Listing 9-4'te olduğu gibi `panic!` yapmasını istiyoruz. Bunun için Listing 9-5'te gösterilen bir iç `match` ifadesi ekliyoruz.

<Listing number="9-5" file-name="src/main.rs" caption="Farklı hata türlerini farklı şekillerde ele alma">

<!-- ignore this test because otherwise it creates hello.txt which causes other
tests to fail lol -->

```rust,ignore
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-05/src/main.rs}}
```

</Listing>

`File::open` fonksiyonunun `Err` variant'ı içinde döndürdüğü değerin türü, standart kütüphane tarafından sağlanan bir struct olan `io::Error`'dur. Bu struct'ın, bir `io::ErrorKind` değeri almak için çağırabileceğimiz `kind` adlı bir metodu vardır. `io::ErrorKind` enum'u standart kütüphane tarafından sağlanır ve bir `io` işleminden kaynaklanabilecek farklı hata türlerini temsil eden variant'lara sahiptir. Kullanmak istediğimiz variant, açmaya çalıştığımız dosyanın henüz mevcut olmadığını belirten `ErrorKind::NotFound`'tur. Dolayısıyla `greeting_file_result` üzerinde eşleştirme yaparız, ancak aynı zamanda `error.kind()` üzerinde bir iç match'imiz de vardır.

İç match'te kontrol etmek istediğimiz koşul, `error.kind()` tarafından döndürülen değerin `ErrorKind` enum'unun `NotFound` variant'ı olup olmadığıdır. Eğer öyleyse, dosyayı `File::create` ile oluşturmayı deneriz. Ancak `File::create` de başarısız olabileceğinden, iç `match` ifadesinde ikinci bir kola ihtiyacımız vardır. Dosya oluşturulamadığında farklı bir hata mesajı yazdırılır. Dış `match`'in ikinci kolu aynı kalır; böylece program, eksik dosya hatası dışındaki her hatada panic yapar.

> #### `Result<T, E>` ile `match` Kullanmaya Alternatifler {#alternatives-to-using-match-with-resultt-e}
>
> Bu çok fazla `match`! `match` ifadesi çok kullanışlıdır ancak aynı zamanda oldukça temel bir yapıdır. 13. Bölüm'de, `Result<T, E>` üzerinde tanımlı birçok metotla birlikte kullanılan closure'ları öğreneceksiniz. Bu metotlar, kodunuzdaki `Result<T, E>` değerlerini ele alırken `match` kullanmaktan daha öz olabilir.
>
> Örneğin, Listing 9-5'te gösterilen aynı mantığı yazmanın başka bir yolu da bu sefer closure'ları ve `unwrap_or_else` metodunu kullanmaktır:
>
> <!-- CAN'T EXTRACT SEE https://github.com/rust-lang/mdBook/issues/1127 -->
>
> ```rust,ignore
> use std::fs::File;
> use std::io::ErrorKind;
>
> fn main() {
>     let greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
>         if error.kind() == ErrorKind::NotFound {
>             File::create("hello.txt").unwrap_or_else(|error| {
>                 panic!("Problem creating the file: {error:?}");
>             })
>         } else {
>             panic!("Problem opening the file: {error:?}");
>         }
>     });
> }
> ```
>
> Bu kod, Listing 9-5 ile aynı davranışa sahip olsa da herhangi bir `match` ifadesi içermez ve okunması daha temizdir. 13. Bölüm'ü okuduktan sonra bu örneğe geri dönün ve standart kütüphane belgelerinde `unwrap_or_else` metoduna bakın. Hatalarla uğraşırken bu metotlardan çok daha fazlası, devasa, iç içe geçmiş `match` ifadelerini sadeleştirebilir.

<!-- Old headings. Do not remove or links may break. -->

<a id="shortcuts-for-panic-on-error-unwrap-and-expect"></a>

#### Hata Durumunda Panik için Kısayollar {#shortcuts-for-panic-on-error}

`match` kullanmak yeterince iyi çalışır, ancak biraz ayrıntılı olabilir ve her zaman amacı iyi bir şekilde ifade etmez. `Result<T, E>` türü, çeşitli ve daha özel görevleri yerine getirmek için üzerinde tanımlanmış birçok yardımcı metoda sahiptir. `unwrap` metodu, Listing 9-4'te yazdığımız `match` ifadesi gibi uygulanmış bir kısayol metodudur. `Result` değeri `Ok` varyantıysa `unwrap`, `Ok` içindeki değeri döndürür. `Result` değeri `Err` varyantıysa `unwrap`, bizim için `panic!` macro'sunu çağırır. İşte `unwrap` metodunun iş başında olduğu bir örnek:

<Listing file-name="src/main.rs">

```rust,should_panic
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-04-unwrap/src/main.rs}}
```

</Listing>

Bu kodu bir _hello.txt_ dosyası olmadan çalıştırırsak, `unwrap` metodunun yaptığı `panic!` çağrısından gelen bir hata mesajı görürüz:

<!-- manual-regeneration
cd listings/ch09-error-handling/no-listing-04-unwrap
cargo run
copy and paste relevant text
-->

```text
thread 'main' panicked at src/main.rs:4:49:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Benzer şekilde, `expect` metodu da `panic!` hata mesajını seçmemize izin verir. `unwrap` yerine `expect` kullanmak ve iyi hata mesajları sağlamak, amacınızı iletmenize ve bir panic'in kaynağını izlemenizi kolaylaştırmaya yardımcı olabilir. `expect` metodunun sözdizimi şöyle görünür:

<Listing file-name="src/main.rs">

```rust,should_panic
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-05-expect/src/main.rs}}
```

</Listing>

`expect` metodunu `unwrap` ile aynı şekilde kullanırız: dosya handle'ını döndürmek ya da `panic!` macro'sunu çağırmak için. `expect` metodunun `panic!` çağrısında kullandığı hata mesajı, `unwrap` metodunun kullandığı varsayılan `panic!` mesajı yerine, `expect` metoduna ilettiğimiz parametre olur. Şöyle görünür:

<!-- manual-regeneration
cd listings/ch09-error-handling/no-listing-05-expect
cargo run
copy and paste relevant text
-->

```text
thread 'main' panicked at src/main.rs:5:10:
hello.txt should be included in this project: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Üretim kalitesindeki kodda, çoğu Rust geliştiricisi `unwrap` yerine `expect` metodunu seçer ve işlemin neden her zaman başarılı olması beklendiğine dair daha fazla bağlam verir. Bu şekilde, varsayımlarınızın bir gün yanlış olduğu kanıtlanırsa, hata ayıklamada kullanabileceğiniz daha fazla bilgiye sahip olursunuz.

### Hataları Yayma {#propagating-errors}

Bir fonksiyonun uygulaması başarısız olabilecek bir şey çağırdığında, hatayı fonksiyonun kendi içinde ele almak yerine, ne yapacağına karar verebilmesi için hatayı çağıran koda döndürebilirsiniz. Buna hatayı _yayma_ denir ve bu, hatanın nasıl ele alınması gerektiğini belirleyen daha fazla bilgiye veya mantığa sahip olabilecek çağıran koda daha fazla kontrol verir; zira çağıran kodun bağlamında sizin elinizde olanlardan daha fazlası mevcut olabilir.

Örneğin, Listing 9-6 bir dosyadan kullanıcı adı okuyan bir fonksiyonu gösterir. Dosya yoksa veya okunamıyorsa bu fonksiyon söz konusu hataları, kendisini çağıran koda döndürecektir.

<Listing number="9-6" file-name="src/main.rs" caption="`match` kullanarak hataları çağıran koda döndüren bir fonksiyon">

<!-- Deliberately not using rustdoc_include here; the `main` function in the
file panics. We do want to include it for reader experimentation purposes, but
don't want to include it for rustdoc testing purposes. -->

```rust
{{#include ../listings/ch09-error-handling/listing-09-06/src/main.rs:here}}
```

</Listing>

Bu fonksiyon çok daha kısa bir şekilde yazılabilir, ancak hata yönetimini keşfetmek için işin çoğunu elle yaparak başlayacağız; sonunda daha kısa yolu göstereceğiz. Önce fonksiyonun dönüş türüne bakalım: `Result<String, io::Error>`. Bu, fonksiyonun `Result<T, E>` türünde bir değer döndürdüğü anlamına gelir; burada generic parametre `T`, somut `String` türüyle, generic tür `E` ise somut `io::Error` türüyle doldurulmuştur.

Bu fonksiyon herhangi bir sorun olmadan başarılı olursa, bu fonksiyonu çağıran kod bir `String` tutan bir `Ok` değeri alacaktır—yani bu fonksiyonun dosyadan okuduğu `username`. Bu fonksiyon herhangi bir sorunla karşılaşırsa, çağıran kod sorunların ne olduğuna dair daha fazla bilgi içeren bir `io::Error` örneği tutan bir `Err` değeri alacaktır. Bu fonksiyonun dönüş türü olarak `io::Error` seçtik, çünkü bu fonksiyonun gövdesinde çağırdığımız ve başarısız olabilecek iki işlemden—`File::open` fonksiyonu ve `read_to_string` metodu—dönen hata değerinin türü tam olarak budur.

Fonksiyonun gövdesi `File::open` fonksiyonunu çağırarak başlar. Ardından, Listing 9-4’teki `match`’e benzer bir `match` ile `Result` değerini ele alırız. `File::open` başarılı olursa, `file` desen değişkenindeki dosya tutamacı, mutable `username_file` değişkenindeki değer olur ve fonksiyon devam eder. `Err` durumunda ise `panic!` çağırmak yerine, fonksiyondan tamamen erken çıkmak ve `File::open`’dan gelen, artık `e` desen değişkeninde bulunan hata değerini bu fonksiyonun hata değeri olarak çağıran koda geri iletmek için `return` anahtar kelimesini kullanırız.

Dolayısıyla, `username_file` içinde bir dosya tutamacımız varsa, fonksiyon ardından `username` değişkeninde yeni bir `String` oluşturur ve dosyanın içeriğini `username` içine okumak için `username_file` içindeki dosya tutamacı üzerinde `read_to_string` metodunu çağırır. `File::open` başarılı olsa bile `read_to_string` metodu da başarısız olabileceği için bir `Result` döndürür. Bu nedenle, bu `Result`’ı ele almak için başka bir `match`’e ihtiyacımız vardır: `read_to_string` başarılı olursa fonksiyonumuz başarılı olmuş olur ve artık `username` içinde bulunan dosyadaki kullanıcı adını bir `Ok` içine sararak döndürürüz. `read_to_string` başarısız olursa, `File::open`’ın dönüş değerini ele alan `match`’te hata değerini döndürdüğümüz şekilde hata değerini döndürürüz. Ancak bu, fonksiyondaki son ifade olduğu için açıkça `return` yazmamıza gerek yoktur.

Bu kodu çağıran kod da ardından ya bir kullanıcı adı içeren bir `Ok` değeri ya da bir `io::Error` içeren bir `Err` değeri alarak bunları ele alacaktır. Bu değerlerle ne yapılacağına karar vermek çağıran koda kalmıştır. Çağıran kod bir `Err` değeri alırsa, örneğin `panic!` çağırıp programı çökertebilir, varsayılan bir kullanıcı adı kullanabilir ya da kullanıcı adını bir dosya dışında başka bir yerden arayabilir. Çağıran kodun gerçekte ne yapmaya çalıştığına dair yeterli bilgimiz yok, bu yüzden tüm başarı veya hata bilgisini uygun şekilde ele alması için yukarıya doğru yayarız.

Hataları yayma kalıbı Rust’ta o kadar yaygındır ki Rust, bunu kolaylaştırmak için soru işareti operatörü `?` sunar.

<!-- Old headings. Do not remove or links may break. -->

<a id="a-shortcut-for-propagating-errors-the--operator"></a>

#### `?` Operatörü Kısayolu {#the--operator-shortcut}

Listing 9-7, Listing 9-6'dakiyle aynı işlevselliğe sahip bir `read_username_from_file` uygulamasını gösterir, ancak bu uygulama `?` operatörünü kullanır.

<Listing number="9-7" file-name="src/main.rs" caption="`?` operatörünü kullanarak çağıran koda hata döndüren bir fonksiyon">

<!-- Deliberately not using rustdoc_include here; the `main` function in the
file panics. We do want to include it for reader experimentation purposes, but
don't want to include it for rustdoc testing purposes. -->

```rust
{{#include ../listings/ch09-error-handling/listing-09-07/src/main.rs:here}}
```

</Listing>

Bir `Result` değerinden sonra yerleştirilen `?`, Listing 9-6'da `Result` değerlerini işlemek için tanımladığımız `match` ifadeleriyle neredeyse aynı şekilde çalışacak biçimde tanımlanmıştır. `Result` değeri bir `Ok` ise, `Ok` içindeki değer bu ifadeden döndürülür ve program devam eder. Değer bir `Err` ise, `Err` sanki `return` anahtar kelimesini kullanmışız gibi tüm fonksiyondan döndürülür; böylece hata değeri çağıran koda yayılır.

Listing 9-6'daki `match` ifadesinin yaptığı şey ile `?` operatörünün yaptığı şey arasında bir fark vardır: Üzerinde `?` operatörü çağrılan hata değerleri, standart kütüphanedeki `From` trait'inde tanımlanan ve bir türdeki değerleri diğerine dönüştürmek için kullanılan `from` fonksiyonundan geçer. `?` operatörü `from` fonksiyonunu çağırdığında, alınan hata türü geçerli fonksiyonun dönüş türünde tanımlanan hata türüne dönüştürülür. Bu, bir fonksiyonun başarısız olabileceği tüm durumları temsil etmek üzere tek bir hata türü döndürdüğünde kullanışlıdır; parçalar birçok farklı nedenden dolayı başarısız olsa bile.

Örneğin, Listing 9-7'deki `read_username_from_file` fonksiyonunu, tanımladığımız `OurError` adlı özel bir hata türü döndürecek şekilde değiştirebiliriz. Bir `io::Error`'dan `OurError` örneği oluşturmak için `impl From<io::Error> for OurError` da tanımlarsak, `read_username_from_file` gövdesindeki `?` operatörü çağrıları `from`'u çağırır ve fonksiyona daha fazla kod eklemeye gerek kalmadan hata türlerini dönüştürür.

Listing 9-7 bağlamında, `File::open` çağrısının sonundaki `?`, bir `Ok` içindeki değeri `username_file` değişkenine döndürür. Bir hata oluşursa, `?` operatörü tüm fonksiyondan erken döner ve herhangi bir `Err` değerini çağıran koda verir. Aynı şey `read_to_string` çağrısının sonundaki `?` için de geçerlidir.

`?` operatörü çok fazla boilerplate'i ortadan kaldırır ve bu fonksiyonun uygulamasını basitleştirir. Bu kodu, Listing 9-8'de gösterildiği gibi `?`'den hemen sonra metot çağrılarını zincirleyerek daha da kısaltabiliriz.

<Listing number="9-8" file-name="src/main.rs" caption="`?` operatöründen sonra metot çağrılarını zincirleme">

<!-- Deliberately not using rustdoc_include here; the `main` function in the
file panics. We do want to include it for reader experimentation purposes, but
don't want to include it for rustdoc testing purposes. -->

```rust
{{#include ../listings/ch09-error-handling/listing-09-08/src/main.rs:here}}
```

</Listing>

`username` içindeki yeni `String` oluşturmayı fonksiyonun başına taşıdık; o kısım değişmedi. `username_file` değişkeni oluşturmak yerine, `read_to_string` çağrısını doğrudan `File::open("hello.txt")?` sonucuna zincirledik. `read_to_string` çağrısının sonunda hâlâ bir `?` var ve hem `File::open` hem de `read_to_string` başarılı olduğunda hata döndürmek yerine `username` içeren bir `Ok` değeri döndürüyoruz. İşlevsellik yine Listing 9-6 ve Listing 9-7'dekiyle aynıdır; bu yalnızca onu yazmanın farklı ve daha ergonomik bir yoludur.

Listing 9-9, `fs::read_to_string` kullanarak bunu daha da kısaltmanın bir yolunu gösterir.

<Listing number="9-9" file-name="src/main.rs" caption="Dosyayı açıp sonra okumak yerine `fs::read_to_string` kullanma">

<!-- Deliberately not using rustdoc_include here; the `main` function in the
file panics. We do want to include it for reader experimentation purposes, but
don't want to include it for rustdoc testing purposes. -->

```rust
{{#include ../listings/ch09-error-handling/listing-09-09/src/main.rs:here}}
```

</Listing>

Bir dosyayı string'e okumak oldukça yaygın bir işlemdir, bu nedenle standart kütüphane dosyayı açan, yeni bir `String` oluşturan, dosyanın içeriğini okuyan, içeriği o `String`'e koyan ve onu döndüren kullanışlı `fs::read_to_string` fonksiyonunu sağlar. Elbette, `fs::read_to_string` kullanmak tüm hata yönetimini açıklama fırsatı vermiyor, bu yüzden ilk önce uzun yoldan yaptık.

<!-- Old headings. Do not remove or links may break. -->

<a id="where-the--operator-can-be-used"></a>

#### `?` Operatörünü Nerede Kullanmalısınız {#where-to-use-the--operator}

`?` operatörü yalnızca dönüş türü, `?` ile kullanıldığı değerle uyumlu olan fonksiyonlarda kullanılabilir. Bunun nedeni, `?` operatörünün, Listing 9-6'da tanımladığımız `match` ifadesiyle aynı şekilde, bir değeri fonksiyondan erken döndürme işlemini gerçekleştirecek şekilde tanımlanmış olmasıdır. Listing 9-6'da `match`, bir `Result` değeri kullanıyordu ve erken dönüş kolu bir `Err(e)` değeri döndürüyordu. Bu `return` ile uyumlu olabilmesi için fonksiyonun dönüş türünün bir `Result` olması gerekir.

Listing 9-10'da, `?` operatörünü, dönüş türü `?` ile kullandığımız değerin türüyle uyumsuz olan bir `main` fonksiyonunda kullandığımızda alacağımız hataya bakalım.

<Listing number="9-10" file-name="src/main.rs" caption="`()` döndüren `main` fonksiyonunda `?` kullanmaya çalışmak derlenmeyecektir.">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-10/src/main.rs}}
```

</Listing>

Bu kod, başarısız olabilecek bir dosya açar. `?` operatörü, `File::open` tarafından döndürülen `Result` değerini takip eder, ancak bu `main` fonksiyonunun dönüş türü `Result` değil `()`'dur. Bu kodu derlediğimizde aşağıdaki hata mesajını alırız:

```console
{{#include ../listings/ch09-error-handling/listing-09-10/output.txt}}
```

Bu hata, `?` operatörünü yalnızca `Result`, `Option` veya `FromResidual` uygulayan başka bir tür döndüren bir fonksiyonda kullanmamıza izin verildiğini gösterir.

Hatayı düzeltmek için iki seçeneğiniz vardır. Bir seçenek, bunu engelleyen bir kısıtlamanız yoksa, fonksiyonunuzun dönüş türünü `?` operatörünü kullandığınız değerle uyumlu olacak şekilde değiştirmektir. Diğer seçenek ise `Result<T, E>` değerini uygun gördüğünüz şekilde işlemek için bir `match` veya `Result<T, E>` yöntemlerinden birini kullanmaktır.

Hata mesajı ayrıca `?` operatörünün `Option<T>` değerleriyle de kullanılabileceğinden bahsediyordu. `Result` üzerinde `?` kullanmada olduğu gibi, `Option` üzerinde de `?` operatörünü yalnızca bir `Option` döndüren fonksiyonda kullanabilirsiniz. `?` operatörünün bir `Option<T>` üzerinde çağrıldığındaki davranışı, bir `Result<T, E>` üzerinde çağrıldığındaki davranışına benzer: Değer `None` ise, `None` o noktada fonksiyondan erken döndürülür. Değer `Some` ise, `Some` içindeki değer ifadenin sonuç değeri olur ve fonksiyon devam eder. Listing 9-11, verilen metindeki ilk satırın son karakterini bulan bir fonksiyon örneği içerir.

<Listing number="9-11" caption="`Option<T>` değeri üzerinde `?` operatörünü kullanma">

```rust
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-11/src/main.rs:here}}
```

</Listing>

Bu fonksiyon `Option<char>` döndürür, çünkü orada bir karakter olabilir ama olmaması da mümkündür. Bu kod, `text` string slice argümanını alır ve üzerinde, string'deki satırlar üzerinde bir iterator döndüren `lines` yöntemini çağırır. Bu fonksiyon ilk satırı incelemek istediğinden, iterator'den ilk değeri almak için iterator üzerinde `next` çağırır. `text` boş string ise, `next` çağrısı `None` döndürür; bu durumda `?` kullanarak dururuz ve `last_char_of_first_line` fonksiyonundan `None` döneriz. `text` boş string değilse, `next`, `text` içindeki ilk satırın bir string slice'ını içeren bir `Some` değeri döndürür.

`?`, string slice'ını çıkarır ve karakterlerinin bir iterator'ünü almak için bu string slice üzerinde `chars` çağırabiliriz. Bu ilk satırdaki son karakterle ilgilendiğimizden, iterator'deki son öğeyi döndürmek için `last` çağırırız. Bu bir `Option`'dır, çünkü ilk satırın boş string olması mümkündür; örneğin `text` boş bir satırla başlayıp diğer satırlarda karakterler içeriyorsa, `"\nhi"` örneğindeki gibi. Ancak ilk satırda bir son karakter varsa, bu `Some` varyantında döndürülür. Ortadaki `?` operatörü, bu mantığı ifade etmemiz için özlü bir yol sunar ve fonksiyonu tek satırda uygulamamıza izin verir. `Option` üzerinde `?` operatörünü kullanamazsak, bu mantığı daha fazla yöntem çağrısı veya bir `match` ifadesi kullanarak uygulamak zorunda kalırdık.

Bir `Result` döndüren fonksiyonda `Result` üzerinde `?` operatörünü kullanabileceğinizi ve bir `Option` döndüren fonksiyonda `Option` üzerinde `?` operatörünü kullanabileceğinizi, ancak bunları karıştıramayacağınızı unutmayın. `?` operatörü bir `Result`'ı otomatik olarak bir `Option`'a dönüştürmez veya tersini yapmaz; bu durumlarda dönüşümü açıkça yapmak için `Result` üzerindeki `ok` yöntemi veya `Option` üzerindeki `ok_or` yöntemi gibi yöntemleri kullanabilirsiniz.

Şimdiye kadar kullandığımız tüm `main` fonksiyonları `()` döndürür. `main` fonksiyonu özeldir, çünkü çalıştırılabilir bir programın giriş ve çıkış noktasıdır ve programın beklendiği gibi davranması için dönüş türünün ne olabileceğine dair kısıtlamalar vardır.

Neyse ki `main` aynı zamanda bir `Result<(), E>` döndürebilir. Listing 9-12, Listing 9-10'daki kodu içerir, ancak `main`'in dönüş türünü `Result<(), Box<dyn Error>>` olarak değiştirdik ve sona bir `Ok(())` dönüş değeri ekledik. Bu kod artık derlenecektir.

<Listing number="9-12" file-name="src/main.rs" caption="`main`'i `Result<(), E>` döndürecek şekilde değiştirmek, `Result` değerleri üzerinde `?` operatörünün kullanılmasına izin verir.">

```rust,ignore
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-12/src/main.rs}}
```

</Listing>

`Box<dyn Error>` türü bir trait object'tir; bundan 18. Bölüm'de [“Paylaşılan Davranış Üzerinde Soyutlama İçin Trait Object'leri Kullanma”][trait-objects]<!-- ignore --> başlığında bahsedeceğiz. Şimdilik `Box<dyn Error>` ifadesini “her türlü hata” olarak okuyabilirsiniz. Hata türü `Box<dyn Error>` olan bir `main` fonksiyonunda bir `Result` değeri üzerinde `?` kullanılmasına izin verilir, çünkü bu herhangi bir `Err` değerinin erken döndürülmesine izin verir. Bu `main` fonksiyonunun gövdesi yalnızca `std::io::Error` türünde hatalar döndürse bile, `Box<dyn Error>` belirtilerek bu imza, `main`'in gövdesine başka hatalar döndüren daha fazla kod eklense bile doğru olmaya devam edecektir.

Bir `main` fonksiyonu `Result<(), E>` döndürdüğünde, `main` `Ok(())` döndürürse çalıştırılabilir program `0` değeriyle çıkar ve `main` bir `Err` değeri döndürürse sıfır olmayan bir değerle çıkar. C ile yazılmış çalıştırılabilir programlar çıkarken tamsayı döndürür: Başarıyla çıkan programlar `0` tamsayısını döndürür ve hata veren programlar `0` dışında bir tamsayı döndürür. Rust da bu geleneğe uyumlu olmak için çalıştırılabilir programlardan tamsayı döndürür.

`main` fonksiyonu, bir `ExitCode` döndüren `report` fonksiyonunu içeren [`std::process::Termination` trait'ini][termination]<!-- ignore --> uygulayan herhangi bir tür döndürebilir. Kendi türleriniz için `Termination` trait'ini uygulama hakkında daha fazla bilgi için standart kütüphane belgelerine başvurun.

Şimdi `panic!` çağırma veya `Result` döndürme ayrıntılarını tartıştığımıza göre, hangi durumda hangisinin kullanılmasının uygun olduğuna nasıl karar verileceği konusuna dönelim.

[handle_failure]: ch02-00-guessing-game-tutorial.html#handling-potential-failure-with-result
[trait-objects]: ch18-02-trait-objects.html#using-trait-objects-to-abstract-over-shared-behavior
[termination]: ../std/process/trait.Termination.html
