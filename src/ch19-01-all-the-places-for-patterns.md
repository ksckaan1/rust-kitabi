## Pattern'lerin Kullanılabileceği Tüm Yerler {#all-the-places-patterns-can-be-used}

Pattern'ler Rust'ta pek çok yerde karşınıza çıkar ve farkında olmadan bunları birçok kez kullandınız! Bu bölümde pattern'lerin geçerli olduğu tüm yerler ele alınacaktır.

### `match` Kolları {#match-arms}

Bölüm 6'da ele alındığı gibi, `match` ifadelerinin kollarında pattern'leri kullanırız. Biçimsel olarak `match` ifadeleri, `match` anahtar kelimesi, eşleştirilecek bir değer ve bir pattern ile o kolun pattern'ine değer uyduğunda çalıştırılacak bir ifadeden oluşan bir veya daha fazla match kolu şeklinde tanımlanır; şöyle:

<!--
  Manually formatted rather than using Markdown intentionally: Markdown does not
  support italicizing code in the body of a block like this!
-->

<pre><code>match <em>VALUE</em> {
    <em>PATTERN</em> => <em>EXPRESSION</em>,
    <em>PATTERN</em> => <em>EXPRESSION</em>,
    <em>PATTERN</em> => <em>EXPRESSION</em>,
}</code></pre>

Örneğin, Listing 6-5'teki, `x` değişkenindeki bir `Option<i32>` değeriyle eşleşen `match` ifadesi şöyledir:

```rust,ignore
match x {
    None => None,
    Some(i) => Some(i + 1),
}
```

Bu `match` ifadesindeki pattern'ler, her okun solundaki `None` ve `Some(i)`'dir.

`match` ifadeleri için bir gereklilik, `match` ifadesindeki değerin tüm olasılıklarının hesaba katılmış olması anlamında eksiksiz (exhaustive) olmalarıdır. Her olasılığı kapsadığınızdan emin olmanın bir yolu, son kol için bir catch-all pattern'e sahip olmaktır: Örneğin, herhangi bir değerle eşleşen bir değişken adı asla başarısız olamaz ve böylece kalan tüm durumları kapsar.

`_` pattern'ü her şeyle eşleşir, ancak hiçbir zaman bir değişkene bağlanmaz, bu yüzden genellikle son match kolunda kullanılır. `_` pattern'ü, örneğin belirtilmemiş herhangi bir değeri yok saymak istediğinizde yararlı olabilir. `_` pattern'ünü bu bölümün ilerleyen kısımlarında [“Bir Pattern'deki Değerleri Yok Sayma”][ignoring-values-in-a-pattern]<!-- ignore --> başlığı altında daha ayrıntılı ele alacağız.

### `let` Statement’ları {#let-statements}

Bu bölümden önce, pattern’leri yalnızca `match` ve `if let` ile açıkça ele almıştık; ancak aslında pattern’leri `let` statement’ları da dahil olmak üzere başka yerlerde de kullanmıştık. Örneğin, `let` ile yapılan bu basit değişken atamasını ele alalım:

```rust
let x = 5;
```

Bunun gibi bir `let` statement’ı her kullandığınızda, fark etmemiş olsanız bile aslında pattern kullanıyordunuz! Daha resmi olarak, bir `let` statement’ı şöyle görünür:

<!--
  Manually formatted rather than using Markdown intentionally: Markdown does not
  support italicizing code in the body of a block like this!
-->

<pre>
<code>let <em>PATTERN</em> = <em>EXPRESSION</em>;</code>
</pre>

PATTERN alanında bir değişken adı bulunan `let x = 5;` gibi statement’larda, değişken adı aslında pattern’in özellikle basit bir biçimidir. Rust ifadeyi pattern ile karşılaştırır ve bulduğu adları atar. Dolayısıyla `let x = 5;` örneğinde `x`, “burada eşleşen şeyi `x` değişkenine bağla” anlamına gelen bir pattern’dir. `x` adı pattern’in tamamı olduğundan, bu pattern fiilen “değer ne olursa olsun her şeyi `x` değişkenine bağla” anlamına gelir.

`let` ifadesinin pattern eşleştirme yönünü daha net görmek için, bir tuple’ı destructure etmek üzere `let` ile bir pattern kullanan Listing 19-1’i ele alalım.

<Listing number="19-1" caption="Bir tuple'ı destructure etmek ve tek seferde üç değişken oluşturmak için bir pattern kullanma">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-01/src/main.rs:here}}
```

</Listing>

Burada bir tuple’ı bir pattern ile eşleştiriyoruz. Rust `(1, 2, 3)` değerini `(x, y, z)` pattern’i ile karşılaştırır ve değerin pattern ile eşleştiğini görür—yani her ikisindeki öğe sayısının aynı olduğunu görür—böylece Rust `1` değişkenini `x` değerine, `2` değişkenini `y` değerine ve `3` değişkenini `z` değerine bağlar. Bu tuple pattern’ini, içinde üç ayrı değişken pattern’inin iç içe geçmiş hali olarak düşünebilirsiniz.

Pattern’deki öğe sayısı tuple’daki öğe sayısıyla eşleşmezse, genel tür eşleşmez ve bir derleyici hatası alırız. Örneğin Listing 19-2, üç öğeli bir tuple’ı iki değişkene destructure etme girişimini gösterir; bu işe yaramayacaktır.

<Listing number="19-2" caption="Değişkenleri tuple'daki öğe sayısıyla eşleşmeyen bir pattern'i yanlış biçimde oluşturma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-02/src/main.rs:here}}
```

</Listing>

Bu kodu derlemeye çalışmak aşağıdaki tür hatasıyla sonuçlanır:

```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-02/output.txt}}
```

Hatayı düzeltmek için, [“Bir Pattern’deki Değerleri Yok Sayma”][ignoring-values-in-a-pattern]<!-- ignore --> bölümünde göreceğiniz gibi, tuple’daki değerlerden birini veya daha fazlasını `_` veya `..` kullanarak yok sayabiliriz. Sorun pattern’de çok fazla değişken olmasıysa çözüm, değişken sayısı tuple’daki öğe sayısına eşit olacak şekilde değişkenleri kaldırıp türlerin eşleşmesini sağlamaktır.

### Koşullu `if let` İfadeleri {#conditional-if-let-expressions}

6. Bölüm'de, `if let` ifadelerini çoğunlukla yalnızca tek bir durumla eşleşen bir `match` ifadesinin eşdeğerini yazmanın daha kısa yolu olarak nasıl kullanacağımızı tartışmıştık. İsteğe bağlı olarak, `if let` ifadesinin bir `if let` içindeki desenle eşleşmemesi durumunda çalıştırılacak kodu içeren bir `else` karşılığı da olabilir.

Listing 19-3, `if let`, `else
if` ve `else if let` ifadelerini bir arada kullanmanın da mümkün olduğunu gösterir. Bu bize, desenlerle karşılaştırılabilecek yalnızca tek bir değeri ifade edebildiğimiz bir `match` ifadesinden daha fazla esneklik sağlar. Ayrıca Rust, bir dizi `if
let`, `else if` ve `else if let` kolundaki koşulların birbiriyle ilişkili olmasını gerektirmez.

Listing 19-3'teki kod, birkaç koşul için yapılan bir dizi kontrole dayanarak arka planınızın hangi renk olacağını belirler. Bu örnek için, gerçek bir programın kullanıcı girdisinden alabileceği değerleri sabit kodlayarak değişkenler oluşturduk.

<Listing number="19-3" file-name="src/main.rs" caption="`if let`, `else if`, `else if let` ve `else` ifadelerini bir arada kullanma">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-03/src/main.rs}}
```

</Listing>

Kullanıcı bir favori renk belirtirse, arka plan olarak bu renk kullanılır. Favori renk belirtilmemişse ve bugün salıysa, arka plan rengi yeşildir. Aksi takdirde, kullanıcı yaşını bir string olarak belirtmişse ve bunu başarılı bir şekilde sayı olarak ayrıştırabiliyorsak, renk sayının değerine bağlı olarak mor ya da turuncu olur. Bu koşullardan hiçbiri geçerli değilse, arka plan rengi mavidir.

Bu koşullu yapı, karmaşık gereksinimleri desteklememizi sağlar. Burada sahip olduğumuz sabit kodlanmış değerlerle, bu örnek `Using purple as the
background color` yazdıracaktır.

`if let` ifadesinin, `match` kollarının yapabildiği gibi, mevcut değişkenleri gölgeleyen yeni değişkenler de tanıtabilmesini görebilirsiniz: `if let Ok(age) = age` satırı, `Ok` varyantının içindeki değeri içeren yeni bir `age` değişkeni tanıtır ve mevcut `age` değişkenini gölgeler. Bu, `if age >
30` koşulunu bu blok içine yerleştirmemiz gerektiği anlamına gelir: Bu iki koşulu `if
let Ok(age) = age && age > 30` içinde birleştiremeyiz. 30 ile karşılaştırmak istediğimiz yeni `age`, yeni kapsam süslü parantezle başlayana kadar geçerli değildir.

`if let` ifadelerini kullanmanın dezavantajı, derleyicinin kapsayıcılık (exhaustive) kontrolü yapmamasıdır; oysa `match` ifadelerinde bu kontrolü yapar. Son `else` bloğunu atlarsaydık ve dolayısıyla bazı durumları ele almayı kaçırsaydık, derleyici olası mantık hatası konusunda bizi uyarmazdı.

### `while let` Koşullu Döngüler {#while-let-conditional-loops}

Yapısı `if let` ile benzer olan `while let` koşullu döngüsü, bir desen eşleşmeye devam ettiği sürece `while` döngüsünün çalışmasına izin verir. Listing 19-4'te, iş parçacıkları arasında gönderilen mesajları bekleyen bir `while let` döngüsü gösteriyoruz, ancak bu durumda bir `Option` yerine bir `Result` kontrol ediliyor.

<Listing number="19-4" caption="Değerleri `rx.recv()` `Ok` döndürdüğü sürece yazdırmak için bir `while let` döngüsü kullanma">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-04/src/main.rs:here}}
```

</Listing>

Bu örnek `1`, `2` ve ardından `3` yazdırır. `recv` yöntemi, kanalın alıcı tarafındaki ilk mesajı alır ve bir `Ok(value)` döndürür. `recv` ile ilk kez 16. Bölüm'de karşılaştığımızda, hatayı doğrudan unwrap etmiştik ya da bir `for` döngüsü kullanarak onunla bir iterator olarak etkileşimde bulunmuştuk. Ancak Listing 19-4'ün gösterdiği gibi, `while let` da kullanabiliriz; çünkü `recv` yöntemi, gönderici var olduğu sürece her mesaj geldiğinde bir `Ok` döndürür ve gönderici tarafı bağlantıyı kestiğinde bir `Err` üretir.

### `for` Döngüleri {#for-loops}

Bir `for` döngüde, `for` anahtar kelimesini doğrudan izleyen değer bir pattern'dir. Örneğin, `for x in y` içinde, `x` bir pattern'dir. Listing 19-5, bir `for` döngüde, `for` döngüsünün bir parçası olarak bir tuple'ı destructure etmek, yani parçalarına ayırmak için bir pattern'in nasıl kullanılacağını gösterir.


<Listing number="19-5" caption="Bir `for` döngüde bir tuple'ı destructure etmek için pattern kullanımı">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-05/src/main.rs:here}}
```

</Listing>

Listing 19-5'teki kod aşağıdakini yazdıracaktır:


```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-05/output.txt}}
```

Bir iterator'ı `enumerate` metodunu kullanarak, bir değer ve o değerin index'ini bir tuple içine yerleştirilmiş olarak üretecek şekilde uyarlarız. Üretilen ilk değer `(0, 'a')` tuple'ıdır. Bu değer `(index,
value)` pattern'iyle match edildiğinde, index `0` ve value `'a'` olur ve çıktının ilk satırı yazdırılır.

### Fonksiyon Parametreleri {#function-parameters}

Fonksiyon parametreleri de pattern olabilir. `foo` adında ve `i32` türünde `x` adlı tek bir parametre alan bir fonksiyon tanımlayan Listing 19-6'daki kod, artık size tanıdık gelmelidir.

<Listing number="19-6" caption="Parametrelerde pattern kullanan bir fonksiyon imzası">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-06/src/main.rs:here}}
```

</Listing>

`x` kısmı bir pattern'dır! `let` ile yaptığımız gibi, bir fonksiyonun argümanlarındaki bir tuple'ı da pattern ile eşleştirebiliriz. Listing 19-7, bir fonksiyona geçirdiğimiz tuple'daki değerleri parçalara ayırır.

<Listing number="19-7" file-name="src/main.rs" caption="Bir tuple'ı destructure eden parametrelere sahip bir fonksiyon">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-07/src/main.rs}}
```

</Listing>

Bu kod `Current location: (3, 5)` yazdırır. `&(3, 5)` değerleri `&(x, y)` pattern'ıyla eşleşir; dolayısıyla `x` değeri `3`, `y` ise `5` değeridir.

Closure'lar fonksiyonlara benzediğinden (Bölüm 13'te tartışıldığı gibi), pattern'ları closure parametre listelerinde de fonksiyon parametre listelerindekiyle aynı şekilde kullanabiliriz.

Bu noktaya kadar pattern'ları kullanmanın birkaç yolunu gördünüz, ancak pattern'lar kullanabildiğimiz her yerde aynı şekilde çalışmaz. Bazı yerlerde pattern'lar irrefutable olmalıdır; diğer durumlarda ise refutable olabilirler. Bu iki kavramı sıradaki bölümde tartışacağız.

[ignoring-values-in-a-pattern]: ch19-03-pattern-syntax.html#ignoring-values-in-a-pattern
