## Vector'lar ile Değer Listelerini Saklama {#storing-lists-of-values-with-vectors}

İnceleyeceğimiz ilk koleksiyon türü, vector olarak da bilinen `Vec<T>`'dir.
Vector'lar, tüm değerleri bellekte yan yana yerleştiren tek bir veri yapısında
birden fazla değer saklamanıza olanak tanır. Vector'lar yalnızca aynı türden
değerler saklayabilir. Bir dosyadaki metin satırları ya da bir alışveriş
sepetindeki ürünlerin fiyatları gibi bir öğe listeniz olduğunda kullanışlıdırlar.

### Yeni Bir Vector Oluşturma {#creating-a-new-vector}

Yeni ve boş bir vector oluşturmak için, Listing 8-1'de gösterildiği gibi
`Vec::new` fonksiyonunu çağırırız.

<Listing number="8-1" caption="`i32` türünden değerler tutacak yeni ve boş bir vector oluşturma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-01/src/main.rs:here}}
```

</Listing>

Burada bir tür açıklaması eklediğimize dikkat edin. Bu vector'a herhangi bir
değer eklemediğimiz için Rust, ne tür öğeler saklamayı amaçladığımızı bilmez.
Bu önemli bir noktadır. Vector'lar generics kullanılarak implement edilir;
kendi türlerinizle generics kullanmayı Bölüm 10'da ele alacağız. Şimdilik,
standart kütüphane tarafından sağlanan `Vec<T>` türünün herhangi bir türü
tutabileceğini bilin. Belirli bir türü tutacak bir vector oluşturduğumuzda,
türü açılı parantezler içinde belirtebiliriz. Listing 8-1'de Rust'a, `v`
içindeki `Vec<T>`'nin `i32` türünden öğeler tutacağını söyledik.

Çoğunlukla, başlangıç değerleriyle bir `Vec<T>` oluşturursunuz ve Rust
saklamak istediğiniz değerin türünü çıkarır, bu nedenle bu tür açıklamasını
nadiren yapmanız gerekir. Rust, size verdiğiniz değerleri tutan yeni bir
vector oluşturan `vec!` macro'sunu kullanışlı biçimde sağlar. Listing 8-2,
`1`, `2` ve `3` değerlerini tutan yeni bir `Vec<i32>` oluşturur. Tamsayı
türü `i32`'dir çünkü Bölüm 3'ün [“Veri Türleri”][data-types]<!-- ignore -->
bölümünde ele aldığımız gibi bu, varsayılan tamsayı türüdür.

<Listing number="8-2" caption="Değerler içeren yeni bir vector oluşturma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-02/src/main.rs:here}}
```

</Listing>

Başlangıç `i32` değerleri verdiğimiz için Rust, `v`'nin türünün `Vec<i32>`
olduğunu çıkarabilir ve tür açıklaması gerekli değildir. Sırada, bir
vector'ın nasıl değiştirileceğine bakacağız.

### Vektörü Güncelleme {#updating-a-vector}

Bir vektör oluşturup ardından ona öğeler eklemek için, Listing 8-3'te gösterildiği gibi `push` yöntemini kullanabiliriz.

<Listing number="8-3" caption="`push` yöntemini kullanarak bir vektöre değer ekleme">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-03/src/main.rs:here}}
```

</Listing>

Herhangi bir değişkende olduğu gibi, değerini değiştirebilmek istiyorsak Bölüm 3'te ele alındığı üzere `mut` anahtar kelimesini kullanarak onu mutable hale getirmemiz gerekir. İçine yerleştirdiğimiz sayıların tümü `i32` türündedir ve Rust bunu verilerden çıkarım yapar, dolayısıyla `Vec<i32>` tür annotation'ına ihtiyacımız yoktur.

### Vektörlerin Öğelerini Okuma {#reading-elements-of-vectors}

Bir vektörde saklanan bir değere başvurmak için iki yol vardır: indeksleme yoluyla veya `get` yöntemini kullanarak. Aşağıdaki örneklerde, bu fonksiyonlardan döndürülen değerlerin türlerini ek netlik için annotation olarak belirttik.

Listing 8-4, bir vektördeki bir değere erişmenin her iki yöntemini de indeksleme sözdizimi ve `get` yöntemiyle birlikte göstermektedir.

<Listing number="8-4" caption="Bir vektördeki öğeye erişmek için indeksleme sözdizimi ve `get` yöntemini kullanma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-04/src/main.rs:here}}
```

</Listing>

Burada birkaç ayrıntıya dikkat edin. Üçüncü öğeyi almak için `2` indeks değerini kullanıyoruz, çünkü vektörler sıfırdan başlayarak sayıyla indekslenir. `&` ve `[]` kullanımı bize indeks değerindeki öğeye bir reference verir. `get` yöntemini argüman olarak iletilen indeksle kullandığımızda, `match` ile kullanabileceğimiz bir `Option<&T>` elde ederiz.

Rust, bir öğeye başvurmak için bu iki yolu sunar; böylece mevcut öğelerin aralığının dışındaki bir indeks değerini kullanmayı denediğinizde programın nasıl davranacağını seçebilirsiniz. Örnek olarak, Listing 8-5'te gösterildiği gibi beş öğeli bir vektörümüz olduğunda ve her bir teknikle 100 indeksindeki bir öğeye erişmeyi denediğimizde neler olduğunu görelim.

<Listing number="8-5" caption="Beş öğe içeren bir vektörde 100 indeksindeki öğeye erişmeyi deneme">

```rust,should_panic,panics
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-05/src/main.rs:here}}
```

</Listing>

Bu kodu çalıştırdığımızda, ilk `[]` yöntemi var olmayan bir öğeye başvurduğu için programın panic'ine neden olur. Bu yöntem, vektörün sonunu aşan bir öğeye erişim girişimi olduğunda programınızın çökmesini istiyorsanız en iyi şekilde kullanılır.

`get` yöntemine vektörün dışında kalan bir indeks iletildiğinde, panic olmadan `None` döndürür. Bu yöntemi, vektörün aralığının ötesindeki bir öğeye erişim normal koşullar altında ara sıra gerçekleşebiliyorsa kullanırsınız. Kodunuzda daha sonra, Bölüm 6'da ele alındığı gibi `Some(&element)` veya `None` durumlarından birini ele alacak bir mantık bulunur. Örneğin, indeks bir kişinin girdiği sayıdan geliyor olabilir. Kişi yanlışlıkla çok büyük bir sayı girerse ve program bir `None` değeri alırsa, kullanıcıya mevcut vektörde kaç öğe bulunduğunu söyleyip geçerli bir değer girme şansını yeniden verebilirsiniz. Bu, bir yazım hatası nedeniyle programı çökertmekten çok daha kullanıcı dostu olur!

Program geçerli bir reference'a sahip olduğunda, borrow checker sahiplik ve ödünç alma kurallarını (Bölüm 4'te ele alınmıştır) uygulayarak bu reference'ın ve vektörün içeriğine işaret eden diğer tüm reference'ların geçerli kalmasını sağlar. Aynı kapsam içinde mutable ve immutable reference'lara sahip olamayacağınızı belirten kuralı hatırlayın. Bu kural, Listing 8-6'da bir vektörün ilk öğesine immutable bir reference tutup sonuna bir öğe eklemeye çalıştığımız yerde geçerlidir. Fonksiyonun ilerleyen kısmında o öğeye başvurmayı da denersek bu program çalışmaz.

<Listing number="8-6" caption="Bir öğeye reference tutarken vektöre öğe eklemeyi deneme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-06/src/main.rs:here}}
```

</Listing>

Bu kodun derlenmesi şu hatayı verecektir:

```console
{{#include ../listings/ch08-common-collections/listing-08-06/output.txt}}
```

Listing 8-6'daki kodun çalışması gerekiyormuş gibi görünebilir: İlk öğeye bir reference, vektörün sonundaki değişiklikleri neden önemsemeli ki? Bu hata, vektörlerin çalışma biçiminden kaynaklanır: Vektörler değerleri bellekte birbirinin yanına yerleştirdiği için, vektörün şu anda saklandığı yerde tüm öğeleri yan yana yerleştirecek kadar yer yoksa, vektörün sonuna yeni bir öğe eklemek yeni bellek ayırmayı ve eski öğeleri yeni alana kopyalamayı gerektirebilir. Bu durumda, ilk öğeye olan reference, bellekten serbest bırakılmış bir alanı işaret ediyor olacaktır. Ödünç alma kuralları, programların bu tür bir duruma düşmesini engeller.

> Not: `Vec<T>` türünün uygulama ayrıntıları hakkında daha fazlası için [“The
> Rustonomicon”][nomicon] kaynağına bakın.

### Bir Vector'deki Değerler Üzerinde Yineleme {#iterating-over-the-values-in-a-vector}

Bir vector'deki her bir öğeye sırayla erişmek için, öğelere tek tek indekslerle erişmek yerine tüm öğeler üzerinde yineleme yaparız. Listing 8-7, bir `i32` değerleri vector'ündeki her bir öğeye değiştirilemez reference'lar almak ve bunları yazdırmak için bir `for` loop'unun nasıl kullanılacağını gösterir.

<Listing number="8-7" caption="Bir `for` loop'u kullanarak öğeler üzerinde yineleme yapıp bir vector'deki her öğeyi yazdırma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-07/src/main.rs:here}}
```

</Listing>

Tüm öğelerde değişiklik yapmak için değiştirilebilir bir vector'deki her bir öğeye mutable reference'lar üzerinden yineleme yapabiliriz. Listing 8-8'deki `for` loop'u her bir öğeye `50` ekleyecektir.

<Listing number="8-8" caption="Bir vector'deki öğelere mutable reference'lar üzerinden yineleme">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-08/src/main.rs:here}}
```

</Listing>

Mutable reference'ın işaret ettiği değeri değiştirmek için, `+=` operator'ünü kullanabilmeden önce `i` içindeki değere erişmek üzere `*` dereference operator'ünü kullanmamız gerekir. Dereference operator'ü hakkında daha fazlasını 15. bölümdeki [“Reference'ı Değere Kadar Takip Etmek”][deref]<!-- ignore --> kısmında konuşacağız.

Bir vector üzerinde, ister değiştirilemez ister değiştirilebilir olsun, yineleme yapmak borrow checker kuralları sayesinde güvenlidir. Listing 8-7 ve Listing 8-8'deki `for` loop gövdelerine öğe eklemeye veya öğe çıkarmaya çalışsaydık, Listing 8-6'daki kodda aldığımıza benzer bir derleyici hatası alırdık. `for` loop'unun tuttuğu vector reference'ı, tüm vector'ün aynı anda değiştirilmesini engeller.

### Birden Çok Türü Saklamak İçin Bir enum Kullanmak {#using-an-enum-to-store-multiple-types}

Vector'lar yalnızca aynı türden değerleri saklayabilir. Bu durum
zahmetli olabilir; farklı türlerden öğelerden oluşan bir liste saklamaya
kesinlikle ihtiyaç duyduğunuz durumlar vardır. Neyse ki bir enum'un
variant'ları aynı enum türü altında tanımlanır; dolayısıyla farklı
türlerdeki öğeleri temsil etmek için tek bir türe ihtiyaç duyduğumuzda
bir enum tanımlayıp kullanabiliriz!

Örneğin, bir elektronik tablodaki bir satırdan değerler almak
istediğimizi düşünelim; bu satırdaki sütunların bir kısmı tamsayılar,
bir kısmı kayan noktalı sayılar ve bir kısmı da string'ler içeriyor.
Variant'ları farklı değer türlerini tutacak bir enum tanımlayabiliriz ve
tüm enum variant'ları aynı tür olarak, yani bu enum'un türü olarak kabul
edilir. Ardından bu enum'u tutacak bir vector oluşturabiliriz ve böylece
nihayetinde farklı türleri saklayabiliriz. Bunu Listing 8-9'da
gösterdik.

<Listing number="8-9" caption="Farklı türdeki değerleri tek bir vector'da saklamak için bir enum tanımlama">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-09/src/main.rs:here}}
```

</Listing>

Rust'ın, her öğeyi saklamak için heap'te tam olarak ne kadar bellek
gerektiğini bilmesi adına vector'da hangi türlerin bulunacağını derleme
zamanında bilmesi gerekir. Bu vector'da hangi türlere izin verildiği
konusunda da açık olmalıyız. Rust bir vector'un herhangi bir türü
tutmasına izin verseydi, türlerden birinin veya birkaçının vector
öğeleri üzerinde gerçekleştirilen işlemlerle hatalara yol açma olasılığı
olurdu. Bir enum ile bir `match` ifadesini birlikte kullanmak, Bölüm
6'da ele alındığı gibi, her olası durumun ele alındığını Rust'ın derleme
zamanında garanti etmesi anlamına gelir.

Bir programın çalışma zamanında bir vector'da saklamak üzere alacağı
türlerin tüketici kümesini bilmiyorsanız enum tekniği işe yaramaz.
Bunun yerine, Bölüm 18'de ele alacağımız bir trait object
kullanabilirsiniz.

Vector'ları kullanmanın en yaygın yollarından bazılarını ele aldığımıza
göre, standart kütüphane tarafından `Vec<T>` üzerinde tanımlanan pek çok
kullanışlı metodun tamamı için [API belgelerini][vec-api]<!-- ignore -->
incelemeyi unutmayın. Örneğin, `push`'a ek olarak bir `pop` metodu son
öğeyi kaldırır ve döndürür.

### Bir Vector'ı Drop Etmek Öğelerini de Drop Eder {#dropping-a-vector-drops-its-elements}

Diğer herhangi bir `struct` gibi, bir vector da kapsam dışına çıktığında serbest bırakılır; bu durum Listing 8-10'da gösterilmiştir.

<Listing number="8-10" caption="Vector'ın ve öğelerinin nerede drop edildiğini gösteriyor">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-10/src/main.rs:here}}
```

</Listing>

Vector drop edildiğinde, içindeki tüm içerikler de drop edilir; yani tuttuğu integer'lar temizlenir. Borrow checker, vector'ın içeriğine yönelik herhangi bir reference'ın yalnızca vector'ın kendisi geçerli olduğu sürece kullanılmasını sağlar.

Şimdi bir sonraki koleksiyon türüne geçelim: `String`!

[data-types]: ch03-02-data-types.html#data-types
[nomicon]: ../nomicon/vec/vec.html
[vec-api]: ../std/vec/struct.Vec.html
[deref]: ch15-02-deref.html#following-the-pointer-to-the-value-with-the-dereference-operator
