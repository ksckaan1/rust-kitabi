## Ek B: Operatörler ve Semboller {#appendix-b-operators-and-symbols}

Bu ek, Rust sözdiziminin bir sözlüğünü içerir; operatörlerin yanı sıra tek başına ya da path'ler, generics, trait bounds, macro'lar, attribute'lar, yorumlar, tuple'lar ve parantezler bağlamında ortaya çıkan diğer sembolleri de kapsar.

### Operatörler {#operators}

Tablo B-1, Rust'taki operatörleri, operatörün bağlam içinde nasıl görüneceğine dair bir örneği, kısa bir açıklamayı ve operatörün aşırı yüklenebilir olup olmadığını içerir. Bir operatör aşırı yüklenebiliyorsa, o operatörü aşırı yüklemek için kullanılacak ilgili trait listelenir.

<span class="caption">Tablo B-1: Operatörler</span>

| Operatör                  | Örnek                                                   | Açıklama                                                              | Aşırı yüklenebilir mi? |
| ------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------- | -------------- |
| `!`                       | `ident!(...)`, `ident!{...}`, `ident![...]`             | Macro genişletmesi                                                    |                |
| `!`                       | `!expr`                                                 | Bit düzeyinde veya mantıksal tümleyen                                 | `Not`          |
| `!=`                      | `expr != expr`                                          | Eşitsizlik karşılaştırması                                            | `PartialEq`    |
| `%`                       | `expr % expr`                                           | Aritmetik kalan                                                       | `Rem`          |
| `%=`                      | `var %= expr`                                           | Aritmetik kalan ve atama                                              | `RemAssign`    |
| `&`                       | `&expr`, `&mut expr`                                    | Ödünç alma                                                            |                |
| `&`                       | `&type`, `&mut type`, `&'a type`, `&'a mut type`        | Ödünç alınmış pointer türü                                            |                |
| `&`                       | `expr & expr`                                           | Bit düzeyinde AND                                                     | `BitAnd`       |
| `&=`                      | `var &= expr`                                           | Bit düzeyinde AND ve atama                                            | `BitAndAssign` |
| `&&`                      | `expr && expr`                                          | Kısa devre yapan mantıksal AND                                        |                |
| `*`                       | `expr * expr`                                           | Aritmetik çarpma                                                      | `Mul`          |
| `*=`                      | `var *= expr`                                           | Aritmetik çarpma ve atama                                             | `MulAssign`    |
| `*`                       | `*expr`                                                 | Dereference                                                           | `Deref`        |
| `*`                       | `*const type`, `*mut type`                              | Raw pointer                                                           |                |
| `+`                       | `trait + trait`, `'a + trait`                           | Bileşik tür kısıtı                                                    |                |
| `+`                       | `expr + expr`                                           | Aritmetik toplama                                                     | `Add`          |
| `+=`                      | `var += expr`                                           | Aritmetik toplama ve atama                                            | `AddAssign`    |
| `,`                       | `expr, expr`                                            | Argüman ve öğe ayırıcı                                                |                |
| `-`                       | `- expr`                                                | Aritmetik negasyon                                                    | `Neg`          |
| `-`                       | `expr - expr`                                           | Aritmetik çıkarma                                                     | `Sub`          |
| `-=`                      | `var -= expr`                                           | Aritmetik çıkarma ve atama                                            | `SubAssign`    |
| `->`                      | `fn(...) -> type`, <code>&vert;...&vert; -> type</code> | Fonksiyon ve closure dönüş türü                                       |                |
| `.`                       | `expr.ident`                                            | Alan erişimi                                                          |                |
| `.`                       | `expr.ident(expr, ...)`                                 | Metot çağrısı                                                         |                |
| `.`                       | `expr.0`, `expr.1`, and so on                           | Tuple indeksleme                                                      |                |
| `..`                      | `..`, `expr..`, `..expr`, `expr..expr`                  | Sağ uç hariç range literali                                           | `PartialOrd`   |
| `..=`                     | `..=expr`, `expr..=expr`                                | Sağ uç dahil range literali                                           | `PartialOrd`   |
| `..`                      | `..expr`                                                | Struct literal güncelleme sözdizimi                                   |                |
| `..`                      | `variant(x, ..)`, `struct_type { x, .. }`               | "Ve geri kalanı" pattern bağlama                                      |                |
| `...`                     | `expr...expr`                                           | (Kullanımdan kaldırıldı, bunun yerine `..=` kullanın) Bir pattern içinde: kapsayıcı aralık pattern'i |                |
| `/`                       | `expr / expr`                                           | Aritmetik bölme                                                       | `Div`          |
| `/=`                      | `var /= expr`                                           | Aritmetik bölme ve atama                                              | `DivAssign`    |
| `:`                       | `pat: type`, `ident: type`                              | Kısıtlar                                                              |                |
| `:`                       | `ident: expr`                                           | Struct alan başlatıcı                                                 |                |
| `:`                       | `'a: loop {...}`                                        | Döngü etiketi                                                         |                |
| `;`                       | `expr;`                                                 | Statement ve item sonlandırıcı                                        |                |
| `;`                       | `[...; len]`                                            | Sabit boyutlu dizi sözdiziminin parçası                               |                |
| `<<`                      | `expr << expr`                                          | Sola kaydırma                                                         | `Shl`          |
| `<<=`                     | `var <<= expr`                                          | Sola kaydırma ve atama                                                | `ShlAssign`    |
| `<`                       | `expr < expr`                                           | Küçüktür karşılaştırması                                              | `PartialOrd`   |
| `<=`                      | `expr <= expr`                                          | Küçük veya eşittir karşılaştırması                                    | `PartialOrd`   |
| `=`                       | `var = expr`, `ident = type`                            | Atama/eşdeğerlik                                                      |                |
| `==`                      | `expr == expr`                                          | Eşitlik karşılaştırması                                               | `PartialEq`    |
| `=>`                      | `pat => expr`                                           | Match kolu sözdiziminin parçası                                        |                |
| `>`                       | `expr > expr`                                           | Büyüktür karşılaştırması                                              | `PartialOrd`   |
| `>=`                      | `expr >= expr`                                          | Büyük veya eşittir karşılaştırması                                    | `PartialOrd`   |
| `>>`                      | `expr >> expr`                                          | Sağa kaydırma                                                         | `Shr`          |
| `>>=`                     | `var >>= expr`                                          | Sağa kaydırma ve atama                                                | `ShrAssign`    |
| `@`                       | `ident @ pat`                                           | Pattern bağlama                                                       |                |
| `^`                       | `expr ^ expr`                                           | Bit düzeyinde XOR                                                     | `BitXor`       |
| `^=`                      | `var ^= expr`                                           | Bit düzeyinde XOR ve atama                                            | `BitXorAssign` |
| <code>&vert;</code>       | <code>pat &vert; pat</code>                             | Pattern alternatifleri                                                |                |
| <code>&vert;</code>       | <code>expr &vert; expr</code>                           | Bit düzeyinde OR                                                      | `BitOr`        |
| <code>&vert;=</code>      | <code>var &vert;= expr</code>                           | Bit düzeyinde OR ve atama                                             | `BitOrAssign`  |
| <code>&vert;&vert;</code> | <code>expr &vert;&vert; expr</code>                     | Kısa devre yapan mantıksal OR                                         |                |
| `?`                       | `expr?`                                                 | Hata yayılımı                                                         |                |

### Operatör Olmayan Semboller {#non-operator-symbols}

Aşağıdaki tablolar, operatör olarak işlev görmeyen; yani bir fonksiyon veya metot çağrısı gibi davranmayan tüm sembolleri içerir.

Tablo B-2, tek başına görünen ve çeşitli konumlarda geçerli olan sembolleri gösterir.

<span class="caption">Tablo B-2: Bağımsız Sözdizimi</span>

| Sembol                                                                 | Açıklama                                                               |
| ---------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `'ident`                                                               | Adlandırılmış lifetime veya döngü etiketi                              |
| Hemen ardından `u8`, `i32`, `f64`, `usize` vb. gelen rakamlar          | Belirli türde sayısal literal                                          |
| `"..."`                                                                | String literal                                                         |
| `r"..."`, `r#"..."#`, `r##"..."##` vb.                                 | Raw string literal; kaçış karakterleri işlenmez                        |
| `b"..."`                                                               | Byte string literal; string yerine bayt dizisi oluşturur               |
| `br"..."`, `br#"..."#`, `br##"..."##` vb.                              | Raw byte string literal; raw ve byte string literal'ın birleşimi       |
| `'...'`                                                                | Karakter literal'i                                                     |
| `b'...'`                                                               | ASCII bayt literal'i                                                   |
| <code>&vert;...&vert; expr</code>                                      | Closure                                                                |
| `!`                                                                    | Diverge eden fonksiyonlar için her zaman boş olan bottom türü          |
| `_`                                                                    | “Yok sayılan” pattern bağlaması; tam sayı literal'lerini okunaklı hale getirmek için de kullanılır |

Tablo B-3, modül hiyerarşisi boyunca bir öğeye giden yol bağlamında görünen sembolleri gösterir.

<span class="caption">Tablo B-3: Yol ile İlgili Sözdizimi</span>

| Sembol                                  | Açıklama                                                                                                       |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------|
| `ident::ident`                          | Namespace yolu                                                                                                 |
| `::path`                                | Crate köküne göre yol (yani açıkça mutlak bir yol)                                                             |
| `self::path`                            | Geçerli modüle göre yol (yani açıkça göreli bir yol)                                                           |
| `super::path`                           | Geçerli modülün üst modülüne göre yol                                                                          |
| `type::ident`, `<type as trait>::ident` | İlişkili sabitler, fonksiyonlar ve türler                                                                      |
| `<type>::...`                           | Doğrudan adlandırılamayan bir tür için ilişkili öğe (örneğin `<&T>::...`, `<[T]>::...` vb.)                   |
| `trait::method(...)`                    | Onu tanımlayan trait'i adlandırarak bir metot çağrısının belirsizliğini giderme                                |
| `type::method(...)`                     | Tanımlandığı türü adlandırarak bir metot çağrısının belirsizliğini giderme                                     |
| `<type as trait>::method(...)`          | Trait'i ve türü adlandırarak bir metot çağrısının belirsizliğini giderme                                       |

Tablo B-4, generic tür parametrelerinin kullanımı bağlamında görünen sembolleri gösterir.

<span class="caption">Tablo B-4: Generic'ler</span>

| Sembol                         | Açıklama                                                                                                                                         |
| ------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `path<...>`                    | Bir türde generic türe parametre belirtir (örneğin `Vec<u8>`)                                                                                      |
| `path::<...>`, `method::<...>` | Bir ifadede generic tür, fonksiyon veya metoda parametre belirtir; genellikle _turbofish_ olarak anılır (örneğin `"42".parse::<i32>()`)           |
| `fn ident<...> ...`            | Generic fonksiyon tanımlar                                                                                                                         |
| `struct ident<...> ...`        | Generic struct tanımlar                                                                                                                            |
| `enum ident<...> ...`          | Generic enum tanımlar                                                                                                                              |
| `impl<...> ...`                | Generic impl tanımlar                                                                                                                              |
| `for<...> type`                | Higher-ranked lifetime sınırları                                                                                                                   |
| `type<ident=type>`             | Bir veya daha fazla ilişkili türün belirli atamalara sahip olduğu generic tür (örneğin `Iterator<Item=T>`)                                        |

Tablo B-5, generic tür parametrelerinin trait bound'larıyla kısıtlanması bağlamında görünen sembolleri gösterir.

<span class="caption">Tablo B-5: Trait Bound Kısıtları</span>

| Sembol                        | Açıklama                                                                                                                                   |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `T: U`                        | `U`'yu implement eden türlerle kısıtlanmış generic parametre `T`                                                                           |
| `T: 'a`                       | Generic tür `T`, `'a` lifetime'ından daha uzun yaşamalıdır (yani tür, geçişli olarak `'a`'dan daha kısa lifetime'a sahip herhangi bir referans içeremez) |
| `T: 'static`                  | Generic tür `T`, `'static` olanların dışında ödünç alınmış referans içermez                                                                 |
| `'b: 'a`                      | Generic lifetime `'b`, `'a` lifetime'ından daha uzun yaşamalıdır                                                                            |
| `T: ?Sized`                   | Generic tür parametresinin dinamik boyutlu bir tür olmasına izin verir                                                                      |
| `'a + trait`, `trait + trait` | Bileşik tür kısıtı                                                                                                                         |

Tablo B-6, macro'ların çağrılması veya tanımlanması ve bir öğede attribute belirtilmesi bağlamında görünen sembolleri gösterir.

<span class="caption">Tablo B-6: Macro'lar ve Attribute'lar</span>

| Sembol                                      | Açıklama           |
| ------------------------------------------- | ------------------ |
| `#[meta]`                                   | Dış attribute      |
| `#![meta]`                                  | İç attribute       |
| `$ident`                                    | Macro yerine koyma |
| `$ident:kind`                               | Macro meta değişkeni |
| `$(...)...`                                 | Macro tekrarı      |
| `ident!(...)`, `ident!{...}`, `ident![...]` | Macro çağrısı      |

Tablo B-7, yorum oluşturan sembolleri gösterir.

<span class="caption">Tablo B-7: Yorumlar</span>

| Sembol     | Açıklama                |
| ---------- | ----------------------- |
| `//`       | Satır yorumu            |
| `//!`      | İç satır doküman yorumu |
| `///`      | Dış satır doküman yorumu |
| `/*...*/`  | Blok yorumu             |
| `/*!...*/` | İç blok doküman yorumu  |
| `/**...*/` | Dış blok doküman yorumu |

Tablo B-8, parantezlerin kullanıldığı bağlamları gösterir.

<span class="caption">Tablo B-8: Parantezler</span>

| Sembol                   | Açıklama                                                                                    |
| ------------------------ | ------------------------------------------------------------------------------------------- |
| `()`                     | Boş tuple (diğer adıyla unit), hem literal hem tür olarak                                    |
| `(expr)`                 | Parantez içine alınmış ifade                                                                |
| `(expr,)`                | Tek öğeli tuple ifadesi                                                                     |
| `(type,)`                | Tek öğeli tuple türü                                                                        |
| `(expr, ...)`            | Tuple ifadesi                                                                               |
| `(type, ...)`            | Tuple türü                                                                                  |
| `expr(expr, ...)`        | Fonksiyon çağrısı ifadesi; ayrıca tuple `struct`'larını ve tuple `enum` varyantlarını başlatmak için kullanılır |

Tablo B-9, süslü parantezlerin kullanıldığı bağlamları gösterir.

<span class="caption">Tablo B-9: Süslü Parantezler</span>

| Bağlam       | Açıklama         |
| ------------ | ---------------- |
| `{...}`      | Blok ifadesi     |
| `Type {...}` | Struct literal'i |

Tablo B-10, köşeli parantezlerin kullanıldığı bağlamları gösterir.

<span class="caption">Tablo B-10: Köşeli Parantezler</span>

| Bağlam                                             | Açıklama                                                                                                                                     |
| -------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `[...]`                                            | Dizi literal'i                                                                                                                               |
| `[expr; len]`                                      | `expr`'nin `len` kopyasını içeren dizi literal'i                                                                                             |
| `[type; len]`                                      | `type`'ın `len` örneğini içeren dizi türü                                                                                                    |
| `expr[expr]`                                       | Koleksiyon indeksleme; aşırı yüklenebilir (`Index`, `IndexMut`)                                                                              |
| `expr[..]`, `expr[a..]`, `expr[..b]`, `expr[a..b]` | Koleksiyon dilimlemesi gibi görünen koleksiyon indeksleme; “indeks” olarak `Range`, `RangeFrom`, `RangeTo` veya `RangeFull` kullanılır |
