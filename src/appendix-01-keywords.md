## Ek A: Anahtar Kelimeler {#appendix-a-keywords}

Aşağıdaki listeler, Rust dili tarafından şu anda veya gelecekte kullanılmak üzere ayrılmış anahtar kelimeleri içerir. Bu nedenle, [“Ham Tanımlayıcılar”][raw-identifiers]<!-- ignore --> bölümünde ele aldığımız gibi raw identifier olarak kullanılmadıkça tanımlayıcı olarak kullanılamazlar. _Tanımlayıcılar_, fonksiyonların, değişkenlerin, parametrelerin, struct alanlarının, modüllerin, crate'lerin, sabitlerin, macro'ların, static değerlerin, attribute'ların, türlerin, trait'lerin veya lifetime'ların adlarıdır.

[raw-identifiers]: #raw-identifiers

### Şu Anda Kullanılan Anahtar Kelimeler {#keywords-currently-in-use}

Aşağıda, işlevleriyle birlikte şu anda kullanımda olan anahtar kelimelerin listesi yer alır.

- **`as`**: İlkel tür dönüşümü (primitive casting) yapar, bir öğeyi içeren belirli trait'i ayırt eder veya `use` ifadelerindeki öğeleri yeniden adlandırır.
- **`async`**: Geçerli thread'i bloklamak yerine bir `Future` döndürür.
- **`await`**: Bir `Future`'ın sonucu hazır olana kadar yürütmeyi askıya alır.
- **`break`**: Bir döngüden hemen çıkar.
- **`const`**: Sabit öğeler veya sabit raw pointer'lar tanımlar.
- **`continue`**: Döngünün bir sonraki yinelemesine geçer.
- **`crate`**: Bir modül yolunda crate köküne başvurur.
- **`dyn`**: Bir trait nesnesine dinamik dispatch yapar.
- **`else`**: `if` ve `if let` kontrol akışı yapıları için yedek daldır.
- **`enum`**: Bir numaralandırma (enumeration) tanımlar.
- **`extern`**: Harici bir fonksiyonu veya değişkeni bağlar.
- **`false`**: Boolean false değişmez değeri.
- **`fn`**: Bir fonksiyon veya fonksiyon pointer türü tanımlar.
- **`for`**: Bir iterator'den öğeler üzerinde döngü kurar, bir trait uygular veya higher-ranked lifetime belirtir.
- **`if`**: Koşullu bir ifadenin sonucuna göre dallanır.
- **`impl`**: Inherent veya trait işlevselliğini uygular.
- **`in`**: `for` döngü sözdiziminin bir parçasıdır.
- **`let`**: Bir değişkeni bağlar.
- **`loop`**: Koşulsuz döngü kurar.
- **`match`**: Bir değeri pattern'lerle eşleştirir.
- **`mod`**: Bir modül tanımlar.
- **`move`**: Bir closure'ın tüm yakaladıklarının sahipliğini almasını sağlar.
- **`mut`**: Reference'larda, raw pointer'larda veya pattern bağlamalarında değiştirilebilirliği belirtir.
- **`pub`**: Struct alanlarında, `impl` bloklarında veya modüllerde genel görünürlüğü belirtir.
- **`ref`**: Reference ile bağlar.
- **`return`**: Fonksiyondan döner.
- **`Self`**: Tanımladığımız veya uyguladığımız tür için bir tür diğer adıdır.
- **`self`**: Metot öznesi veya geçerli modül.
- **`static`**: Global değişken veya tüm program yürütmesi boyunca süren lifetime.
- **`struct`**: Bir yapı tanımlar.
- **`super`**: Geçerli modülün üst modülü.
- **`trait`**: Bir trait tanımlar.
- **`true`**: Boolean true değişmez değeri.
- **`type`**: Bir tür diğer adı veya ilişkili tür tanımlar.
- **`union`**: Bir [union][union]<!-- ignore --> tanımlar; yalnızca bir union bildiriminde kullanıldığında anahtar kelimedir.
- **`unsafe`**: Unsafe kod, fonksiyonlar, trait'ler veya implementasyonları belirtir.
- **`use`**: Sembolleri kapsama getirir.
- **`where`**: Bir türü kısıtlayan yan tümceleri belirtir.
- **`while`**: Bir ifadenin sonucuna bağlı olarak koşullu döngü kurar.

[union]: ../reference/items/unions.html

### Gelecekte Kullanılmak Üzere Ayrılmış Anahtar Kelimeler {#keywords-reserved-for-future-use}

Aşağıdaki anahtar kelimelerin henüz hiçbir işlevi yoktur, ancak Rust tarafından
gelecekte kullanılma olasılığına karşı ayrılmıştır:

- `abstract`
- `become`
- `box`
- `do`
- `final`
- `gen`
- `macro`
- `override`
- `priv`
- `try`
- `typeof`
- `unsized`
- `virtual`
- `yield`

### Raw Tanımlayıcılar {#raw-identifiers}

_Raw tanımlayıcılar_, normalde izin verilmeyecek yerlerde anahtar kelimeleri
kullanmanıza olanak tanıyan söz dizimidir. Bir raw tanımlayıcıyı, anahtar
kelimenin önüne `r#` ekleyerek kullanırsınız.

Örneğin, `match` bir anahtar kelimedir. `match` sözcüğünü adı olarak kullanan
aşağıdaki fonksiyonu derlemeye çalışırsanız:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore,does_not_compile
fn match(needle: &str, haystack: &str) -> bool {
    haystack.contains(needle)
}
```

şu hatayı alırsınız:

```text
error: expected identifier, found keyword `match`
 --> src/main.rs:4:4
  |
4 | fn match(needle: &str, haystack: &str) -> bool {
  |    ^^^^^ expected identifier, found keyword
```

Hata, `match` anahtar kelimesini fonksiyon tanımlayıcısı olarak
kullanamayacağınızı gösterir. `match` sözcüğünü fonksiyon adı olarak kullanmak
için raw tanımlayıcı söz dizimini kullanmanız gerekir, örneğin şöyle:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
fn r#match(needle: &str, haystack: &str) -> bool {
    haystack.contains(needle)
}

fn main() {
    assert!(r#match("foo", "foobar"));
}
```

Bu kod herhangi bir hata olmadan derlenecektir. Fonksiyon adının hem tanımında
hem de `main` içinde çağrıldığı yerde `r#` önekine dikkat edin.

Raw tanımlayıcılar, ayrılmış bir anahtar kelime olsa bile seçtiğiniz herhangi
bir sözcüğü tanımlayıcı olarak kullanmanıza olanak tanır. Bu bize tanımlayıcı
adlarını seçmede daha fazla özgürlük verirken, bu sözcüklerin anahtar kelime
olmadığı bir dille yazılmış programlarla da bütünleşmemizi sağlar. Ayrıca raw
tanımlayıcılar, crate'inizin kullandığından farklı bir Rust edition ile yazılmış
kütüphaneleri kullanmanıza da olanak tanır. Örneğin, `try` 2015 edition'da bir
anahtar kelime değildir, ancak 2018, 2021 ve 2024 edition'larda anahtar
kelimedir. 2015 edition kullanılarak yazılmış ve `try` adında bir fonksiyonu olan
bir kütüphaneye bağımlıysanız, söz konusu fonksiyonu sonraki edition'larda
kodunuzdan çağırmak için raw tanımlayıcı söz dizimini, bu durumda `r#try`
kullanmanız gerekir. Edition'lar hakkında daha fazla bilgi için
[Ek E][appendix-e]<!-- ignore --> bölümüne bakın.

[appendix-e]: appendix-05-editions.html
