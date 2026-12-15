# Bir Tahmin Oyunu Programlama {#programming-a-guessing-game}

Birlikte uygulamalı bir proje üzerinden çalışarak Rust'a hızlı bir giriş yapalım! Bu bölüm, size birkaç yaygın Rust kavramını gerçek bir programda nasıl kullanacağınızı göstererek tanıtır. `let`, `match`, method'lar, ilişkili fonksiyonlar, harici crate'ler ve daha fazlasını öğreneceksiniz! İlerleyen bölümlerde bu fikirleri daha ayrıntılı olarak inceleyeceğiz. Bu bölümde ise yalnızca temelleri pratik edeceksiniz.

Klasik bir başlangıç seviyesi programlama problemini uygulayacağız: bir tahmin oyunu. İşleyişi şöyle: Program 1 ile 100 arasında rastgele bir tam sayı üretecek. Ardından oyuncudan bir tahmin girmesini isteyecek. Tahmin girildikten sonra program, tahminin çok düşük mü yoksa çok yüksek mi olduğunu belirtecek. Tahmin doğruysa oyun bir tebrik mesajı yazdırıp çıkacak.

## Yeni Bir Proje Kurma {#setting-up-a-new-project}

Yeni bir proje kurmak için 1. Bölüm'de oluşturduğunuz _projects_ dizinine gidin ve Cargo ile şu şekilde yeni bir proje oluşturun:

```console
$ cargo new guessing_game
$ cd guessing_game
```

İlk komut olan `cargo new`, ilk argüman olarak projenin adını (`guessing_game`) alır. İkinci komut yeni projenin dizinine geçer.

Oluşturulan _Cargo.toml_ dosyasına bakın:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial
rm -rf no-listing-01-cargo-new
cargo new no-listing-01-cargo-new --name guessing_game
cd no-listing-01-cargo-new
cargo run > output.txt 2>&1
cd ../../..
-->

<span class="filename">Dosya adı: Cargo.toml</span>

```toml
{{#include ../listings/ch02-guessing-game-tutorial/no-listing-01-cargo-new/Cargo.toml}}
```

1. Bölüm'de gördüğünüz gibi, `cargo new` sizin için bir “Hello, world!” programı oluşturur. _src/main.rs_ dosyasına göz atın:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-01-cargo-new/src/main.rs}}
```

Şimdi bu “Hello, world!” programını `cargo run` komutunu kullanarak derleyelim ve aynı adımda çalıştıralım:

```console
{{#include ../listings/ch02-guessing-game-tutorial/no-listing-01-cargo-new/output.txt}}
```

`run` komutu, bir proje üzerinde hızlıca iterasyon yapmanız gerektiğinde — bu oyunda yapacağımız gibi, bir sonraki iterasyona geçmeden önce her iterasyonu hızlıca test ederken — oldukça kullanışlıdır.

_src/main.rs_ dosyasını yeniden açın. Bu dosyadaki tüm kodu siz yazacaksınız.

## Bir Tahminin İşlenmesi {#processing-a-guess}

Tahmin oyunu programının ilk bölümü kullanıcıdan girdi isteyecek, bu girdiyi işleyecek ve girdinin beklenen biçimde olup olmadığını kontrol edecek. Başlamak için, oyuncunun bir tahmin girmesine izin vereceğiz. Listing 2-1'deki kodu _src/main.rs_ dosyasına girin.

<Listing number="2-1" file-name="src/main.rs" caption="Kullanıcıdan bir tahmin alan ve onu yazdıran kod">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:all}}
```

</Listing>

Bu kod çok fazla bilgi içeriyor, bu yüzden satır satır inceleyelim. Kullanıcı girdisini almak ve ardından sonucu çıktı olarak yazdırmak için `io` girdi/çıktı kütüphanesini kapsama almamız gerekir. `io` kütüphanesi, `std` olarak bilinen standart kütüphaneden gelir:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:io}}
```

Varsayılan olarak Rust, her programın kapsamına taşıdığı standart kütüphanede tanımlı bir dizi öğeye sahiptir. Bu kümeye _prelude_ denir ve içindeki her şeyi [standart kütüphane belgelerinde][prelude] görebilirsiniz.

Kullanmak istediğiniz bir tür prelude içinde değilse, bu türü `use` ifadesiyle açıkça kapsama almanız gerekir. `std::io` kütüphanesini kullanmak, kullanıcı girdisini kabul etme yeteneği dahil olmak üzere size bir dizi kullanışlı özellik sağlar.

1. Bölüm'de gördüğünüz gibi, `main` fonksiyonu programa giriş noktasıdır:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:main}}
```

`fn` sözdizimi yeni bir fonksiyon tanımlar; parantezler, `()`, parametre olmadığını belirtir; ve süslü parantez, `{`, fonksiyonun gövdesini başlatır.

Yine 1. Bölüm'de öğrendiğiniz gibi, `println!` ekrana bir string yazdıran bir macro'dır:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:print}}
```

Bu kod, oyunun ne olduğunu belirten ve kullanıcıdan girdi isteyen bir istem yazdırıyor.

### Değerleri Değişkenlerle Saklamak {#storing-values-with-variables}

Şimdi, kullanıcı girdisini saklamak için bir _değişken_ oluşturacağız, şöyle:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:string}}
```

Artık program ilginçleşmeye başlıyor! Bu küçük satırda olup biten çok şey var. Değişkeni oluşturmak için `let` ifadesini kullanırız. İşte başka bir örnek:

```rust,ignore
let apples = 5;
```

Bu satır, `apples` adında yeni bir değişken oluşturur ve onu `5` değerine bağlar. Rust'ta değişkenler varsayılan olarak değiştirilemezdir; yani bir değişkene bir değer verdiğimizde, bu değer artık değişmez. Bu kavramı 3. Bölüm'deki [“Değişkenler ve Değiştirilebilirlik”][variables-and-mutability]<!-- ignore --> bölümünde ayrıntılı olarak ele alacağız. Bir değişkeni değiştirilebilir yapmak için değişken adının önüne `mut` ekleriz:

```rust,ignore
let apples = 5; // değiştirilemez
let mut bananas = 5; // değiştirilebilir
```

> Not: `//` sözdizimi, satır sonuna kadar devam eden bir yorum başlatır.
> Rust yorumlardaki her şeyi yok sayar. Yorumları [Bölüm 3][comments]<!-- ignore --> içinde daha
> ayrıntılı olarak ele alacağız.

Tahmin oyunu programına dönersek, artık `let mut guess` ifadesinin `guess` adında değiştirilebilir bir değişken tanıtacağını biliyorsunuz. Eşittir işareti (`=`) Rust'a şu anda değişkene bir şey bağlamak istediğimizi söyler. Eşittir işaretinin sağında, `guess` öğesinin bağlandığı değer bulunur; bu da, bir `String` türünün yeni bir örneğini döndüren bir fonksiyon olan `String::new` çağrısının sonucudur. [`String`][string]<!-- ignore -->, standart kütüphane tarafından sağlanan, büyüyebilen, UTF-8 kodlamalı bir metin parçası olan bir string türüdür.

`::new` satırındaki `::` sözdizimi, `new` öğesinin `String` türünün bir associated function'ı olduğunu gösterir. Bir _associated function_, bir tür üzerinde uygulanan bir fonksiyondur; bu durumda `String`. Bu `new` fonksiyonu yeni ve boş bir string oluşturur. Birçok tür üzerinde `new` fonksiyonuna rastlarsınız; çünkü bu, bir türden yeni bir değer oluşturan fonksiyonlar için yaygın bir addır.

Tümüyle ele alındığında, `let mut guess = String::new();` satırı, şu anda bir `String` türünün yeni ve boş bir örneğine bağlı olan değiştirilebilir bir değişken oluşturmuştur. Vay canına!

### Kullanıcı Girdisi Alma {#receiving-user-input}

Programın ilk satırında `use std::io;` ile standart kütüphanedeki girdi/çıktı işlevselliğini dahil ettiğimizi hatırlayın. Şimdi, kullanıcı girdisini işlememize olanak tanıyacak olan `io` modülünden `stdin` fonksiyonunu çağıracağız:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:read}}
```

Programın başında `use std::io;` ile `io` modülünü içe aktarmamış olsaydık, fonksiyonu yine de bu fonksiyon çağrısını `std::io::stdin` şeklinde yazarak kullanabilirdik. `stdin` fonksiyonu, [`std::io::Stdin`][iostdin]<!-- ignore --> örneğini döndürür; bu, terminaliniz için standart girdiye bir handle temsil eden bir türdür.

Sırada, `.read_line(&mut guess)` satırı, kullanıcıdan girdi almak için standart girdi handle'ı üzerinde [`read_line`][read_line]<!--
ignore --> metodunu çağırır. Ayrıca `&mut guess` ifadesini `read_line` metoduna argüman olarak geçiriyoruz; bu da ona kullanıcı girdisinin hangi string'de saklanacağını söyler. `read_line` metodunun tüm görevi, kullanıcının standart girdiye yazdığı her şeyi alıp (içeriğinin üzerine yazmadan) bir string'e eklemektir; bu nedenle söz konusu string'i argüman olarak geçiriyoruz. String argümanının mutable olması gerekir, böylece metot string'in içeriğini değiştirebilir.

`&`, bu argümanın bir _reference_ olduğunu gösterir; bu da size, kodunuzun birden çok bölümünün o veriyi belleğe birden çok kez kopyalamaya gerek kalmadan tek bir veri parçasına erişmesine izin vermenin bir yolunu sunar. Reference'lar karmaşık bir özelliktir ve Rust'ın en büyük avantajlarından biri, reference'ları kullanmanın ne kadar güvenli ve kolay olmasıdır. Bu programı bitirmek için bu ayrıntıların çoğunu bilmenize gerek yok. Şimdilik bilmeniz gereken tek şey, değişkenler gibi reference'ların da varsayılan olarak immutable olduğudur. Dolayısıyla onu mutable yapmak için `&guess` yerine `&mut guess` yazmanız gerekir. (Bölüm 4, reference'ları daha ayrıntılı olarak açıklayacaktır.)

<!-- Old headings. Do not remove or links may break. -->

<a id="handling-potential-failure-with-the-result-type"></a>

### Olası Hatayı `Result` ile Ele Almak {#handling-potential-failure-with-result}

Hâlâ bu kod satırı üzerinde çalışıyoruz. Şimdi metnin üçüncü satırını ele alıyoruz, ancak bunun hâlâ tek bir mantıksal kod satırının parçası olduğunu unutmayın. Sıradaki kısım şu metottur:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:expect}}
```

Bu kodu şu şekilde de yazabilirdik:

```rust,ignore
io::stdin().read_line(&mut guess).expect("Failed to read line");
```

Ancak tek bir uzun satır okumayı zorlaştırır, bu yüzden onu bölmek en iyisidir. `.method_name()` sözdizimiyle bir metot çağırdığınızda uzun satırları bölmeye yardımcı olmak için yeni satır ve diğer boşlukları eklemek çoğu zaman akıllıca olur. Şimdi bu satırın ne yaptığını tartışalım.

Daha önce belirtildiği gibi, `read_line` kullanıcının girdiği her şeyi kendisine ilettiğimiz string'e yerleştirir, ancak aynı zamanda bir `Result` değeri döndürür. [`Result`][result]<!--
ignore --> bir [_enumeration_][enums]<!-- ignore --> olup genellikle _enum_ olarak adlandırılır; bu, birden fazla olası durumdan birinde olabilen bir türdür. Her olası duruma _variant_ deriz.

[6. Bölüm][enums]<!-- ignore -->, enum'ları daha ayrıntılı ele alacaktır. Bu `Result` türlerinin amacı hata işleme bilgisini kodlamaktır.

`Result` değerinin variant'ları `Ok` ve `Err` şeklindedir. `Ok` variant'ı işlemin başarılı olduğunu belirtir ve başarıyla oluşturulan değeri içerir. `Err` variant'ı ise işlemin başarısız olduğu anlamına gelir ve işlemin nasıl ya da neden başarısız olduğuna dair bilgi içerir.

`Result` türünün değerleri, herhangi bir türün değerleri gibi, üzerlerinde tanımlanmış metotlara sahiptir. Bir `Result` örneğinin, çağırabileceğiniz bir [`expect` metodu][expect]<!-- ignore --> vardır. Bu `Result` örneği bir `Err` değeriyse, `expect` programın çökmesine ve `expect` metoduna argüman olarak ilettiğiniz mesajı görüntülemesine neden olur. `read_line` metodu bir `Err` döndürürse, bu büyük olasılıkla alttaki işletim sisteminden gelen bir hatanın sonucu olur. Bu `Result` örneği bir `Ok` değeriyse, `expect`, `Ok` değerinin tuttuğu dönüş değerini alır ve yalnızca o değeri kullanabilmeniz için size döndürür. Bu durumda bu değer, kullanıcının girdisindeki bayt sayısıdır.

Eğer `expect` çağırmazsanız, program derlenecek, ancak bir uyarı alacaksınız:

```console
{{#include ../listings/ch02-guessing-game-tutorial/no-listing-02-without-expect/output.txt}}
```

Rust, `read_line` tarafından döndürülen `Result` değerini kullanmadığınız konusunda uyarır; bu da programın olası bir hatayı ele almadığını gösterir.

Uyarıyı bastırmanın doğru yolu gerçekten hata işleme kodu yazmaktır, ancak bizim durumumuzda bir sorun oluştuğunda bu programı yalnızca çökertmek istiyoruz, bu yüzden `expect` kullanabiliriz. Hatalardan kurtulmayı [9. Bölüm][recover]<!-- ignore -->’de öğreneceksiniz.

### `println!` Yer Tutucularıyla Değer Yazdırma {#printing-values-with-println-placeholders}

Kapanış süslü parantezi dışında, şimdiye kadarki kodda tartışılacak yalnızca bir satır daha var:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:print_guess}}
```

Bu satır, artık kullanıcının girdisini içeren string'i yazdırır. `{}` süslü parantez çifti bir yer tutucudur: `{}` ifadesini, bir değeri yerinde tutan küçük yengeç kıskaçları gibi düşünün. Bir değişkenin değerini yazdırırken değişken adı süslü parantezlerin içine girebilir. Bir ifadenin değerlendirilmesinin sonucunu yazdırırken format string'ine boş süslü parantezler yerleştirin, ardından format string'ini, her boş süslü parantez yer tutucusuna aynı sırayla yazdırılacak virgülle ayrılmış ifadeler listesiyle takip edin. Bir değişkeni ve bir ifadenin sonucunu tek bir `println!` çağrısında yazdırmak şöyle görünür:

```rust
let x = 5;
let y = 10;

println!("x = {x} and y + 2 = {}", y + 2);
```

Bu kod `x = 5 and y + 2 = 12` yazdırır.

### İlk Bölümü Test Etme {#testing-the-first-part}

Tahmin oyununun ilk bölümünü test edelim. `cargo run` kullanarak çalıştırın:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-01/
cargo clean
cargo run
input 6 -->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.44s
     Running `target/debug/guessing_game`
Guess the number!
Please input your guess.
6
You guessed: 6
```

Bu noktada oyunun ilk bölümü tamamlanmış oldu: Klavyeden girdi alıyoruz ve ardından bunu yazdırıyoruz.

## Gizli Bir Sayı Oluşturma {#generating-a-secret-number}

Sonraki adımda, kullanıcının tahmin etmeye çalışacağı bir gizli sayı oluşturmamız gerekiyor. Gizli sayı her seferinde farklı olmalı ki oyunu bir defadan fazla oynamak keyifli olsun. Oyunun çok zor olmaması için 1 ile 100 arasında rastgele bir sayı kullanacağız. Rust henüz standart kütüphanesinde rastgele sayı işlevselliği içermiyor. Ancak Rust ekibi, söz konusu işlevselliğe sahip bir [`rand` crate][randcrate] sunuyor.

<!-- Old headings. Do not remove or links may break. -->
<a id="using-a-crate-to-get-more-functionality"></a>

### Bir Crate ile İşlevselliği Artırma {#increasing-functionality-with-a-crate}

Bir crate'in Rust kaynak kodu dosyalarından oluşan bir koleksiyon olduğunu hatırlayın. Şu ana kadar oluşturduğumuz proje, çalıştırılabilir bir dosya olan bir binary crate'tir. `rand` crate'i ise, diğer programlarda kullanılmak üzere tasarlanmış kodu içeren ve tek başına çalıştırılamayan bir library crate'tir.

Cargo'nun dış crate'leri koordine etmesi, Cargo'nun gerçekten parladığı yerdir. `rand` kullanan kod yazmadan önce, `rand` crate'ini bağımlılık olarak eklemek için _Cargo.toml_ dosyasını değiştirmemiz gerekir. Şimdi o dosyayı açın ve aşağıdaki satırı, Cargo'nun sizin için oluşturduğu `[dependencies]` bölüm başlığının altına, dosyanın en altına ekleyin. `rand` değerini tam olarak burada gösterdiğimiz gibi, bu sürüm numarasıyla belirttiğinizden emin olun; aksi takdirde bu eğitimdeki kod örnekleri çalışmayabilir:

<!-- When updating the version of `rand` used, also update the version of
`rand` used in these files so they all match:

* ch01-01-installation.md
* ch07-04-bringing-paths-into-scope-with-the-use-keyword.md
* ch14-03-cargo-workspaces.md
-->

<span class="filename">Dosya adı: Cargo.toml</span>

```toml
{{#include ../listings/ch02-guessing-game-tutorial/listing-02-02/Cargo.toml:8:}}
```

_Cargo.toml_ dosyasında, bir başlıktan sonra gelen her şey, başka bir bölüm başlayana kadar devam eden o bölümün parçasıdır. `[dependencies]` içinde Cargo'ya, projenizin hangi dış crate'lere bağımlı olduğunu ve bu crate'lerin hangi sürümlerine ihtiyaç duyduğunuzu belirtirsiniz. Bu durumda, `rand` crate'ini semantik sürüm belirteci `0.10.1` ile belirtiriz. Cargo, sürüm numaralarını yazmak için bir standart olan [Semantic Versioning][semver]<!-- ignore --> (bazen _SemVer_ olarak adlandırılır) anlayışına sahiptir. `0.10.1` belirteci aslında `^0.10.1` için kısaltmadır; bu da en az 0.10.1 olan ancak 0.11.0'ın altında kalan herhangi bir sürüm anlamına gelir.

Cargo bu sürümleri 0.10.1 sürümüyle uyumlu genel API'lere sahip olarak değerlendirir ve bu belirtim, bu bölümdeki kodla hâlâ derlenecek en son yama sürümünü almanızı sağlar. 0.11.0 veya daha yüksek herhangi bir sürümün, aşağıdaki örneklerin kullandığı API ile aynı API'ye sahip olacağı garanti edilmez.

Şimdi, kodun hiçbirini değiştirmeden, Listing 2-2'de gösterildiği gibi projeyi derleyelim.

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-02/
rm Cargo.lock
cargo clean
cargo build -->

<Listing number="2-2" caption="`rand` crate'ini bağımlılık olarak ekledikten sonra `cargo build` çalıştırmanın çıktısı">

```console
$ cargo build
    Updating crates.io index
     Locking 8 packages to latest Rust 1.96.0 compatible versions
  Downloaded rand_core v0.10.1
  Downloaded chacha20 v0.10.1
  Downloaded rand v0.10.1
  Downloaded 3 crates (162.9KiB) in 0.59s
   Compiling libc v0.2.186
   Compiling rand_core v0.10.1
   Compiling getrandom v0.4.3
   Compiling cfg-if v1.0.4
   Compiling chacha20 v0.10.1
   Compiling rand v0.10.1
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.03s
```

</Listing>

Farklı sürüm numaraları (ancak SemVer sayesinde hepsi kodla uyumlu olacaktır!) ve farklı satırlar (işletim sistemine bağlı olarak) görebilirsiniz; satırlar farklı bir sırada da olabilir.

Bir dış bağımlılık eklediğimizde Cargo, o bağımlılığın ihtiyaç duyduğu her şeyin en son sürümlerini, [Crates.io][cratesio] verilerinin bir kopyası olan _registry_'den alır. Crates.io, Rust ekosistemindeki insanların açık kaynak Rust projelerini başkalarının kullanımına sunduğu yerdir.

Registry'yi güncelledikten sonra Cargo, `[dependencies]` bölümünü kontrol eder ve listelenen crate'lerden henüz indirilmemiş olanları indirir. Bu durumda, yalnızca `rand` bağımlılığını listelemiş olsak da Cargo, `rand` çalışması için bağımlı olduğu diğer crate'leri de aldı. Crate'leri indirdikten sonra Rust bunları derler ve ardından bağımlılıklar kullanılabilir durumdayken projeyi derler.

Hiçbir değişiklik yapmadan hemen `cargo build` komutunu tekrar çalıştırırsanız, `Finished` satırı dışında herhangi bir çıktı almazsınız. Cargo bağımlılıkları zaten indirdiğini ve derlediğini bilir; siz de _Cargo.toml_ dosyanızda bunlarla ilgili hiçbir şeyi değiştirmediniz. Cargo ayrıca kodunuzda da hiçbir şeyi değiştirmediğinizi bilir, bu yüzden onu da yeniden derlemez. Yapacak bir şey olmadığında basitçe çıkar.

Eğer _src/main.rs_ dosyasını açıp önemsiz bir değişiklik yapar, sonra kaydedip yeniden derlerseniz, yalnızca iki satırlık çıktı görürsünüz:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-02/
touch src/main.rs
cargo build -->

```console
$ cargo build
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
```

Bu satırlar, Cargo'nun derlemeyi yalnızca _src/main.rs_ dosyanızdaki küçük değişikliğinizle güncellediğini gösterir. Bağımlılıklarınız değişmedi, bu yüzden Cargo bunlar için zaten indirip derlediklerini yeniden kullanabileceğini bilir.

<!-- Old headings. Do not remove or links may break. -->
<a id="ensuring-reproducible-builds-with-the-cargo-lock-file"></a>

#### Yeniden Üretilebilir Derlemeleri Sağlamak {#ensuring-reproducible-builds}

Cargo, siz ya da bir başkası kodunuzu her derlediğinde aynı artefaktı yeniden oluşturabilmenizi sağlayan bir mekanizmaya sahiptir: Cargo, siz aksini belirtmedikçe yalnızca belirttiğiniz bağımlılık sürümlerini kullanır. Örneğin, gelecek hafta `rand` crate'inin 0.10.2 sürümünün yayımlandığını ve bu sürümün önemli bir hata düzeltmesi içerdiğini, ancak aynı zamanda kodunuzu bozacak bir regresyon da içerdiğini varsayalım. Bununla başa çıkmak için Rust, `cargo build` komutunu ilk kez çalıştırdığınızda _Cargo.lock_ dosyasını oluşturur; dolayısıyla artık _guessing_game_ dizininde bu dosya bulunmaktadır.

Bir projeyi ilk kez derlediğinizde Cargo, ölçütlere uyan tüm bağımlılık sürümlerini belirler ve bunları _Cargo.lock_ dosyasına yazar. Projenizi gelecekte derlediğinizde Cargo, _Cargo.lock_ dosyasının var olduğunu görür ve sürümleri yeniden belirleme işinin tamamını yapmak yerine orada belirtilen sürümleri kullanır. Bu, otomatik olarak yeniden üretilebilir bir derlemeye sahip olmanızı sağlar. Başka bir deyişle, _Cargo.lock_ dosyası sayesinde açıkça yükseltme yapmadığınız sürece projeniz 0.10.1'de kalır. _Cargo.lock_ dosyası yeniden üretilebilir derlemeler için önemli olduğundan, genellikle projenizdeki kodun geri kalanıyla birlikte sürüm kontrolüne kaydedilir.

#### Yeni Bir Sürüm Almak İçin Bir Crate'i Güncellemek {#updating-a-crate-to-get-a-new-version}

Bir crate'i güncellemeyi _gerçekten_ istediğinizde, Cargo `update` komutunu sağlar; bu komut _Cargo.lock_ dosyasını yok sayar ve _Cargo.toml_ içindeki belirtimlerinize uyan tüm en son sürümleri bulur. Cargo ardından bu sürümleri _Cargo.lock_ dosyasına yazar. Aksi halde, varsayılan olarak Cargo yalnızca 0.10.1'den büyük ve 0.11.0'dan küçük sürümleri arar. `rand` crate'i 0.10.2 ve 0.999.0 olmak üzere iki yeni sürüm yayımlamış olsaydı, `cargo update` komutunu çalıştırdığınızda aşağıdakini görürdünüz:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-02/
cargo update
assuming there is a new version of rand; otherwise use another update
as a guide to creating the hypothetical output shown here -->

```console
$ cargo update
    Updating crates.io index
     Locking 1 package to latest Rust 1.96.0 compatible version
    Updating rand v0.10.1 -> v0.10.2 (available: v0.999.0)
```

Cargo 0.999.0 sürümünü yok sayar. Bu noktada, _Cargo.lock_ dosyanızda artık kullanmakta olduğunuz `rand` crate'inin sürümünün 0.10.2 olduğunu belirten bir değişiklik de fark edeceksiniz. `rand` sürümü 0.999.0'ı veya 0.999._x_ serisindeki herhangi bir sürümü kullanmak için _Cargo.toml_ dosyasını bunun yerine aşağıdaki gibi görünecek şekilde güncellemeniz gerekir (bu değişikliği gerçekte yapmayın, çünkü aşağıdaki örnekler `rand` 0.10 kullandığınızı varsayar):

```toml
[dependencies]
rand = "0.999.0"
```

`cargo build` komutunu bir sonraki çalıştırışınızda, Cargo kullanılabilir crate'lerin kayıt dizinini güncelleyecek ve `rand` gereksinimlerinizi belirttiğiniz yeni sürüme göre yeniden değerlendirecektir.

[Cargo][doccargo]<!-- ignore --> ve [ekosistemi][doccratesio]<!-- ignore --> hakkında söylenecek çok daha fazla şey var; bunları 14. Bölüm'de ele alacağız, ancak şimdilik bilmeniz gereken her şey bu kadar. Cargo, kütüphaneleri yeniden kullanmayı çok kolaylaştırır; bu sayede Rustacean'lar bir dizi paketten bir araya getirilmiş daha küçük projeler yazabilir.

### Rastgele Bir Sayı Üretme {#generating-a-random-number}

Tahmin etmek için bir sayı üretmek amacıyla `rand` kullanmaya başlayalım. Sonraki adım, Listing 2-3'te gösterildiği gibi _src/main.rs_ dosyasını güncellemektir.

<Listing number="2-3" file-name="src/main.rs" caption="Rastgele bir sayı üretmek için kod ekleme">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-03/src/main.rs:all}}
```

</Listing>

İlk olarak `use rand::prelude::*;` satırını ekliyoruz. `prelude` modülü, `rand` crate'inin en yaygın kullanılan kısımlarını içerir ve `use` bu öğeleri programımızın kapsamında kullanılabilir hale getirir.

Ardından ortaya iki satır ekliyoruz. İlk satırda, kullanacağımız belirli rastgele sayı üreticisini bize veren `rand::rng` fonksiyonunu çağırıyoruz: bu üretici, çalıştırmanın geçerli thread'ine yereldir ve işletim sistemi tarafından seed edilir. Sonra, rastgele sayı üreticisi üzerinde `random_range` metodunu çağırıyoruz. Bu metot, `use
rand::prelude::*;` ifadesiyle kapsamımıza getirdiğimiz `rand::prelude` modülünün bir parçası olan `RngExt` trait'i tarafından tanımlanır. `random_range` metodu bir argüman olarak aralık ifadesi alır ve bu aralıkta rastgele bir sayı üretir. Burada kullandığımız aralık ifadesi `start..=end` biçimindedir ve alt ve üst sınırları dahil eder; bu nedenle 1 ile 100 arasında bir sayı istemek için `1..=100` belirtmemiz gerekir.

> Not: Bir crate'ten kapsamınıza neleri getireceğinizi ve hangi metotları ve fonksiyonları çağıracağınızı kendiliğinizden bilemezsiniz; bu yüzden her crate, kullanımına ilişkin talimatlar içeren bir dokümantasyona sahiptir. Cargo'nun bir başka güzel özelliği de `cargo doc --open` komutunu çalıştırmanın, tüm bağımlılıklarınızın sağladığı dokümantasyonu yerel olarak oluşturup tarayıcınızda açmasıdır. Örneğin `rand` crate'indeki diğer işlevlerle ilgileniyorsanız `cargo doc --open` komutunu çalıştırın ve soldaki kenar çubuğunda `rand` seçeneğine tıklayın.

İkinci yeni satır gizli sayıyı yazdırır. Programı geliştirirken test edebilmek için bu yararlıdır, ancak bunu son sürümden sileceğiz. Program başlar başlamaz yanıtı yazdırırsa bu pek de bir oyun sayılmaz!

Programı birkaç kez çalıştırmayı deneyin:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-03/
cargo run
4
cargo run
5
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 7
Please input your guess.
4
You guessed: 4

$ cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 83
Please input your guess.
5
You guessed: 5
```

Farklı rastgele sayılar almalısınız ve bunların hepsi 1 ile 100 arasında sayılar olmalıdır. Uyarılar alırsanız bunları yok sayabilirsiniz. Hatalar alırsanız lütfen *Cargo.toml* dosyanızda `rand = "0.10.1"` bulunduğundan emin olun; çünkü `rand` öğesinin gelecekteki sürümleri farklı bir API'ye sahip olabilir, ancak `0.10` serisindeki herhangi bir sürüm bu bölümdeki kodla çalışmalıdır.

## Tahmini Gizli Sayı ile Karşılaştırma {#comparing-the-guess-to-the-secret-number}

Artık kullanıcı girdisine ve rastgele bir sayıya sahip olduğumuza göre bunları karşılaştırabiliriz. Bu adım Listing 2-4'te gösterilmektedir. Açıklayacağımız gibi, bu kodun henüz derlenmeyeceğini unutmayın.

<Listing number="2-4" file-name="src/main.rs" caption="İki sayıyı karşılaştırmanın olası dönüş değerlerini ele alma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-04/src/main.rs:here}}
```

</Listing>

Önce, standart kütüphaneden `std::cmp::Ordering` adlı bir türü kapsama getiren bir `use` ifadesi daha ekliyoruz. `Ordering` türü başka bir enum'dır ve `Less`, `Greater` ve `Equal` varyantlarına sahiptir. Bunlar, iki değeri karşılaştırdığınızda mümkün olan üç sonuçtur.

Ardından, en alta `Ordering` türünü kullanan beş yeni satır ekliyoruz. `cmp` metodu iki değeri karşılaştırır ve karşılaştırılabilen her şey üzerinde çağrılabilir. Karşılaştırmak istediğiniz şeye bir reference alır: Burada `guess` değerini `secret_number` ile karşılaştırıyor. Ardından, `use` ifadesiyle kapsama getirdiğimiz `Ordering` enum'unun bir varyantını döndürür. Hangi `Ordering` varyantının, `guess` ve `secret_number` değerleriyle `cmp` çağrısından döndüğüne bağlı olarak sırada ne yapacağımıza karar vermek için bir [`match`][match]<!-- ignore --> ifadesi kullanıyoruz.

Bir `match` ifadesi _kollardan_ oluşur. Bir kol, eşleştirilecek bir _pattern_ ile `match` ifadesine verilen değer o kolun pattern'ine uyuyorsa çalıştırılması gereken koddan oluşur. Rust, `match` ifadesine verilen değeri alır ve sırayla her kolun pattern'ine bakar. Pattern'ler ve `match` yapısı güçlü Rust özellikleridir: Kodunuzun karşılaşabileceği çeşitli durumları ifade etmenize olanak tanır ve hepsini ele aldığınızdan emin olurlar. Bu özellikler sırasıyla Bölüm 6 ve Bölüm 19'da ayrıntılı olarak ele alınacaktır.

Burada kullandığımız `match` ifadesiyle bir örneği adım adım inceleyelim. Diyelim ki kullanıcı 50 tahmin etti ve bu sefer rastgele oluşturulan gizli sayı 38.

Kod 50 ile 38'i karşılaştırdığında, `cmp` metodu `Ordering::Greater` döndürecektir çünkü 50, 38'den büyüktür. `match` ifadesi `Ordering::Greater` değerini alır ve her kolun pattern'ini kontrol etmeye başlar. İlk kolun pattern'ine, yani `Ordering::Less` ifadesine bakar ve `Ordering::Greater` değerinin `Ordering::Less` ile eşleşmediğini görür; bu nedenle o koldaki kodu yok sayar ve bir sonraki kola geçer. Bir sonraki kolun pattern'i `Ordering::Greater` olur ve `Ordering::Greater` ile _eşleşir_! O koldaki ilişkili kod çalışacak ve ekrana `Too big!` yazdıracaktır. `match` ifadesi ilk başarılı eşleşmeden sonra sona erer, dolayısıyla bu senaryoda son kola bakmaz.

Ancak Listing 2-4'teki kod henüz derlenmeyecektir. Deneyelim:

<!--
The error numbers in this output should be that of the code **WITHOUT** the
anchor or snip comments
-->

```console
{{#include ../listings/ch02-guessing-game-tutorial/listing-02-04/output.txt}}
```

Hatanın özü, _mismatched types_ olduğunu belirtir. Rust güçlü, statik bir tür sistemine sahiptir. Ancak aynı zamanda tür çıkarımına da sahiptir. `let mut guess = String::new()` yazdığımızda Rust, `guess` değerinin bir `String` olması gerektiğini çıkarabildi ve bize türü yazdırmadı. `secret_number` ise bir sayı türüdür. Rust'ın sayı türlerinden birkaçı 1 ile 100 arasında bir değere sahip olabilir: `i32`, 32 bitlik bir sayı; `u32`, işaretsiz 32 bitlik bir sayı; `i64`, 64 bitlik bir sayı; ve diğerleri. Aksi belirtilmedikçe Rust varsayılan olarak bir `i32` kullanır; bu, Rust'ın farklı bir sayısal tür çıkarmasına neden olacak tür bilgisini başka bir yerde eklemediğiniz sürece `secret_number` değerinin türüdür. Hatanın nedeni, Rust'ın bir string ile bir sayı türünü karşılaştıramamasıdır.

Sonuç olarak, programın girdi olarak okuduğu `String` değerini, gizli sayıyla sayısal olarak karşılaştırabilmek için bir sayı türüne dönüştürmek istiyoruz. Bunu, `main` fonksiyonunun gövdesine bu satırı ekleyerek yapıyoruz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-03-convert-string-to-number/src/main.rs:here}}
```

Satır şudur:

```rust,ignore
let guess: u32 = guess.trim().parse().expect("Please type a number!");
```

`guess` adlı bir değişken oluşturuyoruz. Ama durun, programın zaten `guess` adlı bir değişkeni yok muydu? Var, ancak Rust yardımcı olacak şekilde `guess` değişkeninin önceki değerini yeni bir değerle gölgelememize izin verir. _Gölgeleme_, örneğin `guess_str` ve `guess` gibi iki benzersiz değişken oluşturmaya zorlamak yerine `guess` değişken adını yeniden kullanmamıza izin verir. Bunu [Bölüm 3][shadowing]<!-- ignore --> bölümünde daha ayrıntılı ele alacağız, ancak şimdilik bu özelliğin, bir değeri bir türden başka bir türe dönüştürmek istediğinizde sıklıkla kullanıldığını bilin.

Bu yeni değişkeni `guess.trim().parse()` ifadesine bağlıyoruz. İfadedeki `guess`, girdiyi string olarak içeren özgün `guess` değişkenine başvurur. Bir `String` örneği üzerindeki `trim` metodu, baştaki ve sondaki tüm boşlukları kaldırır; string'i yalnızca sayısal veri içerebilen bir `u32` türüne dönüştürebilmemiz için bunu yapmamız gerekir. Kullanıcı, `read_line` koşulunu sağlamak ve tahminini girmek için <kbd>enter</kbd> tuşuna basmalıdır; bu da string'e bir newline karakteri ekler. Örneğin, kullanıcı <kbd>5</kbd> yazıp <kbd>enter</kbd> tuşuna basarsa, `guess` şöyle görünür: `5\n`. `\n` “newline” karakterini temsil eder. (Windows'ta <kbd>enter</kbd> tuşuna basmak bir carriage return ve newline ile sonuçlanır, `\r\n`.) `trim` metodu `\n` veya `\r\n` karakterini kaldırır ve yalnızca `5` kalır.

[String'ler üzerindeki `parse` metodu][parse]<!-- ignore --> bir string'i başka bir türe dönüştürür. Burada onu bir string'den bir sayıya dönüştürmek için kullanıyoruz. İstediğimiz sayı türünü tam olarak `let guess: u32` kullanarak Rust'a söylememiz gerekir. `guess` sonrasındaki iki nokta üst üste (`:`), Rust'a değişkenin türünü belirteceğimizi söyler. Rust'ın birkaç yerleşik sayı türü vardır; burada görülen `u32`, işaretsiz 32 bitlik bir tam sayıdır. Küçük bir pozitif sayı için iyi bir varsayılan seçimdir. Diğer sayı türlerini [Bölüm 3][integers]<!-- ignore --> bölümünde öğreneceksiniz.

Ek olarak, bu örnek programdaki `u32` tür belirtimi ve `secret_number` ile karşılaştırma, Rust'ın `secret_number` değerinin de bir `u32` olması gerektiğini çıkarması anlamına gelir. Böylece artık karşılaştırma aynı türden iki değer arasında olacak!

`parse` metodu yalnızca mantıksal olarak sayılara dönüştürülebilen karakterler üzerinde çalışır ve bu nedenle kolayca hatalara yol açabilir. Örneğin, string `A👍%` içerseydi, bunu bir sayıya dönüştürmenin hiçbir yolu olmazdı. Başarısız olabileceği için `parse` metodu, tıpkı `read_line` metodunun yaptığı gibi (daha önce [“`Result` ile Olası Başarısızlığı Ele Alma”](#handling-potential-failure-with-result)<!-- ignore --> bölümünde ele alınmıştı), bir `Result` türü döndürür. Bu `Result` değerini de aynı şekilde, tekrar `expect` metodunu kullanarak ele alacağız. Eğer `parse`, string'den bir sayı oluşturamadığı için bir `Err` `Result` varyantı döndürürse, `expect` çağrısı oyunu çökertir ve ona verdiğimiz mesajı yazdırır. Eğer `parse` string'i başarıyla bir sayıya dönüştürebilirse, `Result` türünün `Ok` varyantını döndürür ve `expect`, `Ok` değerinden istediğimiz sayıyı döndürür.

Şimdi programı çalıştıralım:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/no-listing-03-convert-string-to-number/
touch src/main.rs
cargo run
  76
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.26s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 58
Please input your guess.
  76
You guessed: 76
Too big!
```

Harika! Tahminin önüne boşluklar eklenmiş olsa da program, kullanıcının 76 tahmin ettiğini yine de anladı. Farklı türde girdilerle farklı davranışı doğrulamak için programı birkaç kez çalıştırın: Sayıyı doğru tahmin edin, çok yüksek bir sayı tahmin edin ve çok düşük bir sayı tahmin edin.

Artık oyunun büyük kısmı çalışıyor, ancak kullanıcı yalnızca bir tahmin yapabiliyor. Bir döngü ekleyerek bunu değiştirelim!

## Döngü Kullanarak Birden Fazla Tahmine İzin Vermek {#allowing-multiple-guesses-with-looping}

`loop` anahtar kelimesi sonsuz bir döngü oluşturur. Kullanıcılara sayıyı tahmin etme konusunda daha fazla şans tanımak için bir döngü ekleyeceğiz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-04-looping/src/main.rs:here}}
```

Gördüğünüz gibi, tahmin girdisi isteminden itibaren her şeyi bir döngünün içine taşıdık. Döngü içindeki satırların her birini dört boşluk daha girintileyip programı yeniden çalıştırdığınızdan emin olun. Program artık sonsuza dek yeni bir tahmin isteyecek; bu da aslında yeni bir soruna yol açıyor. Görünüşe göre kullanıcı programdan çıkamıyor!

Kullanıcı her zaman <kbd>ctrl</kbd>-<kbd>C</kbd> klavye kısayolunu kullanarak programı kesintiye uğratabilir. Ancak bu doymak bilmez canavardan kaçmanın bir yolu daha var; [“Tahmini Gizli Sayıyla Karşılaştırma”](#comparing-the-guess-to-the-secret-number)<!-- ignore --> bölümündeki `parse` tartışmasında belirtildiği gibi: kullanıcı sayı olmayan bir yanıt girerse program çökecektir. Aşağıda gösterildiği gibi, kullanıcının çıkmasına izin vermek için bundan yararlanabiliriz:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/no-listing-04-looping/
touch src/main.rs
cargo run
(too small guess)
(too big guess)
(correct guess)
quit
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 59
Please input your guess.
45
You guessed: 45
Too small!
Please input your guess.
60
You guessed: 60
Too big!
Please input your guess.
59
You guessed: 59
You win!
Please input your guess.
quit

thread 'main' (6694925) panicked at src/main.rs:28:47:
Please type a number!: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

`quit` yazmak oyunu sonlandıracaktır; ancak fark edeceğiniz gibi, sayı olmayan herhangi bir girdi girmek de aynı şeyi yapar. Bu, en hafif tabirle yetersizdir; oyunun doğru sayı tahmin edildiğinde de durmasını istiyoruz.

### Doğru Tahminden Sonra Çıkış {#quitting-after-a-correct-guess}

Kullanıcı kazandığında oyunun çıkmasını sağlamak için `break` ifadesini ekleyerek oyunu programlayalım:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-05-quitting/src/main.rs:here}}
```

`You win!` satırından sonra `break` satırını eklemek, kullanıcı gizli sayıyı doğru tahmin ettiğinde programın döngüden çıkmasını sağlar. Döngüden çıkmak aynı zamanda programdan çıkmak anlamına da gelir, çünkü döngü `main`'ün son parçasıdır.

### Geçersiz Girdiyi İşleme {#handling-invalid-input}

Oyunun davranışını daha da iyileştirmek için, kullanıcı sayı olmayan bir girdi verdiğinde programı çökertmek yerine, oyunun sayı olmayanı yok saymasını ve kullanıcının tahmin yapmaya devam edebilmesini sağlayalım. Bunu, `guess` ifadesinin `String`'ten `u32`'e dönüştürüldüğü satırı değiştirerek yapabiliriz; Listing 2-5'te gösterildiği gibi.

<Listing number="2-5" file-name="src/main.rs" caption="Sayı olmayan bir tahmini yok sayma ve programı çökertmek yerine yeni bir tahmin isteme">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-05/src/main.rs:here}}
```

</Listing>

Bir hatada çökmekten hatayı işlemeye geçmek için bir `expect` çağrısından `match` ifadesine geçiyoruz. `parse`'nin bir `Result` türü döndürdüğünü ve `Result`'nin `Ok` ve `Err` variants'larına sahip bir enum olduğunu unutmayın. Burada, `cmp` metodunun `Ordering` sonucuyla yaptığımız gibi, bir `match` ifadesi kullanıyoruz.

`parse` string'i başarıyla bir sayıya dönüştürebilirse, ortaya çıkan sayıyı içeren bir `Ok` değeri döndürür. Bu `Ok` değeri ilk kolun pattern'ine uyacak ve `match` ifadesi yalnızca `parse`'nin ürettiği ve `Ok` değerinin içine koyduğu `num` değerini döndürecektir. Bu sayı, oluşturduğumuz yeni `guess` değişkeninde tam istediğimiz yere yerleşecektir.

`parse` string'i bir sayıya dönüştüremiyorsa (_not_ able to), hata hakkında daha fazla bilgi içeren bir `Err` değeri döndürür. `Err` değeri ilk `match` kolundaki `Ok(num)` pattern'iyle eşleşmez, ancak ikinci koldaki `Err(_)` pattern'iyle eşleşir. Alt çizgi, `_`, her şeyi yakalayan bir değerdir; bu örnekte, içlerinde hangi bilgi olursa olsun tüm `Err` değerlerini eşleştirmek istediğimizi söylüyoruz. Böylece program, ikinci kolun kodunu, yani `continue`'ü çalıştıracak ve bu da programa `loop` döngüsünün bir sonraki yinelemesine gitmesini ve yeni bir tahmin istemesini söyler. Yani pratikte program, `parse`'nın karşılaşabileceği tüm hataları yok sayar!

Artık programdaki her şey beklendiği gibi çalışmalı. Deneyelim:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-05/
cargo run
(too small guess)
(too big guess)
foo
(correct guess)
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 61
Please input your guess.
10
You guessed: 10
Too small!
Please input your guess.
99
You guessed: 99
Too big!
Please input your guess.
foo
Please input your guess.
61
You guessed: 61
You win!
```

Harika! Tek bir küçük son dokunuşla tahmin oyununu tamamlayacağız. Programın hâlâ gizli sayıyı yazdırdığını hatırlayın. Bu, test etmek için iyi çalışıyordu, ancak oyunu bozuyor. Gizli sayıyı yazdıran `println!`'ü silelim. Listing 2-6 son kodu gösteriyor.

<Listing number="2-6" file-name="src/main.rs" caption="Tam tahmin oyunu kodu">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-06/src/main.rs}}
```

</Listing>

Bu noktada tahmin oyununu başarıyla oluşturdunuz. Tebrikler!

## Özet {#summary}

Bu proje, size birçok yeni Rust kavramını tanıtan uygulamalı bir yoldu:
`let`, `match`, functions, harici crate'lerin kullanımı ve daha fazlası. Önümüzdeki
birkaç bölümde bu kavramları daha ayrıntılı olarak öğreneceksiniz. 3. Bölüm,
çoğu programlama dilinde bulunan değişkenler, veri türleri ve functions gibi
kavramları ele alır ve bunların Rust'ta nasıl kullanılacağını gösterir. 4. Bölüm
ise Rust'ı diğer dillerden farklı kılan bir özellik olan ownership kavramını
inceler. 5. Bölüm struct'ları ve method sözdizimini tartışır, 6. Bölüm ise
enum'ların nasıl çalıştığını açıklar.

[prelude]: ../std/prelude/index.html
[variables-and-mutability]: ch03-01-variables-and-mutability.html#variables-and-mutability
[comments]: ch03-04-comments.html
[string]: ../std/string/struct.String.html
[iostdin]: ../std/io/struct.Stdin.html
[read_line]: ../std/io/struct.Stdin.html#method.read_line
[result]: ../std/result/enum.Result.html
[enums]: ch06-00-enums.html
[expect]: ../std/result/enum.Result.html#method.expect
[recover]: ch09-02-recoverable-errors-with-result.html
[randcrate]: https://crates.io/crates/rand
[semver]: http://semver.org
[cratesio]: https://crates.io/
[doccargo]: https://doc.rust-lang.org/cargo/
[doccratesio]: https://doc.rust-lang.org/cargo/reference/publishing.html
[match]: ch06-02-match.html
[shadowing]: ch03-01-variables-and-mutability.html#shadowing
[parse]: ../std/primitive.str.html#method.parse
[integers]: ch03-02-data-types.html#integer-types
