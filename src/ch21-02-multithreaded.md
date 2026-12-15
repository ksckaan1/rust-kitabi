<!-- Old headings. Do not remove or links may break. -->

<a id="turning-our-single-threaded-server-into-a-multithreaded-server"></a>
<a id="from-single-threaded-to-multithreaded-server"></a>

## Tek İş Parçacıklı Sunucudan Çok İş Parçacıklı Sunucuya {#from-a-single-threaded-to-a-multithreaded-server}

Şu anda sunucu her isteği sırayla işleyecek, yani ilk bağlantının işlenmesi bitmeden ikinci bir bağlantıyı işlemeyecektir. Sunucu giderek daha fazla istek alsaydı, bu sıralı yürütme giderek daha az verimli olurdu. Sunucu işlenmesi uzun süren bir istek alırsa, yeni istekler hızlıca işlenebilecek olsa bile sonraki istekler uzun isteğin bitmesini beklemek zorunda kalacaktır. Bunu düzeltmemiz gerekecek, ancak önce sorunu eylem halinde görelim.

<!-- Old headings. Do not remove or links may break. -->

<a id="simulating-a-slow-request-in-the-current-server-implementation"></a>

### Yavaş Bir İsteği Simüle Etmek {#simulating-a-slow-request}

Yavaş işlenen bir isteğin, mevcut sunucu uygulamamıza yapılan diğer istekleri nasıl etkileyebileceğine bakacağız. Listing 21-10, _/sleep_ isteğini, sunucunun yanıt vermeden önce beş saniye uyumasına neden olan simüle edilmiş yavaş bir yanıtla ele almayı uygular.

<Listing number="21-10" file-name="src/main.rs" caption="Beş saniye uyuyarak yavaş bir isteği simüle etme">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-10/src/main.rs:here}}
```

</Listing>

Artık üç durumumuz olduğu için `if` yerine `match` kullanmaya geçtik. String literal değerlerine karşı pattern-match yapabilmek için açıkça bir `request_line` slice'ı üzerinde match yapmamız gerekiyor; `match`, equality metodunun yaptığı gibi otomatik referencing ve dereferencing yapmaz.

İlk kol, Listing 21-9'daki `if` bloğuyla aynıdır. İkinci kol _/sleep_ isteğiyle eşleşir. Bu istek alındığında, sunucu başarılı HTML sayfasını oluşturmadan önce beş saniye uyuyacaktır. Üçüncü kol, Listing 21-9'daki `else` bloğuyla aynıdır.

Sunucumuzun ne kadar ilkel olduğunu görebilirsiniz: Gerçek kütüphaneler, birden çok isteğin tanınmasını çok daha az ayrıntılı bir biçimde ele alırdı!

`cargo run` kullanarak sunucuyu başlatın. Ardından iki tarayıcı penceresi açın: biri _http://127.0.0.1:7878_, diğeri _http://127.0.0.1:7878/sleep_ için. Daha önce olduğu gibi _/_ URI'sini birkaç kez girerseniz, hızlıca yanıt verdiğini göreceksiniz. Ancak _/sleep_ girip ardından _/_ sayfasını yüklerseniz, _/_ sayfasının, `sleep` tam beş saniyesini uyuyana kadar yüklenmediğini göreceksiniz.

Yavaş bir isteğin arkasında isteklerin birikmesini önlemek için kullanabileceğimiz birden çok teknik vardır; Bölüm 17'de yaptığımız gibi async kullanmak da bunlardan biridir; bizim uygulayacağımız ise bir iş parçacığı havuzudur.

### Thread Pool ile Throughput İyileştirme {#improving-throughput-with-a-thread-pool}

Bir _thread pool_, bir görevi yerine getirmeye hazır ve bekleyen, oluşturulmuş thread'lerden oluşan bir gruptur. Program yeni bir görev aldığında, pool'daki thread'lerden birini bu göreve atar ve o thread görevi işler. Pool'daki kalan thread'ler, ilk thread görevini işlerken gelen diğer görevleri yerine getirmek için kullanılabilir durumdadır. İlk thread görevini işlemeyi bitirdiğinde, boşta duran thread'ler havuzuna geri döner ve yeni bir görevi yerine getirmeye hazır olur. Bir thread pool, bağlantıları eşzamanlı olarak işlemenize olanak tanır ve sunucunuzun throughput'unu artırır.

DoS saldırılarına karşı korunmak için pool'daki thread sayısını küçük bir sayıyla sınırlandıracağız; eğer programımız gelen her istek için yeni bir thread oluştursaydı, sunucumuza 10 milyon istek gönderen biri, sunucumuzun tüm kaynaklarını tüketerek ve isteklerin işlenmesini durma noktasına getirerek büyük bir felakete yol açabilirdi.

Öyleyse sınırsız sayıda thread oluşturmak yerine, pool'da sabit sayıda thread'in beklemesini sağlayacağız. Gelen istekler işlenmek üzere pool'a gönderilir. Pool, gelen isteklerden oluşan bir kuyruk tutar. Pool'daki thread'lerin her biri bu kuyruktan bir isteği alır, isteği işler ve ardından kuyruktan bir istek daha ister. Bu tasarımla, _`N`_ thread sayısı olmak üzere, eşzamanlı olarak en fazla _`N`_ isteği işleyebiliriz. Her thread uzun süren bir isteğe yanıt veriyorsa, sonraki istekler kuyrukta yine de birikebilir; ancak bu noktaya ulaşmadan önce işleyebileceğimiz uzun süreli istek sayısını artırmış oluruz.

Bu teknik, bir web sunucusunun throughput'unu artırmanın birçok yolundan yalnızca biridir. Araştırabileceğiniz diğer seçenekler fork/join modeli, tek thread'li async I/O modeli ve çok thread'li async I/O modelidir. Bu konuyla ilgileniyorsanız, diğer çözümler hakkında daha fazla okuyabilir ve bunları uygulamayı deneyebilirsiniz; Rust gibi düşük seviyeli bir dille tüm bu seçenekler mümkündür.

Bir thread pool uygulamaya başlamadan önce, pool'u kullanmanın nasıl görünmesi gerektiğinden bahsedelim. Kod tasarlamaya çalışırken istemci arayüzünü önce yazmak, tasarımınıza rehberlik etmeye yardımcı olabilir. Kodun API'sini, onu çağırmak istediğiniz biçimde yapılandırılacak şekilde yazın; ardından işlevselliği uygulayıp sonra public API'yi tasarlamak yerine, işlevselliği bu yapı içinde uygulayın.

12. Bölüm'deki projede test-driven development kullandığımıza benzer şekilde, burada da compiler-driven development kullanacağız. İstediğimiz fonksiyonları çağıran kodu yazacağız ve ardından kodun çalışması için sırada neyi değiştirmemiz gerektiğini belirlemek üzere derleyicinin hatalarına bakacağız. Ancak bunu yapmadan önce, başlangıç noktası olarak kullanmayacağımız tekniği inceleyeceğiz.

<!-- Old headings. Do not remove or links may break. -->

<a id="code-structure-if-we-could-spawn-a-thread-for-each-request"></a>

#### Her İstek İçin Bir Thread Oluşturma {#spawning-a-thread-for-each-request}

Önce, kodumuzun her bağlantı için yeni bir thread oluşturması durumunda nasıl görüneceğini inceleyelim. Daha önce de belirttiğimiz gibi, sınırsız sayıda thread oluşturma ihtimalinin yol açacağı sorunlar nedeniyle bu bizim nihai planımız değil; ancak önce çalışan bir çok iş parçacıklı sunucu elde etmek için iyi bir başlangıç noktasıdır. Ardından, iyileştirme olarak thread pool'u ekleyeceğiz ve iki çözümü karşılaştırmak daha kolay olacak.

Listing 21-11, `for` döngüsü içinde her stream'i işlemek üzere yeni bir thread oluşturmak için `main` üzerinde yapılacak değişiklikleri gösterir.

<Listing number="21-11" file-name="src/main.rs" caption="Her stream için yeni bir thread oluşturma">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-11/src/main.rs:here}}
```

</Listing>

Bölüm 16'da öğrendiğiniz gibi, `thread::spawn` yeni bir thread oluşturur ve ardından closure içindeki kodu bu yeni thread'de çalıştırır. Bu kodu çalıştırıp tarayıcınızda _/sleep_ adresini, ardından iki tarayıcı sekmesinde daha _/_ adresini açarsanız, _/_ isteklerinin _/sleep_ tamamlanmasını beklemek zorunda kalmadığını gerçekten de görürsünüz. Ancak belirttiğimiz gibi, herhangi bir sınır olmaksızın yeni thread'ler oluşturacağınız için bu eninde sonunda sistemi boğacaktır.

Bölüm 17'den, async ve await'in tam da böyle bir durumda parladığını da hatırlayabilirsiniz! Thread pool'u oluştururken bunu aklınızda tutun ve async ile işlerin nasıl farklı veya aynı görüneceğini düşünün.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-a-similar-interface-for-a-finite-number-of-threads"></a>

#### Sınırlı Sayıda Thread Oluşturma {#creating-a-finite-number-of-threads}

Thread pool'umuzun benzer ve tanıdık bir şekilde çalışmasını istiyoruz; böylece thread'lerden bir thread pool'a geçmek, API'mizi kullanan kodda büyük değişiklikler gerektirmez. Listing 21-12, `thread::spawn` yerine kullanmak istediğimiz `ThreadPool` struct'ının varsayımsal arayüzünü gösterir.

<Listing number="21-12" file-name="src/main.rs" caption="İdeal `ThreadPool` arayüzümüz">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch21-web-server/listing-21-12/src/main.rs:here}}
```

</Listing>

`ThreadPool::new` kullanarak, yapılandırılabilir sayıda thread'e sahip yeni bir thread pool oluşturuyoruz; burada bu sayı dört. Ardından, `for` döngüsünde `pool.execute`, `thread::spawn` ile benzer bir arayüze sahiptir; havuzun her stream için çalıştırması gereken bir closure alır. Closure'ı alıp havuzdaki bir thread'e çalıştırması için veren `pool.execute`'u uygulamamız gerekiyor. Bu kod henüz derlenmeyecek, ancak derleyicinin bize nasıl düzelteceğimiz konusunda yol göstermesi için deneyeceğiz.

<!-- Old headings. Do not remove or links may break. -->

<a id="building-the-threadpool-struct-using-compiler-driven-development"></a>

#### Derleyici Güdümlü Geliştirme ile `ThreadPool` Oluşturma {#building-threadpool-using-compiler-driven-development}

Listing 21-12'deki değişiklikleri _src/main.rs_ dosyasında yapın ve ardından `cargo check` kaynaklı derleyici hatalarını geliştirmemize yön vermek için kullanalım. İlk aldığımız hata şudur:

```console
{{#include ../listings/ch21-web-server/listing-21-12/output.txt}}
```

Harika! Bu hata, bir `ThreadPool` türüne veya modülüne ihtiyacımız olduğunu söylüyor; şimdi bir tane oluşturacağız. `ThreadPool` uygulamamız, web sunucumuzun yaptığı işin türünden bağımsız olacak. Bu nedenle, `hello` crate'ini bir binary crate'ten, `ThreadPool` uygulamamızı barındıracak bir library crate'e dönüştürelim. Bir library crate'e geçtikten sonra, ayrı thread pool kütüphanesini yalnızca web isteklerine hizmet etmek için değil, bir thread pool kullanarak yapmak istediğimiz her türlü iş için de kullanabiliriz.

Şimdilik sahip olabileceğimiz en basit `ThreadPool` struct tanımını içeren bir _src/lib.rs_ dosyası oluşturun:

<Listing file-name="src/lib.rs">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/no-listing-01-define-threadpool-struct/src/lib.rs}}
```

</Listing>

Ardından, _src/main.rs_ dosyasının en üstüne aşağıdaki kodu ekleyerek `ThreadPool` öğesini library crate kapsamına getirmek için _main.rs_ dosyasını düzenleyin:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch21-web-server/no-listing-01-define-threadpool-struct/src/main.rs:here}}
```

</Listing>

Bu kod hâlâ çalışmayacak, ancak ele almamız gereken sonraki hatayı almak için yeniden kontrol edelim:

```console
{{#include ../listings/ch21-web-server/no-listing-01-define-threadpool-struct/output.txt}}
```

Bu hata, sırada `ThreadPool` için `new` adlı bir associated function oluşturmamız gerektiğini gösteriyor. `new` öğesinin, `4` öğesini argüman olarak kabul edebilen bir parametreye sahip olması ve bir `ThreadPool` örneği döndürmesi gerektiğini de biliyoruz. Bu özelliklere sahip en basit `new` fonksiyonunu uygulayalım:

<Listing file-name="src/lib.rs">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/no-listing-02-impl-threadpool-new/src/lib.rs}}
```

</Listing>

`size` parametresinin türü olarak `usize` seçtik, çünkü negatif bir thread sayısının hiçbir anlamı olmadığını biliyoruz. Bu `4` öğesini bir thread koleksiyonundaki öğe sayısı olarak kullanacağımızı da biliyoruz; `usize` türü tam olarak bunun içindir, Bölüm 3'teki [“Tamsayı Türleri”][integer-types]<!--
ignore --> kısmında tartışıldığı gibi.

Kodu yeniden kontrol edelim:

```console
{{#include ../listings/ch21-web-server/no-listing-02-impl-threadpool-new/output.txt}}
```

Şimdi hata, `ThreadPool` üzerinde bir `execute` metodumuz olmadığı için oluşuyor. [“Sonlu Sayıda Thread Oluşturma”](#creating-a-finite-number-of-threads)<!-- ignore --> bölümünden, thread pool'umuzun `thread::spawn` benzeri bir arayüze sahip olmasına karar verdiğimizi hatırlayın. Ayrıca, `execute` fonksiyonunu, kendisine verilen closure'ı alıp çalıştırması için havuzdaki boşta bir thread'e verecek şekilde uygulayacağız.

`ThreadPool` üzerinde, parametre olarak bir closure alan `execute` metodunu tanımlayacağız. Bölüm 13'teki [“Yakalanan Değerleri Closure'lardan Dışarı Taşıma”][moving-out-of-closures]<!-- ignore --> kısmından, closure'ları parametre olarak üç farklı trait ile alabileceğimizi hatırlayın: `Fn`, `FnMut` ve `FnOnce`. Burada hangi closure türünü kullanacağımıza karar vermemiz gerekiyor. Sonunda standart kütüphanenin `thread::spawn` uygulamasına benzer bir şey yapacağımızı biliyoruz; bu nedenle `thread::spawn` imzasının parametresinde hangi bound'ların bulunduğuna bakabiliriz. Dokümantasyon bize aşağıdakini gösteriyor:

```rust,ignore
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
    where
        F: FnOnce() -> T,
        F: Send + 'static,
        T: Send + 'static,
```

Burada ilgilendiğimiz şey `F` tür parametresidir; `T` tür parametresi dönüş değeriyle ilgilidir ve onunla ilgilenmiyoruz. `spawn` öğesinin `F` üzerinde trait bound olarak `FnOnce` kullandığını görebiliriz. Muhtemelen bizim de istediğimiz budur, çünkü sonunda `execute` içinde aldığımız argümanı `spawn` öğesine geçireceğiz. `FnOnce` trait'inin kullanmak istediğimiz trait olduğundan daha da emin olabiliriz; çünkü bir isteği çalıştıran thread, o isteğin closure'ını yalnızca bir kez çalıştıracaktır ve bu da `FnOnce` içindeki `Once` ile eşleşir.

`F` tür parametresinin ayrıca `Send` trait bound'u ve `'static` lifetime bound'u vardır; bunlar bizim durumumuzda kullanışlıdır: closure'ı bir thread'den diğerine aktarmak için `Send` öğesine ve thread'in çalışmasının ne kadar süreceğini bilmediğimiz için `'static` öğesine ihtiyacımız vardır. `ThreadPool` üzerinde, bu bound'lara sahip `F` türünde bir generic parametre alacak bir `execute` metodu oluşturalım:

<Listing file-name="src/lib.rs">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/no-listing-03-define-execute/src/lib.rs:here}}
```

</Listing>

`FnOnce` öğesinden sonra hâlâ `()` kullanıyoruz, çünkü bu `FnOnce`, parametre almayan ve unit type `()` döndüren bir closure'ı temsil eder. Fonksiyon tanımlarında olduğu gibi, dönüş türü imzadan çıkarılabilir; ancak parametremiz olmasa bile yine de parantezlere ihtiyacımız vardır.

Yine, bu `execute` metodunun en basit uygulamasıdır: Hiçbir şey yapmaz, ancak biz yalnızca kodumuzun derlenmesini sağlamaya çalışıyoruz. Yeniden kontrol edelim:

```console
{{#include ../listings/ch21-web-server/no-listing-03-define-execute/output.txt}}
```

Derlendi! Ancak `cargo run` öğesini deneyip tarayıcıda bir istek yaparsanız, bölümün başında gördüğümüz hataları tarayıcıda görürsünüz. Kütüphanemiz henüz `execute` öğesine geçirilen closure'ı gerçekten çağırmıyor!

> Not: Haskell ve Rust gibi katı derleyicilere sahip diller hakkında
> duyabileceğiniz bir söz vardır: “Kod derleniyorsa çalışıyor demektir.” Ancak bu
> söz her zaman doğru değildir. Projemiz derleniyor, fakat kesinlikle hiçbir şey
> yapmıyor! Gerçek ve eksiksiz bir proje geliştiriyor olsaydık, kodun derlendiğini _ve_
> istediğimiz davranışa sahip olduğunu doğrulamak için unit test yazmaya başlamak
> için iyi bir zaman olurdu.

Düşünün: Bir closure yerine bir future çalıştıracak olsaydık burada neler
farklı olurdu?

#### `new` içindeki Thread Sayısını Doğrulama {#validating-the-number-of-threads-in-new}

`new` ve `execute` parametreleriyle hiçbir şey yapmıyoruz. Bu fonksiyonların
gövdelerini istediğimiz davranışla uygulayalım. Başlamak için `new` üzerine
düşünelim. Daha önce `size` parametresi için işaretsiz bir tür seçmiştik, çünkü
negatif sayıda thread'e sahip bir pool mantıklı değildir. Ancak sıfır thread'e sahip
bir pool da mantıklı değildir; oysa sıfır, tamamen geçerli bir `usize` değeridir.
Bir `ThreadPool` örneği döndürmeden önce `size` değerinin sıfırdan büyük olduğunu
denetleyen kod ekleyeceğiz ve Listing 21-13'te gösterildiği gibi, `assert!` macro'sunu
kullanarak sıfır alması durumunda programın panic vermesini sağlayacağız.

<Listing number="21-13" file-name="src/lib.rs" caption="`size` sıfır olduğunda panic vermesi için `ThreadPool::new` uygulaması">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-13/src/lib.rs:here}}
```

</Listing>

Ayrıca `ThreadPool` için doc comment'lerle biraz belgeleme ekledik. 14. Bölüm'de
tartışıldığı gibi, fonksiyonumuzun panic verebileceği durumları belirten bir bölüm
ekleyerek iyi belgeleme uygulamalarına uyduğumuzu unutmayın. `cargo doc --open` komutunu
çalıştırıp `ThreadPool` struct'ına tıklayarak `new` için üretilen dokümanların
nasıl göründüğüne bakmayı deneyin!

Burada yaptığımız gibi `assert!` macro'sunu eklemek yerine, `new` değerini
`build` olarak değiştirebilir ve Listing 12-9'daki I/O projesinde `Config::build` ile
yaptığımız gibi bir `Result` döndürebilirdik. Ancak bu durumda, hiç thread içermeyen
bir thread pool oluşturmaya çalışmanın kurtarılamaz bir hata olması gerektiğine karar
verdik. İddialı hissediyorsanız, `new` fonksiyonuyla karşılaştırmak için aşağıdaki
imzaya sahip `build` adlı bir fonksiyon yazmayı deneyin:

```rust,ignore
pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError> {
```

#### Thread'leri Depolamak İçin Alan Oluşturma {#creating-space-to-store-the-threads}

Artık pool'da depolayacağımız geçerli sayıda thread'e sahip olduğumuzu bilmenin bir yoluna sahibiz; struct'ı döndürmeden önce bu thread'leri oluşturup `ThreadPool` struct'ında depolayabiliriz. Ancak bir thread'i nasıl “depolarız”? Gelin `thread::spawn` imzasına bir kez daha bakalım:

```rust,ignore
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
    where
        F: FnOnce() -> T,
        F: Send + 'static,
        T: Send + 'static,
```

`spawn` fonksiyonu bir `JoinHandle<T>` döndürür; burada `T`, closure'ın döndürdüğü tiptir. Gelin `JoinHandle`'i de kullanmayı deneyelim ve ne olacağını görelim. Bizim durumumuzda thread pool'a ilettiğimiz closure'lar bağlantıyı işleyecek ve hiçbir şey döndürmeyecek, dolayısıyla `T` unit type olan `()` olacaktır.

Listing 21-14'teki kod derlenecek, ancak henüz hiç thread oluşturmuyor. `ThreadPool`'in tanımını `thread::JoinHandle<()>` örneklerinden oluşan bir vektör tutacak şekilde değiştirdik, vektörü `size` kapasitesiyle başlattık, thread'leri oluşturacak bazı kodu çalıştıracak bir `for` döngüsü kurduk ve bunları içeren bir `ThreadPool` örneği döndürdük.

<Listing number="21-14" file-name="src/lib.rs" caption="Thread'leri tutması için `ThreadPool` için bir vektör oluşturma">

```rust,ignore,not_desired_behavior
{{#rustdoc_include ../listings/ch21-web-server/listing-21-14/src/lib.rs:here}}
```

</Listing>

Kütüphane crate'inde `std::thread`'i kapsama dahil ettik, çünkü `ThreadPool`'deki vektörün öğelerinin türü olarak `thread::JoinHandle` kullanıyoruz.

Geçerli bir boyut alındığında, `ThreadPool`'imiz `size` öğe tutabilen yeni bir vektör oluşturur. `with_capacity` fonksiyonu `Vec::new` ile aynı görevi yerine getirir, ancak önemli bir farkla: Vektörde önceden alan ayırır. Vektörde `size` öğe depolamamız gerektiğini bildiğimizden, bu ayırmayı baştan yapmak, öğeler eklendikçe kendini yeniden boyutlandıran `Vec::new` kullanmaktan biraz daha verimlidir.

`cargo check` komutunu yeniden çalıştırdığınızda başarılı olmalıdır.

<!-- Old headings. Do not remove or links may break. -->
<a id ="a-worker-struct-responsible-for-sending-code-from-the-threadpool-to-a-thread"></a>

#### `ThreadPool` Üzerinden Bir Thread'e Kod Gönderme {#sending-code-from-the-threadpool-to-a-thread}

Listing 21-14'teki `for` döngüsünde thread oluşturmayla ilgili bir yorum bırakmıştık. Burada, thread'leri nasıl gerçekten oluşturduğumuza bakacağız. Standart kütüphane, thread oluşturmanın bir yolu olarak `thread::spawn` sağlar ve `thread::spawn`, thread oluşturulur oluşturulmaz çalıştırması gereken bir kod almayı bekler. Ancak bizim durumumuzda thread'leri oluşturup onların daha sonra göndereceğimiz kodu _beklemesini_ istiyoruz. Standart kütüphanenin thread implementasyonu bunu yapmanın herhangi bir yolunu içermez; bunu elle implemente etmemiz gerekir.

Bu davranışı, `ThreadPool` ile thread'ler arasına bu yeni davranışı yönetecek yeni bir veri yapısı ekleyerek implemente edeceğiz. Bu veri yapısına _Worker_ diyeceğiz; bu, havuz (pooling) implementasyonlarında yaygın kullanılan bir terimdir. `Worker` çalıştırılması gereken kodu alır ve kodu kendi thread'i içinde çalıştırır.

Bir restoranın mutfağında çalışan insanları düşünün: Çalışanlar, müşterilerden siparişler gelene kadar bekler ve ardından o siparişleri alıp yerine getirmekten sorumlu olurlar.

Thread pool içinde bir `JoinHandle<()>` vektörü saklamak yerine `Worker` struct'ının örneklerini saklayacağız. Her `Worker`, tek bir `JoinHandle<()>` örneği saklayacak. Ardından `Worker` üzerinde, çalıştırılacak kodun bir closure'ını alıp çalıştırma için hâlihazırda çalışan thread'e gönderecek bir metot implemente edeceğiz. Ayrıca her `Worker`'e bir `id` vereceğiz; böylece günlükleme veya hata ayıklama sırasında havuzdaki farklı `Worker` örneklerini birbirinden ayırt edebileceğiz.

Bir `ThreadPool` oluşturduğumuzda gerçekleşecek yeni süreç şöyledir. Closure'ı thread'e gönderen kodu, `Worker`'i bu şekilde kurduktan sonra implemente edeceğiz:

1. Bir `id` ve bir `JoinHandle<()>` tutan bir `Worker` struct'ı tanımlayın.
2. `ThreadPool`'i, bir `Worker` örnekleri vektörü tutacak şekilde değiştirin.
3. Bir `id` sayısı alan ve `id` ile boş bir closure'la oluşturulmuş bir thread tutan bir `Worker` örneği döndüren bir `Worker::new` fonksiyonu tanımlayın.
4. `ThreadPool::new` içinde, bir `id` üretmek için `for` döngü sayacını kullanın, o `id` ile yeni bir `Worker` oluşturun ve `Worker`'ı vektöre kaydedin.

Zorluklardan hoşlanıyorsanız, Listing 21-15'teki koda bakmadan önce bu değişiklikleri kendi başınıza implemente etmeyi deneyin.

Hazır mısınız? İşte önceki değişiklikleri yapmanın bir yolunu gösteren Listing 21-15.

<Listing number="21-15" file-name="src/lib.rs" caption="`ThreadPool`'i doğrudan thread'ler yerine `Worker` örnekleri tutacak şekilde değiştirme">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-15/src/lib.rs:here}}
```

</Listing>

`ThreadPool` üzerindeki alanın adını `threads` yerine `workers` olarak değiştirdik, çünkü artık `JoinHandle<()>` örnekleri yerine `Worker` örnekleri tutuyor. `for` döngüsündeki sayacı `Worker::new`'e argüman olarak kullanıyoruz ve her yeni `Worker`'ı `workers` adlı vektörde saklıyoruz.

Dışarıdaki kod (örneğin _src/main.rs_ içindeki sunucumuz) `ThreadPool` içinde bir `Worker` struct'ı kullanmaya ilişkin implementasyon ayrıntılarını bilmek zorunda değildir; bu nedenle `Worker` struct'ını ve `new` fonksiyonunu private yaparız. `Worker::new` fonksiyonu, kendisine verdiğimiz `id`'u kullanır ve boş bir closure kullanarak yeni bir thread oluşturarak yaratılan bir `JoinHandle<()>` örneği saklar.

> Not: İşletim sistemi yeterli sistem kaynağı olmadığı için bir thread oluşturamazsa, `thread::spawn` panic'ler. Bu, bazı thread'lerin oluşturulması başarılı olsa bile tüm sunucumuzun panic'lemesine neden olur. Basitlik uğruna bu davranış sorun değildir, ancak üretim amaçlı bir thread pool implementasyonunda büyük olasılıkla [`std::thread::Builder`][builder]<!-- ignore --> ve bunun `Result` döndüren [`spawn`][builder-spawn]<!-- ignore --> metodunu kullanmak isteyeceksiniz.

Bu kod derlenecek ve `ThreadPool::new`'e argüman olarak belirttiğimiz sayıda `Worker` örneğini saklayacaktır. Ancak `execute` içinde aldığımız closure'ı _hâlâ_ işlemiyoruz. Şimdi bunu nasıl yapacağımıza bakalım.

#### Kanallar Aracılığıyla Thread'lere İstek Gönderme {#sending-requests-to-threads-via-channels}

Ele alacağımız bir sonraki sorun, `thread::spawn` değerine verilen closure'ların hiçbir şey yapmamasıdır. Şu anda çalıştırmak istediğimiz closure'ı `execute` metodunda alıyoruz. Ancak `ThreadPool` oluşturulurken her bir `Worker` yarattığımızda çalıştırması için `thread::spawn` değerine bir closure vermemiz gerekiyor.

Yeni oluşturduğumuz `Worker` struct'larının, çalıştırılacak kodu `ThreadPool` içinde tutulan bir kuyruktan almasını ve bu kodu çalışması için kendi thread'ine göndermesini istiyoruz.

16. Bölüm'de öğrendiğimiz kanallar—iki thread arasında iletişim kurmanın basit bir yolu—bu kullanım durumu için mükemmel olurdu. Bir kanalı iş kuyruğu olarak kullanacağız; `execute`, bir işi `ThreadPool` üzerinden `Worker` örneklerine gönderecek, onlar da işi kendi thread'ine gönderecek. Plan şu:

1. `ThreadPool` bir kanal oluşturacak ve göndericiyi elinde tutacak.
2. Her `Worker` alıcıyı elinde tutacak.
3. Kanal üzerinden göndermek istediğimiz closure'ları tutacak yeni bir `Job` struct'ı oluşturacağız.
4. `execute` metodu, çalıştırmak istediği işi gönderici aracılığıyla gönderecek.
5. Thread'inde `Worker`, alıcısı üzerinde döngü yapacak ve aldığı işlerin closure'larını çalıştıracak.

`ThreadPool::new` içinde bir kanal oluşturarak ve Listing 21-16'da gösterildiği gibi göndericiyi `ThreadPool` örneğinde tutarak başlayalım. `Job` struct'ı şimdilik hiçbir şey tutmuyor ancak kanal üzerinden göndereceğimiz öğenin türü olacak.

<Listing number="21-16" file-name="src/lib.rs" caption="`Job` örneklerini ileten bir kanalın göndericisini depolamak için `ThreadPool`'i değiştirme">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-16/src/lib.rs:here}}
```

</Listing>

`ThreadPool::new` içinde yeni kanalımızı oluşturuyoruz ve pool'un göndericiyi tutmasını sağlıyoruz. Bu başarıyla derlenecek.

Thread pool kanalı oluştururken kanalın alıcısını her bir `Worker` örneğine geçirmeyi deneyelim. `Worker` örneklerinin başlattığı thread'de alıcıyı kullanmak istediğimizi biliyoruz, bu yüzden closure içinde `receiver` parametresine referans vereceğiz. Listing 21-17'deki kod henüz tam olarak derlenmeyecek.

<Listing number="21-17" file-name="src/lib.rs" caption="Alıcıyı her bir `Worker` örneğine geçirme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch21-web-server/listing-21-17/src/lib.rs:here}}
```

</Listing>

Küçük ve anlaşılır değişiklikler yaptık: Alıcıyı `Worker::new` metoduna geçiriyoruz ve ardından closure içinde kullanıyoruz.

Bu kodu kontrol etmeye çalıştığımızda şu hatayı alırız:

```console
{{#include ../listings/ch21-web-server/listing-21-17/output.txt}}
```

Kod, `receiver` değerini birden fazla `Worker` örneğine geçirmeye çalışıyor. Bu işe yaramayacak; 16. Bölüm'den hatırlayacağınız gibi, Rust'ın sağladığı kanal uygulaması çoklu _üretici_, tek _tüketici_ yapısındadır. Bu, bu kodu düzeltmek için kanalın tüketici ucunu basitçe klonlayamayacağımız anlamına gelir. Ayrıca bir mesajı birden fazla tüketiciye birden çok kez göndermek de istemiyoruz; her mesajın bir kez işlenmesi için birden fazla `Worker` örneğiyle tek bir mesaj listesi istiyoruz.

Ek olarak, kanal kuyruğundan bir iş almak `receiver` değerini değiştirmeyi içerir, dolayısıyla thread'lerin `receiver` değerini paylaşması ve değiştirmesi için güvenli bir yola ihtiyacı vardır; aksi halde yarış koşullarıyla karşılaşabiliriz (16. Bölüm'de ele alındığı gibi).

16. Bölüm'de tartışılan thread-safe smart pointer'ları hatırlayın: Sahipliği birden fazla thread arasında paylaşmak ve thread'lerin değeri değiştirmesine izin vermek için `Arc<Mutex<T>>` kullanmamız gerekir. `Arc` türü, birden fazla `Worker` örneğinin alıcıya sahip olmasına izin verecek ve `Mutex`, aynı anda yalnızca bir `Worker` örneğinin alıcıdan bir iş almasını sağlayacak. Listing 21-18 yapmamız gereken değişiklikleri gösteriyor.

<Listing number="21-18" file-name="src/lib.rs" caption="`Arc` ve `Mutex` kullanarak alıcıyı `Worker` örnekleri arasında paylaşma">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-18/src/lib.rs:here}}
```

</Listing>

`ThreadPool::new` içinde alıcıyı bir `Arc` ve bir `Mutex` içine koyuyoruz. Her yeni `Worker` için referans sayısını artırmak amacıyla `Arc` değerini klonluyoruz; böylece `Worker` örnekleri alıcının sahipliğini paylaşabilir.

Bu değişikliklerle kod derleniyor! Hedefe yaklaşıyoruz!

#### `execute` Metodunu Uygulama {#implementing-the-execute-method}

Sonunda `ThreadPool` üzerinde `execute` metodunu uygulayalım. Ayrıca `Job` öğesini bir struct'tan, `execute` tarafından alınan closure türünü tutan bir trait object için type alias'a dönüştüreceğiz. Bölüm 20'deki [“Tür Eş Anlamlıları ve Tür Takma Adları”][type-aliases]<!-- ignore --> kısmında tartışıldığı gibi, type alias'lar uzun türleri kullanım kolaylığı için kısaltmamıza olanak tanır. Liste 21-19'a bakın.

<Listing number="21-19" file-name="src/lib.rs" caption="Her closure'ı tutan bir `Box` için `Job` type alias'ı oluşturma ve ardından işi kanal üzerinden gönderme">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-19/src/lib.rs:here}}
```

</Listing>

`execute` içinde aldığımız closure'ı kullanarak yeni bir `Job` örneği oluşturduktan sonra, o işi kanalın gönderen ucundan gönderiyoruz. Gönderme başarısız olursa diye `send` üzerinde `unwrap` çağırıyoruz. Bu, örneğin tüm thread'lerimizin çalışmasını durdurursak, yani alıcı uç yeni mesajları almayı bırakmışsa gerçekleşebilir. Şu anda thread'lerimizin çalışmasını durduramayız: Thread'lerimiz pool var olduğu sürece çalışmaya devam eder. `unwrap` kullanmamızın nedeni, başarısızlık durumunun gerçekleşmeyeceğini bilmemizdir, ancak derleyici bunu bilmez.

Ama henüz tam olarak bitirmedik! `Worker` içinde, `thread::spawn`'e aktarılan closure'ımız hâlâ kanalın alıcı ucuna yalnızca _referans veriyor_. Bunun yerine closure'ın sonsuza dek döngü yapmasına, kanalın alıcı ucundan bir iş istemesine ve bir tane aldığında işi çalıştırmasına ihtiyacımız var. Liste 21-20'de gösterilen değişikliği `Worker::new` üzerinde yapalım.

<Listing number="21-20" file-name="src/lib.rs" caption="`Worker` örneğinin thread'inde işleri alma ve çalıştırma">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-20/src/lib.rs:here}}
```

</Listing>

Burada, mutex'i elde etmek için önce `receiver` üzerinde `lock` çağırıyoruz, ardından herhangi bir hatada panic yapmak için `unwrap` çağırıyoruz. Mutex _poisoned_ durumundaysa kilit edinme başarısız olabilir; bu, başka bir thread kilidi bırakmak yerine onu elinde tutarken panic yaptıysa gerçekleşebilir. Bu durumda, bu thread'in panic yapması için `unwrap` çağırmak doğru eylemdir. Bu `unwrap` değerini, sizin için anlamlı bir hata mesajına sahip bir `expect` ile değiştirmekten çekinmeyin.

Mutex üzerindeki kilidi alırsak, kanaldan bir `Job` almak için `recv` çağırıyoruz. Son bir `unwrap` burada da herhangi bir hatayı atlar; bu hatalar, alıcı kapandığında `send` metodunun `Err` döndürmesine benzer şekilde, göndereni elinde tutan thread kapanırsa ortaya çıkabilir.

`recv` çağrısı bloklar; bu nedenle henüz bir iş yoksa, geçerli thread bir iş hazır olana kadar bekler. `Mutex<T>`, aynı anda yalnızca bir `Worker` thread'inin iş istemeye çalışmasını sağlar.

Thread pool'umuz artık çalışır durumda! Ona bir `cargo run` verin ve birkaç istek yapın:

<!-- manual-regeneration
cd listings/ch21-web-server/listing-21-20
cargo run
make some requests to 127.0.0.1:7878
Can't automate because the output depends on making requests
-->

```console
$ cargo run
   Compiling hello v0.1.0 (file:///projects/hello)
warning: field `workers` is never read
 --> src/lib.rs:7:5
  |
6 | pub struct ThreadPool {
  |            ---------- field in this struct
7 |     workers: Vec<Worker>,
  |     ^^^^^^^
  |
  = note: `#[warn(dead_code)]` on by default

warning: fields `id` and `thread` are never read
  --> src/lib.rs:48:5
   |
47 | struct Worker {
   |        ------ fields in this struct
48 |     id: usize,
   |     ^^
49 |     thread: thread::JoinHandle<()>,
   |     ^^^^^^

warning: `hello` (lib) generated 2 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.91s
     Running `target/debug/hello`
Worker 0 got a job; executing.
Worker 2 got a job; executing.
Worker 1 got a job; executing.
Worker 3 got a job; executing.
Worker 0 got a job; executing.
Worker 2 got a job; executing.
Worker 1 got a job; executing.
Worker 3 got a job; executing.
Worker 0 got a job; executing.
Worker 2 got a job; executing.
```

Başarılı! Artık bağlantıları eşzamansız olarak yürüten bir thread pool'umuz var. Hiçbir zaman dörtten fazla thread oluşturulmaz; bu nedenle sunucu çok sayıda istek alırsa sistemimiz aşırı yüklenmez. _/sleep_ adresine bir istek yaparsak, sunucu başka bir thread'in bunları çalıştırmasını sağlayarak diğer isteklere de hizmet verebilecektir.

> Not: _/sleep_ adresini birden fazla tarayıcı penceresinde aynı anda açarsanız,
> bunlar beş saniyelik aralıklarla birer birer yüklenebilir. Bazı web tarayıcıları,
> önbelleğe alma nedenleriyle aynı isteğin birden çok örneğini sırayla çalıştırır. Bu
> sınırlama web sunucumuzdan kaynaklanmaz.

Listeler 21-18, 21-19 ve 21-20'deki kodun, yapılacak iş için closure yerine future'lar kullansaydık nasıl farklı olacağını düşünmek için duraklamak iyi bir zaman. Hangi türler değişirdi? Metot imzaları, değişecekse nasıl farklı olurdu? Kodun hangi kısımları aynı kalırdı?

Bölüm 17 ve Bölüm 19'da `while let` döngüsünü öğrendikten sonra, `Worker` thread kodunu neden Liste 21-21'de gösterildiği gibi yazmadığımızı merak ediyor olabilirsiniz.

<Listing number="21-21" file-name="src/lib.rs" caption="`while let` kullanan alternatif bir `Worker::new` uygulaması">

```rust,ignore,not_desired_behavior
{{#rustdoc_include ../listings/ch21-web-server/listing-21-21/src/lib.rs:here}}
```

</Listing>

Bu kod derlenir ve çalışır ancak istenen threading davranışıyla sonuçlanmaz: Yavaş bir istek, diğer isteklerin yine de işlenmeyi beklemesine neden olur. Nedeni biraz inceliklidir: `Mutex` struct'ının public `unlock` method'u yoktur; çünkü kilidin sahipliği, `lock` method'unun döndürdüğü `LockResult<MutexGuard<T>>` içindeki `MutexGuard<T>`'nin lifetime'ına dayanır. Derleme zamanında borrow checker, `Mutex` tarafından korunan bir kaynağa, kilidi tutmadığımız sürece erişilemeyeceği kuralını uygulayabilir. Ancak bu uygulama, `MutexGuard<T>`'nin lifetime'ına dikkat etmezsek kilidin amaçlanandan daha uzun süre tutulmasına da yol açabilir.

Listing 21-20'de `let job =
receiver.lock().unwrap().recv().unwrap();` kullanan kod çalışır; çünkü `let` ile eşittir işaretinin sağ tarafındaki ifadede kullanılan herhangi bir geçici değer, `let` deyimi sona erdiğinde hemen drop edilir. Ancak `while
let` (`if let` ve `match` dahil) geçici değerleri ilgili bloğun sonuna kadar drop etmez. Listing 21-21'de kilit, `job()` çağrısı boyunca tutulmaya devam eder; bu da diğer `Worker` örneklerinin iş alamayacağı anlamına gelir.

[type-aliases]: ch20-03-advanced-types.html#type-synonyms-and-type-aliases
[integer-types]: ch03-02-data-types.html#integer-types
[moving-out-of-closures]: ch13-01-closures.html#moving-captured-values-out-of-closures
[builder]: ../std/thread/struct.Builder.html
[builder-spawn]: ../std/thread/struct.Builder.html#method.spawn
