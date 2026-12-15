## Modülerliği ve Hata Yönetimini İyileştirmek İçin Refactoring {#refactoring-to-improve-modularity-and-error-handling}

Programımızı iyileştirmek için programın yapısıyla ve olası hataları ele alış biçimiyle ilgili dört sorunu düzelteceğiz. İlk olarak, `main` fonksiyonumuz artık iki görev yürütüyor: Argümanları ayrıştırıyor ve dosyaları okuyor. Programımız büyüdükçe `main` fonksiyonunun üstlendiği ayrı görevlerin sayısı da artacak. Bir fonksiyon daha fazla sorumluluk kazandıkça hakkında akıl yürütmek zorlaşır, test etmek güçleşir ve parçalarından birini bozmadan değiştirmek daha da zor hâle gelir. İşlevselliği, her fonksiyonun tek bir görevden sorumlu olacağı şekilde ayırmak en iyisidir.

Bu sorun ikinci sorunla da bağlantılıdır: `query` ve `file_path` programımızın yapılandırma değişkenleri olsa da `contents` gibi değişkenler programın mantığını yürütmek için kullanılır. `main` uzadıkça kapsama getirmemiz gereken değişken sayısı artar; kapsamda ne kadar çok değişken varsa her birinin amacını takip etmek o kadar zorlaşır. Amaçlarını netleştirmek için yapılandırma değişkenlerini tek bir yapı içinde gruplamak en iyisidir.

Üçüncü sorun, dosyayı okuma başarısız olduğunda bir hata mesajı yazdırmak için `expect` kullanmamız, ancak bu hata mesajının yalnızca `Should have been able to read the file` yazdırmasıdır. Bir dosyayı okumak çeşitli şekillerde başarısız olabilir: Örneğin dosya eksik olabilir ya da onu açma iznimiz olmayabilir. Şu anda durum ne olursa olsun her şey için aynı hata mesajını yazdırıyoruz; bu da kullanıcıya hiçbir bilgi vermez!

Dördüncü olarak, bir hatayı ele almak için `expect` kullanıyoruz ve kullanıcı programımızı yeterli sayıda argüman belirtmeden çalıştırırsa Rust'tan sorunu net biçimde açıklamayan bir `index out of bounds` hatası alır. Tüm hata yönetimi kodunun tek bir yerde olması en iyisi olurdu; böylece gelecekteki bakımcılar, hata yönetimi mantığının değişmesi gerekirse yalnızca tek bir yere bakmak zorunda kalırdı. Tüm hata yönetimi kodunu tek bir yerde toplamak, son kullanıcılarımız için anlamlı olacak mesajlar yazdırdığımızdan da emin olmamızı sağlar.

Bu dört sorunu projemizi refactor ederek ele alalım.

<!-- Old headings. Do not remove or links may break. -->

<a id="separation-of-concerns-for-binary-projects"></a>

### Binary Projelerde Sorumlulukları Ayırma {#separating-concerns-in-binary-projects}

Birden çok görevin sorumluluğunu `main` fonksiyonuna dağıtma gibi organizasyonel sorun, birçok binary projede yaygındır. Bunun sonucu olarak birçok Rust programcısı, `main` fonksiyonu büyümeye başladığında bir binary programın ayrı sorumluluklarını bölmeyi faydalı bulur. Bu süreç şu adımlardan oluşur:

- Programınızı bir _main.rs_ dosyası ve bir _lib.rs_ dosyasına bölün ve programınızın mantığını _lib.rs_ içine taşıyın.
- Komut satırı ayrıştırma mantığınız küçük olduğu sürece `main` fonksiyonunda kalabilir.
- Komut satırı ayrıştırma mantığı karmaşıklaşmaya başladığında, onu `main` fonksiyonundan çıkarıp başka fonksiyonlara veya türlere taşıyın.

Bu süreçten sonra `main` fonksiyonunda kalan sorumluluklar aşağıdakilerle sınırlı olmalıdır:

- Komut satırı ayrıştırma mantığını argüman değerleriyle çağırmak
- Diğer tüm yapılandırmaları kurmak
- _lib.rs_ içindeki bir `run` fonksiyonunu çağırmak
- `run` bir hata döndürürse hatayı ele almak

Bu desen, sorumlulukları ayırmayla ilgilidir: _main.rs_ programı çalıştırmayı, _lib.rs_ ise eldeki görevin tüm mantığını ele alır. `main` fonksiyonunu doğrudan test edemediğiniz için bu yapı, programınızın tüm mantığını `main` fonksiyonundan dışarı taşıyarak test etmenizi sağlar. `main` fonksiyonunda kalan kod, doğruluğunu okuyarak doğrulayabileceğiniz kadar küçük olacaktır. Programımızı bu süreci izleyerek yeniden düzenleyelim.

#### Argüman Ayrıştırıcıyı Çıkarma {#extracting-the-argument-parser}

Argüman ayrıştırma işlevselliğini, `main` fonksiyonunun çağıracağı bir fonksiyona ayıracağız. Listing 12-5, _src/main.rs_ içinde tanımlayacağımız `parse_config` adlı yeni bir fonksiyonu çağıran `main` fonksiyonunun yeni başlangıcını gösterir.

<Listing number="12-5" file-name="src/main.rs" caption="`main` içinden bir `parse_config` fonksiyonu çıkarma">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-05/src/main.rs:here}}
```

</Listing>

Komut satırı argümanlarını hâlâ bir vektöre topluyoruz, ancak `main` fonksiyonu içinde indeks 1'deki argüman değerini `query` değişkenine ve indeks 2'deki argüman değerini `file_path` değişkenine atamak yerine, vektörün tamamını `parse_config` fonksiyonuna geçiriyoruz. `parse_config` fonksiyonu daha sonra hangi argümanın hangi değişkene ait olduğunu belirleyen mantığı barındırır ve değerleri `main` fonksiyonuna geri döndürür. `query` ve `file_path` değişkenlerini hâlâ `main` içinde oluşturuyoruz, ancak `main` artık komut satırı argümanlarının ve değişkenlerin birbirine nasıl karşılık geldiğini belirleme sorumluluğunu taşımıyor.

Bu yeniden düzenleme küçük programımız için aşırıya kaçmış gibi görünebilir, ancak küçük ve kademeli adımlarla refaktör yapıyoruz. Bu değişikliği yaptıktan sonra, argüman ayrıştırmanın hâlâ çalıştığını doğrulamak için programı yeniden çalıştırın. İlerlemenizi sık sık kontrol etmek, sorunlar ortaya çıktığında nedenini belirlemenize yardımcı olması açısından faydalıdır.

#### Yapılandırma Değerlerini Gruplama {#grouping-configuration-values}

`parse_config` fonksiyonunu daha da iyileştirmek için bir küçük adım daha atabiliriz. Şu anda bir tuple döndürüyoruz, ancak hemen ardından bu tuple'ı yeniden ayrı parçalara ayırıyoruz. Bu, henüz doğru soyutlamaya sahip olmadığımızın bir işaretidir.

İyileştirme için alan olduğunu gösteren bir başka gösterge de `parse_config` içindeki `config` kısmıdır; bu, döndürdüğümüz iki değerin ilişkili olduğunu ve her ikisinin de tek bir yapılandırma değerinin parçası olduğunu ima eder. Şu anda bu anlamı, iki değeri bir tuple içinde gruplamak dışında veri yapısında iletmiyoruz; bunun yerine iki değeri tek bir struct içine koyup struct alanlarının her birine anlamlı bir ad vereceğiz. Böyle yapmak, bu kodu ileride bakımını yapacak kişilerin farklı değerlerin birbiriyle nasıl ilişkili olduğunu ve amaçlarının ne olduğunu anlamasını kolaylaştıracaktır.

Listing 12-6, `parse_config` fonksiyonundaki iyileştirmeleri gösterir.

<Listing number="12-6" file-name="src/main.rs" caption="`parse_config` fonksiyonunu bir `Config` struct örneği döndürecek şekilde yeniden düzenleme">

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-06/src/main.rs:here}}
```

</Listing>

`query` ve `file_path` adlı alanlara sahip olacak şekilde tanımlanmış `Config` adında bir struct ekledik. `parse_config` fonksiyonunun imzası artık bir `Config` değeri döndürdüğünü belirtiyor. `parse_config` gövdesinde, eskiden `args` içindeki `String` değerlerine referans veren string slice'ları döndürdüğümüz yerde, artık `Config`'in sahipli `String` değerleri içermesini tanımlıyoruz. `main` içindeki `args` değişkeni, argüman değerlerinin sahibidir ve `parse_config` fonksiyonunun yalnızca bunları ödünç almasına izin verir; bu da `Config` `args` içindeki değerlerin sahipliğini almaya çalışsaydı Rust'ın ödünç alma kurallarını ihlal edeceğimiz anlamına gelir.

`String` verisini yönetmenin birkaç yolu vardır; en kolayı, ancak bir bakıma verimsiz olan yol, değerler üzerinde `clone` metodunu çağırmaktır. Bu, `Config` örneğinin sahip olacağı verinin tam bir kopyasını oluşturur; bu da string verisine bir referans saklamaktan daha fazla zaman ve bellek harcar. Ancak veriyi klonlamak kodumuzu da çok basit hale getirir, çünkü referansların lifetime'larını yönetmek zorunda kalmayız; bu durumda, biraz performanstan vazgeçip basitlik kazanmak değerli bir ödünleşimdir.

> ### `clone` Kullanmanın Ödünleşimleri {#the-trade-offs-of-using-clone}
>
> Pek çok Rustacean arasında, çalışma zamanı maliyeti nedeniyle sahiplik sorunlarını çözmek için `clone` kullanmaktan kaçınma eğilimi vardır.
> [13. Bölüm][ch13]<!-- ignore --> bölümünde, bu tür bir durumda daha verimli yöntemleri nasıl kullanacağınızı öğreneceksiniz. Ancak şimdilik, ilerlemeye devam etmek için birkaç string'i kopyalamak sorun değil, çünkü bu kopyaları yalnızca bir kez oluşturacaksınız ve dosya yolunuz ile sorgu string'iniz çok küçük. İlk denemede kodu aşırı optimize etmeye çalışmaktan ziyade, biraz verimsiz de olsa çalışan bir programa sahip olmak daha iyidir. Rust'ta daha deneyimli hale geldikçe, en verimli çözümle başlamak daha kolay olacaktır, ancak şimdilik `clone` çağırmak tamamen kabul edilebilir.

`main` fonksiyonunu, `parse_config` tarafından döndürülen `Config` örneğini `config` adlı bir değişkene yerleştirecek şekilde güncelledik ve önceden ayrı `query` ve `file_path` değişkenlerini kullanan kodu da artık bunun yerine `Config` struct'ındaki alanları kullanacak şekilde güncelledik.

Artık kodumuz, `query` ve `file_path` değerlerinin ilişkili olduğunu ve amaçlarının programın nasıl çalışacağını yapılandırmak olduğunu daha açık bir şekilde ifade ediyor. Bu değerleri kullanan herhangi bir kod, onları `config` örneğinde, amaçlarına göre adlandırılmış alanlarda bulacağını bilir.

#### `Config` için Bir Constructor Oluşturma {#creating-a-constructor-for-config}

Şimdiye kadar, komut satırı argümanlarını ayrıştırmaktan sorumlu mantığı `main`'den çıkarıp `parse_config` fonksiyonuna yerleştirdik. Bunu yapmak, `query` ve `file_path` değerlerinin birbiriyle ilişkili olduğunu görmemize yardımcı oldu ve bu ilişki kodumuzda da aktarılmalıydı. Ardından `query` ile `file_path`'in ilişkili amacını adlandırmak ve bu değerlerin adlarını `parse_config` fonksiyonundan struct alan adları olarak döndürebilmek için bir `Config` struct'ı ekledik.

Dolayısıyla, artık `parse_config` fonksiyonunun amacı bir `Config` örneği oluşturmak olduğuna göre, `parse_config`'i düz bir fonksiyondan `Config` struct'ıyla ilişkili `new` adlı bir fonksiyona dönüştürebiliriz. Bu değişikliği yapmak kodu daha idiomatik hale getirecektir. Standart kütüphanedeki türlerin, örneğin `String`'in örneklerini `String::new` çağırarak oluşturabiliriz. Benzer şekilde, `parse_config`'i `Config` ile ilişkili bir `new` fonksiyonuna dönüştürerek `Config` örneklerini `Config::new` çağırarak oluşturabileceğiz. Listing 12-7 yapmamız gereken değişiklikleri gösteriyor.

<Listing number="12-7" file-name="src/main.rs" caption="`parse_config`'i `Config::new`'e dönüştürme">

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-07/src/main.rs:here}}
```

</Listing>

`main` içinde `parse_config` çağırdığımız yeri `Config::new` çağıracak şekilde güncelledik. `parse_config`'in adını `new` olarak değiştirdik ve onu, `new` fonksiyonunu `Config` ile ilişkilendiren bir `impl` bloğunun içine taşıdık. Çalıştığından emin olmak için bu kodu yeniden derlemeyi deneyin.

### Hata Yönetimini Düzeltme {#fixing-the-error-handling}

Şimdi hata yönetimimizi düzeltmeye çalışacağız. Hatırlayın ki `args` vector'ündeki değerlere 1 veya 2 indeksinden erişmeye çalışmak, vector üç öğeden az öğe içeriyorsa programın panic'e girmesine neden olur. Programı herhangi bir argüman olmadan çalıştırmayı deneyin; şu şekilde görünecektir:

```console
{{#include ../listings/ch12-an-io-project/listing-12-07/output.txt}}
```

`index out of bounds: the len is 1 but the index is 1` satırı, programcılara yönelik bir hata mesajıdır. Son kullanıcılarımızın bunun yerine ne yapmaları gerektiğini anlamalarına yardımcı olmaz. Bunu şimdi düzeltelim.

#### Hata Mesajını İyileştirme {#improving-the-error-message}

Listing 12-8'de, `new` fonksiyonuna, 1 ve 2 indekslerine erişmeden önce slice'ın yeterince uzun olup olmadığını doğrulayan bir kontrol ekliyoruz. Slice yeterince uzun değilse, program panic'e girer ve daha iyi bir hata mesajı görüntüler.

<Listing number="12-8" file-name="src/main.rs" caption="Argüman sayısı için kontrol ekleme">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-08/src/main.rs:here}}
```

</Listing>

Bu kod, [Listing 9-13'te yazdığımız `Guess::new` fonksiyonuna][ch9-custom-types]<!-- ignore --> benzer; orada `value` argümanı geçerli değerler aralığının dışında olduğunda `panic!` çağırmıştık. Burada bir değer aralığını kontrol etmek yerine, `args` uzunluğunun en az `3` olduğunu kontrol ediyoruz ve fonksiyonun geri kalanı bu koşulun sağlandığı varsayımıyla çalışabilir. `args` üç öğeden az öğeye sahipse, bu koşul `true` olur ve programı hemen sonlandırmak için `panic!` macro'sunu çağırırız.

`new` içindeki bu birkaç ek kod satırıyla, hatanın şimdi nasıl göründüğünü görmek için programı tekrar herhangi bir argüman olmadan çalıştıralım:

```console
{{#include ../listings/ch12-an-io-project/listing-12-08/output.txt}}
```

Bu çıktı daha iyi: Artık makul bir hata mesajımız var. Ancak kullanıcılarımıza vermek istemediğimiz gereksiz bilgiler de var. Belki de Listing 9-13'te kullandığımız teknik burada kullanmak için en iyisi değildir: `panic!` çağrısı, [9. Bölüm'de tartışıldığı gibi][ch9-error-guidelines]<!-- ignore --> bir kullanım sorunundan ziyade bir programlama sorunu için daha uygundur. Bunun yerine, 9. Bölüm'de öğrendiğiniz diğer tekniği kullanacağız—başarıyı ya da bir hatayı belirten [bir `Result` döndürme][ch9-result]<!-- ignore -->.

<!-- Old headings. Do not remove or links may break. -->

<a id="returning-a-result-from-new-instead-of-calling-panic"></a>

#### `panic!` Çağırmak Yerine `Result` Döndürmek {#returning-a-result-instead-of-calling-panic}

Bunun yerine, başarılı durumda bir `Config` örneği içeren ve hata durumunda sorunu açıklayan bir `Result` değeri döndürebiliriz. Ayrıca fonksiyonun adını `new` yerine `build` olarak değiştireceğiz çünkü birçok programcı `new` fonksiyonlarının asla başarısız olmamasını bekler. `Config::build`, `main` ile iletişim kurarken bir sorun olduğunu belirtmek için `Result` türünü kullanabiliriz. Ardından, `main` fonksiyonunu, kullanıcılarımız için `Err` varyantını daha pratik bir hataya dönüştürecek şekilde değiştirebiliriz; bu sayede `panic!` çağrısının yol açtığı `thread 'main'` ve `RUST_BACKTRACE` hakkındaki çevreleyen metne ihtiyaç kalmaz.

Listing 12-9, artık `Config::build` olarak adlandırdığımız fonksiyonun dönüş değerinde yapmamız gereken değişiklikleri ve fonksiyonun `Result` döndürmesi için gereken gövdesini gösterir. Bunun, `main` fonksiyonunu da güncelleyene kadar derlenmeyeceğini unutmayın; bunu bir sonraki listing'de yapacağız.

<Listing number="12-9" file-name="src/main.rs" caption="`Config::build` fonksiyonundan `Result` döndürme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-09/src/main.rs:here}}
```

</Listing>

`build` fonksiyonumuz, başarılı durumda bir `Config` örneği ve hata durumunda bir string literal içeren bir `Result` döndürür. Hata değerlerimiz her zaman `'static` lifetime'a sahip string literal'ler olacaktır.

Fonksiyonun gövdesinde iki değişiklik yaptık: Kullanıcı yeterli sayıda argüman geçmediğinde `panic!` çağırmak yerine artık bir `Err` değeri döndürüyoruz ve `Config` dönüş değerini bir `Ok` içine sardık. Bu değişiklikler, fonksiyonun yeni tür imzasına uygun hale gelmesini sağlar.

`Config::build` fonksiyonundan bir `Err` değeri döndürmek, `main` fonksiyonunun `build` fonksiyonundan döndürülen `Result` değerini ele almasına ve hata durumunda işlemi daha temiz bir şekilde sonlandırmasına olanak tanır.

<!-- Old headings. Do not remove or links may break. -->

<a id="calling-confignew-and-handling-errors"></a>

#### `Config::build` Çağırma ve Hataları Ele Alma {#calling-configbuild-and-handling-errors}

Hata durumunu ele almak ve kullanıcı dostu bir mesaj yazdırmak için, Listing 12-10'da gösterildiği gibi `main` fonksiyonunu `Config::build` tarafından döndürülen `Result` değerini ele alacak şekilde güncellememiz gerekiyor. Ayrıca komut satırı aracını sıfır olmayan bir hata koduyla sonlandırma sorumluluğunu `panic!`'dan alıp bunu elle uygulayacağız. Sıfır olmayan bir çıkış durumu, programımızı çağıran sürece programın bir hata durumuyla sonlandığını bildirmek için kullanılan bir gelenektir.

<Listing number="12-10" file-name="src/main.rs" caption="Bir `Config` oluşturma başarısız olursa hata koduyla çıkma">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-10/src/main.rs:here}}
```

</Listing>

Bu listing'de henüz ayrıntılı olarak ele almadığımız bir metot kullandık: standart kütüphane tarafından `Result<T, E>` üzerinde tanımlanan `unwrap_or_else`. `unwrap_or_else` kullanmak, `panic!` olmayan özel bir hata ele alma tanımlamamıza olanak tanır. `Result` bir `Ok` değeriyse, bu metodun davranışı `unwrap`'a benzer: `Ok`'un sardığı iç değeri döndürür. Ancak değer bir `Err` değeriyse, bu metot closure içindeki kodu çağırır; bu closure, tanımlayıp `unwrap_or_else`'e argüman olarak ilettiğimiz anonim bir fonksiyondur. Closure'ları [Bölüm 13][ch13]<!-- ignore -->'te daha ayrıntılı olarak ele alacağız. Şimdilik bilmeniz gereken tek şey, `unwrap_or_else`'in `Err`'ün iç değerini — ki bu durumda Listing 12-9'da eklediğimiz `"not enough arguments"` statik string'idir — dikey çubuklar arasında görünen `err` argümanındaki closure'ımıza ileteceğidir. Closure içindeki kod, çalıştığınde `err` değerini kullanabilir.

`process`'i standart kütüphaneden kapsama getirmek için yeni bir `use` satırı ekledik. Hata durumunda çalıştırılacak closure içindeki kod yalnızca iki satırdır: `err` değerini yazdırırız ve ardından `process::exit`'i çağırırız. `process::exit` fonksiyonu programı hemen durdurur ve çıkış durumu kodu olarak iletilen sayıyı döndürür. Bu, Listing 12-8'de kullandığımız `panic!` tabanlı ele almaya benzer, ancak artık tüm ekstra çıktıyı almıyoruz. Hadi deneyelim:

```console
{{#include ../listings/ch12-an-io-project/listing-12-10/output.txt}}
```

Harika! Bu çıktı kullanıcılarımız için çok daha dostça.

<!-- Old headings. Do not remove or links may break. -->

<a id="extracting-logic-from-the-main-function"></a>

### `main` İşlevinden Mantığı Çıkarma {#extracting-logic-from-main}

Yapılandırma ayrıştırmayı yeniden düzenlemeyi bitirdiğimize göre, şimdi
programın mantığına dönelim. [“İkili Projelerde Sorumlulukları
Ayırma”](#separation-of-concerns-for-binary-projects)<!-- ignore --> bölümünde
belirttiğimiz gibi, yapılandırmayı ayarlamakla veya hatalarla ilgilenmekle
ilgili olmayan, `main` işlevinde bulunan tüm mantığı barındıracak `run` adında
bir işlev çıkaracağız. İşimiz bittiğinde, `main` işlevi kısa ve inceleme yoluyla
doğrulanması kolay olacak ve diğer tüm mantık için testler yazabileceğiz.

Listing 12-11, bir `run` işlevi çıkarmanın küçük, kademeli iyileştirmesini
gösteriyor.

<Listing number="12-11" file-name="src/main.rs" caption="Program mantığının geri kalanını içeren bir `run` işlevi çıkarma">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-11/src/main.rs:here}}
```

</Listing>

`run` işlevi artık, dosyayı okumaktan başlayarak `main` içindeki kalan tüm
mantığı içeriyor. `run` işlevi, `Config` örneğini bir argüman olarak alır.

<!-- Old headings. Do not remove or links may break. -->

<a id="returning-errors-from-the-run-function"></a>

#### `run` Fonksiyonundan Hata Döndürmek {#returning-errors-from-run}

Kalan program mantığını `run` fonksiyonuna ayırdığımıza göre, Listing 12-9'daki `Config::build` için yaptığımız gibi hata yönetimini iyileştirebiliriz. Programın `expect` çağırarak panic'e girmesine izin vermek yerine, bir şeyler ters gittiğinde `run` fonksiyonu bir `Result<T, E>` döndürecek. Bu sayede hata yönetimiyle ilgili mantığı `main` içinde kullanıcı dostu bir biçimde daha da toparlayabileceğiz. Listing 12-12, `run` fonksiyonunun imzasında ve gövdesinde yapmamız gereken değişiklikleri gösteriyor.

<Listing number="12-12" file-name="src/main.rs" caption="`run` fonksiyonunu `Result` döndürecek şekilde değiştirme">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-12/src/main.rs:here}}
```

</Listing>

Burada üç önemli değişiklik yaptık. İlk olarak, `run` fonksiyonunun dönüş türünü `Result<(), Box<dyn Error>>` olarak değiştirdik. Bu fonksiyon daha önce unit type olan `()` döndürüyordu ve `Ok` durumunda döndürülen değer olarak bunu koruyoruz.

Hata türü için `Box<dyn Error>` trait nesnesini kullandık (ve `std::error::Error`'ı en üstteki bir `use` ifadesiyle kapsama getirdik). Trait nesnelerini [18. Bölüm][ch18]<!-- ignore -->'de ele alacağız. Şimdilik yalnızca şunu bilmeniz yeterli: `Box<dyn Error>`, fonksiyonun `Error` trait'ini uygulayan bir tür döndüreceği anlamına gelir; ancak dönüş değerinin hangi özel tür olacağını belirtmemize gerek yoktur. Bu bize, farklı hata durumlarında farklı türlerde olabilecek hata değerlerini döndürme esnekliği sağlar. `dyn` anahtar kelimesi, _dynamic_ sözcüğünün kısaltmasıdır.

İkinci olarak, [9. Bölüm][ch9-question-mark]<!-- ignore -->'de konuştuğumuz gibi `expect` çağrısını kaldırıp yerine `?` operatorünü kullandık. Bir hata durumunda `panic!` yerine `?`, hata değerini çağıranın ele alması için mevcut fonksiyondan döndürür.

Üçüncü olarak, `run` fonksiyonu artık başarı durumunda bir `Ok` değeri döndürüyor. İmzada `run` fonksiyonunun başarı türünü `()` olarak bildirmiştik; bu da unit type değerini `Ok` değerinin içine sarmamız gerektiği anlamına gelir. Bu `Ok(())` sözdizimi ilk bakışta biraz tuhaf görünebilir. Ancak `()`'ı bu şekilde kullanmak, `run` fonksiyonunu yalnızca yan etkileri için çağırdığımızı belirtmenin idiomatik yoludur; ihtiyaç duyduğumuz bir değeri döndürmez.

Bu kodu çalıştırdığınızda derlenecek ancak bir uyarı gösterecektir:

```console
{{#include ../listings/ch12-an-io-project/listing-12-12/output.txt}}
```

Rust, kodumuzun `Result` değerini yok saydığını ve `Result` değerinin bir hatanın oluştuğuna işaret edebileceğini söylüyor. Ancak biz bir hata olup olmadığını kontrol etmiyoruz ve derleyici bize muhtemelen burada bir hata yönetimi kodu bulundurmayı amaçladığımızı hatırlatıyor! Şimdi bu sorunu düzeltelim.

#### `main` İçindeki `run` Fonksiyonundan Dönen Hataları Ele Alma {#handling-errors-returned-from-run-in-main}

Hataları kontrol edecek ve Listing 12-10’da `Config::build` ile kullandığımıza benzer bir teknikle, ancak küçük bir farkla ele alacağız:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/no-listing-01-handling-errors-in-main/src/main.rs:here}}
```

`run` fonksiyonunun bir `Err` değeri döndürüp döndürmediğini kontrol etmek ve döndürüyorsa `process::exit(1)` çağırmak için `unwrap_or_else` yerine `if let` kullanıyoruz. `run` fonksiyonu, `Config::build` fonksiyonunun `Config` örneğini döndürmesi gibi `unwrap` etmek isteyeceğimiz bir değer döndürmez. Başarı durumunda `run` `()` döndürdüğü için yalnızca bir hatayı algılamakla ilgileniriz; bu nedenle `unwrap_or_else` fonksiyonunun, yalnızca `()` olacak unwrap edilmiş değeri döndürmesine ihtiyacımız yoktur.

Her iki durumda da `if let` ve `unwrap_or_else` fonksiyonlarının gövdeleri aynıdır: Hatayı yazdırır ve çıkarız.

### Kodu Bir Library Crate'e Bölmek {#splitting-code-into-a-library-crate}

`minigrep` projemiz şimdiye kadar iyi görünüyor! Şimdi _src/main.rs_ dosyasını bölüp bir miktar kodu _src/lib.rs_ dosyasına taşıyacağız. Bu sayede kodu test edebilir ve daha az sorumluluğa sahip bir _src/main.rs_ dosyasına sahip olabiliriz.

Metin arama ile ilgili kodu _src/main.rs_ yerine _src/lib.rs_ içinde tanımlayalım; bu sayede biz (veya `minigrep` kütüphanemizi kullanan herhangi biri) arama işlevini `minigrep` binary'sinden daha fazla bağlamdan çağırabiliriz.

Önce, Listing 12-13'te gösterildiği gibi _src/lib.rs_ içinde `search` fonksiyon imzasını tanımlayalım; gövdesi `unimplemented!` macro'sunu çağırsın. Uygulamayı doldurduğumuzda imzayı daha ayrıntılı açıklayacağız.

<Listing number="12-13" file-name="src/lib.rs" caption="`search` fonksiyonunu *src/lib.rs* içinde tanımlamak">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-13/src/lib.rs}}
```

</Listing>

Fonksiyon tanımında `pub` anahtar kelimesini kullanarak `search`'ün library crate'imizin public API'sinin bir parçası olduğunu belirledik. Artık binary crate'imizden kullanabileceğimiz ve test edebileceğimiz bir library crate'e sahibiz!

Şimdi _src/lib.rs_ içinde tanımlanan kodu _src/main.rs_ içindeki binary crate'in kapsamına getirip çağırmamız gerekiyor; Listing 12-14'te gösterildiği gibi.

<Listing number="12-14" file-name="src/main.rs" caption="`minigrep` library crate'inin `search` fonksiyonunu *src/main.rs* içinde kullanmak">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-14/src/main.rs:here}}
```

</Listing>

`search` fonksiyonunu library crate'ten binary crate'in kapsamına getirmek için bir `use minigrep::search` satırı ekliyoruz. Ardından `run` fonksiyonunda dosyanın içeriğini yazdırmak yerine `search` fonksiyonunu çağırıyor ve `config.query` değeri ile `contents`'i argüman olarak geçiyoruz. Sonra `run`, `search`'ten dönen ve sorguyla eşleşen her satırı yazdırmak için bir `for` loop'u kullanacak. Bu aynı zamanda `main` fonksiyonunda sorguyu ve dosya yolunu görüntüleyen `println!` çağrılarını kaldırmak için de iyi bir zaman; böylece programımız (hata oluşmazsa) yalnızca arama sonuçlarını yazdırır.

Arama fonksiyonunun, herhangi bir yazdırma gerçekleşmeden önce tüm sonuçları döndürdüğü bir vector'de toplayacağını unutmayın. Bu uygulama, büyük dosyalarda arama yaparken sonuçları görüntülemekte yavaş kalabilir, çünkü sonuçlar bulundukça yazdırılmaz; 13. Bölüm'de bunu iterator'lar kullanarak düzeltmenin olası bir yolunu ele alacağız.

Vay canına! Bu epey bir işti, ancak kendimizi gelecekteki başarı için hazırladık. Artık hataları ele almak çok daha kolay ve kodu daha modüler hale getirdik. Bundan sonra işimizin neredeyse tamamı _src/lib.rs_ içinde yapılacak.

Bu yeni kazanılan modülerlikten yararlanarak, eski kodla zor olacak ama yeni kodla kolay olan bir şey yapalım: Bazı testler yazacağız!

[ch13]: ch13-00-functional-features.html
[ch9-custom-types]: ch09-03-to-panic-or-not-to-panic.html#creating-custom-types-for-validation
[ch9-error-guidelines]: ch09-03-to-panic-or-not-to-panic.html#guidelines-for-error-handling
[ch9-result]: ch09-02-recoverable-errors-with-result.html
[ch18]: ch18-00-oop.html
[ch9-question-mark]: ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator
