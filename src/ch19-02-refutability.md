## Çürütülebilirlik: Bir Pattern Eşleşemeyebilir mi? {#refutability-whether-a-pattern-might-fail-to-match}

Pattern'ler iki biçimde gelir: çürütülebilir ve çürütülemez. Kendisine geçirilen her olası değerle eşleşecek pattern'ler _çürütülemez_. Buna örnek, `let x = 5;` deyimindeki `x`'tir; çünkü `x` her şeyle eşleşir ve dolayısıyla eşleşememe ihtimali yoktur. Bazı olası değerler için eşleşemeyen pattern'ler _çürütülebilir_. Buna örnek, `if let Some(x) = a_value` ifadesindeki `Some(x)` olur; çünkü `a_value` değişkenindeki değer `Some` yerine `None` ise, `Some(x)` pattern'i eşleşmez.

Fonksiyon parametreleri, `let` deyimleri ve `for` döngüleri yalnızca çürütülemez pattern'leri kabul edebilir; çünkü değerler eşleşmediğinde program anlamlı bir şey yapamaz. `if let` ve `while let` ifadeleri ile `let...else` deyimi hem çürütülebilir hem de çürütülemez pattern'leri kabul eder; ancak derleyici çürütülemez pattern'ler konusunda uyarır, çünkü tanımları gereği bunlar olası başarısızlığı ele almak için tasarlanmıştır: Bir koşulun işlevi, başarıya ya da başarısızlığa bağlı olarak farklı davranabilmesindedir.

Genel olarak, çürütülebilir ve çürütülemez pattern'ler arasındaki ayrım konusunda endişelenmeniz gerekmez; ancak bir hata mesajında gördüğünüzde yanıt verebilmeniz için çürütülebilirlik kavramına aşina olmanız gerekir. Bu durumlarda, kodun amaçlanan davranışına bağlı olarak ya pattern'i ya da pattern'i kullandığınız yapıyı değiştirmeniz gerekecektir.

Rust'ın çürütülemez pattern gerektirdiği yerde çürütülebilir pattern kullanmaya çalıştığımızda ve bunun tersinde ne olduğuna dair bir örneğe bakalım. Liste 19-8 bir `let` deyimi gösterir; ancak pattern olarak çürütülebilir bir pattern olan `Some(x)` belirtmişizdir. Bekleyebileceğiniz gibi, bu kod derlenmeyecektir.

<Listing number="19-8" caption="`let` ile çürütülebilir bir pattern kullanmaya çalışmak">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-08/src/main.rs:here}}
```

</Listing>

`some_option_value` bir `None` değeri olsaydı, `Some(x)` pattern'iyle eşleşmezdi; bu da pattern'in çürütülebilir olduğu anlamına gelir. Ancak `let` deyimi yalnızca çürütülemez bir pattern kabul edebilir; çünkü kodun bir `None` değeriyle yapabileceği geçerli hiçbir şey yoktur. Derleme zamanında Rust, çürütülemez bir pattern gereken yerde çürütülebilir bir pattern kullanmaya çalıştığımızı bildirerek hata verir:

```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-08/output.txt}}
```

`Some(x)` pattern'iyle her geçerli değeri kapsamadığımız (ve kapsayamayacağımız!) için Rust haklı olarak bir derleyici hatası üretir.

Çürütülemez bir pattern gereken yerde çürütülebilir bir pattern'imiz varsa, bunu pattern'i kullanan kodu değiştirerek düzeltebiliriz: `let` kullanmak yerine `let...else` kullanabiliriz. Ardından, pattern eşleşmezse süslü parantezler içindeki kod değeri işleyecektir. Liste 19-9, Liste 19-8'deki kodun nasıl düzeltileceğini gösterir.

<Listing number="19-9" caption="`let` yerine `let...else` ve çürütülebilir pattern'ler içeren bir blok kullanmak">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-09/src/main.rs:here}}
```

</Listing>

Koda bir çıkış yolu verdik! Bu kod tamamen geçerlidir; ancak bu, uyarı almadan çürütülemez bir pattern kullanamayacağımız anlamına gelir. Liste 19-10'da gösterildiği gibi `let...else` yapısına her zaman eşleşecek bir pattern, örneğin `x`, verirsek derleyici bir uyarı verir.

<Listing number="19-10" caption="`let...else` ile çürütülemez bir pattern kullanmaya çalışmak">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-10/src/main.rs:here}}
```

</Listing>

Rust, çürütülemez bir pattern ile `let...else` kullanmanın anlamlı olmadığını, çünkü `else` bloğuna asla ulaşılmayacağını bildirir:

```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-10/output.txt}}
```

Bu nedenle, match kolları çürütülebilir pattern'ler kullanmalıdır; son kol hariç, o da kalan tüm değerlerle çürütülemez bir pattern aracılığıyla eşleşmelidir. Rust, yalnızca bir kolu olan bir `match` içinde çürütülemez bir pattern kullanmamıza izin verir; ancak bu sözdizimi özellikle kullanışlı değildir ve daha basit bir `let` deyimiyle değiştirilebilir.

Artık pattern'leri nerede kullanacağınızı ve çürütülebilir ile çürütülemez pattern'ler arasındaki farkı bildiğinize göre, pattern oluşturmak için kullanabileceğimiz tüm sözdizimini ele alalım.
