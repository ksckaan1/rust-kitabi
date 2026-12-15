## Pattern Sözdizimi {#pattern-syntax}

Bu bölümde, pattern'lerde geçerli olan tüm sözdizimini bir araya getiriyor ve her birini neden ve ne zaman kullanmak isteyebileceğinizi ele alıyoruz.

### Sabit Değerlerle Eşleştirme {#matching-literals}

Bölüm 6'da gördüğünüz gibi, pattern'leri doğrudan sabit değerlerle eşleştirebilirsiniz. Aşağıdaki kod bazı örnekler verir:

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-01-literals/src/main.rs:here}}
```

Bu kod `one` yazdırır çünkü `x` içindeki değer `1`'dir. Bu sözdizimi, kodunuzun belirli bir somut değer aldığında bir eylem gerçekleştirmesini istediğinizde kullanışlıdır.

### Adlandırılmış Değişkenlerle Eşleştirme {#matching-named-variables}

Adlandırılmış değişkenler, herhangi bir değerle eşleşen irrefutable pattern'lerdir ve bunları bu kitapta birçok kez kullandık. Ancak, adlandırılmış değişkenleri `match`, `if let` veya `while let` ifadelerinde kullandığınızda bir karmaşıklık ortaya çıkar. Bu tür ifadelerin her biri yeni bir kapsam başlattığı için, bu ifadelerin içindeki bir pattern'ün parçası olarak tanımlanan değişkenler, tüm değişkenlerde olduğu gibi, yapıların dışındaki aynı ada sahip değişkenleri gölgeler. Listing 19-11'de, değeri `Some(5)` olan `x` adlı bir değişken ve değeri `10` olan `y` adlı bir değişken tanımlıyoruz. Ardından `x` değeri üzerinde bir `match` ifadesi oluşturuyoruz. Match arm'larındaki pattern'lere ve sondaki `println!` ifadesine bakın; kodu çalıştırmadan veya daha ilerisini okumadan önce kodun ne yazdıracağını anlamaya çalışın.

<Listing number="19-11" file-name="src/main.rs" caption="Var olan bir `y` değişkenini gölgeleyen yeni bir değişken sunan bir arm'a sahip `match` ifadesi">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-11/src/main.rs:here}}
```

</Listing>

`match` ifadesi çalıştığında neler olduğunu adım adım inceleyelim. İlk match arm'ındaki pattern, `x`'in tanımlı değeriyle eşleşmez, bu nedenle kod devam eder.

İkinci match arm'ındaki pattern, bir `Some` değerinin içindeki herhangi bir değerle eşleşecek `y` adlı yeni bir değişken sunar. `match` ifadesinin içinde yeni bir kapsamda olduğumuz için bu, başlangıçta değeri `10` olarak tanımladığımız `y` değil, yeni bir `y` değişkenidir. Bu yeni `y` bağlaması bir `Some` içindeki herhangi bir değerle eşleşir ki `x` içinde de böyle bir değer vardır. Dolayısıyla bu yeni `y`, `x` içindeki `Some`'un iç değerine bağlanır. Bu değer `5`'tir, bu nedenle o arm'ın ifadesi çalışır ve `Matched, y = 5` yazdırır.

Eğer `x`, `Some(5)` yerine bir `None` değeri olsaydı, ilk iki arm'daki pattern'ler eşleşmeyecekti, bu yüzden değer alt çizgiyle eşleşecekti. Alt çizgi arm'ının pattern'ünde `x` değişkenini sunmadığımız için ifadedeki `x` hâlâ gölgelenmemiş olan dıştaki `x`'tir. Bu varsayımsal durumda `match`, `Default case, x = None` yazdırırdı.

`match` ifadesi tamamlandığında kapsamı sona erer ve içteki `y`'nin kapsamı da sona erer. Son `println!`, `at the end: x = Some(5), y = 10` üretir.

Dıştaki `x` ve `y` değerlerini karşılaştıran, yani var olan `y` değişkenini gölgeleyen yeni bir değişken sunmayan bir `match` ifadesi oluşturmak için bunun yerine bir match guard koşulu kullanmamız gerekirdi. Match guard'larını ileride [“Match Guard'larla Koşullar Ekleme”](#adding-conditionals-with-match-guards)<!-- ignore --> bölümünde ele alacağız.

<!-- Old headings. Do not remove or links may break. -->
<a id="multiple-patterns"></a>

### Birden Fazla Pattern'i Eşleştirme {#matching-multiple-patterns}

`match` ifadelerinde, pattern _veya_ operatörü olan `|` sözdizimini kullanarak birden fazla pattern'i eşleştirebilirsiniz. Örneğin aşağıdaki kodda `x`'in değerini match arm'larına karşı eşleştiriyoruz; bunlardan ilki bir _veya_ seçeneğine sahiptir, yani `x`'in değeri o arm'daki değerlerden herhangi biriyle eşleşirse o arm'ın kodu çalışacaktır:

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-02-multiple-patterns/src/main.rs:here}}
```

Bu kod `one or two` yazdırır.

### `..=` ile Değer Aralıklarını Eşleştirme {#matching-ranges-of-values-with-}

`..=` sözdizimi, kapsayıcı bir değer aralığıyla eşleştirme yapmamıza olanak tanır. Aşağıdaki kodda, bir pattern verilen aralıktaki değerlerden herhangi biriyle eşleştiğinde o arm çalışacaktır:

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-03-ranges/src/main.rs:here}}
```

`x` `1`, `2`, `3`, `4` veya `5` ise ilk arm eşleşecektir. Bu sözdizimi, birden fazla match değeri için aynı fikri ifade etmek üzere `|` operatörünü kullanmaktan çok daha kullanışlıdır; `|` kullansaydık `1 | 2 | 3 | 4 | 5` şeklinde belirtmemiz gerekirdi. Bir aralık belirtmek çok daha kısadır; özellikle diyelim ki 1 ile 1.000 arasındaki herhangi bir sayıyı eşleştirmek istediğimizi düşünün!

Derleyici, aralığın boş olmadığını derleme zamanında kontrol eder ve Rust'ın bir aralığın boş olup olmadığını anlayabildiği tek türler `char` ve sayısal değerler olduğundan, aralıklara yalnızca sayısal veya `char` değerlerle izin verilir.

İşte `char` değer aralıklarını kullanan bir örnek:

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-04-ranges-of-char/src/main.rs:here}}
```

Rust, `'c'`'nin ilk pattern'in aralığında olduğunu anlayabilir ve `early ASCII letter` yazdırır.

### Değerleri Parçalamak için Destructuring {#destructuring-to-break-apart-values}

Bu değerlerin farklı parçalarını kullanmak üzere struct'ları, enum'ları ve tuple'ları destructuring yapmak için pattern'leri de kullanabiliriz. Şimdi her bir değeri tek tek ele alalım.

<!-- Old headings. Do not remove or links may break. -->

<a id="destructuring-structs"></a>

#### Struct'lar {#structs}

Listing 19-12, bir `let` ifadesiyle birlikte kullanılan bir pattern aracılığıyla parçalayabileceğimiz, `x` ve `y` olmak üzere iki alana sahip bir `Point` struct'ını gösteriyor.

<Listing number="19-12" file-name="src/main.rs" caption="Bir struct'ın alanlarını ayrı değişkenlere destructuring ile parçalama">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-12/src/main.rs}}
```

</Listing>

Bu kod, `p` struct'ının `x` ve `y` alanlarının değerlerine karşılık gelen `a` ve `b` değişkenlerini oluşturur. Bu örnek, pattern'deki değişken adlarının struct'ın alan adlarıyla aynı olmak zorunda olmadığını gösterir. Ancak, hangi değişkenin hangi alandan geldiğini hatırlamayı kolaylaştırmak için değişken adlarını alan adlarıyla eşleştirmek yaygındır. Bu yaygın kullanım nedeniyle ve `let Point { x: x, y: y } = p;` yazmanın çok fazla tekrar içermesi nedeniyle Rust, struct alanlarıyla eşleşen pattern'ler için bir kısayol sunar: yalnızca struct alanının adını listelemeniz yeterlidir; pattern'den oluşturulan değişkenler de aynı adlara sahip olur. Listing 19-13, Listing 19-12'deki kodla aynı şekilde davranır, ancak `let` pattern'inde oluşturulan değişkenler `a` ve `b` yerine `x` ve `y`'dir.

<Listing number="19-13" file-name="src/main.rs" caption="Struct alan kısayolunu kullanarak struct alanlarını destructuring ile parçalama">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-13/src/main.rs}}
```

</Listing>

Bu kod, `p` değişkeninin `x` ve `y` alanlarına karşılık gelen `x` ve `y` değişkenlerini oluşturur. Sonuç olarak, `x` ve `y` değişkenleri `p` struct'ındaki değerleri içerir.

Tüm alanlar için değişken oluşturmanın yerine, struct pattern'inin bir parçası olarak literal değerlerle de destructuring yapabiliriz. Böylece, diğer alanları parçalamak için değişkenler oluştururken bazı alanların belirli değerlere sahip olup olmadığını test edebiliriz.

Listing 19-14'te, `Point` değerlerini üç duruma ayıran bir `match` ifadesine sahibiz: doğrudan `x` ekseni üzerinde bulunan noktalar (`y = 0` olduğunda bu doğrudur), `y` ekseni üzerinde bulunan noktalar (`x = 0`) veya herhangi bir eksende bulunmayan noktalar.

<Listing number="19-14" file-name="src/main.rs" caption="Tek bir pattern'de literal değerleri destructuring ile parçalama ve eşleştirme">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-14/src/main.rs:here}}
```

</Listing>

İlk arm, `y` alanının değeri `0` literal değeriyle eşleşiyorsa alanın eşleşeceğini belirterek `x` ekseni üzerinde bulunan herhangi bir noktayla eşleşir. Pattern yine de bu arm'ın kodunda kullanabileceğimiz bir `x` değişkeni oluşturur.

Benzer şekilde, ikinci arm, değeri `0` olan `x` alanıyla eşleşeceğini belirterek `y` ekseni üzerindeki herhangi bir noktayla eşleşir ve `y` alanının değeri için bir `y` değişkeni oluşturur. Üçüncü arm hiçbir literal belirtmez; dolayısıyla diğer tüm `Point` değerleriyle eşleşir ve hem `x` hem de `y` alanları için değişkenler oluşturur.

Bu örnekte, `p` değeri `x`'in `0` içermesi nedeniyle ikinci arm ile eşleşir, dolayısıyla bu kod `On the y axis at 7` yazdırır.

Bir `match` ifadesinin ilk eşleşen pattern'i bulduğu anda arm'ları kontrol etmeyi durdurduğunu unutmayın; bu nedenle `Point { x: 0, y: 0 }` hem `x` ekseni hem de `y` ekseni üzerinde olmasına rağmen bu kod yalnızca `On the x axis at 0` yazdırır.

<!-- Old headings. Do not remove or links may break. -->

<a id="destructuring-enums"></a>

#### Enum'lar {#enums}

Bu kitapta enum'ların yapısını bozduk (örneğin, Bölüm 6'daki Listing 6-5), ancak bir enum'un yapısını bozmaya yönelik desenin, enum içinde saklanan verinin tanımlanma biçimine karşılık geldiğini henüz açıkça tartışmadık. Örnek olarak, Listing 19-15'te Listing 6-2'deki `Message` enum'unu kullanıyor ve her bir iç değerin yapısını bozacak desenlerle bir `match` yazıyoruz.

<Listing number="19-15" file-name="src/main.rs" caption="Farklı türde değerler tutan enum varyantlarının yapısını bozma">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-15/src/main.rs}}
```

</Listing>

Bu kod `Change color to red 0, green 160, and blue 255` yazdıracak. `msg` değerini değiştirmeyi deneyerek diğer kollardaki kodun çalışmasını görebilirsiniz.

`Message::Quit` gibi herhangi bir verisi olmayan enum varyantları için değerin yapısını daha fazla bozamayız. Yalnızca birebir `Message::Quit` değeriyle eşleştirme yapabiliriz ve bu desende hiçbir değişken yoktur.

`Message::Move` gibi struct benzeri enum varyantları için struct'larla eşleştirme yapmak üzere belirttiğimiz desene benzer bir desen kullanabiliriz. Varyant adından sonra süslü parantezler koyar ve ardından alanları değişkenlerle listeleriz; böylece parçaları ayırıp bu koldaki kodda kullanırız. Burada Listing 19-13'te yaptığımız gibi kısa biçimi kullanıyoruz.

Bir öğe içeren tuple tutan `Message::Write` ve üç öğe içeren tuple tutan `Message::ChangeColor` gibi tuple benzeri enum varyantları için desen, tuple'larla eşleştirme yapmak üzere belirttiğimiz desene benzer. Desendeki değişkenlerin sayısı, eşleştirdiğimiz varyanttaki öğelerin sayısıyla aynı olmalıdır.

<!-- Old headings. Do not remove or links may break. -->

<a id="destructuring-nested-structs-and-enums"></a>

#### İç İçe Struct'lar ve Enum'lar {#nested-structs-and-enums}

Şimdiye kadar örneklerimizde struct'ları veya enum'ları yalnızca tek seviye derinlikte eşleştirdik, ancak eşleştirme iç içe öğeler üzerinde de çalışabilir! Örneğin, Listing 19-15'teki kodu, Listing 19-16'da gösterildiği gibi `ChangeColor` mesajında RGB ve HSV renklerini destekleyecek şekilde yeniden düzenleyebiliriz.

<Listing number="19-16" caption="İç içe enum'lar üzerinde eşleştirme">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-16/src/main.rs}}
```

</Listing>

`match` ifadesindeki ilk arm'ın pattern'i, `Color::Rgb` variant'ını içeren bir `Message::ChangeColor` enum variant'ıyla eşleşir; ardından pattern, içteki üç `i32` değerine bağlanır. İkinci arm'ın pattern'i de bir `Message::ChangeColor` enum variant'ıyla eşleşir, ancak iç enum bu kez `Color::Hsv` ile eşleşir. İki enum söz konusu olsa bile bu karmaşık koşulları tek bir `match` ifadesinde belirtebiliriz.

<!-- Old headings. Do not remove or links may break. -->

<a id="destructuring-structs-and-tuples"></a>

#### Struct'lar ve Tuple'lar {#structs-and-tuples}

Destructuring pattern'lerini daha da karmaşık yollarla karıştırabilir, eşleştirebilir ve iç içe yerleştirebiliriz. Aşağıdaki örnek, bir tuple içine struct'ları ve tuple'ları yerleştirdiğimiz ve tüm ilkel değerleri dışarıya destructure ettiğimiz karmaşık bir destructure'ı gösterir:

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-05-destructuring-structs-and-tuples/src/main.rs:here}}
```

Bu kod, karmaşık türleri bileşen parçalarına ayırmamıza olanak tanır; böylece ilgilendiğimiz değerleri ayrı ayrı kullanabiliriz.

Pattern'lerle destructuring, bir struct'taki her alanın değeri gibi değer parçalarını birbirinden ayrı olarak kullanmanın kullanışlı bir yoludur.

### Bir Pattern'de Değerleri Yoksayma {#ignoring-values-in-a-pattern}

Bir pattern'deki değerleri yoksaymanın bazen yararlı olduğunu gördünüz; örneğin, bir `match`in son kolunda, gerçekte hiçbir şey yapmayan ancak kalan tüm olası değerleri hesaba katan bir catch-all elde etmek için. Bir pattern'de tüm değerleri veya değerlerin parçalarını yoksaymanın birkaç yolu vardır: `_` pattern'ini kullanmak (gördüğünüz gibi), başka bir pattern içinde `_` pattern'ini kullanmak, alt çizgiyle başlayan bir ad kullanmak veya bir değerin kalan parçalarını yoksaymak için `..` kullanmak. Gelin bu pattern'lerin her birini nasıl ve neden kullanacağımızı inceleyelim.

<!-- Old headings. Do not remove or links may break. -->

<a id="ignoring-an-entire-value-with-_"></a>

#### `_` ile Bir Değerin Tamamı {#an-entire-value-with-_}

Alt çizgiyi, herhangi bir değerle eşleşen ancak değere bağlanmayan bir wildcard pattern olarak kullandık. Bu, özellikle bir `match` ifadesindeki son arm olarak kullanışlıdır; ancak Listing 19-17'de gösterildiği gibi, fonksiyon parametreleri de dahil olmak üzere herhangi bir pattern içinde de kullanabiliriz.

<Listing number="19-17" file-name="src/main.rs" caption="Bir fonksiyon imzasında `_` kullanmak">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-17/src/main.rs}}
```

</Listing>

Bu kod, ilk argüman olarak geçirilen `3` değerini tamamen yok sayacak ve `This code only uses the y parameter: 4` yazdıracaktır.

Çoğu durumda belirli bir fonksiyon parametresine artık ihtiyaç duymadığınızda, imzayı kullanılmayan parametreyi içermeyecek şekilde değiştirirsiniz. Bir fonksiyon parametresini yok saymak, örneğin belirli bir tür imzasına ihtiyaç duyduğunuz ancak implementation içindeki fonksiyon gövdesinin parametrelerden birine ihtiyaç duymadığı bir trait impl sırasında özellikle kullanışlı olabilir. Böylece, bunun yerine bir isim kullanmanız durumunda alacağınız kullanılmayan fonksiyon parametreleriyle ilgili derleyici uyarısından kaçınmış olursunuz.

<!-- Old headings. Do not remove or links may break. -->

<a id="ignoring-parts-of-a-value-with-a-nested-_"></a>

#### İç İçe `_` Kullanılan Bir Değerin Parçaları {#parts-of-a-value-with-a-nested-_}

Bir değerin yalnızca bir kısmını yok saymak için başka bir pattern içinde de `_` kullanabiliriz; örneğin, bir değerin yalnızca bir kısmını test etmek isteyip çalıştırmak istediğimiz ilgili kodda diğer kısımlarına ihtiyacımız olmadığında. Listing 19-18, bir ayarın değerini yönetmekten sorumlu kodu gösterir. İş gereksinimleri, kullanıcının bir ayarın mevcut özelleştirmesinin üzerine yazmasına izin verilmemesi, ancak ayarı sıfırlayabilmesi ve şu anda sıfırlanmışsa ona bir değer verebilmesidir.

<Listing number="19-18" caption="`Some` içindeki değere ihtiyacımız olmadığında `Some` varyantlarıyla eşleşen pattern'ler içinde alt çizgi kullanma">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-18/src/main.rs:here}}
```

</Listing>

Bu kod `Can't overwrite an existing customized value` ve ardından `setting is Some(5)` yazdıracaktır. İlk match arm'ında, `Some` varyantlarının herhangi birinin içindeki değerlerle eşleşmemize ya da bu değerleri kullanmamıza gerek yoktur; ancak `setting_value` ve `new_setting_value`'nun `Some` varyantı olduğu durumu test etmemiz gerekir. Bu durumda, `setting_value`'nun neden değiştirilmediğini yazdırırız ve değer değişmez.

İkinci arm'da `_` pattern'iyle ifade edilen diğer tüm durumlarda (yani `setting_value` veya `new_setting_value`'ndan biri `None` ise), `new_setting_value`'nun `setting_value` olmasına izin vermek isteriz.

Belirli değerleri yok saymak için tek bir pattern içinde birden fazla yerde de alt çizgi kullanabiliriz. Listing 19-19, beş öğeli bir tuple'daki ikinci ve dördüncü değerleri yok sayma örneğini gösterir.

<Listing number="19-19" caption="Bir tuple'ın birden fazla kısmını yok sayma">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-19/src/main.rs:here}}
```

</Listing>

Bu kod `Some numbers: 2, 8, 32` yazdıracak ve `4` ile `16` değerleri yok sayılacaktır.

<!-- Old headings. Do not remove or links may break. -->

<a id="ignoring-an-unused-variable-by-starting-its-name-with-_"></a>

#### Adını `_` ile Başlatarak Kullanılmayan Bir Değişken Oluşturmak {#an-unused-variable-by-starting-its-name-with-_}

Bir değişken oluşturup onu hiçbir yerde kullanmazsanız, Rust genellikle kullanılmayan bir değişken bir hata olabileceği için bir uyarı verir. Ancak bazen, henüz kullanmayacağınız bir değişken oluşturabilmek yararlı olur; örneğin prototip hazırlarken ya da yeni bir projeye başlarken. Bu durumda, değişkenin adını bir alt çizgiyle başlatarak Rust'a kullanılmayan değişken hakkında sizi uyarmamasını söyleyebilirsiniz. Listing 19-20'de kullanılmayan iki değişken oluşturuyoruz, ancak bu kodu derlediğimizde yalnızca biri hakkında uyarı almalıyız.

<Listing number="19-20" file-name="src/main.rs" caption="Kullanılmayan değişken uyarıları almamak için bir değişken adını alt çizgiyle başlatmak">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-20/src/main.rs}}
```

</Listing>

Burada `y` değişkenini kullanmadığımız için bir uyarı alırız, ancak `_x` değişkenini kullanmadığımız için bir uyarı almıyoruz.

Yalnızca `_` kullanmak ile bir alt çizgiyle başlayan bir ad kullanmak arasında ince bir fark olduğunu unutmayın. `_x` sözdizimi değeri hâlâ değişkene bağlar, oysa `_` hiç bağlamaz. Bu ayrımın önemli olduğu bir durumu göstermek için Listing 19-21 bize bir hata verecektir.

<Listing number="19-21" caption="Alt çizgiyle başlayan kullanılmayan bir değişken değeri hâlâ bağlar; bu da değerin sahipliğini alabilir.">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-21/src/main.rs:here}}
```

</Listing>

Bir hata alacağız çünkü `s` değeri hâlâ `_s` içine taşınacak ve bu da `s` değerini yeniden kullanmamızı engelleyecek. Ancak alt çizginin kendisini kullanmak değere hiçbir zaman bağlanmaz. Listing 19-22 herhangi bir hata olmadan derlenecektir çünkü `s`, `_` içine taşınmaz.

<Listing number="19-22" caption="Alt çizgi kullanmak değeri bağlamaz.">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-22/src/main.rs:here}}
```

</Listing>

Bu kod sorunsuz çalışır çünkü `s` değerini hiçbir şeye bağlamıyoruz; değer taşınmıyor.

<a id="ignoring-remaining-parts-of-a-value-with-"></a>

#### `..` ile Bir Değerin Kalan Kısımları {#remaining-parts-of-a-value-with-}

Pek çok parçadan oluşan değerlerde, belirli parçaları kullanıp geri kalanını yok saymak için `..` sözdizimini kullanabiliriz; böylece yok sayılan her değer için alt çizgi listelemek zorunda kalmayız. `..` pattern'i, bir değerin pattern'in geri kalanında açıkça eşleştirmediğimiz tüm parçalarını yok sayar. Listeleme 19-23'te üç boyutlu uzayda bir koordinat tutan bir `Point` struct'ımız var. `match` ifadesinde yalnızca `x` koordinatı üzerinde işlem yapmak, `y` ve `z` alanlarındaki değerleri ise yok saymak istiyoruz.

<Listing number="19-23" caption="`..` kullanarak bir `Point`'in `x` dışındaki tüm alanlarını yok sayma">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-23/src/main.rs:here}}
```

</Listing>

`x` değerini listeleriz ve ardından yalnızca `..` pattern'ini dahil ederiz. Bu, `y: _` ve `z: _` yazmak zorunda kalmaktan daha hızlıdır; özellikle de yalnızca bir veya iki alanın ilgili olduğu durumlarda pek çok alana sahip struct'larla çalışırken.

`..` sözdizimi, ihtiyaç duyduğu kadar çok değere genişler. Listeleme 19-24, bir tuple ile `..`'in nasıl kullanılacağını gösterir.

<Listing number="19-24" file-name="src/main.rs" caption="Bir tuple'daki yalnızca ilk ve son değerleri eşleştirip diğer tüm değerleri yok sayma">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-24/src/main.rs}}
```

</Listing>

Bu kodda ilk ve son değerler `first` ve `last` ile eşleştirilir. `..` ortadaki her şeyi eşleştirip yok sayar.

Ancak `..` kullanımı belirsizlik içermemelidir. Hangi değerlerin eşleştirme için amaçlandığı ve hangilerinin yok sayılması gerektiği belirsizse Rust bize bir hata verir. Listeleme 19-25, `..`'in belirsiz biçimde kullanıldığı bir örnek gösterir, bu yüzden derlenmeyecektir.

<Listing number="19-25" file-name="src/main.rs" caption="`..`'i belirsiz bir biçimde kullanma girişimi">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-25/src/main.rs}}
```

</Listing>

Bu örneği derlediğimizde şu hatayı alırız:

```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-25/output.txt}}
```

Rust'ın, `second` ile bir değeri eşleştirmeden önce tuple'daki kaç değeri yok sayacağını ve ardından sonrasında kaç değeri daha yok sayacağını belirlemesi imkânsızdır. Bu kod, `2`'yi yok sayıp `second`'ü `4`'e bağlamak ve ardından `8`, `16` ve `32`'yi yok saymak istediğimiz anlamına gelebilir; ya da `2` ve `4`'ü yok sayıp `second`'ü `8`'e bağlamak ve ardından `16` ile `32`'yi yok saymak istediğimiz anlamına gelebilir; ve böyle devam eder. `second` değişken adı Rust için özel bir anlam taşımaz; bu yüzden `..`'i bu şekilde iki yerde kullanmak belirsiz olduğundan bir derleyici hatası alırız.

<!-- Old headings. Do not remove or links may break. -->

<a id="extra-conditionals-with-match-guards"></a>

### Match Guard'larıyla Koşullar Ekleme {#adding-conditionals-with-match-guards}

Bir _match guard_, bir `match` arm'ında pattern'den sonra belirtilen ve o arm'ın seçilebilmesi için ayrıca eşleşmesi gereken ek bir `if` koşuludur. Match guard'lar, tek başına bir pattern'ın izin verdiğinden daha karmaşık fikirleri ifade etmek için kullanışlıdır. Ancak unutmayın ki bunlar yalnızca `match` ifadelerinde mevcuttur; `if let` veya `while let` ifadelerinde değil.

Koşul, pattern içinde oluşturulan değişkenleri kullanabilir. Listing 19-26, ilk arm'ının pattern'ı `Some(x)` olan ve ayrıca `if x % 2 == 0` match guard'ına sahip bir `match` gösterir (sayı çiftse bu `true` olur).

<Listing number="19-26" caption="Bir pattern'a match guard ekleme">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-26/src/main.rs:here}}
```

</Listing>

Bu örnek `The number 4 is even` yazdıracaktır. `num`, ilk arm'daki pattern ile karşılaştırıldığında eşleşir çünkü `Some(4)`, `Some(x)` ile eşleşir. Ardından match guard, `x`'in 2'ye bölümünden kalanın 0'a eşit olup olmadığını kontrol eder ve eşit olduğu için ilk arm seçilir.

Eğer `num` bunun yerine `Some(5)` olsaydı, ilk arm'daki match guard `false` olurdu çünkü 5'in 2'ye bölümünden kalan 1'dir ve bu 0'a eşit değildir. Rust bu durumda ikinci arm'a geçerdi; ikinci arm'da match guard olmadığından ve dolayısıyla herhangi bir `Some` varyantıyla eşleştiğinden bu arm eşleşirdi.

`if x % 2 == 0` koşulunu bir pattern içinde ifade etmenin bir yolu yoktur; bu nedenle match guard bize bu mantığı ifade etme imkânı verir. Bu ek ifade gücünün dezavantajı, match guard ifadeleri işin içine girdiğinde derleyicinin exhaustiveness kontrolü yapmaya çalışmamasıdır.

Listing 19-11'i tartışırken, pattern gölgeleme sorunumuzu çözmek için match guard'ları kullanabileceğimizden bahsetmiştik. Hatırlayın ki `match` ifadesindeki pattern içinde, `match` dışındaki değişkeni kullanmak yerine yeni bir değişken oluşturmuştuk. Bu yeni değişken, dıştaki değişkenin değerine karşı test yapamayacağımız anlamına geliyordu. Listing 19-27, bu sorunu düzeltmek için bir match guard'ı nasıl kullanabileceğimizi gösterir.

<Listing number="19-27" file-name="src/main.rs" caption="Dış bir değişkenle eşitliği test etmek için match guard kullanma">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-27/src/main.rs}}
```

</Listing>

Bu kod artık `Default case, x = Some(5)` yazdıracaktır. İkinci match arm'ındaki pattern, dıştaki `y`'yi gölgeleyecek yeni bir `y` değişkeni oluşturmaz; bu da match guard içinde dıştaki `y`'yi kullanabileceğimiz anlamına gelir. Dıştaki `y`'yi gölgeleyecek olan `Some(y)` şeklinde bir pattern belirtmek yerine `Some(n)` belirtiriz. Bu, `match` dışında `n` değişkeni olmadığı için hiçbir şeyi gölgelemeyen yeni bir `n` değişkeni oluşturur.

`if n == y` match guard'ı bir pattern değildir ve bu nedenle yeni değişkenler oluşturmaz. Buradaki `y` _gerçekten de_ dıştaki `y`'dir; onu gölgeleyen yeni bir `y` değildir ve `n`'i `y` ile karşılaştırarak dıştaki `y` ile aynı değere sahip bir değer arayabiliriz.

Birden fazla pattern belirtmek için match guard içinde _or_ operatörü `|` operatörünü de kullanabilirsiniz; match guard koşulu tüm pattern'lara uygulanacaktır. Listing 19-28, `|` kullanan bir pattern'ı bir match guard ile birleştirirken öncelik sırasının nasıl işlediğini gösterir. Bu örnekte önemli olan nokta, `if y` match guard'ının `4`, `5`, _ve_ `6` değerlerine uygulanmasıdır; oysa `if y` yalnızca `6`'ya uygulanıyormuş gibi görünebilir.

<Listing number="19-28" caption="Birden fazla pattern'ı bir match guard ile birleştirme">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-28/src/main.rs:here}}
```

</Listing>

Match koşulu, arm'ın yalnızca `x`'in değeri `4`, `5` veya `6`'ya eşitse _ve_ `y` `true` ise eşleştiğini belirtir. Bu kod çalıştığında ilk arm'ın pattern'ı eşleşir çünkü `x` `4`'tür, ancak `if y` match guard'ı `false` olduğundan ilk arm seçilmez. Kod ikinci arm'a geçer; bu arm eşleşir ve program `no` yazdırır. Bunun nedeni, `if` koşulunun yalnızca son değer `6`'ya değil, `4 | 5 | 6` pattern'ının tamamına uygulanmasıdır. Başka bir deyişle, bir match guard'ın bir pattern'a göre önceliği şöyle davranır:

```text
(4 | 5 | 6) if y => ...
```

şöyle değil:

```text
4 | 5 | (6 if y) => ...
```

Kodu çalıştırdıktan sonra öncelik davranışı açıkça görülür: Eğer match guard yalnızca `|` operatörüyle belirtilen değerler listesindeki son değere uygulanmış olsaydı, arm eşleşir ve program `yes` yazdırırdı.

<!-- Old headings. Do not remove or links may break. -->

<a id="-bindings"></a>

### `@` Bağlamalarını Kullanmak {#using--bindings}

_At_ operatörü `@`, bir değeri bir desen eşleşmesi için test ederken aynı zamanda o değeri tutan bir değişken oluşturmamızı sağlar. Listing 19-29'da bir `Message::Hello` `id` alanının `3..=7` aralığında olduğunu test etmek istiyoruz. Ayrıca değeri `id` değişkenine bağlamak istiyoruz; böylece bu değeri arm ile ilişkili kodda kullanabiliriz.

<Listing number="19-29" caption="Bir desendeki değere bağlanmak ve aynı zamanda onu test etmek için `@` kullanmak">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-29/src/main.rs:here}}
```

</Listing>

Bu örnek `Found an id in range: 5` yazdıracaktır. `3..=7` aralığından önce `id @` belirterek, aralıkla eşleşen değeri `id` adlı bir değişkende yakalıyor ve aynı zamanda o değerin aralık deseniyle eşleştiğini test ediyoruz.

Desende yalnızca bir aralığın belirtildiği ikinci arm'da, arm ile ilişkili kodda `id` alanının gerçek değerini içeren bir değişken yoktur. `id` alanının değeri 10, 11 ya da 12 olabilirdi, ancak bu desene karşılık gelen kod hangisi olduğunu bilemez. Desen kodu, `id` değerini bir değişkende saklamadığımız için `id` alanındaki değeri kullanamaz.

Bir aralık olmadan bir değişken belirttiğimiz son arm'da ise, değeri arm'ın kodunda `id` adlı bir değişken olarak kullanıma hazır bir biçimde elde ederiz. Bunun nedeni, struct field kısayol sözdizimini kullanmış olmamızdır. Ancak ilk iki arm'da yaptığımız gibi bu arm'da da `id` alanındaki değere herhangi bir test uygulamadık: Bu desenle her değer eşleşir.

`@` kullanmak, tek bir desen içinde bir değeri test etmemize ve onu bir değişkende saklamamıza olanak tanır.

## Özet {#summary}

Rust’ın pattern’ları, farklı veri türlerini ayırt etmede çok kullanışlıdır. `match` ifadelerinde kullanıldığında Rust, pattern’larınızın olası her değeri kapsamasını sağlar; aksi takdirde programınız derlenmez. `let` ifadelerindeki ve fonksiyon parametrelerindeki pattern’lar bu yapıları daha kullanışlı hale getirir; değerlerin destructuring ile daha küçük parçalara ayrılmasına ve bu parçaların değişkenlere atanmasına olanak tanır. İhtiyaçlarımıza uygun basit veya karmaşık pattern’lar oluşturabiliriz.

Sırada, kitabın sondan bir önceki bölümünde, Rust’ın çeşitli özelliklerinin bazı ileri düzey yönlerini ele alacağız.
