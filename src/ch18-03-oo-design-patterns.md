## Nesne Yönelimli Bir Tasarım Desenini Uygulamak {#implementing-an-object-oriented-design-pattern}

_state pattern_, nesne yönelimli bir tasarım desenidir. Desenin özü, bir değerin
içsel olarak sahip olabileceği bir dizi durumu tanımlamamızdır. Durumlar bir
dizi _state object_ ile temsil edilir ve değerin davranışı içinde bulunduğu
duruma göre değişir. Burada, durumunu tutan bir alana sahip olan ve bu alanın
"taslak," "inceleme" ya da "yayımlandı" kümesinden bir state object olacağı bir
blog yazısı struct'ı örneği üzerinden ilerleyeceğiz.

State object'ler işlevselliği paylaşır: Rust'ta elbette nesneler ve kalıtım yerine
struct'lar ve trait'ler kullanırız. Her state object kendi davranışından ve
başka bir duruma ne zaman geçmesi gerektiğini yönetmekten sorumludur. Bir state
object tutan değer, durumların farklı davranışlarından ya da durumlar arasında
ne zaman geçiş yapılacağından hiçbir şey bilmez.

State pattern'i kullanmanın avantajı, programın iş gereksinimleri değiştiğinde,
durumu tutan değerin kodunu ya da bu değeri kullanan kodu değiştirmemize gerek
kalmamasıdır. Yalnızca kurallarını değiştirmek için state object'lerden birinin
içindeki kodu güncellememiz ya da belki daha fazla state object eklememiz
yeterlidir.

Önce state pattern'i daha geleneksel, nesne yönelimli bir biçimde
uygulayacağız. Ardından Rust'ta biraz daha doğal olan bir yaklaşım kullanacağız.
Gelin, state pattern'i kullanarak adım adım bir blog yazısı iş akışı
uygulamaya başlayalım.

Son işlevsellik şöyle görünecek:

1. Bir blog yazısı boş bir taslak olarak başlar.
1. Taslak tamamlandığında yazının incelenmesi istenir.
1. Yazı onaylandığında yayımlanır.
1. Yalnızca yayımlanmış blog yazıları içeriği yazdırılmak üzere döndürür; böylece
   onaylanmamış yazılar yanlışlıkla yayımlanamaz.

Bir yazı üzerinde denenmesi muhtemel diğer tüm değişikliklerin hiçbir etkisi
olmamalıdır. Örneğin, inceleme istemeden önce bir taslak blog yazısını onaylamaya
çalışırsak, yazı yayımlanmamış bir taslak olarak kalmalıdır.

<!-- Old headings. Do not remove or links may break. -->

<a id="a-traditional-object-oriented-attempt"></a>

### Geleneksel Nesne Yönelimli Üslubu Denemek {#attempting-traditional-object-oriented-style}

Aynı problemi çözmek için kodu yapılandırmanın, her biri farklı ödünleşimlere sahip sonsuz yolu vardır. Bu bölümdeki uygulama, daha çok geleneksel nesne yönelimli bir üsluptur; bu üslubu Rust'ta yazmak mümkündür ancak Rust'ın bazı güçlü yanlarından yararlanmaz. Daha sonra, hâlâ nesne yönelimli tasarım desenini kullanan ama nesne yönelimli deneyimi olan programcılara daha az tanıdık gelebilecek şekilde yapılandırılmış farklı bir çözüm göstereceğiz. Rust kodunu diğer dillerdeki koddan farklı tasarlamanın ödünleşimlerini deneyimlemek için iki çözümü karşılaştıracağız.

Listing 18-11 bu iş akışını kod biçiminde gösterir: Bu, `blog` adlı bir library crate'inde uygulayacağımız API'nin örnek bir kullanımıdır. `blog` crate'ini henüz uygulamadığımız için bu kod henüz derlenmeyecektir.

<Listing number="18-11" file-name="src/main.rs" caption="`blog` crate'imizin sahip olmasını istediğimiz davranışı gösteren kod">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch18-oop/listing-18-11/src/main.rs:all}}
```

</Listing>

Kullanıcının `Post::new` ile yeni bir taslak blog yazısı oluşturmasına izin vermek istiyoruz. Blog yazısına metin eklenmesine izin vermek istiyoruz. Onaydan önce yazının içeriğini hemen almaya çalışırsak, yazı hâlâ taslak olduğu için herhangi bir metin almamalıyız. Gösterme amacıyla koda `assert_eq!` ekledik. Bunun için harika bir unit test, taslak bir blog yazısının `content` metodundan boş bir string döndürdüğünü doğrulamak olurdu, ancak bu örnek için test yazmayacağız.

Ardından, yazı için bir inceleme talebini etkinleştirmek istiyoruz ve inceleme beklenirken `content` metodunun boş bir string döndürmesini istiyoruz. Yazı onay aldığında yayımlanmalıdır; yani `content` çağrıldığında yazının metni döndürülecektir.

Crate'ten etkileşimde bulunduğumuz tek türün `Post` türü olduğuna dikkat edin. Bu tür, state pattern'i kullanacak ve bir yazının bulunabileceği çeşitli durumları—taslak, inceleme veya yayımlanmış—temsil eden üç state nesnesinden biri olacak bir değer tutacaktır. Bir durumdan diğerine geçiş, `Post` türü içinde dahili olarak yönetilecektir. Durumlar, kütüphanemizin kullanıcılarının `Post` örneği üzerinde çağırdığı metodlara yanıt olarak değişir, ancak kullanıcıların durum değişikliklerini doğrudan yönetmesi gerekmez. Ayrıca kullanıcılar, bir yazıyı incelenmeden önce yayımlamak gibi durumlarla ilgili hata yapamazlar.

<!-- Old headings. Do not remove or links may break. -->

<a id="defining-post-and-creating-a-new-instance-in-the-draft-state"></a>

#### `Post` Tanımlama ve Yeni Bir Örnek Oluşturma {#defining-post-and-creating-a-new-instance}

Kütüphanenin implementasyonuna başlayalım! Bir miktar içerik tutan bir public `Post` struct'ına ihtiyacımız olduğunu biliyoruz; bu yüzden Listing 18-12'de gösterildiği gibi struct'ın tanımıyla ve `Post` örneği oluşturan ilişkili bir public `new` fonksiyonuyla başlayacağız. Ayrıca bir `Post` için tüm durum (state) nesnelerinin sahip olması gereken davranışı tanımlayacak özel bir `State` trait'i de oluşturacağız.

Ardından `Post`, durum nesnesini tutmak için `state` adlı özel bir alanda bir `Option<T>` içinde `Box<dyn State>` trait object'i barındıracak. `Option<T>`'nin neden gerekli olduğunu birazdan göreceksiniz.

<Listing number="18-12" file-name="src/lib.rs" caption="Yeni bir `Post` örneği oluşturan bir `new` fonksiyonu, bir `State` trait'i ve bir `Draft` struct'ıyla birlikte `Post` struct'ının tanımı">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-12/src/lib.rs}}
```

</Listing>

`State` trait'i, farklı gönderi (post) durumlarının paylaştığı davranışı tanımlar. Durum nesneleri `Draft`, `PendingReview` ve `Published`'tir ve hepsi `State` trait'ini implemente edecektir. Şimdilik trait'in hiçbir metodu yok ve yalnızca `Draft` durumunu tanımlayarak başlayacağız, çünkü bir gönderinin başlangıçta bulunmasını istediğimiz durum budur.

Yeni bir `Post` oluşturduğumuzda, `state` alanını bir `Box` barındıran bir `Some` değerine ayarlarız. Bu `Box`, `Draft` struct'ının yeni bir örneğini işaret eder. Bu, ne zaman yeni bir `Post` örneği oluştursak onun bir taslak (draft) olarak başlayacağını garanti eder. `Post`'un `state` alanı özel olduğundan, bir `Post`'u başka herhangi bir durumda oluşturmanın hiçbir yolu yoktur! `Post::new` fonksiyonunda `content` alanını yeni, boş bir `String` olarak ayarlarız.

#### Gönderi İçeriğinin Metnini Saklama {#storing-the-text-of-the-post-content}

Listing 18-11'de, `add_text` adlı bir metodu çağırabilmek ve ona blog gönderisinin metin içeriği olarak eklenecek bir `&str` geçirebilmek istediğimizi görmüştük. Bunu, `content` alanını `pub` olarak açığa çıkarmak yerine bir metot olarak uyguluyoruz; böylece daha sonra `content` alanının verilerinin nasıl okunacağını kontrol edecek bir metot uygulayabiliriz. `add_text` metodu oldukça basittir, bu yüzden Listing 18-13'teki uygulamayı `impl Post` bloğuna ekleyelim.

<Listing number="18-13" file-name="src/lib.rs" caption="Bir gönderinin `content` alanına metin eklemek için `add_text` metodunu uygulama">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-13/src/lib.rs:here}}
```

</Listing>

`add_text` metodu `self`e değiştirilebilir bir reference alır, çünkü `add_text` çağırdığımız `Post` örneğini değiştiriyoruz. Ardından `content` içindeki `String` üzerinde `push_str` çağırır ve kaydedilmiş `content`e eklemek için `text` argümanını geçiririz. Bu davranış, gönderinin içinde bulunduğu duruma bağlı değildir; dolayısıyla state pattern'in bir parçası değildir. `add_text` metodu `state` alanıyla hiç etkileşime girmez, ancak desteklemek istediğimiz davranışın bir parçasıdır.

<!-- Old headings. Do not remove or links may break. -->

<a id="ensuring-the-content-of-a-draft-post-is-empty"></a>

#### Taslak Gönderinin İçeriğinin Boş Olduğundan Emin Olmak {#ensuring-that-the-content-of-a-draft-post-is-empty}

`add_text` çağrısı yapıp gönderimize bir miktar içerik ekledikten sonra bile, gönderi hâlâ taslak durumunda olduğu için `content` metodunun boş bir string slice döndürmesini istiyoruz; Listing 18-11'deki ilk `assert_eq!` bunu göstermektedir. Şimdilik `content` metodunu bu gereksinimi karşılayacak en basit biçimde uygulayalım: her zaman boş bir string slice döndürmek. Gönderinin yayımlanabilmesi için durumunu değiştirme yeteneğini uyguladığımızda bunu daha sonra değiştireceğiz. Şu ana kadar gönderiler yalnızca taslak durumunda olabildiğinden, gönderi içeriği her zaman boş olmalıdır. Listing 18-14 bu yer tutucu uygulamayı göstermektedir.

<Listing number="18-14" file-name="src/lib.rs" caption="`Post` üzerindeki `content` metodu için her zaman boş bir string slice döndüren bir yer tutucu uygulama ekleme">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-14/src/lib.rs:here}}
```

</Listing>

Bu eklenen `content` metoduyla birlikte, Listing 18-11'deki ilk `assert_eq!` kısmına kadar olan her şey amaçlandığı gibi çalışır.

<!-- Old headings. Do not remove or links may break. -->

<a id="requesting-a-review-of-the-post-changes-its-state"></a>
<a id="requesting-a-review-changes-the-posts-state"></a>

#### Gönderinin Durumunu Değiştiren İnceleme Talebinde Bulunma {#requesting-a-review-which-changes-the-posts-state}

Sonraki adımda, bir gönderi için inceleme talep etme ve bunun durumunu `Draft` durumundan `PendingReview` durumuna değiştirmesi gereken işlevselliği eklememiz gerekiyor. Liste 18-15 bu kodu gösterir.

<Listing number="18-15" file-name="src/lib.rs" caption="`Post` ve `State` trait’i üzerinde `request_review` metotlarını uygulama">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-15/src/lib.rs:here}}
```

</Listing>

`Post` türüne, `self` için mutable bir reference alacak `request_review` adında public bir metot veriyoruz. Ardından `Post`’un mevcut durumu üzerinde içsel bir `request_review` metodu çağırıyoruz; bu ikinci `request_review` metodu mevcut durumu tüketir ve yeni bir durum döndürür.

`request_review` metodunu `State` trait’ine ekliyoruz; artık bu trait’i implement eden tüm türlerin `request_review` metodunu implement etmesi gerekecek. Metodun ilk parametresi olarak `self`, `&self` veya `&mut self` yerine `self: Box<Self>` kullandığımıza dikkat edin. Bu sözdizimi, metodun yalnızca türü tutan bir `Box` üzerinde çağrıldığında geçerli olduğu anlamına gelir. Bu sözdizimi `Box<Self>`’in sahipliğini alır ve eski durumu geçersiz kılar; böylece `Post`’un durum değeri yeni bir duruma dönüşebilir.

Eski durumu tüketmek için `request_review` metodunun durum değerinin sahipliğini alması gerekir. İşte burada `Post`’un `state` alanındaki `Option` devreye girer: `state` alanından `Some` değerini çıkarmak ve yerine `None` bırakmak için `take` metodunu çağırırız; çünkü Rust, struct’larda doldurulmamış alanlar bulundurmamıza izin vermez. Bu, `state` değerini ödünç almak yerine `Post`’un dışına taşımamızı sağlar. Ardından gönderinin `state` değerini bu işlemin sonucuna ayarlarız.

`state` değerinin sahipliğini almak için `self.state = self.state.request_review();` gibi bir kodla doğrudan ayarlamak yerine `state`’i geçici olarak `None` yapmamız gerekir. Bu, `Post`’un eski `state` değerini yeni bir duruma dönüştürdükten sonra kullanamamasını sağlar.

`Draft` üzerindeki `request_review` metodu, bir gönderi inceleme beklerken durumu temsil eden yeni bir `PendingReview` struct’ının boxed bir örneğini döndürür. `PendingReview` struct’ı da `request_review` metodunu implement eder ancak herhangi bir dönüşüm yapmaz. Bunun yerine kendisini döndürür; çünkü zaten `PendingReview` durumunda olan bir gönderi için inceleme talep ettiğimizde gönderi `PendingReview` durumunda kalmalıdır.

Artık state pattern’in avantajlarını görmeye başlayabiliriz: `Post` üzerindeki `request_review` metodu, `state` değeri ne olursa olsun aynıdır. Her durum kendi kurallarından sorumludur.

`Post` üzerindeki `content` metodunu olduğu gibi bırakacağız; boş bir string slice döndürecek. Artık `Draft` durumunun yanı sıra `PendingReview` durumunda da bir `Post`’a sahip olabiliriz, ancak `PendingReview` durumunda da aynı davranışı istiyoruz. Liste 18-11 artık ikinci `assert_eq!` çağrısına kadar çalışıyor!

<!-- Old headings. Do not remove or links may break. -->

<a id="adding-the-approve-method-that-changes-the-behavior-of-content"></a>
<a id="adding-approve-to-change-the-behavior-of-content"></a>

#### `content` Davranışını Değiştirmek İçin `approve` Ekleme {#adding-approve-to-change-contents-behavior}

`approve` method'u `request_review` method'una benzer olacak: Mevcut durumun, onaylandığında sahip olması gerektiğini söylediği değeri `state` alanına ayarlayacak; Listing 18-16'da gösterildiği gibi.

<Listing number="18-16" file-name="src/lib.rs" caption="`Post` üzerinde `approve` method'unu ve `State` trait'ini uygulama">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-16/src/lib.rs:here}}
```

</Listing>

`State` trait'ine `approve` method'unu ekliyoruz ve `State` trait'ini uygulayan yeni bir struct, yani `Published` durumunu ekliyoruz.

`PendingReview` üzerindeki `request_review` method'unun çalışma şekline benzer biçimde, bir `Draft` üzerinde `approve` method'unu çağırırsak hiçbir etkisi olmayacaktır çünkü `approve` `self` döndürecektir. `PendingReview` üzerinde `approve` çağırdığımızda ise yeni, boxed bir `Published` struct örneği döndürür. `Published` struct'ı `State` trait'ini uygular ve hem `request_review` method'u hem de `approve` method'u için kendini döndürür; çünkü bu durumlarda gönderi `Published` durumunda kalmalıdır.

Şimdi `Post` üzerindeki `content` method'unu güncellememiz gerekiyor. `content`'ten döndürülen değerin `Post`'un mevcut durumuna bağlı olmasını istiyoruz; bu yüzden Listing 18-17'de gösterildiği gibi `Post`'un, `state` alanında tanımlı bir `content` method'una delege etmesini sağlayacağız.

<Listing number="18-17" file-name="src/lib.rs" caption="`Post` üzerindeki `content` method'unu, `State` üzerindeki bir `content` method'una delege edecek şekilde güncelleme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch18-oop/listing-18-17/src/lib.rs:here}}
```

</Listing>

Amaç bu kuralların tümünü `State` trait'ini uygulayan struct'ların içinde tutmak olduğundan, `state` içindeki değer üzerinde bir `content` method'u çağırıyoruz ve gönderi örneğini (yani `self`'i) argüman olarak geçiyoruz. Ardından, `state` değeri üzerinde `content` method'u kullanılarak döndürülen değeri döndürüyoruz.

`Option` üzerinde `as_ref` method'unu çağırıyoruz çünkü değerin sahipliği yerine `Option` içindeki değere bir reference istiyoruz. `state` bir `Option<Box<dyn State>>` olduğundan, `as_ref` çağırdığımızda bir `Option<&Box<dyn State>>` döndürülür. `as_ref`'i çağırmasaydık hata alırdık çünkü fonksiyon parametresinin ödünç alınmış `&self`'inden `state`'i taşıyamayız.

Sonra `unwrap` method'unu çağırıyoruz; bunun asla panic vermeyeceğini biliyoruz çünkü `Post` üzerindeki method'ların, tamamlandıklarında `state`'in her zaman bir `Some` değeri içermesini sağladığını biliyoruz. Bu, 9. Bölüm'ün [“Derleyiciden Daha Fazla Bilgiye Sahip Olduğunuzda”][more-info-than-rustc]<!-- ignore --> kısmında konuştuğumuz durumlardan biridir; burada bir `None` değerinin asla mümkün olmadığını biliriz, derleyici bunu anlayamasa bile.

Bu noktada, `&Box<dyn State>` üzerinde `content` çağırdığımızda, deref coercion `&` ve `Box` üzerinde devreye girecek; böylece `content` method'u sonunda `State` trait'ini uygulayan tür üzerinde çağrılacaktır. Bu da `content`'i `State` trait tanımına eklememiz gerektiği anlamına gelir; hangi duruma sahip olduğumuza bağlı olarak hangi içeriğin döndürüleceğine dair mantığı da buraya koyacağız, Listing 18-18'de gösterildiği gibi.

<Listing number="18-18" file-name="src/lib.rs" caption="`State` trait'ine `content` method'unu ekleme">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-18/src/lib.rs:here}}
```

</Listing>

`content` method'u için boş bir string slice döndüren bir varsayılan uygulama ekliyoruz. Bu, `Draft` ve `PendingReview` struct'larında `content`'i uygulamamız gerekmediği anlamına gelir. `Published` struct'ı `content` method'unu override edecek ve `post.content` içindeki değeri döndürecektir. Kullanışlı olsa da, `State` üzerindeki `content` method'unun `Post`'un içeriğini belirlemesi, `State`'in sorumluluğu ile `Post`'un sorumluluğu arasındaki çizgileri bulanıklaştırır.

Bu method üzerinde lifetime ek açıklamalarına ihtiyacımız olduğunu unutmayın; 10. Bölüm'de tartıştığımız gibi. Bir `post`'a reference'ı argüman olarak alıyoruz ve o `post`'un bir kısmına reference döndürüyoruz; dolayısıyla döndürülen reference'ın lifetime'ı, `post` argümanının lifetime'ı ile ilişkilidir.

Ve tamamlandı—Listing 18-11'in tamamı artık çalışıyor! Blog gönderisi iş akışının kurallarıyla durum desenini uyguladık. Kurallarla ilgili mantık, `Post` boyunca dağılmak yerine durum nesnelerinde yaşıyor.

> ### Neden Enum Değil? {#why-not-an-enum}
>
> Farklı olası gönderi durumlarını varyant olarak içeren bir enum'u neden kullanmadığımızı merak etmiş olabilirsiniz. Bu kesinlikle olası bir çözümdür; deneyin ve hangisini tercih ettiğinizi görmek için nihai sonuçları karşılaştırın! Enum kullanmanın bir dezavantajı, enum'un değerini kontrol eden her yerin olası her varyantı ele almak için bir `match` ifadesine veya benzerine ihtiyaç duymasıdır. Bu, bu trait object çözümünden daha tekrarlı hale gelebilir.

<!-- Old headings. Do not remove or links may break. -->

<a id="trade-offs-of-the-state-pattern"></a>

#### State Pattern'ini Değerlendirme {#evaluating-the-state-pattern}

Rust'ın, bir gönderinin her durumda sahip olması gereken farklı davranış türlerini kapsüllemek için nesne yönelimli state pattern'ini uygulayabildiğini gösterdik. `Post` üzerindeki metotlar çeşitli davranışlar hakkında hiçbir şey bilmez. Kodu düzenleme biçimimiz sayesinde, yayımlanmış bir gönderinin farklı nasıl davranabileceğini öğrenmek için yalnızca tek bir yere bakmamız yeterlidir: `Published` struct'ı üzerindeki `State` trait uygulaması.

State pattern kullanmayan alternatif bir uygulama oluştursaydık, bunun yerine `Post` üzerindeki metotlarda, hatta gönderinin durumunu kontrol edip davranışı o yerlerde değiştiren `main` kodunda `match` ifadeleri kullanabilirdik. Bu, bir gönderinin yayımlanmış durumda olmasının tüm sonuçlarını anlamak için birkaç yere bakmamız gerekeceği anlamına gelirdi.

State pattern ile `Post` metotları ve `Post`'u kullandığımız yerler `match` ifadelerine ihtiyaç duymaz; yeni bir durum eklemek için yalnızca yeni bir struct eklememiz ve trait metotlarını tek bir konumda o struct üzerinde implement etmemiz yeterli olur.

State pattern kullanan uygulamayı daha fazla işlevsellik ekleyecek şekilde genişletmek kolaydır. State pattern kullanan kodu sürdürmenin basitliğini görmek için bu önerilerden birkaçını deneyin:

- Gönderinin durumunu `PendingReview`'dan tekrar `Draft`'a değiştiren bir `reject` metodu ekleyin.
- Durumun `Published` olarak değiştirilebilmesi için iki `approve` çağrısı gerektirin.
- Kullanıcıların yalnızca gönderi `Draft` durumundayken metin içeriği eklemesine izin verin.
  İpucu: state nesnesini içerikte nelerin değişebileceğinden sorumlu yapın, ancak `Post`'u değiştirmekten sorumlu yapmayın.

State pattern'in bir dezavantajı, durumlar arasındaki geçişleri durumların kendisi implement ettiği için bazı durumların birbirine bağlı olmasıdır. `PendingReview` ile `Published` arasına `Scheduled` gibi başka bir durum eklersek, `PendingReview` içindeki kodu bunun yerine `Scheduled`'a geçiş yapacak şekilde değiştirmemiz gerekir. Yeni bir durum eklendiğinde `PendingReview`'un değişmesi gerekmese daha az iş olurdu, ancak bu başka bir tasarım desenine geçmek anlamına gelirdi.

Bir başka dezavantaj, bazı mantığı yinelemiş olmamızdır. Tekrarın bir kısmını ortadan kaldırmak için `State` trait'i üzerindeki `request_review` ve `approve` metotları için `self` döndüren varsayılan implementasyonlar yapmayı deneyebiliriz. Ancak bu işe yaramaz: `State`'i bir trait object olarak kullanırken trait, somut `self`'in tam olarak ne olacağını bilmez, dolayısıyla dönüş türü derleme zamanında bilinmez. (Bu, daha önce bahsedilen dyn compatibility kurallarından biridir.)

Diğer tekrar, `Post` üzerindeki `request_review` ve `approve` metotlarının benzer implementasyonlarını içerir. Her iki metot da `Post`'un `state` alanıyla `Option::take` kullanır ve `state` `Some` ise aynı metodun sarılı değer üzerindeki implementasyonuna devreder ve `state` alanının yeni değerini sonuç olarak ayarlar. `Post` üzerinde bu pattern'i izleyen çok sayıda metot olsaydı, tekrarı ortadan kaldırmak için bir macro tanımlamayı düşünebilirdik (20. Bölüm'deki [“Makrolar”][macros]<!-- ignore --> bölümüne bakın).

State pattern'ini nesne yönelimli diller için tanımlandığı biçimde birebir uygulayarak Rust'ın güçlü yanlarından alabileceğimiz kadar tam yararlanmıyoruz. Geçersiz durumları ve geçişleri derleme zamanı hatalarına dönüştürebilecek `blog` crate'inde yapabileceğimiz bazı değişikliklere bakalım.

### Durumları ve Davranışı Türler Olarak Kodlamak {#encoding-states-and-behavior-as-types}

Durum desenini farklı bir dizi ödünleşim elde etmek için nasıl yeniden düşüneceğinizi göstereceğiz. Durumları ve geçişleri, dışarıdaki kodun bunlar hakkında hiçbir bilgisi olmayacak şekilde tamamen kapsüllemek yerine, durumları farklı türlere kodlayacağız. Sonuç olarak Rust’ın tür denetleme sistemi, yalnızca yayımlanmış gönderilere izin verilen yerlerde taslak gönderileri kullanma girişimlerini bir derleyici hatası vererek engelleyecek.

Listing 18-11’deki `main` bölümünün ilk kısmını ele alalım:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch18-oop/listing-18-11/src/main.rs:here}}
```

</Listing>

Hâlâ `Post::new` kullanarak taslak durumunda yeni gönderiler oluşturmayı ve gönderinin içeriğine metin eklemeyi etkinleştiriyoruz. Ancak bir taslak gönderide boş bir string döndüren bir `content` metodu bulundurmak yerine, taslak gönderilerin `content` metoduna hiç sahip olmamasını sağlayacağız. Bu sayede bir taslak gönderinin içeriğini almaya çalışırsak, metodun var olmadığını söyleyen bir derleyici hatası alırız. Sonuç olarak, taslak gönderi içeriğini üretimde yanlışlıkla görüntülememiz imkânsız olacak çünkü bu kod derlenmeyecek bile. Listing 18-19 bir `Post` struct’ının ve bir `DraftPost` struct’ının tanımını ve her biri üzerindeki metotları gösterir.

<Listing number="18-19" file-name="src/lib.rs" caption="`content` metodu olan bir `Post` ve `content` metodu olmayan bir `DraftPost`">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-19/src/lib.rs}}
```

</Listing>

Her iki `Post` ve `DraftPost` struct’ının da blog gönderisi metnini saklayan private bir `content` alanı vardır. Struct’lar artık `state` alanına sahip değildir çünkü durumun kodlanmasını struct’ların türlerine taşıyoruz. `Post` struct’ı yayımlanmış bir gönderiyi temsil edecek ve `content` değerini döndüren bir `content` metoduna sahip olacak.

Hâlâ bir `Post::new` fonksiyonumuz var, ancak `Post` örneği döndürmek yerine bir `DraftPost` örneği döndürür. `content` private olduğundan ve `Post` döndüren hiçbir fonksiyon bulunmadığından, şu anda bir `Post` örneği oluşturmak mümkün değildir.

`DraftPost` struct’ının bir `add_text` metodu vardır, dolayısıyla daha önce olduğu gibi `content` alanına metin ekleyebiliriz; ancak `DraftPost` üzerinde tanımlı bir `content` metodu olmadığına dikkat edin! Böylece program artık tüm gönderilerin taslak gönderi olarak başlamasını sağlar ve taslak gönderilerin içerikleri görüntülenebilir durumda değildir. Bu kısıtlamaları aşmaya yönelik her girişim bir derleyici hatasıyla sonuçlanacaktır.

<!-- Old headings. Do not remove or links may break. -->

<a id="implementing-transitions-as-transformations-into-different-types"></a>

Peki yayımlanmış bir gönderiyi nasıl elde edeceğiz? Bir taslak gönderinin yayımlanabilmesi için önce incelenmesi ve onaylanması gerektiği kuralını uygulamak istiyoruz. İnceleme bekleyen durumdaki bir gönderi de hâlâ hiçbir içerik görüntülememelidir. Bu kısıtlamaları, `PendingReviewPost` adlı başka bir struct ekleyerek, `DraftPost` üzerinde bir `PendingReviewPost` döndüren `request_review` metodunu tanımlayarak ve `PendingReviewPost` üzerinde bir `Post` döndüren bir `approve` metodunu tanımlayarak uygulayalım; Listing 18-20’de gösterildiği gibi.

<Listing number="18-20" file-name="src/lib.rs" caption="`DraftPost` üzerinde `request_review` çağrılarak oluşturulan bir `PendingReviewPost` ve bir `PendingReviewPost`’u yayımlanmış bir `Post`’a dönüştüren bir `approve` metodu">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-20/src/lib.rs:here}}
```

</Listing>

`request_review` ve `approve` metotları `self` üzerinde sahiplik alır; böylece `DraftPost` ve `PendingReviewPost` örneklerini tüketir ve bunları sırasıyla bir `PendingReviewPost` ve yayımlanmış bir `Post`’a dönüştürür. Bu sayede, üzerlerinde `request_review` çağırdıktan sonra elimizde kalan `DraftPost` örnekleri olmaz ve bu böyle devam eder. `PendingReviewPost` struct’ında tanımlı bir `content` metodu yoktur, dolayısıyla `DraftPost`’ta olduğu gibi içeriğini okumaya çalışmak bir derleyici hatasıyla sonuçlanır. Tanımlı bir `content` metoduna sahip yayımlanmış bir `Post` örneği elde etmenin tek yolu bir `PendingReviewPost` üzerinde `approve` metodunu çağırmak ve bir `PendingReviewPost` elde etmenin tek yolu da bir `DraftPost` üzerinde `request_review` metodunu çağırmak olduğundan, blog gönderisi iş akışını artık tür sistemine kodlamış olduk.

Ancak `main` üzerinde de bazı küçük değişiklikler yapmamız gerekiyor. `request_review` ve `approve` metotları, çağrıldıkları struct’ı değiştirmek yerine yeni örnekler döndürür; bu nedenle döndürülen örnekleri saklamak için daha fazla `let post =` gölgeleme ataması eklememiz gerekir. Ayrıca taslak ve inceleme bekleyen gönderilerin içeriklerine ilişkin doğrulamaların boş string’ler olmasını sağlayamayız; buna ihtiyacımız da yoktur: Artık bu durumlardaki gönderilerin içeriğini kullanmaya çalışan kodu derleyemeyiz. `main` içindeki güncellenmiş kod Listing 18-21’de gösterilmiştir.

<Listing number="18-21" file-name="src/main.rs" caption="Blog gönderisi iş akışının yeni uygulamasını kullanmak için `main` üzerinde yapılan değişiklikler">

```rust,ignore
{{#rustdoc_include ../listings/ch18-oop/listing-18-21/src/main.rs}}
```

</Listing>

`post` değişkenini yeniden atamak için `main` üzerinde yapmamız gereken değişiklikler, bu uygulamanın artık nesne yönelimli durum desenini tam olarak izlemediği anlamına gelir: Durumlar arasındaki dönüşümler artık tamamen `Post` uygulamasının içinde kapsüllenmez. Ancak kazancımız, tür sistemi ve derleme zamanında gerçekleşen tür denetimi sayesinde geçersiz durumların artık imkânsız olmasıdır! Bu, yayımlanmamış bir gönderinin içeriğinin görüntülenmesi gibi belirli hataların üretime ulaşmadan önce keşfedilmesini sağlar.

Listing 18-21’den sonraki haliyle `blog` crate’i üzerinde bu bölümün başında önerilen görevleri deneyerek kodun bu sürümünün tasarımı hakkında ne düşündüğünüzü görün. Bazı görevlerin bu tasarımda zaten tamamlanmış olabileceğini unutmayın.

Rust nesne yönelimli tasarım desenlerini uygulayabilse de, durumu tür sistemine kodlamak gibi başka desenlerin de Rust’ta mevcut olduğunu gördük. Bu desenlerin farklı ödünleşimleri vardır. Nesne yönelimli desenlere çok aşina olsanız bile, sorunu Rust’ın özelliklerinden yararlanacak şekilde yeniden düşünmek, bazı hataları derleme zamanında önlemek gibi faydalar sağlayabilir. Nesne yönelimli dillerde bulunmayan sahiplik gibi belirli özellikler nedeniyle nesne yönelimli desenler Rust’ta her zaman en iyi çözüm olmayacaktır.

## Özet {#summary}

Bu bölümü okuduktan sonra Rust'ın nesne yönelimli bir dil olup olmadığını düşünseniz de artık trait nesnelerini kullanarak Rust'ta bazı nesne yönelimli özellikleri elde edebileceğinizi biliyorsunuz. Dinamik dispatch, biraz çalışma zamanı performansı karşılığında kodunuza bir miktar esneklik kazandırabilir. Bu esnekliği, kodunuzun bakımını kolaylaştırabilecek nesne yönelimli pattern'leri uygulamak için kullanabilirsiniz. Rust ayrıca sahiplik gibi nesne yönelimli dillerde bulunmayan başka özelliklere de sahiptir. Bir nesne yönelimli pattern, Rust'ın güçlü yanlarından yararlanmanın her zaman en iyi yolu olmayabilir, ancak kullanılabilir bir seçenektir.

Sırada, Rust'ın çok fazla esneklik sağlayan bir diğer özelliği olan pattern'lere bakacağız. Kitap boyunca bunlara kısaca değindik ancak henüz tam kapasitelerini görmedik. Hadi başlayalım!

[more-info-than-rustc]: ch09-03-to-panic-or-not-to-panic.html#cases-in-which-you-have-more-information-than-the-compiler
[macros]: ch20-05-macros.html#macros
