## Futures ve Async Sözdizimi {#futures-and-the-async-syntax}

Rust'ta asenkron programlamanın temel unsurları _future_'lar ve Rust'ın
`async` ve `await` anahtar kelimeleridir.

Bir _future_, şu anda hazır olmayan ancak gelecekte bir noktada hazır hale
gelecek bir değerdir. (Bu aynı kavram birçok dilde, bazen _task_ veya _promise_
gibi başka adlarla karşımıza çıkar.) Rust, farklı async işlemlerin farklı veri
yapılarıyla ancak ortak bir arayüzle uygulanabilmesi için yapı taşı olarak bir
`Future` trait'i sağlar. Rust'ta future'lar, `Future` trait'ini implement eden
türlerdir. Her future, kendi ilerleme durumu ve “hazır” olmanın ne anlama
geldiğine dair bilgiyi kendi içinde tutar.

`async` anahtar kelimesini bloklara ve fonksiyonlara uygulayarak kesintiye
uğratılıp kaldığı yerden devam ettirilebileceklerini belirtebilirsiniz. Bir
async blok veya async fonksiyon içinde, bir future'ı _await etmek_ (yani hazır
hale gelmesini beklemek) için `await` anahtar kelimesini kullanabilirsiniz. Bir
async blok veya fonksiyon içinde bir future'ı await ettiğiniz her nokta, o
bloğun veya fonksiyonun duraklayıp devam edebileceği potansiyel bir noktadır.
Bir future'a değerinin henüz kullanılabilir olup olmadığını görmek için bakma
sürecine _polling_ denir.

C# ve JavaScript gibi bazı diğer diller de async programlama için `async` ve
`await` anahtar kelimelerini kullanır. Bu dillere aşinaysanız, Rust'ın
sözdizimini nasıl ele aldığında bazı önemli farklılıklar fark edebilirsiniz.
Bunun iyi bir nedeni var, göreceğiz!

Async Rust yazarken çoğu zaman `async` ve `await` anahtar kelimelerini
kullanırız. Rust, `for` döngülerini `Iterator` trait'ini kullanan eşdeğer
koda derlediği gibi, bunları da `Future` trait'ini kullanan eşdeğer koda
derler. Ancak Rust `Future` trait'ini sağladığı için, gerektiğinde kendi veri
türleriniz için de bunu implement edebilirsiniz. Bu bölüm boyunca göreceğimiz
fonksiyonların birçoğu, kendi `Future` implementasyonlarına sahip türler
döndürür. Bölümün sonunda trait'in tanımına geri dönecek ve nasıl çalıştığını
daha ayrıntılı inceleyeceğiz; ancak ilerlememiz için bu kadarı yeterli.

Bunların hepsi biraz soyut gelebilir, bu yüzden ilk async programımızı yazalım:
küçük bir web scraper. Komut satırından iki URL alacağız, ikisini eşzamanlı
olarak fetch edeceğiz ve hangisi önce biterse onun sonucunu döndüreceğiz. Bu
örnekte epeyce yeni sözdizimi olacak, ancak endişelenmeyin—ihtiyacınız olan her
şeyi ilerledikçe açıklayacağız.

## İlk Async Programımız {#our-first-async-program}

Bu bölümün odağını ekosistemin parçalarıyla uğraşmak yerine async öğrenmeye yoğunlaştırmak için `trpl` crate’ini oluşturduk (`trpl`, “The Rust Programming Language”ın kısaltmasıdır). İhtiyaç duyacağınız tüm türleri, trait’leri ve fonksiyonları, ağırlıklı olarak [`futures`][futures-crate]<!-- ignore --> ve [`tokio`][tokio]<!-- ignore --> crate’lerinden yeniden dışa aktarır. `futures` crate’i, Rust’ta async kod denemeleri için resmi bir yuvadır ve aslında `Future` trait’inin özgün olarak tasarlandığı yerdir. Tokio, bugün Rust’ta, özellikle web uygulamaları için en yaygın kullanılan async runtime’dır. Başka harika runtime’lar da vardır ve bunlar amaçlarınıza daha uygun olabilir. `trpl` için kaputun altında `tokio` crate’ini kullanıyoruz çünkü iyi test edilmiş ve yaygın olarak kullanılmaktadır.

Bazı durumlarda `trpl`, sizi bu bölümle ilgili ayrıntılara odaklanmış tutmak için özgün API’leri yeniden adlandırır veya sarar. Crate’in ne yaptığını anlamak isterseniz, [kaynak koduna][crate-source] göz atmanızı öneririz. Her yeniden dışa aktarmanın hangi crate’ten geldiğini görebilecek ve crate’in ne yaptığını açıklayan kapsamlı yorumlar bıraktık.

`hello-async` adında yeni bir binary proje oluşturun ve `trpl` crate’ini bağımlılık olarak ekleyin:

```console
$ cargo new hello-async
$ cd hello-async
$ cargo add trpl
```

Artık ilk async programımızı yazmak için `trpl` tarafından sağlanan çeşitli parçaları kullanabiliriz. İki web sayfası getiren, her birinden `<title>` öğesini çeken ve bu sürecin tamamını ilk bitiren sayfanın başlığını yazdıran küçük bir komut satırı aracı oluşturacağız.

### page_title Fonksiyonunu Tanımlama {#defining-the-page_title-function}

Bir sayfa URL'sini parametre olarak alan, ona bir istek gönderen ve `<title>` öğesinin metnini döndüren bir fonksiyon yazarak başlayalım (bkz. Liste 17-1).

<Listing number="17-1" file-name="src/main.rs" caption="Bir HTML sayfasından title öğesini almak için async bir fonksiyon tanımlama">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-01/src/main.rs:all}}
```

</Listing>

İlk olarak `page_title` adında bir fonksiyon tanımlar ve onu `async` anahtar sözcüğüyle işaretleriz. Ardından, kendisine verilen URL'yi almak için `trpl::get` fonksiyonunu kullanır ve yanıtı await etmek için `await` anahtar sözcüğünü ekleriz. `response` öğesinin metnini almak için onun `text` yöntemini çağırır ve bir kez daha `await` anahtar sözcüğüyle await ederiz. Bu adımların ikisi de asenkron. `get` fonksiyonu için sunucunun yanıtının ilk kısmını geri göndermesini beklememiz gerekir; bu kısım HTTP başlıklarını, çerezleri vb. içerir ve yanıt gövdesinden ayrı olarak iletilebilir. Özellikle gövde çok büyükse, tamamının gelmesi biraz zaman alabilir. Yanıtın _tamamını_ almayı beklememiz gerektiğinden, `text` yöntemi de async'tir.

Rust'taki future'lar _lazy_ olduğundan, bu future'ların ikisini de açıkça await etmemiz gerekir: `await` anahtar sözcüğüyle siz istemedikçe hiçbir şey yapmazlar. (Aslında bir future kullanmazsanız Rust bir derleyici uyarısı gösterir.) Bu, size 13. bölümdeki [“Iterator'lerle Bir Dizi Öğeyi İşleme”][iterators-lazy]<!-- ignore --> bölümünde iterator'lerle ilgili tartışmayı hatırlatabilir. Iterator'ler, `next` yöntemlerini doğrudan çağırmadığınız ya da `for` döngüleri veya kaputun altında `next` kullanan `map` gibi yöntemler aracılığıyla çağırmadığınız sürece hiçbir şey yapmaz. Aynı şekilde future'lar da açıkça istemedikçe hiçbir şey yapmaz. Bu laziness, Rust'ın async kodu yalnızca gerçekten ihtiyaç duyulana kadar çalıştırmaktan kaçınmasını sağlar.

> Not: Bu, 16. bölümdeki [“spawn ile Yeni Bir Thread Oluşturma”][thread-spawn]<!-- ignore -->
> bölümünde `thread::spawn` kullanırken gördüğümüz davranıştan farklıdır; orada başka bir
> thread'e geçirdiğimiz closure hemen çalışmaya başlıyordu. Bu aynı zamanda birçok
> başka dilin async'e yaklaşımından da farklıdır. Ancak Rust'ın, tıpkı iterator'lerde
> olduğu gibi performans garantilerini sağlayabilmesi önemlidir.

`response_text` elimizde olduğunda, onu `Html::parse` kullanarak `Html` türünün bir örneğine ayrıştırabiliriz. Artık ham bir string yerine, HTML ile daha zengin bir veri yapısı olarak çalışmamıza olanak tanıyan bir veri türümüz var. Özellikle, belirli bir CSS seçicisinin ilk eşleşmesini bulmak için `select_first` yöntemini kullanabiliriz. `"title"` string'ini geçerek, varsa belgedeki ilk `<title>` öğesini elde ederiz. Eşleşen hiçbir öğe olmayabileceğinden, `select_first` bir `Option<ElementRef>` döndürür. Son olarak, `Option::map` yöntemini kullanırız; bu yöntem, `Option` içindeki öğe mevcutsa onunla çalışmamıza, değilse hiçbir şey yapmamamıza olanak tanır. (Burada bir `match` ifadesi de kullanabilirdik, ancak `map` daha idiomatiktir.) `map`'a verdiğimiz fonksiyonun gövdesinde, içeriğini almak için `title` üzerinde `inner_html` çağırırız; bu içerik bir `String`'tür. Sonuçta elimizde bir `Option<String>` olur.

Rust'ın `await` anahtar sözcüğünün, await ettiğiniz ifadenin _öncesine_ değil, _sonrasına_ geldiğine dikkat edin. Yani bu bir _postfix_ anahtar sözcüktür. Başka dillerde `async` kullandıysanız bu, alışkın olduğunuzdan farklı olabilir; ancak Rust'ta yöntem zincirleriyle çalışmayı çok daha hoş hale getirir. Sonuç olarak, Liste 17-2'de gösterildiği gibi `page_title` fonksiyonunun gövdesini, `trpl::get` ve `text` fonksiyon çağrılarını aralarında `await` ile zincirleyecek şekilde değiştirebiliriz.

<Listing number="17-2" file-name="src/main.rs" caption="`await` anahtar sözcüğüyle zincirleme">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-02/src/main.rs:chaining}}
```

</Listing>

Böylece ilk async fonksiyonumuzu başarıyla yazmış olduk! Onu çağırmak için `main` içine biraz kod eklemeden önce, yazdıklarımız ve bunların ne anlama geldiği hakkında biraz daha konuşalım.

Rust, `async` anahtar sözcüğüyle işaretlenmiş bir _blok_ gördüğünde, onu `Future` trait'ini uygulayan benzersiz, anonim bir veri türüne derler. Rust, `async` ile işaretlenmiş bir _fonksiyon_ gördüğünde, onu gövdesi bir async blok olan async olmayan bir fonksiyona derler. Bir async fonksiyonun dönüş türü, derleyicinin o async blok için oluşturduğu anonim veri türünün türüdür.

Dolayısıyla, `async fn` yazmak, dönüş türünde bir _future_ döndüren bir fonksiyon yazmakla eşdeğerdir. Derleyici için, Liste 17-1'deki `async fn page_title` gibi bir fonksiyon tanımı, aşağıdaki gibi tanımlanmış async olmayan bir fonksiyonla kabaca eşdeğerdir:

```rust
# extern crate trpl; // mdbook test için gerekli
use std::future::Future;
use trpl::Html;

fn page_title(url: &str) -> impl Future<Output = Option<String>> {
    async move {
        let text = trpl::get(url).await.text().await;
        Html::parse(&text)
            .select_first("title")
            .map(|title| title.inner_html())
    }
}
```

Dönüştürülmüş sürümün her bir parçasını ele alalım:

- 10. bölümdeki [“Parametre Olarak Trait'ler”][impl-trait]<!-- ignore --> bölümünde ele aldığımız `impl Trait` sözdizimini kullanır.
- Döndürülen değer, ilişkili türü `Output` olan `Future` trait'ini uygular. `Output` türünün `Option<String>` olduğuna dikkat edin; bu, `page_title`'nın `async fn` sürümündeki özgün dönüş türüyle aynıdır.
- Özgün fonksiyonun gövdesinde çağrılan tüm kod, bir `async move` bloğu içine sarılır. Blokların ifade olduğunu unutmayın. Bu bloğun tamamı, fonksiyondan döndürülen ifadedir.
- Bu async blok, az önce açıklandığı gibi `Option<String>` türünde bir değer üretir. Bu değer, dönüş türündeki `Output` türüyle eşleşir. Bu, gördüğünüz diğer bloklarla aynıdır.
- Yeni fonksiyon gövdesi, `url` parametresini kullanma biçimi nedeniyle bir `async move` bloğudur. (`async` ile `async move` arasındaki farktan bölümün ilerleyen kısımlarında çok daha fazla söz edeceğiz.)

Artık `main` içinde `page_title` çağrısını yapabiliriz.

<!-- Old headings. Do not remove or links may break. -->

<a id ="determining-a-single-pages-title"></a>

### Bir Runtime ile Async Fonksiyon Çalıştırma {#executing-an-async-function-with-a-runtime}

Başlamak için, Listing 17-3'te gösterildiği gibi tek bir sayfanın başlığını alacağız.
Ne yazık ki bu kod henüz derlenmiyor.

<Listing number="17-3" file-name="src/main.rs" caption="Kullanıcı tarafından sağlanan bir argümanla `main` içinden `page_title` fonksiyonunu çağırma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-03/src/main.rs:main}}
```

</Listing>

Bölüm 12'deki [“Komut Satırı Argümanlarını Kabul Etme”][cli-args]<!-- ignore --> bölümünde komut satırı argümanlarını almak için kullandığımız kalıbın aynısını izliyoruz. Ardından URL argümanını `page_title`'e geçirir ve sonucu await ederiz. Future'ın ürettiği değer bir `Option<String>` olduğundan, sayfanın bir `<title>` olup olmadığını hesaba katarak farklı mesajlar yazdırmak için bir `match` ifadesi kullanırız.

`await` anahtar kelimesini kullanabileceğimiz tek yer async fonksiyonlar ya da bloklardır ve Rust, özel `main` fonksiyonunu `async` olarak işaretlememize izin vermez.

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-03
cargo build
copy just the compiler error
-->

```text
error[E0752]: `main` function is not allowed to be `async`
 --> src/main.rs:6:1
  |
6 | async fn main() {
  | ^^^^^^^^^^^^^^^ `main` function is not allowed to be `async`
```

`main`'nin `async` olarak işaretlenememesinin nedeni, async kodun bir _runtime_'a ihtiyaç duymasıdır: asynchronous kodu çalıştırmanın ayrıntılarını yöneten bir Rust crate. Bir programın `main` fonksiyonu bir runtime'ı _başlatabilir_, ancak kendisi bir runtime _değildir_. (Bunun neden böyle olduğunu birazdan daha ayrıntılı göreceğiz.) Async kod çalıştıran her Rust programının, future'ları çalıştıran bir runtime kurduğu en az bir yeri vardır.

Async'i destekleyen dillerin çoğu bir runtime'ı beraberinde getirir, ancak Rust getirmez. Bunun yerine, her biri hedeflediği kullanım durumuna uygun farklı ödünleşimler yapan birçok farklı async runtime mevcuttur. Örneğin, çok sayıda CPU çekirdeği ve büyük miktarda RAM'e sahip yüksek verimli bir web sunucusunun ihtiyaçları, tek çekirdekli, az miktarda RAM'i olan ve heap allocation yeteneği bulunmayan bir mikrodenetleyicininkinden çok farklıdır. Bu runtime'ları sağlayan crate'ler ayrıca dosya ya da ağ I/O gibi yaygın işlevselliğin async sürümlerini de sıklıkla sunar.

Burada ve bu bölümün geri kalanı boyunca, `trpl` crate'inden gelen `block_on` fonksiyonunu kullanacağız; bu fonksiyon bir future'ı argüman olarak alır ve bu future tamamlanana kadar geçerli thread'i bloklar. Arka planda, `block_on` çağrısı, kendisine geçirilen future'ı çalıştırmak için kullanılan `tokio` crate'ini kullanan bir runtime kurar (`trpl` crate'inin `block_on` davranışı, diğer runtime crate'lerinin `block_on` fonksiyonlarına benzer). Future tamamlandığında `block_on`, future'ın ürettiği değeri döndürür.

`page_title` tarafından döndürülen future'ı doğrudan `block_on`'e geçirebilir ve tamamlandığında, Listing 17-3'te yapmaya çalıştığımız gibi, ortaya çıkan `Option<String>` üzerinde match yapabilirdik. Ancak bölümdeki örneklerin çoğunda (ve gerçek dünyadaki async kodun çoğunda) tek bir async fonksiyon çağrısından fazlasını yapacağız; bu nedenle Listing 17-4'te olduğu gibi bunun yerine bir `async` bloğu geçirip `page_title` çağrısının sonucunu açıkça await edeceğiz.

<Listing number="17-4" caption="`trpl::block_on` ile bir async bloğu await etme" file-name="src/main.rs">

<!-- should_panic,noplayground because mdbook test does not pass args -->

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch17-async-await/listing-17-04/src/main.rs:run}}
```

</Listing>

Bu kodu çalıştırdığımızda, başlangıçta beklediğimiz davranışı elde ederiz:

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-04
cargo build # skip all the build noise
cargo run -- "https://www.rust-lang.org"
# copy the output here
-->

```console
$ cargo run -- "https://www.rust-lang.org"
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.05s
     Running `target/debug/async_await 'https://www.rust-lang.org'`
The title for https://www.rust-lang.org was
            Rust Programming Language
```

Oh be—sonunda çalışan bir async kodumuz oldu! Ancak iki siteyi birbirine karşı yarıştıracak kodu eklemeden önce, dikkatimizi kısaca future'ların nasıl çalıştığına geri çevirelim.

Her _await noktası_—yani kodun `await` anahtar kelimesini kullandığı her yer—kontrolün runtime'a geri verildiği bir yeri temsil eder. Bunun çalışması için Rust'ın, async bloğun içerdiği durumu takip etmesi gerekir; öyle ki runtime başka bir işi başlatabilsin ve sonra ilkini ilerletmeyi denemeye hazır olduğunda geri dönebilsin. Bu, her await noktasında geçerli durumu kaydetmek için aşağıdaki gibi bir enum yazmışsınız gibi işleyen görünmez bir durum makinesidir:

```rust
{{#rustdoc_include ../listings/ch17-async-await/no-listing-state-machine/src/lib.rs:enum}}
```

Ancak her durum arasında geçiş yapan kodu elle yazmak, özellikle koda sonradan daha fazla işlevsellik ve daha fazla durum eklemeniz gerektiğinde, sıkıcı ve hataya açık olurdu. Neyse ki Rust derleyicisi, async kod için durum makinesi veri yapılarını otomatik olarak oluşturur ve yönetir. Veri yapılarıyla ilgili olağan ödünç alma ve sahiplik kuralları yine de geçerlidir ve sevindirici biçimde derleyici bunları bizim için denetlemeyi de üstlenir ve faydalı hata mesajları sunar. Bunlardan birkaçını bölümün ilerleyen kısımlarında ele alacağız.

Sonuçta bu durum makinesini çalıştıracak bir şey gerekir ve o şey bir runtime'dır. (Bu nedenle runtime'lara bakarken _executor_ kavramına rastlayabilirsiniz: bir executor, bir runtime'ın async kodu çalıştırmaktan sorumlu parçasıdır.)

Artık Listing 17-3'te derleyicinin `main` fonksiyonunun kendisini async bir fonksiyon yapmamızı neden engellediğini görebilirsiniz. `main` async bir fonksiyon olsaydı, `main` fonksiyonunun döndürdüğü future için durum makinesini yönetecek başka bir şey gerekirdi, ama `main` programın başlangıç noktasıdır! Bunun yerine, `main` içinde `trpl::block_on` fonksiyonunu çağırarak bir runtime kurduk ve `async` bloğunun döndürdüğü future'ı tamamlanana kadar çalıştırdık.

> Not: Bazı runtime'lar macro'lar sağlar, böylece async bir `main` fonksiyonu _yazabilirsiniz_. Bu macro'lar `async fn main() { ... }`'i normal bir `fn
> main` olacak şekilde yeniden yazar; bu da Listing 17-4'te elle yaptığımız şeyin aynısını yapar: `trpl::block_on`'ün yaptığı gibi bir future'ı tamamlanana kadar çalıştıran bir fonksiyonu çağırır.

Şimdi bu parçaları bir araya getirelim ve eşzamanlı kodun nasıl yazılacağını görelim.

<!-- Old headings. Do not remove or links may break. -->

<a id="racing-our-two-urls-against-each-other"></a>

### İki URL'yi Eşzamanlı Olarak Birbirleriyle Yarıştırma {#racing-two-urls-against-each-other-concurrently}

Listing 17-5'te, komut satırından iletilen iki farklı URL ile `page_title` öğesini çağırıyor ve hangi future önce tamamlanırsa onu seçerek bunları yarıştırıyoruz.

<Listing number="17-5" caption="Hangisinin önce döndüğünü görmek için iki URL için `page_title` öğesini çağırma" file-name="src/main.rs">

<!-- should_panic,noplayground because mdbook does not pass args -->

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch17-async-await/listing-17-05/src/main.rs:all}}
```

</Listing>

Kullanıcının sağladığı URL'lerin her biri için `page_title` öğesini çağırarak başlıyoruz. Elde edilen future'ları `title_fut_1` ve `title_fut_2` olarak kaydediyoruz. Unutmayın, bunlar henüz hiçbir şey yapmaz; çünkü future'lar tembeldir ve biz onları henüz await etmedik. Ardından future'ları `trpl::select` öğesine aktarıyoruz; bu da kendisine iletilen future'lardan hangisinin önce tamamlandığını belirten bir değer döndürür.

> Not: Kaputun altında, `trpl::select` öğesi `futures` crate'inde tanımlanan daha genel bir `select` fonksiyonu üzerine kuruludur. `futures` crate'inin `select` fonksiyonu, `trpl::select` fonksiyonunun yapamadığı pek çok şeyi yapabilir; ancak şimdilik atlayabileceğimiz bazı ek karmaşıklıkları da vardır.

Her iki future da meşru biçimde “kazanabilir,” dolayısıyla bir `Result` döndürmek mantıklı değildir. Bunun yerine `trpl::select`, daha önce görmediğimiz bir tür olan `trpl::Either` türünü döndürür. `Either` türü, iki durumu olması bakımından bir `Result` türüne biraz benzer. Ancak `Result` türünden farklı olarak `Either` içine başarı ya da başarısızlık kavramı işlenmemiştir. Bunun yerine “biri ya da diğeri”ni belirtmek için `Left` ve `Right` kullanır:

```rust
enum Either<A, B> {
    Left(A),
    Right(B),
}
```

`select` fonksiyonu, ilk argüman kazanırsa o future'ın çıktısıyla birlikte `Left` döndürür; ikinci future argümanı kazanırsa _onun_ çıktısıyla birlikte `Right` döndürür. Bu, fonksiyon çağrılırken argümanların göründüğü sırayla eşleşir: ilk argüman ikinci argümanın solundadır.

Ayrıca `page_title` fonksiyonunu, kendisine iletilen aynı URL'yi döndürecek şekilde güncelliyoruz. Böylece, önce dönen sayfada çözümleyebileceğimiz bir `<title>` yoksa bile anlamlı bir mesaj yazdırabiliriz. Bu bilgi elimizde olduğunda, `println!` çıktımızı hem hangi URL'nin önce tamamlandığını hem de o URL'deki web sayfası için varsa `<title>` değerinin ne olduğunu belirtecek şekilde güncelleyerek işi bitiriyoruz.

Artık küçük ama çalışan bir web kazıyıcı (web scraper) oluşturdunuz! Birkaç URL seçin ve komut satırı aracını çalıştırın. Bazı sitelerin diğerlerinden tutarlı biçimde daha hızlı olduğunu, bazı durumlarda ise hangi sitenin daha hızlı olduğunun çalıştırmadan çalıştırmaya değiştiğini görebilirsiniz. Daha da önemlisi, future'larla çalışmanın temellerini öğrendiniz; artık async ile neler yapabileceğimize daha derinlemesine inebiliriz.

[impl-trait]: ch10-02-traits.html#traits-as-parameters
[iterators-lazy]: ch13-02-iterators.html
[thread-spawn]: ch16-01-threads.html#creating-a-new-thread-with-spawn
[cli-args]: ch12-01-accepting-command-line-arguments.html

<!-- TODO: map source link version to version of Rust? -->

[crate-source]: https://github.com/rust-lang/book/tree/main/packages/trpl
[futures-crate]: https://crates.io/crates/futures
[tokio]: https://tokio.rs
