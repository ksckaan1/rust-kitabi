## Tek İş Parçacıklı Bir Web Sunucusu Oluşturma {#building-a-single-threaded-web-server}

Tek iş parçacıklı bir web sunucusunu çalışır hale getirerek başlayacağız. Başlamadan önce, web sunucuları oluşturmada kullanılan protokollere kısa bir genel bakış atalım. Bu protokollerin ayrıntıları bu kitabın kapsamı dışındadır, ancak kısa bir genel bakış ihtiyacınız olan bilgiyi size verecektir.

Web sunucularında kullanılan iki ana protokol _Hypertext Transfer Protocol_ _(HTTP)_ ve _Transmission Control Protocol_ _(TCP)_'dir. Her iki protokol de _istek-yanıt_ protokolleridir; yani bir _istemci_ istekleri başlatır ve bir _sunucu_ istekleri dinleyip istemciye bir yanıt sağlar. Bu isteklerin ve yanıtların içeriği protokoller tarafından tanımlanır.

TCP, bilginin bir sunucudan diğerine nasıl gittiğinin ayrıntılarını tanımlayan ancak bu bilginin ne olduğunu belirtmeyen daha düşük seviyeli bir protokoldür. HTTP, isteklerin ve yanıtların içeriğini tanımlayarak TCP'nin üzerine inşa edilir. Teknik olarak HTTP'yi diğer protokollerle kullanmak mümkündür, ancak vakaların büyük çoğunluğunda HTTP verilerini TCP üzerinden gönderir. TCP ve HTTP isteklerinin ve yanıtlarının ham byte'ları ile çalışacağız.

### TCP Bağlantısını Dinleme {#listening-to-the-tcp-connection}

Web sunucumuzun bir TCP bağlantısını dinlemesi gerekiyor, bu yüzden üzerinde çalışacağımız ilk kısım bu olacak. Standart kütüphane bunu yapmamızı sağlayan bir `std::net` modülü sunar. Hadi her zamanki şekilde yeni bir proje oluşturalım:

```console
$ cargo new hello
     Created binary (application) `hello` project
$ cd hello
```

Şimdi başlamak için Listing 21-1'deki kodu _src/main.rs_ dosyasına girin. Bu kod, gelen TCP stream'lerini yerel `127.0.0.1:7878` adresinde dinleyecektir. Gelen bir stream aldığında `Connection established!` yazdıracaktır.

<Listing number="21-1" file-name="src/main.rs" caption="Gelen stream'leri dinleme ve bir stream aldığımızda bir mesaj yazdırma">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-01/src/main.rs}}
```

</Listing>

`TcpListener` kullanarak `127.0.0.1:7878` adresinde TCP bağlantılarını dinleyebiliriz. Adreste, iki nokta üst üste öncesindeki kısım bilgisayarınızı temsil eden bir IP adresidir (bu her bilgisayarda aynıdır ve özellikle yazarların bilgisayarını temsil etmez) ve `7878` de porttur. Bu portu iki nedenden dolayı seçtik: HTTP normalde bu portta kabul edilmez, dolayısıyla sunucumuz makinenizde çalışıyor olabilecek herhangi bir web sunucusuyla çakışma olasılığı düşüktür ve 7878, telefon tuş takımında _rust_ yazılışıdır.

Bu senaryodaki `bind` fonksiyonu, yeni bir `TcpListener` örneği döndürmesi bakımından `new` fonksiyonu gibi çalışır. Fonksiyona `bind` adı verilmesinin nedeni, ağ oluşturmada dinlenecek bir porta bağlanmanın “bir porta bind etme” olarak bilinmesidir.

`bind` fonksiyonu bir `Result<T, E>` döndürür; bu, bind işleminin başarısız olabileceğini gösterir; örneğin, programımızın iki örneğini çalıştırırsak ve dolayısıyla aynı portu dinleyen iki programımız olursa. Yalnızca öğrenme amacıyla basit bir sunucu yazdığımız için bu tür hataları ele almakla ilgilenmeyeceğiz; bunun yerine hatalar olursa programı durdurmak için `unwrap` kullanacağız.

`TcpListener` üzerindeki `incoming` metodu bize bir stream dizisi (daha spesifik olarak `TcpStream` türünden stream'ler) veren bir iterator döndürür. Tek bir _stream_, istemci ile sunucu arasındaki açık bir bağlantıyı temsil eder. _Connection_, istemcinin sunucuya bağlandığı, sunucunun bir yanıt oluşturduğu ve sunucunun bağlantıyı kapattığı tam istek ve yanıt sürecinin adıdır. Bu nedenle, istemcinin ne gönderdiğini görmek için `TcpStream`'den okuyacak ve ardından verileri istemciye geri göndermek için yanıtımızı stream'e yazacağız. Genel olarak, bu `for` döngüsü her bağlantıyı sırayla işleyecek ve işlememiz için bize bir dizi stream üretecektir.

Şimdilik stream'i ele almamız, stream'de herhangi bir hata varsa programımızı sonlandırmak için `unwrap` çağırmaktan ibarettir; hata yoksa program bir mesaj yazdırır. Bir sonraki kod listesinde başarı durumu için daha fazla işlevsellik ekleyeceğiz. Bir istemci sunucuya bağlandığında `incoming` metodundan hata almamızın nedeni, aslında bağlantılar üzerinde yineleme yapmıyor olmamızdır. Bunun yerine _bağlantı denemeleri_ üzerinde yineleme yapıyoruz. Bağlantı birçok nedenden dolayı başarısız olabilir; bunların çoğu işletim sistemine özgüdür. Örneğin, birçok işletim sisteminin destekleyebileceği eşzamanlı açık bağlantı sayısına bir sınırı vardır; bu sayının ötesindeki yeni bağlantı denemeleri, açık bağlantılardan bazıları kapatılana kadar bir hata üretecektir.

Bu kodu çalıştırmayı deneyelim! Terminalde `cargo run` komutunu çalıştırın ve ardından bir web tarayıcısında _127.0.0.1:7878_ adresini yükleyin. Tarayıcı “Connection reset” gibi bir hata mesajı göstermelidir çünkü sunucu şu anda herhangi bir veri geri göndermiyordur. Ancak terminalinize baktığınızda, tarayıcı sunucuya bağlandığında yazdırılan birkaç mesaj görmelisiniz!

```text
     Running `target/debug/hello`
Connection established!
Connection established!
Connection established!
```

Bazen tek bir tarayıcı isteği için birden fazla mesaj yazdırıldığını görürsünüz; bunun nedeni, tarayıcının sayfa için bir istek yapmasının yanı sıra tarayıcı sekmesinde görünen _favicon.ico_ simgesi gibi diğer kaynaklar için de istek yapması olabilir.

Ayrıca tarayıcı, sunucu herhangi bir veriyle yanıt vermediği için sunucuya birden fazla kez bağlanmaya çalışıyor olabilir. `stream` kapsam dışına çıkıp döngünün sonunda drop edildiğinde, bağlantı `drop` implementasyonunun bir parçası olarak kapatılır. Tarayıcılar bazen kapalı bağlantılarla yeniden deneme yaparak başa çıkar, çünkü sorun geçici olabilir.

Tarayıcılar ayrıca bazen herhangi bir istek göndermeden sunucuya birden fazla bağlantı açar; böylece daha sonra istek *gerçekten* gönderirlerse bu istekler daha hızlı gerçekleşebilir. Bu olduğunda, sunucumuz o bağlantı üzerinden herhangi bir istek olup olmadığına bakmaksızın her bağlantıyı görür. Örneğin, Chrome tabanlı tarayıcıların birçok sürümü bunu yapar; gizli tarama modunu kullanarak veya farklı bir tarayıcı kullanarak bu optimizasyonu devre dışı bırakabilirsiniz.

Önemli olan nokta, bir TCP bağlantısına yönelik bir handle elde etmeyi başarmış olmamızdır!

Kodun belirli bir sürümünü çalıştırmayı bitirdiğinizde programı <kbd>ctrl</kbd>-<kbd>C</kbd> tuşlarına basarak durdurmayı unutmayın. Ardından, en yeni kodu çalıştırdığınızdan emin olmak için her kod değişikliği setinden sonra `cargo run` komutunu çalıştırarak programı yeniden başlatın.

### İsteği Okuma {#reading-the-request}

Tarayıcıdan gelen isteği okuma işlevselliğini uygulayalım! Önce bir bağlantı alma ve ardından bağlantıyla ilgili bir işlem yapma sorumluluklarını birbirinden ayırmak için bağlantıları işleyen yeni bir fonksiyon başlatacağız. Bu yeni `handle_connection` fonksiyonunda TCP stream'inden veri okuyup yazdıracağız; böylece tarayıcıdan gönderilen verileri görebileceğiz. Kodu Listing 21-2'deki gibi olacak şekilde değiştirin.

<Listing number="21-2" file-name="src/main.rs" caption="`TcpStream`'den okuma ve verileri yazdırma">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-02/src/main.rs}}
```

</Listing>

Stream'den okuma ve stream'e yazma yapmamıza olanak tanıyan trait'lere ve türlere erişebilmek için `std::io::BufReader` ve `std::io::prelude`'u kapsama getiriyoruz. `main` fonksiyonundaki `for` döngüsünde artık bir bağlantı kurduğumuzu belirten bir mesaj yazdırmak yerine yeni `handle_connection` fonksiyonunu çağırıp `stream`'i ona aktarıyoruz.

`handle_connection` fonksiyonunda, `stream`'e bir reference'ı saran yeni bir `BufReader` örneği oluşturuyoruz. `BufReader`, `std::io::Read` trait metodlarına yapılan çağrıları bizim adımıza yöneterek buffering ekler.

Tarayıcının sunucumuza gönderdiği isteğin satırlarını toplamak için `http_request` adlı bir değişken oluşturuyoruz. Bu satırları bir vector içinde toplamak istediğimizi `Vec<_>` tür ek açıklamasını ekleyerek belirtiyoruz.

`BufReader`, `lines` metodunu sağlayan `std::io::BufRead` trait'ini implement eder. `lines` metodu, veri akışını her yeni satır baytı gördüğünde bölerek bir `Result<String, std::io::Error>` iterator'ı döndürür. Her bir `String`'i elde etmek için her `Result` üzerinde `map` ve `unwrap` kullanıyoruz. Veri geçerli UTF-8 değilse ya da stream'den okumada bir sorun olduysa `Result` bir hata olabilir. Yine de bir üretim programı bu hataları daha zarif bir şekilde ele almalıdır; ancak biz basitlik adına hata durumunda programı durdurmayı tercih ediyoruz.

Tarayıcı, HTTP isteğinin sonunu art arda iki yeni satır karakteri göndererek bildirir; dolayısıyla stream'den bir istek almak için boş string olan bir satıra ulaşana dek satırları alıyoruz. Satırları vector içinde topladıktan sonra, web tarayıcısının sunucumuza gönderdiği talimatlara bir göz atabilmek için onları güzel debug biçimlendirmesi kullanarak yazdırıyoruz.

Bu kodu deneyelim! Programı başlatın ve bir web tarayıcısında yeniden bir istek yapın. Tarayıcıda hâlâ bir hata sayfası alacağımızı, ancak programımızın terminaldeki çıktısının artık aşağıdakine benzer görüneceğini unutmayın:

<!-- manual-regeneration
cd listings/ch21-web-server/listing-21-02
cargo run
make a request to 127.0.0.1:7878
Can't automate because the output depends on making requests
-->

```console
$ cargo run
   Compiling hello v0.1.0 (file:///projects/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s
     Running `target/debug/hello`
Request: [
    "GET / HTTP/1.1",
    "Host: 127.0.0.1:7878",
    "User-Agent: Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:99.0) Gecko/20100101 Firefox/99.0",
    "Accept: text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8",
    "Accept-Language: en-US,en;q=0.5",
    "Accept-Encoding: gzip, deflate, br",
    "DNT: 1",
    "Connection: keep-alive",
    "Upgrade-Insecure-Requests: 1",
    "Sec-Fetch-Dest: document",
    "Sec-Fetch-Mode: navigate",
    "Sec-Fetch-Site: none",
    "Sec-Fetch-User: ?1",
    "Cache-Control: max-age=0",
]
```

Tarayıcınıza bağlı olarak biraz farklı bir çıktı alabilirsiniz. Artık istek verilerini yazdırdığımıza göre, isteğin ilk satırında `GET` sonrasındaki yola bakarak tek bir tarayıcı isteğinden neden birden çok bağlantı aldığımızı görebiliriz. Tekrarlanan bağlantıların hepsi _/_ yolunu istiyorsa, tarayıcının programımızdan bir yanıt alamadığı için _/_ yolunu tekrar tekrar getirmeye çalıştığını biliyoruz.

Tarayıcının programımızdan ne istediğini anlamak için bu istek verilerini parçalarına ayıralım.

<!-- Old headings. Do not remove or links may break. -->

<a id="a-closer-look-at-an-http-request"></a>
<a id="looking-closer-at-an-http-request"></a>

### Bir HTTP Request'e Daha Yakından Bakmak {#looking-more-closely-at-an-http-request}

HTTP metin tabanlı bir protokoldür ve bir request şu biçimi alır:

```text
Method Request-URI HTTP-Version CRLF
headers CRLF
message-body
```

İlk satır, istemcinin ne talep ettiğine dair bilgi taşıyan _request line_'dır. Request line'ın ilk kısmı, kullanılan metodu belirtir; `GET` veya `POST` gibi. Bu, istemcinin bu request'i nasıl yaptığını açıklar. Bizim istemcimiz bir `GET` request'i kullandı; bu, bilgi istediği anlamına gelir.

Request line'ın sonraki kısmı _/_; istemcinin talep ettiği _uniform resource identifier_ _(URI)_'yi belirtir. Bir URI, bir _uniform resource locator_ _(URL)_ ile neredeyse aynıdır ama tam olarak değil. Bu bölümdeki amaçlarımız açısından URI'ler ile URL'ler arasındaki fark önemli değildir; ancak HTTP spec'i _URI_ terimini kullanır, dolayısıyla burada _URI_ yerine zihnimizde _URL_ koyabiliriz.

Son kısım, istemcinin kullandığı HTTP sürümüdür ve ardından request line bir CRLF dizisiyle sona erer. (_CRLF_, _carriage return_ ve _line feed_ anlamına gelir; bunlar daktilo günlerinden kalma terimlerdir!) CRLF dizisi `\r\n` olarak da yazılabilir; burada `\r` carriage return, `\n` ise line feed'dir. _CRLF sequence_, request line'ı request verisinin geri kalanından ayırır. CRLF yazdırıldığında `\r\n` yerine yeni bir satırın başladığını gördüğümüzü unutmayın.

Programımızı şimdiye kadar çalıştırarak aldığımız request line verisine baktığımızda, metodun `GET`, request URI'nin _/_ ve sürümün `HTTP/1.1` olduğunu görüyoruz.

Request line'dan sonra `Host:`'tan itibaren kalan satırlar header'lardır. `GET` request'lerinin body'si yoktur.

Request verisinin nasıl değiştiğini görmek için farklı bir tarayıcıdan request yapmayı veya _127.0.0.1:7878/test_ gibi farklı bir adres istemeyi deneyin.

Artık tarayıcının ne istediğini bildiğimize göre, biraz veri geri gönderelim!

### Bir Yanıt Yazmak {#writing-a-response}

Bir istemci isteğine yanıt olarak veri göndermeyi uygulayacağız.
Yanıtlar aşağıdaki biçime sahiptir:

```text
HTTP-Version Status-Code Reason-Phrase CRLF
headers CRLF
message-body
```

İlk satır, yanıtta kullanılan HTTP sürümünü, isteğin sonucunu özetleyen sayısal
bir durum kodunu ve durum kodunun metinsel açıklamasını sağlayan bir neden
ifadesini içeren bir _durum satırıdır_ (status line). CRLF dizisinden sonra
başlıklar, bir CRLF dizisi daha ve yanıtın gövdesi gelir.

İşte HTTP sürümü 1.1'i kullanan, 200 durum kodu ve OK neden ifadesi olan, başlığı
ve gövdesi bulunmayan örnek bir yanıt:

```text
HTTP/1.1 200 OK\r\n\r\n
```

200 durum kodu standart başarı yanıtıdır. Bu metin, küçük bir başarılı HTTP
yanıtıdır. Bunu, başarılı bir isteğe yanıtımız olarak stream'e yazalım!
`handle_connection` fonksiyonundan istek verilerini yazdıran `println!`'i kaldırın
ve Listing 21-3'teki kodla değiştirin.

<Listing number="21-3" file-name="src/main.rs" caption="stream'e küçük, başarılı bir HTTP yanıtı yazmak">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-03/src/main.rs:here}}
```

</Listing>

İlk yeni satır, başarı mesajının verilerini tutan `response` değişkenini tanımlar.
Ardından, string verilerini baytlara dönüştürmek için `response` üzerinde
`as_bytes` çağırırız. `stream` üzerindeki `write_all` metodu bir `&[u8]` alır ve bu
baytları doğrudan bağlantı üzerinden gönderir. `write_all` işlemi başarısız
olabileceğinden, daha önce olduğu gibi herhangi bir hata sonucunda `unwrap`
kullanırız. Yine, gerçek bir uygulamada burada hata işleme eklerdiniz.

Bu değişikliklerle kodumuzu çalıştırıp bir istek yapalım. Artık terminale herhangi
bir veri yazdırmıyoruz, dolayısıyla Cargo'nun çıktısı dışında bir çıktı
görmeyeceğiz. Web tarayıcınızda _127.0.0.1:7878_ adresini açtığınızda, hata
yerine boş bir sayfa almalısınız. Bir HTTP isteğini alma ve bir yanıt göndermeyi
elle kodladınız!

### Gerçek HTML Döndürme {#returning-real-html}

Şimdi boş bir sayfadan daha fazlasını döndürme işlevini hayata geçirelim. Proje dizininizin kökünde, _src_ dizininde değil, _hello.html_ adında yeni bir dosya oluşturun. İstediğiniz herhangi bir HTML'i girebilirsiniz; Listing 21-4 bir olasılığı gösteriyor.

<Listing number="21-4" file-name="hello.html" caption="Bir yanıtta döndürülecek örnek HTML dosyası">

```html
{{#include ../listings/ch21-web-server/listing-21-05/hello.html}}
```

</Listing>

Bu, bir başlık ve biraz metin içeren minimal bir HTML5 belgesidir. Bir istek alındığında bunu sunucudan döndürmek için `handle_connection` fonksiyonunu Listing 21-5'te gösterildiği gibi değiştirerek HTML dosyasını okuyacak, yanıta gövde olarak ekleyecek ve göndereceğiz.

<Listing number="21-5" file-name="src/main.rs" caption="*hello.html* dosyasının içeriğini yanıtın gövdesi olarak gönderme">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-05/src/main.rs:here}}
```

</Listing>

Standart kütüphanenin dosya sistemi modülünü kapsama almak için `use` ifadesine `fs` ekledik. Bir dosyanın içeriğini bir string'e okumaya yönelik kod size tanıdık gelecektir; bunu Listing 12-4'te I/O projemiz için bir dosyanın içeriğini okurken kullanmıştık.

Ardından, dosyanın içeriğini başarılı yanıtın gövdesi olarak eklemek için `format!` kullanıyoruz. Geçerli bir HTTP yanıtı sağlamak amacıyla, yanıt gövdemizin boyutuna—bu durumda `hello.html` dosyasının boyutuna—ayarlanan `Content-Length` başlığını ekliyoruz.

Bu kodu `cargo run` ile çalıştırın ve tarayıcınızda _127.0.0.1:7878_ adresini yükleyin; HTML'inizin işlendiğini görmelisiniz!

Şu anda `http_request` içindeki istek verilerini yok sayıyor ve koşulsuz olarak HTML dosyasının içeriğini geri gönderiyoruz. Bu da tarayıcınızda _127.0.0.1:7878/something-else_ adresini istemeyi denerseniz yine aynı HTML yanıtını alacağınız anlamına gelir. Şu an sunucumuz oldukça sınırlı ve çoğu web sunucusunun yaptığını yapmıyor. Yanıtlarımızı isteğe bağlı olarak özelleştirmek ve yalnızca _/_ adresine yapılan düzgün biçimli bir istek için HTML dosyasını geri göndermek istiyoruz.

### İsteği Doğrulama ve Seçici Yanıt Verme {#validating-the-request-and-selectively-responding}

Şu anda web sunucumuz, istemcinin ne talep ettiğinden bağımsız olarak dosyadaki HTML'i döndürür. HTML dosyasını döndürmeden önce tarayıcının _/_ talep ettiğini doğrulayan ve tarayıcı bunun dışında bir şey talep ederse bir hata döndüren bir işlevsellik ekleyelim. Bunun için Listing 21-6'da gösterildiği gibi `handle_connection` fonksiyonunu değiştirmemiz gerekiyor. Bu yeni kod, alınan isteğin içeriğini _/_ isteğinin nasıl göründüğüne dair bildiklerimizle karşılaştırır ve istekleri farklı şekilde ele almak için `if` ve `else` blokları ekler.

<Listing number="21-6" file-name="src/main.rs" caption="*/* isteklerini diğer isteklerden farklı şekilde ele alma">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-06/src/main.rs:here}}
```

</Listing>

HTTP isteğinin yalnızca ilk satırına bakacağız; bu yüzden isteğin tamamını bir vector'e okumak yerine iterator'den ilk öğeyi almak için `next` çağırıyoruz. İlk `unwrap`, `Option` ile ilgilenir ve iterator hiç öğe içermiyorsa programı durdurur. İkinci `unwrap` ise `Result` ile ilgilenir ve Listing 21-2'de eklenen `map` içindeki `unwrap` ile aynı etkiye sahiptir.

Ardından, `request_line` değerinin _/_ yoluna yapılan bir GET isteğinin istek satırına eşit olup olmadığını kontrol ederiz. Eşitse, `if` bloğu HTML dosyamızın içeriğini döndürür.

`request_line`, _/_ yoluna yapılan GET isteğine eşit _değilse_, başka bir istek aldığımız anlamına gelir. Diğer tüm isteklere yanıt vermek için birazdan `else` bloğuna kod ekleyeceğiz.

Bu kodu şimdi çalıştırın ve _127.0.0.1:7878_ adresini talep edin; _hello.html_ dosyasındaki HTML'i almalısınız. Başka bir istekte bulunursanız, örneğin _127.0.0.1:7878/something-else_, Listing 21-1 ve Listing 21-2'deki kodu çalıştırdığınızda gördükleriniz gibi bir bağlantı hatası alırsınız.

Şimdi, istenen içeriğin bulunamadığını bildiren 404 durum kodlu bir yanıt döndürmek için Listing 21-7'deki kodu `else` bloğuna ekleyelim. Ayrıca son kullanıcıya yanıtı belirten, tarayıcıda işlenecek bir sayfa için de bir miktar HTML döndüreceğiz.

<Listing number="21-7" file-name="src/main.rs" caption="*/* dışında bir şey talep edildiğinde 404 durum kodu ve bir hata sayfasıyla yanıt verme">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-07/src/main.rs:here}}
```

</Listing>

Burada yanıtımız, 404 durum kodu ve `NOT FOUND` sebep ifadesini içeren bir durum satırına sahiptir. Yanıtın gövdesi, _404.html_ dosyasındaki HTML olacaktır. Hata sayfası için _hello.html_ dosyasının yanına bir _404.html_ dosyası oluşturmanız gerekecek; yine istediğiniz HTML'i kullanmakta özgürsünüz ya da Listing 21-8'deki örnek HTML'i kullanabilirsiniz.

<Listing number="21-8" file-name="404.html" caption="Herhangi bir 404 yanıtıyla birlikte geri gönderilecek sayfa için örnek içerik">

```html
{{#include ../listings/ch21-web-server/listing-21-07/404.html}}
```

</Listing>

Bu değişikliklerle sunucunuzu tekrar çalıştırın. _127.0.0.1:7878_ adresini talep etmek _hello.html_ içeriğini döndürmeli, diğer herhangi bir istek, örneğin _127.0.0.1:7878/foo_, ise _404.html_ dosyasındaki hata HTML'ini döndürmelidir.

<!-- Old headings. Do not remove or links may break. -->

<a id="a-touch-of-refactoring"></a>

### Yeniden Düzenleme {#refactoring}

Şu anda `if` ve `else` bloklarında çok fazla tekrar var: Her ikisi de dosyaları okuyor ve dosyaların içeriğini stream'e yazıyor. Tek fark durum satırı ve dosya adı. Bu farkları, durum satırının ve dosya adının değerlerini değişkenlere atayacak ayrı `if` ve `else` satırlarına çıkararak kodu daha kısa hale getirelim; ardından bu değişkenleri dosyayı okumak ve yanıtı yazmak için kodda koşulsuz olarak kullanabiliriz. Listing 21-9, büyük `if` ve `else` blokları değiştirildikten sonra ortaya çıkan kodu gösteriyor.

<Listing number="21-9" file-name="src/main.rs" caption="`if` ve `else` bloklarını yalnızca iki durum arasında farklılık gösteren kodu içerecek şekilde yeniden düzenleme">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-09/src/main.rs:here}}
```

</Listing>

Artık `if` ve `else` blokları yalnızca durum satırı ve dosya adı için uygun değerleri bir tuple içinde döndürüyor; ardından Bölüm 19'da anlatıldığı gibi, `let` statement'ındaki bir pattern kullanarak destructuring ile bu iki değeri `status_line` ve `filename` değişkenlerine atıyoruz.

Önceden tekrarlanan kod artık `if` ve `else` bloklarının dışında ve `status_line` ile `filename` değişkenlerini kullanıyor. Bu, iki durum arasındaki farkı görmeyi kolaylaştırıyor ve dosya okuma ile yanıt yazmanın nasıl çalıştığını değiştirmek istediğimizde kodu güncellememiz gereken yalnızca tek bir yer olduğu anlamına geliyor. Listing 21-9'daki kodun davranışı, Listing 21-7'dekiyle aynı olacak.

Harika! Artık yaklaşık 40 satır Rust kodunda, bir isteğe bir sayfa içerikle yanıt veren ve diğer tüm isteklere 404 yanıtı veren basit bir web sunucumuz var.

Şu anda sunucumuz tek bir thread'de çalışıyor, yani aynı anda yalnızca bir isteğe hizmet verebiliyor. Bazı yavaş istekleri simüle ederek bunun nasıl bir sorun olabileceğini inceleyelim. Ardından, sunucumuzun aynı anda birden fazla isteği işleyebilmesi için bunu düzelteceğiz.
