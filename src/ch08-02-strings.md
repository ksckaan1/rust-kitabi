## UTF-8 Kodlanmış Metni String'lerle Saklamak {#storing-utf-8-encoded-text-with-strings}

String'lerden Bölüm 4'te bahsetmiştik, ancak şimdi onlara daha derinlemesine bakacağız. Rust'a yeni başlayanlar genellikle string'lerde üç nedenin birleşimi yüzünden takılır: Rust'ın olası hataları açığa çıkarma eğilimi, string'lerin birçok programcının onlara atfettiğinden daha karmaşık bir veri yapısı olması ve UTF-8. Bu etkenler, başka programlama dillerinden geliyorsanız zor görünebilecek bir biçimde bir araya gelir.

String'leri koleksiyonlar bağlamında ele alıyoruz, çünkü string'ler bir byte koleksiyonu olarak, artı bu byte'lar metin olarak yorumlandığında faydalı işlevsellik sağlayan bazı method'larla birlikte gerçeklenir. Bu bölümde, her koleksiyon türünün sahip olduğu `String` üzerindeki işlemlerden, örneğin oluşturma, güncelleme ve okumadan bahsedeceğiz. Ayrıca `String` nasıl diğer koleksiyonlardan farklıdır, yani insanların ve bilgisayarların `String` verisini yorumlama biçimleri arasındaki farklılıklar nedeniyle bir `String` içine indekslemenin nasıl karmaşıklaştığından da bahsedeceğiz.

<!-- Old headings. Do not remove or links may break. -->

<a id="what-is-a-string"></a>

### String'leri Tanımlamak {#defining-strings}

Öncelikle _string_ terimiyle ne kastettiğimizi tanımlayalım. Rust'ın çekirdek dilinde yalnızca tek bir string türü vardır; bu da string slice `str` türüdür ve genellikle ödünç alınmış biçimi `&str` olarak görülür. 4. Bölüm'de, başka bir yerde saklanan UTF-8 kodlanmış string verilerine yapılan reference'lar olan string slice'ları konuşmuştuk. Örneğin string literal'lar programın binary'sinde saklanır ve dolayısıyla string slice'lardır.

Çekirdek dile kodlanmak yerine Rust'ın standart kütüphanesi tarafından sağlanan `String` türü; büyüyebilen, mutable, owned, UTF-8 kodlanmış bir string türüdür. Rust kullanıcıları Rust'ta “string'ler”den bahsederken, yalnızca bu türlerden birini değil, `String` veya string slice `&str` türlerinden birini kastediyor olabilirler. Bu bölüm büyük ölçüde `String` hakkında olsa da, her iki tür de Rust'ın standart kütüphanesinde yoğun olarak kullanılır ve hem `String` hem de string slice'lar UTF-8 kodlanmıştır.

### Yeni Bir String Oluşturmak {#creating-a-new-string}

`Vec<T>` ile kullanılabilen aynı işlemlerin birçoğu `String` ile de kullanılabilir; çünkü `String` aslında bir byte vektörünün etrafında, bazı ek garantiler, kısıtlamalar ve yeteneklerle bir wrapper olarak implement edilmiştir. `Vec<T>` ve `String` ile aynı şekilde çalışan bir fonksiyon örneği, Listing 8-11'de gösterilen ve bir instance oluşturmak için kullanılan `new` fonksiyonudur.

<Listing number="8-11" caption="Yeni ve boş bir `String` oluşturma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-11/src/main.rs:here}}
```

</Listing>

Bu satır, `s` adında yeni ve boş bir string oluşturur; ardından bu string'e veri yükleyebiliriz. Çoğu zaman string'e başlamak için kullanmak istediğimiz bazı başlangıç verilerimiz olur. Bunun için `to_string` metodunu kullanırız; bu metod, string literal'ların yaptığı gibi `Display` trait'ini implement eden herhangi bir türde kullanılabilir. Listing 8-12 iki örnek gösterir.

<Listing number="8-12" caption="`to_string` metodunu bir string literal'dan `String` oluşturmak için kullanma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-12/src/main.rs:here}}
```

</Listing>

Bu kod, `initial contents` içeren bir string oluşturur.

Bir string literal'dan bir `String` oluşturmak için `String::from` fonksiyonunu da kullanabiliriz. Listing 8-13'teki kod, Listing 8-12'de `to_string` kullanan koda eşdeğerdir.

<Listing number="8-13" caption="`String::from` fonksiyonunu bir string literal'dan `String` oluşturmak için kullanma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-13/src/main.rs:here}}
```

</Listing>

String'ler pek çok farklı şey için kullanıldığından, string'ler için pek çok farklı generic API kullanabiliriz ve bu da bize birçok seçenek sunar. Bazıları gereksiz görünebilir, ancak hepsinin kendine göre bir yeri vardır! Bu durumda `String::from` ve `to_string` aynı şeyi yapar; dolayısıyla hangisini seçeceğiniz bir stil ve okunabilirlik meselesidir.

String'lerin UTF-8 kodlanmış olduğunu unutmayın; bu nedenle Listing 8-14'te gösterildiği gibi, düzgün kodlanmış herhangi bir veriyi bunlara dahil edebiliriz.

<Listing number="8-14" caption="String'lerde farklı dillerdeki selamları saklama">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-14/src/main.rs:here}}
```

</Listing>

Bunların hepsi geçerli `String` değerleridir.

### Bir String'i Güncelleme {#updating-a-string}

Bir `String`, içine daha fazla veri ekledikçe bir `Vec<T>`'ün içeriği gibi boyut olarak büyüyebilir ve içeriği değişebilir. Ayrıca `String` değerlerini birleştirmek için `+` operatörünü veya `format!` macro'sunu rahatça kullanabilirsiniz.

<!-- Old headings. Do not remove or links may break. -->

<a id="appending-to-a-string-with-push_str-and-push"></a>

#### `push_str` veya `push` ile Ekleme {#appending-with-push_str-or-push}

Liste 8-15'te gösterildiği gibi, bir string slice eklemek için `push_str` metodunu kullanarak bir `String` değerini büyütebiliriz.

<Listing number="8-15" caption="`push_str` metodunu kullanarak bir `String` değerine string slice ekleme">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-15/src/main.rs:here}}
```

</Listing>

Bu iki satırdan sonra `s`, `foobar` içerecek. `push_str` metodu bir string slice alır çünkü parametrenin sahipliğini almak istemeyiz. Örneğin, Liste 8-16'daki kodda, içeriğini `s1` değerine ekledikten sonra `s2` değerini kullanabilmek isteriz.

<Listing number="8-16" caption="İçeriğini bir `String` değerine ekledikten sonra bir string slice kullanma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-16/src/main.rs:here}}
```

</Listing>

`push_str` metodu `s2` değerinin sahipliğini alsaydı, son satırda değerini yazdıramazdık. Ancak bu kod beklediğimiz gibi çalışıyor!

`push` metodu tek bir karakteri parametre olarak alır ve `String` değerine ekler. Liste 8-17, `push` metodunu kullanarak bir `String` değerine _l_ harfini ekler.

<Listing number="8-17" caption="`push` kullanarak bir `String` değerine tek bir karakter ekleme">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-17/src/main.rs:here}}
```

</Listing>

Sonuç olarak, `s`, `lol` içerecek.

<!-- Old headings. Do not remove or links may break. -->

<a id="concatenation-with-the--operator-or-the-format-macro"></a>

#### `+` veya `format!` ile Birleştirme {#concatenating-with--or-format}

Çoğu zaman, var olan iki string'i birleştirmek isteyeceksiniz. Bunu yapmanın bir yolu, Listing 8-18'de gösterildiği gibi `+` operatörünü kullanmaktır.

<Listing number="8-18" caption="`+` operatörünü kullanarak iki `String` değerini yeni bir `String` değerinde birleştirme">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-18/src/main.rs:here}}
```

</Listing>

`s3` string'i `Hello, world!` içerecektir. Ekleme işleminden sonra `s1`'in artık geçerli olmamasının ve `s2`'e bir reference kullanmamızın nedeni, `+` operatörünü kullandığımızda çağrılan metodun imzasıyla ilgilidir. `+` operatörü, imzası şöyle görünen `add` metodunu kullanır:

```rust,ignore
fn add(self, s: &str) -> String {
```

Standart kütüphanede `add`'ün generic'ler ve associated type'lar kullanılarak tanımlandığını göreceksiniz. Burada somut türleri yerine koyduk; bu metod `String` değerleriyle çağrıldığında olan şey tam olarak budur. Generic'leri 10. Bölüm'de tartışacağız. Bu imza, `+` operatörünün zor kısımlarını anlamak için ihtiyacımız olan ipuçlarını bize verir.

İlk olarak, `s2` bir `&` alır; yani ikinci string'in bir reference'ını ilk string'e ekliyoruz. Bunun nedeni `add` fonksiyonundaki `s` parametresidir: Bir string slice'ı yalnızca bir `String`'e ekleyebiliriz; iki `String` değerini birbirine ekleyemeyiz. Ama bekleyin—`&s2`'in türü, `add`'in ikinci parametresinde belirtildiği gibi `&str` değil, `&String`'tür. Öyleyse, Listing 8-18 neden derlenir?

`add` çağrısında `&s2`'ı kullanabilmemizin nedeni, derleyicinin `&String` argümanını bir `&str`'e zorlayabilmesidir. `add` metodunu çağırdığımızda Rust bir deref coercion kullanır; burada bu, `&s2`'i `&s2[..]`'e dönüştürür. Deref coercion'ı 15. Bölüm'de daha derinlemesine tartışacağız. `add`, `s` parametresinin sahipliğini almadığı için `s2` bu işlemden sonra hâlâ geçerli bir `String` olacaktır.

İkinci olarak, imzada `add`'nin `self`'in sahipliğini aldığını görebiliriz çünkü `self`'ün bir `&`'ı _yoktur_. Bu, Listing 8-18'deki `s1`'in `add` çağrısına taşınacağı ve sonrasında artık geçerli olmayacağı anlamına gelir. Dolayısıyla, `let s3 = s1 + &s2;` her iki string'i de kopyalayıp yeni bir tane oluşturacakmış gibi görünse de, bu ifade aslında `s1`'ün sahipliğini alır, `s2`'in içeriğinin bir kopyasını ekler ve ardından sonucun sahipliğini döndürür. Başka bir deyişle, çok sayıda kopya oluşturuyormuş gibi görünür ama öyle değildir; uygulama kopyalamadan daha verimlidir.

Birden fazla string'i birleştirmemiz gerekirse, `+` operatörünün davranışı hantal hale gelir:

```rust
{{#rustdoc_include ../listings/ch08-common-collections/no-listing-01-concat-multiple-strings/src/main.rs:here}}
```

Bu noktada, `s` `tic-tac-toe` olacaktır. Tüm bu `+` ve `"` karakterleriyle neler olduğunu görmek zordur. String'leri daha karmaşık yollarla birleştirmek için bunun yerine `format!` macro'sunu kullanabiliriz:

```rust
{{#rustdoc_include ../listings/ch08-common-collections/no-listing-02-format/src/main.rs:here}}
```

Bu kod da `s`'i `tic-tac-toe` olarak ayarlar. `format!` macro'su `println!` gibi çalışır, ancak çıktıyı ekrana yazdırmak yerine içeriği barındıran bir `String` döndürür. `format!` kullanan kod sürümü okunması çok daha kolaydır ve `format!` macro'sunun ürettiği kod reference'lar kullanır, böylece bu çağrı parametrelerinin hiçbirinin sahipliğini almaz.

### String'lere İndeksleme {#indexing-into-strings}

Diğer birçok programlama dilinde, bir string'deki tek tek karakterlere indeks yoluyla başvurarak erişmek geçerli ve yaygın bir işlemdir. Ancak Rust'ta indeksleme söz dizimini kullanarak bir `String` dilimine erişmeye çalışırsanız bir hata alırsınız. Listing 8-19'daki geçersiz kodu ele alalım.

<Listing number="8-19" caption="Bir `String` ile indeksleme söz dizimini kullanmaya çalışma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-19/src/main.rs:here}}
```

</Listing>

Bu kod aşağıdaki hatayla sonuçlanacaktır:

```console
{{#include ../listings/ch08-common-collections/listing-08-19/output.txt}}
```

Hata her şeyi anlatıyor: Rust string'leri indekslemeyi desteklemez. Peki neden? Bu soruyu yanıtlamak için Rust'ın string'leri bellekte nasıl sakladığını ele almamız gerekiyor.

#### İç Temsil {#internal-representation}

Bir `String`, bir `Vec<u8>` üzerine kurulu bir sarmalayıcıdır. Listing 8-14'teki düzgün kodlanmış UTF-8 örnek string'lerimizden bazılarına bakalım. Önce şuna:

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-14/src/main.rs:spanish}}
```

Bu durumda `len`, `4` olacaktır; bu da `"Hola"` string'ini saklayan vector'ün 4 bayt uzunluğunda olduğu anlamına gelir. Bu harflerin her biri UTF-8'de kodlandığında 1 bayt yer kaplar. Ancak aşağıdaki satır sizi şaşırtabilir (bu string'in 3 rakamıyla değil, büyük Kiril harfi _Ze_ ile başladığına dikkat edin):

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-14/src/main.rs:russian}}
```

Bu string'in ne kadar uzun olduğu sorulsaydı, 12 diyebilirdiniz. Aslında Rust'ın yanıtı 24'tür: Bu, “Здравствуйте” ifadesini UTF-8'de kodlamak için gereken bayt sayısıdır, çünkü bu string'deki her Unicode scalar value depolamada 2 bayt kaplar. Dolayısıyla string'in baytlarındaki bir index her zaman geçerli bir Unicode scalar value'ya karşılık gelmeyecektir. Bunu göstermek için şu geçersiz Rust kodunu ele alalım:

```rust,ignore,does_not_compile
let hello = "Здравствуйте";
let answer = &hello[0];
```

Zaten `answer` değerinin ilk harf olan `З` olmayacağını biliyorsunuz. UTF-8 ile kodlandığında `З` değerinin ilk baytı `208`, ikincisi `151` olur; dolayısıyla `answer` değerinin aslında `208` olması gerekiyormuş gibi görünür, ancak `208` tek başına geçerli bir karakter değildir. Bu string'in ilk harfini isteyen bir kullanıcının `208` değerinin döndürülmesini istemesi pek olası değildir; ancak Rust'ın 0. bayt index'inde sahip olduğu tek veri budur. Kullanıcılar, string yalnızca Latin harfleri içerse bile genellikle bayt değerinin döndürülmesini istemezler: `&"hi"[0]` bayt değerini döndüren geçerli bir kod olsaydı, `h` değil, `104` döndürürdü.

O halde yanıt şudur: Beklenmedik bir değer döndürmekten ve hemen fark edilmeyebilecek hatalara yol açmaktan kaçınmak için Rust bu kodu hiç derlemez ve geliştirme sürecinin başlarında yanlış anlamaları önler.

<!-- Old headings. Do not remove or links may break. -->

<a id="bytes-and-scalar-values-and-grapheme-clusters-oh-my"></a>

#### Baytlar, Skaler Değerler ve Grafem Kümeleri {#bytes-scalar-values-and-grapheme-clusters}

UTF-8 ile ilgili bir başka nokta da şudur: Rust açısından string'lere bakmanın aslında üç ilgili yolu vardır: baytlar, skaler değerler ve grafem kümeleri (bizim _harfler_ dediğimiz şeye en yakın olan şey).

Devanagari yazısıyla yazılmış Hintçe “नमस्ते” kelimesine bakarsak, bu kelime şöyle görünen bir `u8` değerleri vektörü olarak saklanır:

```text
[224, 164, 168, 224, 164, 174, 224, 164, 184, 224, 165, 141, 224, 164, 164,
224, 165, 135]
```

Bu 18 bayttır ve bilgisayarların bu veriyi nihayetinde saklama biçimi budur. Onlara Unicode skaler değerleri olarak bakarsak — ki Rust'ın `char` türü de budur — bu baytlar şöyle görünür:

```text
['न', 'म', 'स', '्', 'त', 'े']
```

Burada altı `char` değeri vardır, ancak dördüncü ve altıncı harf değildir: Bunlar tek başlarına anlam ifade etmeyen diyakritik işaretlerdir. Son olarak, onlara grafem kümeleri olarak bakarsak, bir kişinin Hintçe kelimeyi oluşturan dört harf olarak adlandıracağı şeyi elde ederiz:

```text
["न", "म", "स्", "ते"]
```

Rust, bilgisayarların sakladığı ham string verisini yorumlamanın farklı yollarını sunar; böylece her program, veri hangi insan dilinde olursa olsun, ihtiyaç duyduğu yorumu seçebilir.

Rust'ın bir `String` içinde indeksleme yaparak bir karakter elde etmemize izin vermemesinin son bir nedeni de, indeksleme işlemlerinin her zaman sabit zamanda (O(1)) gerçekleşmesinin beklenmesidir. Ancak bir `String` ile bu performansı garanti etmek mümkün değildir; çünkü Rust'ın, kaç geçerli karakter olduğunu belirlemek için içeriği baştan indekse kadar adım adım taraması gerekir.

### String'leri Dilimleme {#slicing-strings}

Bir string içinde indeksleme yapmak çoğu zaman kötü bir fikirdir; çünkü string indeksleme işleminin dönüş türünün ne olması gerektiği net değildir: bir byte değeri mi, bir karakter mi, bir grapheme cluster mı yoksa bir string slice mı? Dolayısıyla, string slice'lar oluşturmak için gerçekten indeksleri kullanmanız gerekiyorsa Rust sizden daha belirgin olmanızı ister.

Tek bir sayıyla `[]` kullanarak indeksleme yapmak yerine, belirli byte'ları içeren bir string slice oluşturmak için bir aralıkla `[]` kullanabilirsiniz:

```rust
let hello = "Здравствуйте";

let s = &hello[0..4];
```

Burada `s`, string'in ilk 4 byte'ını içeren bir `&str` olacaktır. Daha önce bu karakterlerin her birinin 2 byte olduğundan bahsetmiştik; bu da `s` değerinin `Зд` olacağı anlamına gelir.

`&hello[0..1]` gibi bir şeyle bir karakterin byte'larının yalnızca bir kısmını dilimlemeye çalışsaydık, Rust çalışma zamanında, bir vector'de geçersiz bir indekse erişilmiş gibi panic'lerdi:

```console
{{#include ../listings/ch08-common-collections/output-only-01-not-char-boundary/output.txt}}
```

Aralıklarla string slice'lar oluştururken dikkatli olmalısınız; çünkü bunu yapmak programınızı çökertebilir.

<!-- Old headings. Do not remove or links may break. -->

<a id="methods-for-iterating-over-strings"></a>

### String'ler Üzerinde Iterasyon Yapmak {#iterating-over-strings}

String parçaları üzerinde çalışmanın en iyi yolu, karakter mi yoksa bayt mı istediğiniz konusunda açık olmaktır. Tekil Unicode scalar değerleri için `chars` metodunu kullanın. `chars` metodu “Зд” üzerinde çağrıldığında iki `char` değerini ayırıp döndürür ve her bir öğeye erişmek için sonuç üzerinde iterasyon yapabilirsiniz:

```rust
for c in "Зд".chars() {
    println!("{c}");
}
```

Bu kod aşağıdakini yazdıracaktır:

```text
З
д
```

Alternatif olarak, `bytes` metodu her bir ham baytı döndürür; bu da sizin alanınız için uygun olabilir:

```rust
for b in "Зд".bytes() {
    println!("{b}");
}
```

Bu kod, bu string'i oluşturan 4 baytı yazdıracaktır:

```text
208
151
208
180
```

Ancak geçerli Unicode scalar değerlerinin 1 bayttan fazlasından oluşabileceğini unutmayın.

Devanagari yazısında olduğu gibi string'lerden grapheme kümelerini elde etmek karmaşıktır, bu nedenle bu işlevsellik standart kütüphane tarafından sunulmaz. İhtiyacınız olan işlevsellik buysa, [crates.io](https://crates.io/)<!-- ignore --> üzerinde crate'ler mevcuttur.

<!-- Old headings. Do not remove or links may break. -->

<a id="strings-are-not-so-simple"></a>

### String'lerin Karmaşıklıklarıyla Başa Çıkmak {#handling-the-complexities-of-strings}

Özetlemek gerekirse, string'ler karmaşıktır. Farklı programlama dilleri, bu karmaşıklığı programcıya nasıl sunacakları konusunda farklı tercihler yapar. Rust, `String` verisinin doğru şekilde ele alınmasını tüm Rust programları için varsayılan davranış haline getirmeyi seçmiştir; bu da programcıların UTF-8 verisini işlerken baştan daha fazla düşünmesi gerektiği anlamına gelir. Bu ödünleşim, string'lerin karmaşıklığını diğer programlama dillerinde göründüğünden daha fazla açığa çıkarır, ancak geliştirme yaşam döngünüzün ilerleyen aşamalarında ASCII olmayan karakterlerle ilgili hatalarla uğraşmanızı engeller.

İyi haber şu ki standart kütüphane, bu karmaşık durumları doğru şekilde ele almanıza yardımcı olmak için `String` ve `&str` türleri üzerine inşa edilmiş pek çok işlevsellik sunar. Bir string içinde arama yapmak için `contains` ve bir string'in parçalarını başka bir string ile değiştirmek için `replace` gibi kullanışlı metotların dokümantasyonuna göz atmayı unutmayın.

Biraz daha az karmaşık bir şeye geçelim: hash map'ler!
