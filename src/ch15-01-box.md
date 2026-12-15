## Heap'teki Verilere İşaret Etmek için `Box<T>` Kullanma {#using-boxt-to-point-to-data-on-the-heap}

En basit smart pointer bir box'tır; türü `Box<T>` olarak yazılır. _Box'lar_, verileri stack yerine heap'te saklamanıza olanak tanır. Stack'te kalan şey, heap verisine işaret eden pointer'dır. Stack ile heap arasındaki farkı gözden geçirmek için Bölüm 4'e bakabilirsiniz.

Box'ların, verilerini stack yerine heap'te saklaması dışında performans ek yükü yoktur. Ancak pek fazla ek yetenekleri de yoktur. Bunları en sık şu durumlarda kullanırsınız:

- Boyutu derleme zamanında bilinemeyen bir türünüz olduğunda ve bu türden bir değeri tam bir boyut gerektiren bir bağlamda kullanmak istediğinizde
- Büyük miktarda veriniz olduğunda ve sahipliği devretmek ancak bunu yaparken verinin kopyalanmamasını sağlamak istediğinizde
- Bir değere sahip olmak istediğinizde ve onun belirli bir türden olmasından çok, belirli bir trait'i implement eden bir tür olmasıyla ilgilendiğinizde

İlk durumu [“Box'larla Özyinelemeli Türleri Etkinleştirme”](#enabling-recursive-types-with-boxes)<!-- ignore --> bölümünde göstereceğiz. İkinci durumda, büyük miktarda verinin sahipliğini devretmek uzun zaman alabilir çünkü veri stack üzerinde kopyalanır. Bu durumda performansı iyileştirmek için büyük miktarda veriyi heap'te bir box içinde saklayabiliriz. Böylece stack üzerinde yalnızca küçük miktardaki pointer verisi kopyalanırken, işaret ettiği veri heap'te tek bir yerde kalır. Üçüncü durum _trait object_ olarak bilinir ve Bölüm 18'deki [“Trait Object'leri Paylaşılan Davranışı Soyutlamak için Kullanma”][trait-objects]<!-- ignore --> bu konuya ayrılmıştır. Dolayısıyla burada öğrendiklerinizi o bölümde yeniden uygulayacaksınız!

<!-- Old headings. Do not remove or links may break. -->

<a id="using-boxt-to-store-data-on-the-heap"></a>

### Verileri Heap'te Saklamak {#storing-data-on-the-heap}

`Box<T>` için heap'te depolama kullanım durumunu tartışmadan önce, sözdizimini ve bir `Box<T>` içinde saklanan değerlerle nasıl etkileşime geçileceğini ele alacağız.

Listing 15-1, bir box kullanarak bir `i32` değerinin heap'te nasıl saklanacağını gösterir.

<Listing number="15-1" file-name="src/main.rs" caption="Bir box kullanarak bir `i32` değerini heap'te saklamak">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-01/src/main.rs}}
```

</Listing>

`b` değişkenini, heap'te tahsis edilmiş `5` değerini işaret eden bir `Box` değerine sahip olacak şekilde tanımlıyoruz. Bu program `b = 5` yazdıracaktır; bu durumda box içindeki veriye, bu veri stack'teymiş gibi benzer şekilde erişebiliriz. Sahiplenilmiş her değerde olduğu gibi, tıpkı `b`'nin `main` sonunda yaptığı gibi bir box kapsam dışına çıktığında, tahsisi geri alınır. Bu tahsis geri alma işlemi hem box için (stack'te saklanan) hem de işaret ettiği veri için (heap'te saklanan) gerçekleşir.

Tek bir değeri heap'e koymak pek kullanışlı değildir, bu yüzden box'ları bu şekilde tek başlarına çok sık kullanmazsınız. Tek bir `i32` gibi değerlerin varsayılan olarak saklandıkları stack'te bulunması çoğu durumda daha uygundur. Şimdi, box'lar olmasaydı tanımlamamıza izin verilmeyecek türleri box'lar sayesinde tanımlayabildiğimiz bir duruma bakalım.

### Box'lar ile Özyinelemeli Türleri Etkinleştirme {#enabling-recursive-types-with-boxes}

Bir _özyinelemeli tür_ değeri, kendisinin bir parçası olarak aynı türden başka bir değer barındırabilir. Özyinelemeli türler bir sorun oluşturur, çünkü Rust'ın derleme zamanında bir türün ne kadar yer kapladığını bilmesi gerekir. Ancak özyinelemeli türlerin değerlerinin iç içe geçmesi teorik olarak sonsuza kadar sürebilir, dolayısıyla Rust değerin ne kadar yere ihtiyaç duyduğunu bilemez. Box'ların boyutu bilindiğinden, özyinelemeli tür tanımına bir box ekleyerek özyinelemeli türleri etkinleştirebiliriz.

Özyinelemeli bir türe örnek olarak cons list'i inceleyelim. Bu, fonksiyonel programlama dillerinde sıkça karşılaşılan bir veri türüdür. Tanımlayacağımız cons list türü, özyineleme dışında oldukça basittir; bu nedenle üzerinde çalışacağımız örnekteki kavramlar, özyinelemeli türleri içeren daha karmaşık durumlarla karşılaştığınızda her zaman işinize yarayacaktır.

<!-- Old headings. Do not remove or links may break. -->

<a id="more-information-about-the-cons-list"></a>

#### Cons List'i Anlamak {#understanding-the-cons-list}

Bir _cons list_, Lisp programlama dilinden ve lehçelerinden gelen, iç içe geçmiş çiftlerden oluşan ve Lisp'teki bağlı liste (linked list) sürümü olan bir veri yapısıdır. Adını, Lisp'te iki argümanından yeni bir çift oluşturan `cons` fonksiyonundan (kısaltması _construct function_, yani oluşturma fonksiyonu) alır. Bir değer ve başka bir çiftten oluşan bir çift üzerinde `cons` çağırarak, özyinelemeli çiftlerden oluşan cons list'ler oluşturabiliriz.

Örneğin, `1, 2, 3` listesini içeren ve her çifti parantez içinde gösterilen bir cons list'in sözde kod gösterimi şöyledir:

```text
(1, (2, (3, Nil)))
```

Bir cons list'teki her öğe iki unsur içerir: geçerli öğenin değeri ve bir sonraki öğenin değeri. Listedeki son öğe, bir sonraki öğe olmaksızın yalnızca `Nil` adlı bir değer içerir. Bir cons list, `cons` fonksiyonunun özyinelemeli olarak çağrılmasıyla üretilir. Özyinelemenin temel durumunu belirtmek için kullanılan geleneksel ad `Nil`'dir. Bunun, Bölüm 6'da tartışılan ve geçersiz ya da eksik bir değeri ifade eden "null" veya "nil" kavramıyla aynı olmadığını unutmayın.

Cons list, Rust'ta yaygın olarak kullanılan bir veri yapısı değildir. Rust'ta bir öğe listeniz olduğunda çoğu zaman `Vec<T>` kullanmak daha iyi bir seçimdir. Diğer, daha karmaşık özyinelemeli veri türleri _de_ çeşitli durumlarda faydalıdır, ancak bu bölümde cons list ile başlayarak, box'ların dikkatimizi fazla dağıtmadan özyinelemeli bir veri türünü nasıl tanımlamamıza izin verdiğini inceleyebiliriz.

Listing 15-2, bir cons list için enum tanımı içerir. Bu kodun henüz derlenmeyeceğini unutmayın; çünkü `List` türünün bilinen bir boyutu yoktur, bunu göstereceğiz.

<Listing number="15-2" file-name="src/main.rs" caption="`i32` değerlerinden oluşan bir cons list veri yapısını temsil etmek üzere bir enum tanımlamaya yönelik ilk deneme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-02/src/main.rs:here}}
```

</Listing>

> Not: Bu örnek kapsamında yalnızca `i32` değerleri tutan bir cons list uyguluyoruz. Bölüm 10'da tartıştığımız gibi, herhangi bir türden değer saklayabilecek bir cons list türü tanımlamak için generic'leri kullanabilirdik.

`1, 2, 3` listesini saklamak için `List` türünü kullanmak, Listing 15-3'teki koda benzeyecektir.

<Listing number="15-3" file-name="src/main.rs" caption="`1, 2, 3` listesini saklamak için `List` enum'unu kullanma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-03/src/main.rs:here}}
```

</Listing>

İlk `Cons` değeri `1` ve başka bir `List` değeri içerir. Bu `List` değeri, `2` ve başka bir `List` değeri içeren başka bir `Cons` değeridir. Bu `List` değeri, `3` ve bir `List` değeri içeren bir `Cons` değeri daha olup, bu da sonunda listenin sonunu bildiren özyinelemeli olmayan varyant olan `Nil`'dir.

Listing 15-3'teki kodu derlemeye çalışırsak, Listing 15-4'te gösterilen hatayı alırız.

<Listing number="15-4" caption="Özyinelemeli bir enum tanımlamaya çalıştığımızda aldığımız hata">

```console
{{#include ../listings/ch15-smart-pointers/listing-15-03/output.txt}}
```

</Listing>

Hata, bu türün "sonsuz boyuta sahip olduğunu" gösterir. Bunun nedeni, `List`'i özyinelemeli bir varyantla tanımlamış olmamızdır: Kendisinden başka bir değeri doğrudan içerir. Sonuç olarak Rust, bir `List` değerini saklamak için ne kadar yere ihtiyaç duyduğunu hesaplayamaz. Bu hatayı neden aldığımızı adım adım inceleyelim. Önce, Rust'ın özyinelemeli olmayan bir türden değeri saklamak için ne kadar yere ihtiyaç duyduğuna nasıl karar verdiğine bakacağız.

#### Özyinelemesiz Bir Türün Boyutunu Hesaplama {#computing-the-size-of-a-non-recursive-type}

6. Bölüm'de enum tanımlarını ele aldığımızda Listing 6-2'de tanımladığımız `Message` enum'unu hatırlayın:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-02/src/main.rs:here}}
```

Bir `Message` değeri için ne kadar alan ayıracağını belirlemek amacıyla Rust her bir varyantı gözden geçirir ve hangi varyantın en fazla alana ihtiyaç duyduğunu görür. Rust, `Message::Quit`'in hiç alana ihtiyaç duymadığını, `Message::Move`'un iki `i32` değerini depolayacak kadar alana ihtiyaç duyduğunu ve böyle devam ettiğini görür. Yalnızca bir varyant kullanılacağından, bir `Message` değerinin ihtiyaç duyacağı en fazla alan, varyantlarının en büyüğünü depolamak için gereken alan kadardır.

Bunu, Rust'ın Listing 15-2'deki `List` enum'u gibi özyinelemeli bir türün ne kadar alana ihtiyaç duyduğunu belirlemeye çalışırken neler olduğuyla karşılaştırın. Derleyici, `i32` türünde bir değer ile `List` türünde bir değer tutan `Cons` varyantına bakarak başlar. Dolayısıyla `Cons`, bir `i32`'nin boyutu artı bir `List`'in boyutuna eşit miktarda alana ihtiyaç duyar. Derleyici, `List` türünün ne kadar belleğe ihtiyaç duyduğunu bulmak için varyantlara bakar ve `Cons` varyantıyla başlar. `Cons` varyantı `i32` türünde bir değer ve `List` türünde bir değer tutar ve bu süreç, Figure 15-1'de gösterildiği gibi sonsuza dek devam eder.

<img alt="Sonsuz bir Cons listesi: 'Cons' etiketli bir dikdörtgen, iki daha küçük dikdörtgene bölünmüştür. İlk küçük dikdörtgen 'i32' etiketini, ikinci küçük dikdörtgen ise 'Cons' etiketini ve dıştaki 'Cons' dikdörtgeninin daha küçük bir sürümünü tutar. 'Cons' dikdörtgenleri, en küçük ve rahatça sığabilecek boyuttaki dikdörtgen bir sonsuzluk simgesi tutana değin kendilerinin giderek daha küçük sürümlerini tutmaya devam eder; bu da bu tekrarın sonsuza dek sürdüğünü gösterir." src="img/trpl15-01.svg" class="center" style="width: 50%;" />

<span class="caption">Figure 15-1: Sonsuz sayıda `Cons` varyantından oluşan sonsuz bir `List`</span>

<!-- Old headings. Do not remove or links may break. -->

<a id="using-boxt-to-get-a-recursive-type-with-a-known-size"></a>

#### Bilinen Boyuta Sahip Özyinelemeli Bir Tür Elde Etmek {#getting-a-recursive-type-with-a-known-size}

Rust, özyinelemeli olarak tanımlanmış türler için ne kadar alan ayıracağını hesaplayamadığından, derleyici şu yardımcı öneriyle birlikte bir hata verir:

<!-- manual-regeneration
after doing automatic regeneration, look at listings/ch15-smart-pointers/listing-15-03/output.txt and copy the relevant line
-->

```text
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Cons(i32, Box<List>),
  |               ++++    +
```

Bu öneride _indirection_ (dolaylılık), bir değeri doğrudan depolamak yerine, değere işaret eden bir pointer depolayarak veri yapısını değeri dolaylı olarak depolayacak biçimde değiştirmemiz gerektiği anlamına gelir.

`Box<T>` bir pointer olduğu için Rust, bir `Box<T>`'in ne kadar alana ihtiyaç duyduğunu her zaman bilir: Bir pointer'ın boyutu, işaret ettiği veri miktarına göre değişmez. Bu da demektir ki `Cons` variant'ının içine doğrudan başka bir `List` değeri koymak yerine bir `Box<T>` koyabiliriz. `Box<T>`, `Cons` variant'ının içinde değil de heap üzerinde bulunacak bir sonraki `List` değerine işaret edecektir. Kavramsal olarak hâlâ başka listeleri tutan listelerle oluşturulmuş bir listemiz vardır, ancak bu implementasyon artık öğeleri birbirinin içine yerleştirmekten çok yan yana dizmeye benzer.

Liste 15-2'deki `List` enum tanımını ve Liste 15-3'teki `List` kullanımını, derlenecek olan Liste 15-5'teki kodla değiştirebiliriz.

<Listing number="15-5" file-name="src/main.rs" caption="Bilinen bir boyuta sahip olması için `Box<T>` kullanan `List` tanımı">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-05/src/main.rs}}
```

</Listing>

`Cons` variant'ı bir `i32`'nin boyutuna ek olarak box'ın pointer verisini depolayacak alana ihtiyaç duyar. `Nil` variant'ı hiçbir değer depolamaz, dolayısıyla stack üzerinde `Cons` variant'ından daha az yer kaplar. Artık herhangi bir `List` değerinin bir `i32`'nin boyutu artı bir box'ın pointer verisinin boyutu kadar yer kaplayacağını biliyoruz. Bir box kullanarak sonsuz, özyinelemeli zinciri kırdık; böylece derleyici bir `List` değerini depolamak için gereken boyutu hesaplayabilir. Şekil 15-2, `Cons` variant'ının artık nasıl göründüğünü gösterir.

<img alt="'Cons' etiketli bir dikdörtgenin iki küçük dikdörtgene bölünmüş hali. İlk küçük dikdörtgen 'i32' etiketini, ikinci küçük dikdörtgen ise 'Box' etiketini ve box'ın pointer'ının sonlu boyutunu temsil eden 'usize' etiketini içeren bir iç dikdörtgeni barındırıyor." src="img/trpl15-02.svg" class="center" />

<span class="caption">Şekil 15-2: `Cons` bir `Box` tuttuğu için sonsuz boyutlu olmayan bir `List`</span>

Box'lar yalnızca dolaylılık ve heap tahsisi sağlar; diğer smart pointer türlerinde göreceğimiz gibi başka özel yeteneklere sahip değillerdir. Ayrıca bu özel yeteneklerin getirdiği performans ek yüküne de sahip değildirler; bu nedenle dolaylılığın ihtiyaç duyduğumuz tek özellik olduğu cons list gibi durumlarda faydalı olabilirler. Box'lar için daha fazla kullanım durumuna Bölüm 18'de bakacağız.

`Box<T>` türü bir smart pointer'dır, çünkü `Deref` trait'ini implemente eder; bu da `Box<T>` değerlerinin reference'lar gibi ele alınmasına olanak tanır. Bir `Box<T>` değeri kapsam dışına çıktığında, `Drop` trait implementasyonu sayesinde box'ın işaret ettiği heap verisi de temizlenir. Bu iki trait, bu bölümün geri kalanında ele alacağımız diğer smart pointer türlerinin sunduğu işlevsellik açısından daha da önemli olacaktır. Gelin bu iki trait'i daha ayrıntılı inceleyelim.

[trait-objects]: ch18-02-trait-objects.html#using-trait-objects-to-abstract-over-shared-behavior
