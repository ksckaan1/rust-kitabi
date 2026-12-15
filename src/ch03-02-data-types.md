## Veri Türleri {#data-types}

Rust'taki her değer belirli bir _veri türüne_ sahiptir; bu tür, Rust'a ne tür bir verinin belirtildiğini söyler, böylece Rust o veriyle nasıl çalışacağını bilir. İki veri türü alt kümesine bakacağız: skaler ve bileşik.

Rust'ın _statik olarak türlendirilmiş_ bir dil olduğunu unutmayın; bu, derleme zamanında tüm değişkenlerin türlerini bilmesi gerektiği anlamına gelir. Derleyici, değere ve onu nasıl kullandığımıza bakarak genellikle hangi türü kullanmak istediğimizi çıkarabilir. Birçok türün mümkün olduğu durumlarda—örneğin Bölüm 2'deki [“Tahmini Gizli Sayıyla Karşılaştırma”][comparing-the-guess-to-the-secret-number]<!-- ignore --> bölümünde `parse` kullanarak bir `String` değerini sayısal bir türe dönüştürdüğümüzde olduğu gibi—aşağıdaki gibi bir tür açıklaması eklememiz gerekir:

```rust
let guess: u32 = "42".parse().expect("Not a number!");
```

Önceki kodda gösterilen `: u32` tür açıklamasını eklemezsek Rust aşağıdaki hatayı gösterecektir; bu, derleyicinin hangi türü kullanmak istediğimizi bilmesi için bizden daha fazla bilgiye ihtiyaç duyduğu anlamına gelir:

```console
{{#include ../listings/ch03-common-programming-concepts/output-only-01-no-type-annotations/output.txt}}
```

Diğer veri türleri için farklı tür açıklamaları göreceksiniz.

### Skaler Türler {#scalar-types}

Bir _skaler_ tür tek bir değeri temsil eder. Rust'ta dört temel skaler tür vardır:
tamsayılar, kayan noktalı sayılar, Boolean'lar ve karakterler. Bunları
diğer programlama dillerinden tanıyor olabilirsiniz. Gelin Rust'ta nasıl
çalıştıklarına bakalım.

#### Tamsayı Türleri {#integer-types}

Bir _tamsayı_, kesirli bileşeni olmayan bir sayıdır. 2. Bölüm'de,
`u32` türü olan bir tamsayı türü kullandık. Bu tür bildirimi, ilişkili
olduğu değerin 32 bit yer kaplayan işaretsiz bir tamsayı olması gerektiğini
belirtir (işaretli tamsayı türleri `u` yerine `i` ile başlar).
Tablo 3-1, Rust'taki yerleşik tamsayı türlerini gösterir. Bir tamsayı değerinin
türünü bildirmek için bu varyantlardan herhangi birini kullanabiliriz.

<span class="caption">Tablo 3-1: Rust'taki Tamsayı Türleri</span>

| Uzunluk  | İşaretli  | İşaretsiz |
| ------- | ------- | -------- |
| 8-bit   | `i8`    | `u8`     |
| 16-bit  | `i16`   | `u16`    |
| 32-bit  | `i32`   | `u32`    |
| 64-bit  | `i64`   | `u64`    |
| 128-bit | `i128`  | `u128`   |
| Mimariye bağlı | `isize` | `usize`  |

Her varyant işaretli veya işaretsiz olabilir ve açık bir boyuta sahiptir.
_İşaretli_ ve _işaretsiz_, sayının negatif olup olamayacağını ifade eder—başka
bir deyişle, sayının yanında bir işaret taşıması gerekip gerekmediğini
(işaretli) yoksa sayının yalnızca pozitif olup bu nedenle işaretsiz temsil
edilip edilebileceğini (işaretsiz) belirtir. Bu, sayıları kağıda yazmaya
benzer: İşaret önemli olduğunda sayı bir artı veya eksi işaretiyle gösterilir;
ancak sayının pozitif olduğunu varsaymak güvenli olduğunda işaretsiz gösterilir.
İşaretli sayılar, [two’s complement][twos-complement]<!-- ignore
--> gösterimi kullanılarak
saklanır.

Her işaretli varyant, −(2<sup>n − 1</sup>) ile 2<sup>n − 1</sup> − 1 arasındaki
(uçlar dahil) sayıları saklayabilir; burada _n_, varyantın kullandığı bit
sayısıdır. Dolayısıyla bir `i8`, −(2<sup>7</sup>) ile 2<sup>7</sup> − 1
arasındaki, yani −128 ile 127 arasındaki sayıları saklayabilir. İşaretsiz
varyantlar 0 ile 2<sup>n</sup> − 1 arasındaki sayıları saklayabilir; bu nedenle
bir `u8`, 0 ile 2<sup>8</sup> − 1 arasındaki, yani 0 ile 255 arasındaki
sayıları saklayabilir.

Ayrıca `isize` ve `usize` türleri, programınızın çalıştığı bilgisayarın
mimarisine bağlıdır: 64 bitlik bir mimarideyseniz 64 bit, 32 bitlik bir
mimarideyseniz 32 bittir.

Tamsayı literal'lerini Tablo 3-2'de gösterilen biçimlerden herhangi birinde
yazabilirsiniz. Birden fazla sayısal tür olabilen sayı literal'lerinin, türü
belirtmek için `57u8` gibi bir tür soneki kullanmasına izin verildiğini
unutmayın. Sayı literal'leri ayrıca, sayıyı okumayı kolaylaştırmak için görsel
bir ayırıcı olarak `_` kullanabilir; örneğin `1_000`, `1000`
belirtmişsiniz gibi aynı değere sahip olur.

<span class="caption">Tablo 3-2: Rust'taki Tamsayı Literal'leri</span>

| Sayı literal'leri  | Örnek       |
| ---------------- | ------------- |
| Ondalık          | `98_222`      |
| Onaltılık              | `0xff`        |
| Sekizlik            | `0o77`        |
| İkili           | `0b1111_0000` |
| Bayt (yalnızca `u8`) | `b'A'`        |

Peki hangi tamsayı türünü kullanacağınızı nasıl bileceksiniz? Emin değilseniz,
Rust'ın varsayılanları genellikle iyi bir başlangıç noktasıdır: Tamsayı türleri
varsayılan olarak `i32` türündedir. `isize` veya `usize` kullanacağınız
başlıca durum, bir tür koleksiyonu indekslemektir.

> ##### Tamsayı Taşması {#integer-overflow}
>
> 0 ile 255 arasındaki değerleri tutabilen `u8` türünde bir değişkeniniz
> olduğunu varsayalım. Değişkeni bu aralığın dışında bir değere, örneğin 256'ya
> değiştirmeye çalışırsanız _integer overflow_ meydana gelir; bu da iki
> davranıştan birine yol açabilir. debug modunda derleme yaparken Rust, bu
> davranış oluşursa programınızın çalışma zamanında _panic_ olmasına neden olan
> tamsayı taşması denetimleri ekler. Rust, bir program hata ile sonlandığında
> _panicking_ terimini kullanır; panic'leri 9. Bölüm'deki [“`panic!` ile
> Kurtarılamaz Hatalar”][unrecoverable-errors-with-panic]<!-- ignore --> bölümünde
> daha ayrıntılı olarak ele alacağız.
>
> `--release` bayrağıyla release modunda derleme yaparken Rust, panic'e neden
> olan tamsayı taşması denetimlerini _dahil etmez_. Bunun yerine, taşma
> oluşursa Rust _two’s complement wrapping_ işlemini gerçekleştirir. Kısacası,
> türün tutabileceği en büyük değerden büyük değerler, türün tutabileceği en
> küçük değere “sarılır”. `u8` söz konusu olduğunda 256 değeri 0 olur, 257
> değeri 1 olur ve bu böyle devam eder. Program panic yapmaz, ancak değişken
> muhtemelen beklemediğiniz bir değere sahip olur. Tamsayı taşmasının sarma
> davranışına güvenmek bir hata olarak kabul edilir.
>
> Taşma olasılığını açıkça ele almak için standart kütüphanenin ilkel sayısal
> türler için sağladığı şu yöntem ailelerini kullanabilirsiniz:
>
> - Tüm derleme modlarında `wrapping_*` yöntemleriyle, örneğin
>   `wrapping_add` ile sarma yapın.
> - Taşma durumunda `checked_*` yöntemleriyle `None` değerini döndürün.
> - `overflowing_*` yöntemleriyle değeri ve taşma olup olmadığını belirten bir
>   Boolean döndürün.
> - `saturating_*` yöntemleriyle değeri en küçük veya en büyük değerde doyurun.

#### Kayan Noktalı Sayı Türleri {#floating-point-types}

Rust'ta ayrıca _kayan noktalı sayılar_, yani ondalık nokta içeren sayılar için iki ilkel tür bulunur. Rust'ın kayan noktalı türleri sırasıyla 32 bit ve 64 bit boyutunda olan `f32` ve `f64` türleridir. Varsayılan tür `f64`'tür; çünkü modern CPU'larda kabaca `f32` ile aynı hızdadır, ancak daha fazla hassasiyet sunabilir. Tüm kayan noktalı türler işaretlidir.

İşte kayan noktalı sayıların kullanımını gösteren bir örnek:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-06-floating-point/src/main.rs}}
```

Kayan noktalı sayılar IEEE-754 standardına göre temsil edilir.

#### Sayısal İşlemler {#numeric-operations}

Rust, tüm sayı türleri için bekleyeceğiniz temel matematiksel işlemleri destekler: toplama, çıkarma, çarpma, bölme ve kalan. Tam sayı bölmesi, sıfıra doğru en yakın tam sayıya keser. Aşağıdaki kod, her sayısal işlemi bir `let` statement içinde nasıl kullanacağınızı gösterir:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-07-numeric-operations/src/main.rs}}
```

Bu statement'lardaki her ifade bir matematiksel operatör kullanır ve tek bir değere indirgenir; bu değer de ardından bir değişkene bağlanır. Rust'ın sağladığı tüm operatörlerin listesi [Ek B][appendix_b]<!-- ignore --> içinde yer alır.

#### Boolean Türü {#the-boolean-type}

Diğer birçok programlama dilinde olduğu gibi Rust'ta da Boolean türünün iki olası değeri vardır: `true` ve `false`. Boolean değerler bir bayt boyutundadır. Rust'taki Boolean türü `bool` kullanılarak belirtilir. Örneğin:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-08-boolean/src/main.rs}}
```

Boolean değerleri kullanmanın temel yolu, bir `if` ifadesi gibi koşullu ifadelerdir. `if` ifadelerinin Rust'ta nasıl çalıştığını [“Kontrol Akışı”][control-flow]<!-- ignore --> bölümünde ele alacağız.

#### Karakter Türü {#the-character-type}

Rust'ın `char` türü, dilin en ilkel alfabetik türüdür. İşte `char` değerleri tanımlamaya dair bazı örnekler:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-09-char/src/main.rs}}
```

`char` literallerini, çift tırnak kullanan string literallerinin aksine tek tırnakla belirttiğimize dikkat edin. Rust'ın `char` türü 4 bayt boyutundadır ve bir Unicode scalar değerini temsil eder; bu da yalnızca ASCII'den çok daha fazlasını temsil edebileceği anlamına gelir. Vurgulu harfler; Çince, Japonca ve Korece karakterler; emojiler ve sıfır genişlikli boşluklar Rust'ta geçerli `char` değerleridir. Unicode scalar değerleri `U+0000` ile `U+D7FF` ve `U+E000` ile `U+10FFFF` aralıklarında (uçlar dahil) yer alır. Ancak Unicode'da bir “karakter” gerçekte bir kavram değildir; dolayısıyla “karakter”in ne olduğuna dair insani sezginiz, Rust'taki bir `char` ile örtüşmeyebilir. Bu konuyu Bölüm 8'de [“String'lerle UTF-8 Kodlanmış Metni Saklamak”][strings]<!-- ignore --> başlığında ayrıntılı olarak ele alacağız.

### Bileşik Türler {#compound-types}

_Bileşik türler_, birden fazla değeri tek bir türde gruplayabilir. Rust'ta iki ilkel bileşik tür vardır: tuple'lar ve array'ler.

#### Tuple Türü {#the-tuple-type}

_Tuple_, farklı türlerde bir dizi değeri tek bir bileşik türde gruplamanın genel bir yoludur. Tuple'lar sabit uzunluğa sahiptir: Bir kez bildirildiklerinde boyut olarak büyüyemez veya küçülemezler.

Bir tuple'ı, parantez içinde virgülle ayrılmış bir değer listesi yazarak oluştururuz. Tuple içindeki her konumun bir türü vardır ve tuple'daki farklı değerlerin türlerinin aynı olması gerekmez. Bu örnekte isteğe bağlı tür açıklamaları ekledik:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-10-tuples/src/main.rs}}
```

`tup` değişkeni tüm tuple'a bağlanır çünkü tuple tek bir bileşik öğe olarak kabul edilir. Bir tuple'dan tek tek değerleri çıkarmak için aşağıdaki gibi bir tuple değerinin yapısını çözmek üzere desen eşleştirme kullanabiliriz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-11-destructuring-tuples/src/main.rs}}
```

Bu program önce bir tuple oluşturur ve onu `tup` değişkenine bağlar. Ardından `let` içeren bir desen kullanarak `tup` değerini alır ve onu üç ayrı değişkene dönüştürür: `x`, `y` ve `z`. Buna _destructuring_ denir çünkü tek tuple'ı üç parçaya ayırır. Son olarak program, değeri `6.4` olan `y` değerini yazdırır.

Ayrıca bir nokta (`.`) ve ardından erişmek istediğimiz değerin dizini ile bir tuple öğesine doğrudan erişebiliriz. Örneğin:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-12-tuple-indexing/src/main.rs}}
```

Bu program `x` tuple'ını oluşturur ve ardından tuple'ın her öğesine ilgili dizinlerini kullanarak erişir. Çoğu programlama dilinde olduğu gibi, bir tuple'daki ilk dizin 0'dır.

Hiç değeri olmayan tuple'ın özel bir adı vardır: _unit_. Bu değer ve karşılık gelen türün ikisi de `()` olarak yazılır ve boş bir değeri veya boş bir dönüş türünü temsil eder. İfadeler başka bir değer döndürmezlerse örtük olarak unit değerini döndürürler.

#### Array Türü {#the-array-type}

Birden çok değerden oluşan bir koleksiyona sahip olmanın bir başka yolu da bir _array_ kullanmaktır. Bir tuple'ın aksine, bir array'in her elemanı aynı türe sahip olmalıdır. Bazı diğer dillerdeki array'lerin aksine, Rust'taki array'ler sabit bir uzunluğa sahiptir.

Bir array'deki değerleri köşeli parantezler içinde virgülle ayrılmış bir liste olarak yazarız:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-13-arrays/src/main.rs}}
```

Array'ler, verilerinizin şimdiye kadar gördüğümüz diğer türler gibi heap yerine stack'te tahsis edilmesini istediğinizde (stack ve heap'i [4. Bölüm][stack-and-heap]<!-- ignore --> bölümünde daha ayrıntılı ele alacağız) veya her zaman sabit sayıda elemana sahip olacağınızdan emin olmak istediğinizde kullanışlıdır. Bununla birlikte bir array, vector türü kadar esnek değildir. Bir vector, standart kütüphane tarafından sağlanan benzer bir koleksiyon türüdür ve içeriği heap'te yaşadığı için boyut olarak büyüyüp küçülmesine _izin verilir_. Bir array mi yoksa vector mü kullanacağınızdan emin değilseniz, büyük ihtimalle vector kullanmalısınız. [8. Bölüm][vectors]<!-- ignore --> bölümü vector'leri daha ayrıntılı ele alır.

Bununla birlikte array'ler, eleman sayısının değişmesi gerekmeyeceğini bildiğiniz durumlarda daha kullanışlıdır. Örneğin bir programda ayların adlarını kullanıyorsanız, her zaman 12 eleman içereceğini bildiğinizden vector yerine muhtemelen bir array kullanırdınız:

```rust
let months = ["January", "February", "March", "April", "May", "June", "July",
              "August", "September", "October", "November", "December"];
```

Bir array'in türünü, köşeli parantez içinde her elemanın türünü, bir noktalı virgülü ve ardından array'deki eleman sayısını yazacak şekilde belirtirsiniz, tıpkı şöyle:

```rust
let a: [i32; 5] = [1, 2, 3, 4, 5];
```

Burada `i32` her elemanın türüdür. Noktalı virgülden sonraki `5` sayısı, array'in beş eleman içerdiğini belirtir.

Ayrıca bir array'i, her eleman için aynı değeri içerecek şekilde, başlangıç değerini belirtip ardından bir noktalı virgül ve köşeli parantez içinde array'in uzunluğunu yazarak da başlatabilirsiniz, tıpkı burada gösterildiği gibi:

```rust
let a = [3; 5];
```

`a` adlı array, başlangıçta hepsi `3` değerine ayarlanmış `5` eleman içerecektir. Bu, `let a = [3, 3, 3, 3, 3];` yazmakla aynıdır, ancak daha kısa bir yoldur.

<!-- Old headings. Do not remove or links may break. -->
<a id="accessing-array-elements"></a>

#### Dizi Öğelerine Erişim {#array-element-access}

Bir dizi, stack üzerinde ayrılabilen, boyutu bilinen ve sabit olan tek bir bellek parçasıdır. Dizinin öğelerine şu şekilde indeksleme kullanarak erişebilirsiniz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-14-array-indexing/src/main.rs}}
```

Bu örnekte `first` adlı değişken `1` değerini alır, çünkü bu dizideki `[0]` indeksindeki değerdir. `second` adlı değişken ise dizideki `[1]` indeksinden `2` değerini alır.

#### Geçersiz Dizi Öğesi Erişimi {#invalid-array-element-access}

Dizinin sonunu aşan bir öğeye erişmeye çalıştığınızda ne olduğunu görelim. Kullanıcıdan bir dizi indeksi almak için Bölüm 2'deki tahmin oyununa benzer şu kodu çalıştırdığınızı varsayalım:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore,panics
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-15-invalid-array-access/src/main.rs}}
```

Bu kod başarıyla derlenir. Bu kodu `cargo run` kullanarak çalıştırır ve `0`, `1`, `2`, `3` veya `4` girerseniz, program dizideki o indekse karşılık gelen değeri yazdırır. Bunun yerine dizinin sonunu aşan bir sayı girerseniz, örneğin `10`, aşağıdakine benzer bir çıktı görürsünüz:

<!-- manual-regeneration
cd listings/ch03-common-programming-concepts/no-listing-15-invalid-array-access
cargo run
10
-->

```console
thread 'main' panicked at src/main.rs:19:19:
index out of bounds: the len is 5 but the index is 10
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Program, indeksleme işleminde geçersiz bir değer kullanıldığı noktada bir runtime hatasıyla sonuçlandı. Program bir hata mesajıyla çıktı ve son `println!` statement'ını çalıştırmadı. İndeksleme kullanarak bir öğeye erişmeye çalıştığınızda Rust, belirttiğiniz indeksin dizi uzunluğundan küçük olduğunu kontrol eder. İndeks uzunluğa eşit ya da ondan büyükse Rust panic yapar. Bu kontrolün runtime'da yapılması gerekir, özellikle de bu durumda, çünkü derleyicinin kullanıcının kodu daha sonra çalıştırdığında hangi değeri gireceğini bilmesi mümkün değildir.

Bu, Rust'ın bellek güvenliği ilkelerinin iş başında olduğu bir örnektir. Birçok düşük seviyeli dilde bu tür bir kontrol yapılmaz ve yanlış bir indeks sağladığınızda geçersiz belleğe erişilebilir. Rust, belleğe erişime izin verip devam etmek yerine hemen çıkarak sizi bu tür bir hatadan korur. Bölüm 9, Rust'ın hata yönetimini ve ne panic yapan ne de geçersiz bellek erişimine izin veren okunabilir, güvenli kod yazmayı daha ayrıntılı ele alır.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.html#comparing-the-guess-to-the-secret-number
[twos-complement]: https://en.wikipedia.org/wiki/Two%27s_complement
[control-flow]: ch03-05-control-flow.html#control-flow
[strings]: ch08-02-strings.html#storing-utf-8-encoded-text-with-strings
[stack-and-heap]: ch04-01-what-is-ownership.html#the-stack-and-the-heap
[vectors]: ch08-01-vectors.html
[unrecoverable-errors-with-panic]: ch09-01-unrecoverable-errors-with-panic.html
[appendix_b]: appendix-02-operators.md
