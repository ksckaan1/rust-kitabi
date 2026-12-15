<!-- Old headings. Do not remove or links may break. -->

<a id="digging-into-the-traits-for-async"></a>

## Async için Trait'lere Daha Yakından Bakış {#a-closer-look-at-the-traits-for-async}

Bölüm boyunca `Future`, `Stream` ve `StreamExt` trait'lerini çeşitli şekillerde kullandık. Ancak şimdiye kadar, nasıl çalıştıkları veya birbirlerine nasıl uyduklarıyla ilgili ayrıntılara çok fazla dalmaktan kaçındık; günlük Rust çalışmanızda bu çoğu zaman sorun değildir. Bununla birlikte bazen, bu trait'lerin birkaç ayrıntısını, `Pin` türü ve `Unpin` trait'i ile birlikte anlamanız gereken durumlarla karşılaşırsınız. Bu bölümde, bu senaryolarda yardımcı olacak kadar derine inecek, _gerçekten_ derin dalışı ise diğer belgelere bırakacağız.

<!-- Old headings. Do not remove or links may break. -->

<a id="future"></a>

### `Future` Trait'i {#the-future-trait}

`Future` trait'inin nasıl çalıştığına daha yakından bakarak başlayalım. Rust bunu şöyle tanımlar:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

Bu trait tanımı bir dizi yeni tür ve daha önce görmediğimiz bazı sözdizimleri içeriyor; gelin tanımı parça parça ele alalım.

İlk olarak, `Future`'ın associated type'ı `Output`, future'ın neye çözümleneceğini söyler. Bu, `Iterator` trait'inin `Item` associated type'ına benzer. İkincisi, `Future`'ın, `self` parametresi için özel bir `Pin` reference'ı ve `Context` türüne bir mutable reference alan ve `Poll<Self::Output>` döndüren `poll` method'u vardır. `Pin` ve `Context` hakkında birazdan daha fazla konuşacağız. Şimdilik method'un ne döndürdüğüne, yani `Poll` türüne odaklanalım:

```rust
pub enum Poll<T> {
    Ready(T),
    Pending,
}
```

Bu `Poll` türü bir `Option`'a benzer. Bir değer taşıyan bir variant'ı, `Ready(T)` ve taşımayan bir variant'ı, `Pending` vardır. Ancak `Poll`, `Option`'tan oldukça farklı bir anlam taşır! `Pending` variant'ı, future'ın hâlâ yapacak işi olduğunu, dolayısıyla çağıranın daha sonra tekrar kontrol etmesi gerektiğini belirtir. `Ready` variant'ı ise `Future`'ın işini bitirdiğini ve `T` değerinin kullanılabilir olduğunu belirtir.

> Not: `poll`'u doğrudan çağırmanız nadiren gerekir, ancak gerekiyorsa şunu unutmayın: çoğu future'da, çağıran, future `Ready` döndürdükten sonra `poll`'u tekrar çağırmamalıdır. Birçok future, ready hale geldikten sonra tekrar poll edilirse panic verir. Tekrar poll edilmesi güvenli olan future'lar bunu belgelerinde açıkça belirtir. Bu, `Iterator::next`'in davranışına benzer.

`await` kullanan kod gördüğünüzde, Rust bunu arka planda `poll`'u çağıran koda derler. Tek bir URL'nin çözümlendiğinde sayfa başlığını yazdırdığımız Listing 17-4'e geri dönerseniz, Rust bunu aşağıdakine oldukça (tam olarak değilse de) benzeyen bir şeye derler:

```rust,ignore
match page_title(url).poll() {
    Ready(page_title) => match page_title {
        Some(title) => println!("The title for {url} was {title}"),
        None => println!("{url} had no title"),
    }
    Pending => {
        // Ama buraya ne gelir?
    }
}
```

Future hâlâ `Pending` olduğunda ne yapmalıyız? Future sonunda hazır olana kadar tekrar, tekrar ve tekrar deneyecek bir yola ihtiyacımız var. Başka bir deyişle, bir loop'a ihtiyacımız var:

```rust,ignore
let mut page_title_fut = page_title(url);
loop {
    match page_title_fut.poll() {
        Ready(value) => match page_title {
            Some(title) => println!("The title for {url} was {title}"),
            None => println!("{url} had no title"),
        }
        Pending => {
            // devam et
        }
    }
}
```

Ancak Rust bunu tam olarak bu koda derleseydi, her `await` blocking olurdu—bu da amaçladığımız şeyin tam tersi olurdu! Bunun yerine Rust, loop'un kontrolü, bu future üzerindeki işi duraklatıp diğer future'lar üzerinde çalışabilen ve daha sonra bu future'ı tekrar kontrol edebilen bir şeye devredebilmesini sağlar. Gördüğümüz gibi bu şey bir async runtime'dır ve bu zamanlama ve koordinasyon işi onun ana görevlerinden biridir.

["Mesaj Geçirme Kullanarak İki Görev Arasında Veri Gönderme"][message-passing]<!-- ignore --> bölümünde `rx.recv` üzerinde beklemeyi anlatmıştık. `recv` çağrısı bir future döndürür ve future'ı await etmek onu poll eder. Bir runtime'ın, future'ı, kanal kapandığında `Some(message)` ya da `None` ile hazır olana kadar duraklatacağını belirtmiştik. `Future` trait'i ve özellikle `Future::poll` hakkındaki bu daha derin anlayışımızla bunun nasıl çalıştığını görebiliriz. Runtime, future `Poll::Pending` döndürdüğünde onun hazır olmadığını bilir. Tersine, `poll` `Poll::Ready(Some(message))` veya `Poll::Ready(None)` döndürdüğünde runtime future'ın hazır _olduğunu_ bilir ve onu ilerletir.

Bir runtime'ın bunu nasıl yaptığının kesin ayrıntıları bu kitabın kapsamı dışındadır, ancak anahtar nokta future'ların temel mekaniğini görmektir: bir runtime, sorumlu olduğu her future'ı _poll_ eder ve future henüz hazır değilse onu tekrar uykuya alır.

<!-- Old headings. Do not remove or links may break. -->

<a id="pinning-and-the-pin-and-unpin-traits"></a>
<a id="the-pin-and-unpin-traits"></a>

### `Pin` Türü ve `Unpin` Trait'i {#the-pin-type-and-the-unpin-trait}

Daha önce Listing 17-13'te üç future'ı await etmek için `trpl::join!` macro'sunu kullanmıştık. Ancak, çalışma zamanına kadar sayısı bilinmeyecek bir dizi future içeren bir vector gibi bir koleksiyona sahip olmak yaygındır. Listing 17-13'ü, üç future'ı bir vector'e koyup bunun yerine `trpl::join_all` fonksiyonunu çağıran Listing 17-23'teki kodla değiştirelim; bu kod henüz derlenmeyecektir.

<Listing number="17-23" caption="Bir koleksiyondaki future'ları await etmek"  file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-23/src/main.rs:here}}
```

</Listing>

Her bir future'ı bir `Box` içine koyarak onları _trait nesnelerine_ dönüştürdük; tıpkı Bölüm 12'deki “`run` Fonksiyonundan Hataları Döndürme” bölümünde yaptığımız gibi. (Trait nesnelerini Bölüm 18'de ayrıntılı olarak ele alacağız.) Trait nesnelerini kullanmak, bu türler tarafından üretilen anonim future'ların her birini aynı tür olarak ele almamızı sağlar, çünkü hepsi `Future` trait'ini implement eder.

Bu şaşırtıcı olabilir. Sonuçta, async blokların hiçbiri bir şey döndürmez, dolayısıyla her biri bir `Future<Output = ()>` üretir. Ancak `Future`'ın bir trait olduğunu ve derleyicinin, çıktı türleri aynı olsa bile her async blok için benzersiz bir enum oluşturduğunu unutmayın. Tıpkı iki farklı elle yazılmış struct'ı bir `Vec` içine koyamayacağınız gibi, derleyici tarafından oluşturulan enum'ları da karıştıramazsınız.

Ardından future koleksiyonunu `trpl::join_all` fonksiyonuna geçirip sonucu await ederiz. Ancak bu derlenmez; hata mesajlarının ilgili kısmı şöyledir.

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-23
cargo build
copy *only* the final `error` block from the errors
-->

```text
error[E0277]: `dyn Future<Output = ()>` cannot be unpinned
  --> src/main.rs:48:33
   |
48 |         trpl::join_all(futures).await;
   |                                 ^^^^^ the trait `Unpin` is not implemented for `dyn Future<Output = ()>`
   |
   = note: consider using the `pin!` macro
           consider using `Box::pin` if you need to access the pinned value outside of the current scope
   = note: required for `Box<dyn Future<Output = ()>>` to implement `Future`
note: required by a bound in `futures_util::future::join_all::JoinAll`
  --> file:///home/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/futures-util-0.3.30/src/future/join_all.rs:29:8
   |
27 | pub struct JoinAll<F>
   |            ------- required by a bound in this struct
28 | where
29 |     F: Future,
   |        ^^^^^^ required by this bound in `JoinAll`
```

Bu hata mesajındaki not, değerleri _pinlemek_ için `pin!` macro'sunu kullanmamız gerektiğini söyler; bu da onları, değerlerin bellekte taşınmayacağını garanti eden `Pin` türünün içine koymak anlamına gelir. Hata mesajı, `dyn Future<Output = ()>`'nin `Unpin` trait'ini implement etmesi gerektiği ve şu anda etmediği için pinlemenin gerekli olduğunu belirtir.

`trpl::join_all` fonksiyonu `JoinAll` adlı bir struct döndürür. Bu struct, `Future` trait'ini implement etmekle sınırlandırılmış bir `F` türü üzerinde generic'tir. Bir future'ı doğrudan `await` ile await etmek, future'ı dolaylı olarak pinler. Bu yüzden future'ları await etmek istediğimiz her yerde `pin!` kullanmamız gerekmez.

Ancak burada doğrudan bir future'ı await etmiyoruz. Bunun yerine, `join_all` fonksiyonuna bir future koleksiyonu geçirerek JoinAll adlı yeni bir future oluşturuyoruz. `join_all` imzası, koleksiyondaki öğelerin türlerinin tümünün `Future` trait'ini implement etmesini gerektirir; `Box<T>` ise yalnızca sardığı `T`, `Unpin` trait'ini implement eden bir future'sa `Future`'ı implement eder.

Bu, sindirmek için çok fazla! Gerçekten anlamak için, `Future` trait'inin özellikle pinleme etrafında nasıl çalıştığına biraz daha derinlemesine bakalım. `Future` trait'inin tanımına tekrar bakın:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;

    // Gerekli metot
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

`cx` parametresi ve `Context` türü, bir runtime'ın yine de lazy kalarak herhangi bir future'ı ne zaman kontrol edeceğini nasıl bildiğinin anahtarıdır. Yine, bunun nasıl çalıştığının ayrıntıları bu bölümün kapsamı dışındadır ve genellikle bunu yalnızca özel bir `Future` implementasyonu yazarken düşünmeniz gerekir. Bunun yerine `self` için tür üzerine odaklanacağız, çünkü `self`'in bir tür açıklamasına sahip olduğu bir metodu ilk kez görüyoruz. `self` için tür açıklaması, diğer fonksiyon parametreleri için tür açıklamaları gibi çalışır, ancak iki önemli farkla:

- Metodun çağrılabilmesi için `self`'in hangi türde olması gerektiğini Rust'a söyler.
- Herhangi bir tür olamaz. Metodun üzerinde implement edildiği tür, o türe bir reference veya smart pointer ya da o türe bir reference'ı saran bir `Pin` ile sınırlıdır.

Bu sözdizimi hakkında daha fazlasını [Bölüm 18][ch-18]<!-- ignore -->'de göreceğiz. Şimdilik, bir future'ı `Pending` mi yoksa `Ready(Output)` mu olduğunu kontrol etmek için poll etmek istiyorsak, türe bir `Pin` ile sarılmış mutable reference'a ihtiyacımız olduğunu bilmek yeterlidir.

`Pin`, `&`, `&mut`, `Box` ve `Rc` gibi pointer benzeri türler için bir sarmalayıcıdır. (Teknik olarak `Pin`, `Deref` veya `DerefMut` trait'lerini implement eden türlerle çalışır, ancak bu fiilen yalnızca reference'lar ve smart pointer'larla çalışmaya eşdeğerdir.) `Pin` kendisi bir pointer değildir ve `Rc` ile `Arc`'ın reference counting ile yaptığı gibi kendine ait bir davranışı yoktur; yalnızca derleyicinin pointer kullanımına ilişkin kısıtları zorlamak için kullanabileceği bir araçtır.

`await` işleminin `poll` çağrıları üzerinden implement edildiğini hatırlamak, daha önce gördüğümüz hata mesajını açıklamaya başlar; ancak o mesaj `Pin` değil `Unpin` açısındandı. Peki `Pin` tam olarak `Unpin` ile nasıl ilişkilidir ve `Future` neden `poll`'u çağırmak için `self`'in bir `Pin` türünde olmasını gerektirir?

Bu bölümün başlarında, bir future'daki bir dizi await noktasının bir durum makinesine derlendiğini ve derleyicinin bu durum makinesinin ödünç alma ve sahiplik dahil olmak üzere Rust'ın güvenlikle ilgili tüm normal kurallarına uymasını sağladığını hatırlayın. Bunu mümkün kılmak için Rust, bir await noktası ile ya bir sonraki await noktası ya da async bloğun sonu arasında hangi verilerin gerekli olduğuna bakar. Ardından derlenmiş durum makinesinde buna karşılık gelen bir variant oluşturur. Her variant, kaynak kodun o bölümünde kullanılacak verilere ihtiyaç duyduğu erişimi alır; bu, o verinin sahipliğini almak ya da ona mutable veya immutable bir reference almak yoluyla olur.

Şimdiye kadar iyi: belirli bir async bloktaki sahiplik veya reference'lar konusunda bir hata yaparsak, borrow checker bunu bize söyler. O bloğa karşılık gelen future'ı taşımak istediğimizde—örneğin onu `join_all`'a geçirmek için bir `Vec` içine taşımak gibi—işler zorlaşır.

Bir future'ı taşıdığımızda—ister `join_all` ile iterator olarak kullanmak üzere bir veri yapısına iterek ister bir fonksiyondan döndürerek—aslında Rust'ın bizim için oluşturduğu durum makinesini taşımış oluruz. Rust'taki diğer türlerin çoğundan farklı olarak, Rust'ın async bloklar için oluşturduğu future'lar, herhangi bir variant'ın alanlarında kendilerine referanslar içerebilir; Şekil 17-4'teki basitleştirilmiş gösterimde olduğu gibi.

<figure>

<img alt="fut1 adlı bir future'ı temsil eden tek sütunlu, üç satırlı bir tablo; ilk iki satırında 0 ve 1 veri değerleri var ve üçüncü satırdan ikinci satıra geri dönen bir ok, future içindeki dahili bir referansı temsil ediyor." src="img/trpl17-04.svg" class="center" />

<figcaption>Şekil 17-4: Kendine referans veren bir veri türü</figcaption>

</figure>

Ancak varsayılan olarak, kendisine referans içeren herhangi bir nesneyi taşımak güvenli değildir, çünkü referanslar her zaman işaret ettikleri şeyin gerçek bellek adresini gösterir (bkz. Şekil 17-5). Veri yapısının kendisini taşırsanız, bu dahili referanslar eski konumu göstermeye devam eder. Ancak bu bellek konumu artık geçersizdir. Bir yandan, veri yapısında değişiklik yaptığınızda değeri güncellenmez. Daha da önemlisi, bilgisayar artık bu belleği başka amaçlarla yeniden kullanmakta serbesttir! Daha sonra tamamen ilgisiz veriler okuyabilirsiniz.

<figure>

<img alt="İki tablo, fut1 ve fut2 adlı iki future'ı tasvir ediyor; her birinin bir sütunu ve üç satırı var ve bir future'ı fut1'den fut2'ye taşımanın sonucunu temsil ediyor. İlki, fut1, grileşmiş durumda ve her indekste bir soru işareti var; bu bilinmeyen belleği temsil ediyor. İkincisi, fut2, birinci ve ikinci satırlarında 0 ve 1'e sahip ve üçüncü satırından fut1'in ikinci satırına geri dönen bir ok var; bu, future taşınmadan önce bellekteki eski konumuna referans veren bir pointer'ı temsil ediyor." src="img/trpl17-05.svg" class="center" />

<figcaption>Şekil 17-5: Kendine referans veren bir veri türünü taşımanın güvensiz sonucu</figcaption>

</figure>

Teorik olarak Rust derleyicisi, bir nesne her taşındığında ona yapılan her referansı güncellemeyi deneyebilirdi; ancak bu, özellikle tüm bir referans ağı güncellenmesi gerekiyorsa ciddi performans ek yükü getirebilirdi. Bunun yerine söz konusu veri yapısının _bellekte taşınmadığından_ emin olabilseydik, hiçbir referansı güncellemek zorunda kalmazdık. Rust'ın borrow checker'ı tam olarak bunun içindir: güvenli kodda, üzerinde etkin bir referans bulunan herhangi bir öğeyi taşımanızı engeller.

`Pin`, ihtiyacımız olan tam garantiyi vermek için bunun üzerine kurulur. Bir değere giden pointer'ı `Pin` içine sararak o değeri _pin_'lediğimizde, artık taşınamaz. Dolayısıyla `Pin<Box<SomeType>>` türüne sahipseniz, aslında `Box` pointer'ını _değil_, `SomeType` değerini pinlersiniz. Şekil 17-6 bu süreci gösterir.

<figure>

<img alt="Yan yana yerleştirilmiş üç kutu. Birincisi “Pin”, ikincisi “b1”, üçüncüsü “pinned” olarak etiketlenmiş. “pinned” içinde “fut” etiketli, tek sütunlu bir tablo var; veri yapısının her parçası için hücreleri olan bir future'ı temsil ediyor. İlk hücresinde “0” değeri var; ikinci hücresinden çıkan bir ok dördüncü ve son hücreye işaret ediyor ve o hücrede “1” değeri bulunuyor; üçüncü hücrede ise kesikli çizgiler ve bir üç nokta var, bu da veri yapısının başka parçaları olabileceğini belirtiyor. Hep birlikte “fut” tablosu, kendine referans veren bir future'ı temsil ediyor. “Pin” etiketli kutudan çıkan bir ok, “b1” etiketli kutudan geçiyor ve “pinned” kutusunun içinde, “fut” tablosunda sona eriyor." src="img/trpl17-06.svg" class="center" />

<figcaption>Şekil 17-6: Kendine referans veren bir future türüne işaret eden bir `Box`'ı pinlemek</figcaption>

</figure>

Aslında `Box` pointer'ı hâlâ serbestçe hareket edebilir. Unutmayın: bizi ilgilendiren, nihayetinde referans verilen verinin yerinde kalmasını sağlamaktır. Şekil 17-7'de olduğu gibi bir pointer hareket etse _ancak işaret ettiği veri_ aynı yerde kalsa, olası bir sorun yoktur. (Bağımsız bir alıştırma olarak, türlerin belgelerine ve `std::pin` modülüne bakın ve bir `Box`'ı saran bir `Pin` ile bunu nasıl yapacağınızı çözmeye çalışın.) Kilit nokta, kendine referans veren türün kendisinin taşınamamasıdır, çünkü hâlâ pinlenmiştir.

<figure>

<img alt="Üç kaba sütuna yerleştirilmiş dört kutu; ikinci sütundaki değişiklik dışında önceki diyagramla aynı. Artık ikinci sütunda “b1” ve “b2” etiketli iki kutu var, “b1” grileşmiş durumda ve “Pin”den gelen ok “b1” yerine “b2”den geçiyor; bu, pointer'ın “b1”den “b2”ye hareket ettiğini ancak “pinned” içindeki verinin hareket etmediğini gösteriyor." src="img/trpl17-07.svg" class="center" />

<figcaption>Şekil 17-7: Kendine referans veren bir future türüne işaret eden bir `Box`'ı taşımak</figcaption>

</figure>

Ancak türlerin çoğu, bir `Pin` pointer'ının arkasında olsalar bile taşınmak için tamamen güvenlidir. Yalnızca öğeler dahili referanslara sahip olduğunda pinlemeyi düşünmemiz gerekir. Sayılar ve Boolean'lar gibi ilkel değerler güvenlidir, çünkü açıkça hiçbir dahili referansları yoktur. Rust'ta normalde çalıştığınız türlerin çoğu da böyledir. Örneğin bir `Vec`'i endişelenmeden taşıyabilirsiniz. Şimdiye kadar gördüklerimize göre, bir `Pin<Vec<String>>` türüne sahipseniz, bir `Vec<String>` için başka referans yoksa onu taşımak her zaman güvenli olsa bile her şeyi `Pin` tarafından sağlanan güvenli ama kısıtlayıcı API'ler üzerinden yapmanız gerekir. Bu gibi durumlarda öğeleri taşımanın sorun olmadığını derleyiciye söylemenin bir yoluna ihtiyacımız var—ve işte burada `Unpin` devreye girer.

`Unpin` bir marker trait'tir; Bölüm 16'da gördüğümüz `Send` ve `Sync` trait'lerine benzer ve bu nedenle kendine ait bir işlevselliği yoktur. Marker trait'ler yalnızca, belirli bir trait'i uygulayan türü belirli bir bağlamda kullanmanın güvenli olduğunu derleyiciye bildirmek için vardır. `Unpin`, derleyiciye belirli bir türün, söz konusu değerin güvenle taşınıp taşınamayacağına ilişkin herhangi bir garantiyi yerine getirmesinin _gerekmediğini_ bildirir.

<!--
  The inline `<code>` in the next block is to allow the inline `<em>` inside it,
  matching what NoStarch does style-wise, and emphasizing within the text here
  that it is something distinct from a normal type.
-->

`Send` ve `Sync`'te olduğu gibi, derleyici `Unpin`'i güvenli olduğunu kanıtlayabildiği tüm türler için otomatik olarak uygular. Yine `Send` ve `Sync`'e benzer özel bir durum, `Unpin`'in bir tür için _uygulanmadığı_ durumdur. Bunun gösterimi <code>impl !Unpin for <em>SomeType</em></code> şeklindedir; burada <code><em>SomeType</em></code>, o türe giden bir pointer bir `Pin` içinde kullanıldığında güvenli olması için söz konusu garantileri yerine getirmesi _gereken_ bir türün adıdır.

Başka bir deyişle, `Pin` ile `Unpin` arasındaki ilişki hakkında akılda tutulması gereken iki şey vardır. Birincisi, `Unpin` “normal” durumdur, `!Unpin` ise özel durumdur. İkincisi, bir türün `Unpin` mi yoksa `!Unpin` mi uyguladığı _yalnızca_ o türe giden pinlenmiş bir pointer'ı <code>Pin<&mut <em>SomeType</em>></code> gibi kullandığınızda önemlidir.

Bunu somutlaştırmak için bir `String` düşünün: bir uzunluğu ve onu oluşturan Unicode karakterleri vardır. Şekil 17-8'de görüldüğü gibi bir `String`'i `Pin` içine sarabiliriz. Ancak `String`, Rust'taki diğer türlerin çoğu gibi otomatik olarak `Unpin` uygular.

<figure>

<img alt="Solda “Pin” etiketli bir kutu ve ondan sağda “String” etiketli bir kutuya giden bir ok. “String” kutusu, string'in uzunluğunu temsil eden 5usize verisini ve bu String örneğinde saklanan “hello” string'inin karakterlerini temsil eden “h”, “e”, “l”, “l” ve “o” harflerini içeriyor. “String” kutusunu ve etiketini noktalı bir dikdörtgen sarıyor, ancak “Pin” kutusunu sarmıyor." src="img/trpl17-08.svg" class="center" />

<figcaption>Şekil 17-8: Bir `String`'i pinlemek; noktalı çizgi, `String`'in `Unpin` trait'ini uyguladığını ve dolayısıyla pinlenmediğini gösterir</figcaption>

</figure>

Sonuç olarak, `String` bunun yerine `!Unpin` uygulasaydı kural dışı olacak şeyler yapabiliriz; örneğin Şekil 17-9'daki gibi bellekte tamamen aynı konumda bir string'i başka bir string ile değiştirmek. Bu, `Pin` sözleşmesini ihlal etmez, çünkü `String`'in taşınmasını güvensiz kılan hiçbir dahili referansı yoktur. Tam da bu nedenle `!Unpin` yerine `Unpin` uygular.

<figure>

<img alt="Önceki örnekteki aynı “hello” string verisi, şimdi “s1” olarak etiketlenmiş ve grileşmiş durumda. Önceki örnekteki “Pin” kutusu artık farklı bir String örneğine işaret ediyor; bu örnek “s2” olarak etiketlenmiş, geçerli, 7usize uzunluğunda ve “goodbye” string'inin karakterlerini içeriyor. s2 de Unpin trait'ini uyguladığı için noktalı bir dikdörtgenle sarılmış." src="img/trpl17-09.svg" class="center" />

<figcaption>Şekil 17-9: Bellekteki bir `String`'i tamamen farklı bir `String` ile değiştirmek</figcaption>

</figure>

Artık Listing 17-23'teki `join_all` çağrısı için bildirilen hataları anlamaya yetecek kadar bilgiye sahibiz. Başlangıçta async bloklarının ürettiği future'ları bir `Vec<Box<dyn Future<Output = ()>>>` içine taşımayı denemiştik, ancak gördüğümüz gibi bu future'lar içsel reference'lar barındırabilir; dolayısıyla otomatik olarak `Unpin` implement etmezler. Onları pinlediğimizde, ortaya çıkan `Pin` türünü `Vec` içine aktarabiliriz; bu durumda future'ların içindeki verilerin _taşınmayacağından_ emin olabiliriz. Listing 17-24, üç future'ın her birinin tanımlandığı yerde `pin!` macro'sunu çağırarak ve trait object türünü ayarlayarak kodun nasıl düzeltileceğini gösterir.

<Listing number="17-24" caption="Future'ları vektöre taşınabilir hale getirmek için pinleme">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-24/src/main.rs:here}}
```

</Listing>

Bu örnek artık derlenip çalışıyor ve vektöre çalışma zamanında future ekleyip çıkarabilir ve hepsini birleştirebiliriz.

`Pin` ve `Unpin` çoğunlukla daha düşük seviyeli kütüphaneler oluştururken ya da bir runtime'ın kendisini geliştirirken önemlidir; günlük Rust kodu yazarken değil. Ancak bu trait'leri hata mesajlarında gördüğünüzde, artık kodunuzu nasıl düzelteceğiniz konusunda daha iyi bir fikriniz olacak!

> Not: `Pin` ve `Unpin`'in bu birleşimi, Rust'ta aksi halde kendi kendine referans veren yapıları nedeniyle zorlayıcı olacak karmaşık bir tür sınıfının güvenle implement edilmesini mümkün kılar. `Pin` gerektiren türler bugün en yaygın olarak async Rust'ta karşımıza çıkar, ancak arada bir bunları başka bağlamlarda da görebilirsiniz.
>
> `Pin` ve `Unpin`'in nasıl çalıştığının ayrıntıları ve uymaları gereken kurallar, `std::pin` için API dokümantasyonunda kapsamlı biçimde ele alınmaktadır; daha fazlasını öğrenmek isterseniz bu harika bir başlangıç noktasıdır.
>
> İşlerin kaputun altında nasıl yürüdüğünü daha da ayrıntılı anlamak isterseniz, [_Asynchronous Programming in Rust_][async-book] kitabının [2][under-the-hood]<!-- ignore --> ve [4][pinning]<!-- ignore --> bölümlerine bakın.

### `Stream` Trait'i {#the-stream-trait}

Artık `Future`, `Pin` ve `Unpin` trait'leri hakkında daha derin bir kavrayışa sahip olduğunuza göre, dikkatimizi `Stream` trait'ine çevirebiliriz. Bölümün başlarında öğrendiğiniz gibi, stream'ler asynchronous iterator'lara benzer. Ancak `Iterator` ve `Future`'dan farklı olarak, `Stream`'in bu yazı itibarıyla standart kütüphanede bir tanımı yoktur; fakat ekosistem genelinde kullanılan `futures` crate'inden gelen çok yaygın bir tanımı _vardır_.

Bir `Stream` trait'inin bunları nasıl bir araya getirebileceğine bakmadan önce `Iterator` ve `Future` trait'lerinin tanımlarını gözden geçirelim. `Iterator`'dan bir dizi fikrini alıyoruz: `next` metodu bir `Option<Self::Item>` sağlar. `Future`'dan ise zaman içinde hazır olma fikrini alıyoruz: `poll` metodu bir `Poll<Self::Output>` sağlar. Zaman içinde hazır hale gelen bir öğe dizisini temsil etmek için bu özellikleri bir araya getiren bir `Stream` trait'i tanımlarız:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

trait Stream {
    type Item;

    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>
    ) -> Poll<Option<Self::Item>>;
}
```

`Stream` trait'i, stream tarafından üretilen öğelerin türü için `Item` adlı bir associated type tanımlar. Bu, sıfırdan çoğa öğe olabilecek `Iterator`'a benzer; tek bir `Output`'un her zaman bulunduğu `Future`'dan farklıdır, bu `()` unit type olsa bile.

`Stream` ayrıca bu öğeleri almak için bir metot tanımlar. Buna `poll_next` diyoruz; böylece `Future::poll` ile aynı şekilde poll yaptığı ve `Iterator::next` ile aynı şekilde bir öğe dizisi ürettiği açık olur. Dönüş türü `Poll` ile `Option`'ı birleştirir. Dış tür `Poll`'dur, çünkü tıpkı bir future gibi hazır olup olmadığı kontrol edilmelidir. İç tür `Option`'dır, çünkü tıpkı bir iterator gibi daha fazla mesaj olup olmadığını bildirmesi gerekir.

Bu tanıma çok benzer bir şeyin muhtemelen Rust'ın standart kütüphanesinin bir parçası haline gelmesi beklenir. Bu arada, çoğu runtime'ın araç setinin bir parçasıdır; dolayısıyla ona güvenebilirsiniz ve bundan sonra ele alacağımız her şey genel olarak geçerli olmalıdır!

Ancak [“Stream'ler: Sıralı Future'lar”][streams]<!--
ignore --> bölümünde gördüğümüz örneklerde `poll_next` _veya_ `Stream`'i kullanmadık; bunun yerine `next` ve `StreamExt`'i kullandık. Elbette kendi `Stream` state machine'lerimizi elle yazarak doğrudan `poll_next` API'siyle çalışabiliriz; tıpkı future'larla doğrudan `poll` metotları üzerinden _çalışabildiğimiz_ gibi. Ancak `await` kullanmak çok daha güzeldir ve `StreamExt` trait'i `next` metodunu sağlar, böylece tam da bunu yapabiliriz:

```rust
{{#rustdoc_include ../listings/ch17-async-await/no-listing-stream-ext/src/lib.rs:here}}
```

<!--
TODO: update this if/when tokio/etc. update their MSRV and switch to using async functions
in traits, since the lack thereof is the reason they do not yet have this.
-->

> Not: Bölümün başlarında kullandığımız asıl tanım bundan biraz farklı görünüyor, çünkü trait'lerde async fonksiyon kullanımını henüz desteklemeyen Rust sürümlerini destekliyor. Sonuç olarak şöyle görünür:
>
> ```rust,ignore
> fn next(&mut self) -> Next<'_, Self> where Self: Unpin;
> ```
>
> Bu `Next` türü, `Future`'ı implement eden bir `struct`'tır ve `self` referansının lifetime'ını `Next<'_, Self>` ile adlandırmamıza izin verir; böylece `await` bu metotla çalışabilir.

`StreamExt` trait'i aynı zamanda stream'lerle kullanılabilecek tüm ilginç metotların da evidir. `StreamExt`, `Stream`'i implement eden her tür için otomatik olarak implement edilir; ancak bu trait'ler, topluluğun temel trait'i etkilemeden kolaylık API'leri üzerinde iterasyon yapabilmesini sağlamak için ayrı ayrı tanımlanmıştır.

`trpl` crate'inde kullanılan `StreamExt` sürümünde trait yalnızca `next` metodunu tanımlamakla kalmaz, aynı zamanda `Stream::poll_next` çağırmanın ayrıntılarını doğru şekilde ele alan varsayılan bir `next` implementasyonu da sağlar. Bu, kendi streaming veri türünüzü yazmanız gerektiğinde _yalnızca_ `Stream`'i implement etmeniz gerektiği anlamına gelir; ardından veri türünüzü kullanan herkes `StreamExt`'i ve metotlarını otomatik olarak onunla kullanabilir.

Bu trait'lerin alt seviye ayrıntıları hakkında ele alacağımız her şey bu kadar. Kapatırken, future'ların (stream'ler dahil), task'lerin ve thread'lerin hep birlikte nasıl bir araya geldiğini düşünelim!

[message-passing]: ch17-02-concurrency-with-async.md#sending-data-between-two-tasks-using-message-passing
[ch-18]: ch18-00-oop.html
[async-book]: https://rust-lang.github.io/async-book/
[under-the-hood]: https://rust-lang.github.io/async-book/02_execution/01_chapter.html
[pinning]: https://rust-lang.github.io/async-book/04_pinning/01_chapter.html
[first-async]: ch17-01-futures-and-syntax.html#our-first-async-program
[any-number-futures]: ch17-03-more-futures.html#working-with-any-number-of-futures
[streams]: ch17-04-streams.html
