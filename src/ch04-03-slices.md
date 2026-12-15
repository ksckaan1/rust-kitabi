## Slice Türü {#the-slice-type}

_Slice_'lar, bir [koleksiyon](ch08-00-common-collections.md)<!-- ignore --> içindeki bitişik bir öğe dizisine referans vermenizi sağlar. Bir slice bir tür referanstır, dolayısıyla sahipliği yoktur.

İşte küçük bir programlama problemi: Boşluklarla ayrılmış kelimelerden oluşan bir string alan ve o string'de bulduğu ilk kelimeyi döndüren bir fonksiyon yazın. Fonksiyon string'de bir boşluk bulamazsa, string'in tamamı tek bir kelime olmalıdır, dolayısıyla string'in tamamı döndürülmelidir.

> Not: Bu bölümde slice'ları tanıtmak amacıyla yalnızca ASCII varsayıyoruz; UTF-8 işlemenin daha ayrıntılı bir tartışması 8. Bölüm'ün [“String'lerle UTF-8 Kodlanmış Metin Saklama”][strings]<!-- ignore --> kısmındadır.

Slice'ların çözeceği problemi anlamak için bu fonksiyonun imzasını slice kullanmadan nasıl yazacağımızı ele alalım:

```rust,ignore
fn first_word(s: &String) -> ?
```

`first_word` fonksiyonunun `&String` türünde bir parametresi vardır. Sahipliğe ihtiyacımız yok, dolayısıyla bu uygundur. (Idiomatik Rust'ta fonksiyonlar, ihtiyaç duymadıkça argümanlarının sahipliğini almaz; bunun nedenleri ilerledikçe netleşecektir.) Ancak ne döndürmeliyiz? Bir string'in *bir kısmından* söz etmenin gerçekten bir yolu yok. Bununla birlikte, kelimenin sonunun indeksini, yani bir boşlukla belirtilen konumu döndürebiliriz. Listing 4-7'de gösterildiği gibi bunu deneyelim.

<Listing number="4-7" file-name="src/main.rs" caption="`String` parametresine bir bayt dizini değeri döndüren `first_word` fonksiyonu">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-07/src/main.rs:here}}
```

</Listing>

`String`'i öğe öğe dolaşıp bir değerin boşluk olup olmadığını kontrol etmemiz gerektiğinden, `as_bytes` metodunu kullanarak `String` değerimizi bir bayt dizisine dönüştüreceğiz.

```rust,ignore
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-07/src/main.rs:as_bytes}}
```

Ardından, `iter` metodunu kullanarak bayt dizisi üzerinde bir iterator oluşturuyoruz:

```rust,ignore
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-07/src/main.rs:iter}}
```

Iterator'ları [13. Bölüm][ch13]<!-- ignore -->'de daha ayrıntılı ele alacağız. Şimdilik `iter`'in bir koleksiyondaki her öğeyi döndüren bir metot olduğunu ve `enumerate`'in `iter`'in sonucunu sarmalayıp bunun yerine her öğeyi bir tuple'ın parçası olarak döndürdüğünü bilin. `enumerate`'ten dönen tuple'ın ilk öğesi indekstir, ikinci öğesi ise öğeye bir referanstır. Bu, indeksi kendimiz hesaplamaktan biraz daha kullanışlıdır.

`enumerate` metodu bir tuple döndürdüğü için bu tuple'ı parçalamak üzere pattern'ler kullanabiliriz. Pattern'leri [6. Bölüm][ch6]<!-- ignore -->'de daha fazla ele alacağız. `for` döngüsünde, tuple'daki indeks için `i` ve tuple'daki tek bayt için `&item` içeren bir pattern belirtiriz. Öğeye referansı `.iter().enumerate()` üzerinden aldığımız için pattern'de `&` kullanırız.

`for` döngüsünün içinde boşluğu temsil eden baytı bayt literal sözdizimini kullanarak ararız. Bir boşluk bulursak konumu döndürürüz. Aksi takdirde `s.len()` kullanarak string'in uzunluğunu döndürürüz.

```rust,ignore
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-07/src/main.rs:inside_for}}
```

Artık string'deki ilk kelimenin sonunun indeksini bulmanın bir yoluna sahibiz, ama bir sorun var. Tek başına bir `usize` döndürüyoruz, ancak bu yalnızca `&String` bağlamında anlamlı bir sayıdır. Başka bir deyişle, `String`'den ayrı bir değer olduğu için gelecekte hâlâ geçerli olacağının garantisi yoktur. Listing 4-7'deki `first_word` fonksiyonunu kullanan Listing 4-8'deki programı düşünün.

<Listing number="4-8" file-name="src/main.rs" caption="`first_word` fonksiyonunu çağırmanın sonucunu saklama ve ardından `String` içeriğini değiştirme">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-08/src/main.rs:here}}
```

</Listing>

Bu program herhangi bir hata olmadan derlenir ve `s.clear()` çağrısından sonra `word` kullanılsaydı da aynı şekilde derlenirdi. Çünkü `word` hiçbir şekilde `s`'nin durumuna bağlı değildir; `word` hâlâ `5` değerini içerir. Bu `5` değerini `s` değişkeniyle birlikte kullanarak ilk kelimeyi çıkarmaya çalışabiliriz, ancak bu bir hata olurdu çünkü `s`'nin içeriği `5` değerini `word` içinde kaydettiğimizden beri değişmiştir.

`word` içindeki indeksin `s`'deki verilerle senkronizasyondan çıkması konusunda endişelenmek zorunda kalmak sıkıcı ve hataya açıktır! Bir `second_word` fonksiyonu yazarsak bu indeksleri yönetmek daha da kırılgan olur. İmzası şöyle görünmek zorunda kalırdı:

```rust,ignore
fn second_word(s: &String) -> (usize, usize) {
```

Şimdi bir başlangıç _ve_ bir bitiş indeksi izliyoruz ve belirli bir durumdaki verilerden hesaplanmış ama o duruma hiç bağlı olmayan daha da fazla değerimiz var. Senkronize tutulması gereken, ortada dolaşan birbiriyle ilgisiz üç değişkenimiz var.

Neyse ki Rust'ın bu probleme bir çözümü var: string slice'ları.

### String Slice'ları {#string-slices}

Bir _string slice_, bir `String` öğelerinin bitişik bir dizisine yönelik bir reference'tır ve şöyle görünür:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-17-slice/src/main.rs:here}}
```

`hello`, tüm `String`'e bir reference olmak yerine, ek `[0..5]` kısmında belirtilen `String` parçasına bir reference'tır. Slice'ları köşeli parantezler içinde bir range belirterek oluştururuz: `[starting_index..ending_index]`. Burada _`starting_index`_ slice'taki ilk konumdur ve _`ending_index`_ slice'taki son konumdan bir fazlasıdır. Dahili olarak slice veri yapısı, başlangıç konumunu ve slice'ın uzunluğunu saklar; bu uzunluk _`ending_index`_ eksi _`starting_index`_ değerine karşılık gelir. Dolayısıyla `let world = &s[6..11];` durumunda `world`, `s`'in 6. indeksindeki byte'a bir pointer içeren ve uzunluk değeri `5` olan bir slice olur.

Şekil 4-7 bunu bir diyagramla gösterir.

<img alt="Üç tablo: s'nin stack verisini temsil eden ve heap üzerindeki &quot;hello world&quot; string verisi tablosunda 0. indeksteki byte'a işaret eden bir tablo. Üçüncü tablo, dünya diliminin stack verisini temsil eder; bu dilimin uzunluk değeri 5'tir ve heap veri tablosundaki 6. byte'a işaret eder."
src="img/trpl04-07.svg" class="center" style="width: 50%;" />

<span class="caption">Şekil 4-7: Bir `String`'in bir kısmına başvuran bir string slice</span>

Rust'ın `..` range sözdizimiyle, 0 indeksinden başlamak isterseniz iki noktadan önceki değeri atlayabilirsiniz. Başka bir deyişle bunlar eşittir:

```rust
let s = String::from("hello");

let slice = &s[0..2];
let slice = &s[..2];
```

Aynı şekilde, slice'ınız `String`'in son byte'ını içeriyorsa sondaki sayıyı da atlayabilirsiniz. Yani bunlar eşittir:

```rust
let s = String::from("hello");

let len = s.len();

let slice = &s[3..len];
let slice = &s[3..];
```

Tüm string'in bir slice'ını almak için iki değeri de atlayabilirsiniz. Yani bunlar eşittir:

```rust
let s = String::from("hello");

let len = s.len();

let slice = &s[0..len];
let slice = &s[..];
```

> Not: String slice range indeksleri geçerli UTF-8 karakter sınırlarında bulunmalıdır. Bir multibyte karakterin ortasında bir string slice oluşturmaya çalışırsanız programınız bir hatayla sonlanır.

Tüm bu bilgiler ışığında, bir slice döndürmesi için `first_word` fonksiyonunu yeniden yazalım. “string slice” anlamına gelen tür `&str` olarak yazılır:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-18-first-word-slice/src/main.rs:here}}
```

</Listing>

Kelimenin sonuna ait indeksi, Listing 4-7'de yaptığımız gibi ilk boşluğu bularak elde ederiz. Bir boşluk bulduğumuzda, string'in başlangıcını ve boşluğun indeksini başlangıç ve bitiş indeksleri olarak kullanarak bir string slice döndürürüz.

Artık `first_word` çağırdığımızda, alttaki veriye bağlı tek bir değer geri alırız. Bu değer, slice'ın başlangıç noktasına bir reference ile slice'taki öğe sayısından oluşur.

Bir slice döndürmek bir `second_word` fonksiyonu için de işe yarar:

```rust,ignore
fn second_word(s: &String) -> &str {
```

Artık çok daha zor bozulabilen, anlaşılır bir API'miz var; çünkü derleyici `String` içine yapılan reference'ların geçerli kalmasını sağlar. Listing 4-8'deki programdaki hatayı hatırlayın: ilk kelimenin sonuna ait indeksi almış, ancak sonra string'i temizlediğimiz için indeksimiz geçersiz hale gelmişti, değil mi? Bu kod mantıksal olarak yanlıştı ancak hemen herhangi bir hata göstermiyordu. Boşaltılmış bir string ile ilk kelime indeksini kullanmaya devam etseydik sorunlar daha sonra ortaya çıkacaktı. Slice'lar bu hatayı imkânsız hale getirir ve kodumuzda bir sorun olduğunu çok daha erken fark etmemizi sağlar. `first_word` fonksiyonunun slice sürümünü kullanmak bir derleme zamanı hatası üretir:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-19-slice-error/src/main.rs:here}}
```

</Listing>

Derleyici hatası şöyledir:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-19-slice-error/output.txt}}
```

Ödünç alma kurallarından hatırlayın: bir şeye immutable reference'ımız varsa aynı zamanda mutable reference alamayız. `clear` fonksiyonu `String`'i kısaltması gerektiğinden bir mutable reference alması gerekir. `clear` çağrısından sonraki `println!`, `word` içindeki reference'ı kullanır; dolayısıyla immutable reference o noktada hâlâ etkin olmalıdır. Rust, `clear` içindeki mutable reference ile `word` içindeki immutable reference'ın aynı anda var olmasına izin vermez ve derleme başarısız olur. Rust yalnızca API'mizi kullanımı daha kolay hale getirmekle kalmadı, aynı zamanda derleme zamanında bütün bir hata sınıfını da ortadan kaldırdı!

<!-- Old headings. Do not remove or links may break. -->

<a id="string-literals-are-slices"></a>

#### String Literallerinin Slice Olarak Kullanılması {#string-literals-as-slices}

String literallerinin ikili dosyanın içinde saklandığından bahsettiğimizi hatırlayın. Artık slice'ları bildiğimize göre string literallerini düzgün bir şekilde anlayabiliriz:

```rust
let s = "Hello, world!";
```

Buradaki `s` değişkeninin türü `&str`'dir: İkili dosyanın o belirli noktasına işaret eden bir slice'tır. String literallerinin değiştirilemez olmasının nedeni de budur; `&str` değiştirilemez bir reference'tır.

#### Parametre Olarak String Slice'ları {#string-slices-as-parameters}

Literallerin ve `String` değerlerinin slice'larını alabileceğinizi bilmek, bizi `first_word` fonksiyonunda bir iyileştirmeye daha götürür; bu da onun imzasıdır:

```rust,ignore
fn first_word(s: &String) -> &str {
```

Daha deneyimli bir Rustacean, Listing 4-9'da gösterilen imzayı yazardı; çünkü bu imza aynı fonksiyonu hem `&String` değerlerinde hem de `&str` değerlerinde kullanmamıza olanak tanır.

<Listing number="4-9" caption="`s` parametresinin türü için bir string slice kullanarak `first_word` fonksiyonunu iyileştirme">

```rust,ignore
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-09/src/main.rs:here}}
```

</Listing>

Bir string slice'ımız varsa onu doğrudan geçebiliriz. Bir `String`'imiz varsa, `String`'in bir slice'ını veya `String`'e bir reference geçebiliriz. Bu esneklik, 15. bölümdeki [“Fonksiyonlarda ve Metotlarda Deref Coercion Kullanımı”][deref-coercions]<!--
ignore --> bölümünde ele alacağımız bir özellik olan deref coercion'lardan yararlanır.

Bir fonksiyonu `String`'e reference yerine string slice alacak şekilde tanımlamak, hiçbir işlevsellik kaybetmeksizin API'mizi daha genel ve kullanışlı hale getirir:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-09/src/main.rs:usage}}
```

</Listing>

### Diğer Slice Türleri {#other-slices}

String slice'ların, tahmin edebileceğiniz gibi, string'lere özgü olduğunu düşünebilirsiniz. Ancak daha genel bir slice türü de vardır. Şu array'i ele alalım:

```rust
let a = [1, 2, 3, 4, 5];
```

Tıpkı bir string'in bir kısmına referans vermek isteyebileceğimiz gibi, bir array'in de bir kısmına referans vermek isteyebiliriz. Bunu şöyle yaparız:

```rust
let a = [1, 2, 3, 4, 5];

let slice = &a[1..3];

assert_eq!(slice, &[2, 3]);
```

Bu slice'ın türü `&[i32]`'dir. String slice'ların çalıştığı gibi çalışır: ilk öğeye bir reference ve bir uzunluk saklar. Bu tür slice'ı her türlü diğer koleksiyon için kullanacaksınız. Bu koleksiyonları, 8. Bölüm'de vector'lerden bahsederken ayrıntılı olarak ele alacağız.

## Özet {#summary}

Sahiplik, ödünç alma ve slice kavramları, Rust programlarında bellek güvenliğini derleme zamanında sağlar. Rust dili, bellek kullanımınız üzerinde diğer sistem programlama dillerindeki gibi kontrol sağlar. Ancak verinin sahibi kapsam dışına çıktığında bu verinin otomatik olarak temizlenmesi, bu kontrolü elde etmek için ek kod yazmanıza ve hata ayıklamanıza gerek kalmaması anlamına gelir.

Sahiplik, Rust'ın birçok başka bölümünün nasıl çalıştığını etkiler; bu yüzden kitabın geri kalanında bu kavramlar üzerine daha fazla konuşacağız. Gelin 5. Bölüm'e geçelim ve veri parçalarını bir `struct` içinde gruplamaya bakalım.

[ch13]: ch13-02-iterators.html
[ch6]: ch06-02-match.html#patterns-that-bind-to-values
[strings]: ch08-02-strings.html#storing-utf-8-encoded-text-with-strings
[deref-coercions]: ch15-02-deref.html#using-deref-coercions-in-functions-and-methods
