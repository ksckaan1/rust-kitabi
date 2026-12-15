## Hash Map'lerde İlişkili Değerlerle Anahtarları Saklamak {#storing-keys-with-associated-values-in-hash-maps}

Yaygın koleksiyonlarımızın sonuncusu hash map'tir. `HashMap<K, V>` türü, `K` türünden anahtarların `V` türünden değerlere eşlenmesini bir _hashing function_ kullanarak saklar; bu fonksiyon, bu anahtarların ve değerlerin belleğe nasıl yerleştirileceğini belirler. Birçok programlama dili bu tür bir veri yapısını destekler, ancak çoğunlukla farklı bir ad kullanır; örneğin _hash_, _map_, _object_, _hash table_, _dictionary_ veya _associative array_ gibi birkaçını saymak gerekirse.

Hash map'ler, verileri vector'lerde yapabildiğiniz gibi bir index kullanarak değil, herhangi bir türde olabilen bir anahtar kullanarak aramak istediğinizde kullanışlıdır. Örneğin bir oyunda, her anahtarın bir takımın adı ve değerlerin her takımın puanı olduğu bir hash map'te her takımın puanını takip edebilirsiniz. Bir takım adı verildiğinde, puanını alabilirsiniz.

Bu bölümde hash map'lerin temel API'sini ele alacağız, ancak standart kütüphanenin `HashMap<K, V>` üzerinde tanımladığı fonksiyonlarda çok daha fazlası saklı. Her zamanki gibi, daha fazla bilgi için standart kütüphane dokümantasyonuna göz atın.

### Yeni Bir Hash Map Oluşturma {#creating-a-new-hash-map}

Boş bir hash map oluşturmanın bir yolu `new` kullanmak ve `insert` ile öğe eklemektir. Listing 8-20'de, adları _Blue_ ve _Yellow_ olan iki takımın puanlarını takip ediyoruz. Blue takımı 10 puanla, Yellow takımı ise 50 puanla başlar.

<Listing number="8-20" caption="Yeni bir hash map oluşturma ve bazı anahtarlar ile değerler ekleme">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-20/src/main.rs:here}}
```

</Listing>

Öncelikle standart kütüphanenin collections kısmından `HashMap`'i `use` etmemiz gerektiğini unutmayın. Üç yaygın koleksiyonumuz arasında en az kullanılanı budur, bu yüzden prelude içinde otomatik olarak kapsama getirilen özellikler arasında yer almaz. Hash map'ler ayrıca standart kütüphaneden daha az destek alır; örneğin, onları oluşturmak için yerleşik bir macro yoktur.

Tıpkı vector'ler gibi, hash map'ler de verilerini heap'te saklar. Bu `HashMap`'in anahtarları `String` türünde, değerleri ise `i32` türündedir. Vector'ler gibi hash map'ler de homojendir: Tüm anahtarlar aynı türe sahip olmalıdır ve tüm değerler aynı türe sahip olmalıdır.

### Hash Map'teki Değerlere Erişme {#accessing-values-in-a-hash-map}

Bir hash map'ten bir değeri, anahtarını `get` metoduna vererek alabiliriz; Listing 8-21'de gösterildiği gibi.

<Listing number="8-21" caption="Hash map'te saklanan Blue takımının skoruna erişme">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-21/src/main.rs:here}}
```

</Listing>

Burada `score`, Blue takımıyla ilişkili değere sahip olacak ve sonuç `10` olacaktır. `get` metodu bir `Option<&V>` döndürür; hash map'te o anahtar için bir değer yoksa `get` `None` döndürür. Bu program, `Option` ile `copied` çağırarak `Option<&i32>` yerine bir `Option<i32>` elde etme, ardından da `scores` içinde anahtar için bir girdi yoksa `score` değerini sıfıra ayarlamak üzere `unwrap_or` çağırma yoluyla ilgilenir.

Bir hash map'teki her anahtar-değer çifti üzerinde, vektörlerde yaptığımıza benzer bir şekilde, bir `for` döngüsü kullanarak iterasyon yapabiliriz:

```rust
{{#rustdoc_include ../listings/ch08-common-collections/no-listing-03-iterate-over-hashmap/src/main.rs:here}}
```

Bu kod her çifti rastgele bir sırayla yazdıracaktır:

```text
Yellow: 50
Blue: 10
```

<!-- Old headings. Do not remove or links may break. -->

<a id="hash-maps-and-ownership"></a>

### Hash Map'lerde Sahipliği Yönetmek {#managing-ownership-in-hash-maps}

`i32` gibi `Copy` trait'ini implement eden türler için değerler hash map'e kopyalanır. `String` gibi sahiplenilmiş değerler içinse değerler taşınır ve hash map bu değerlerin sahibi olur; Listing 8-22'de bu durum gösterilmektedir.

<Listing number="8-22" caption="Anahtar ve değerlerin, eklendikten sonra hash map'in sahipliğine geçtiğini gösteriyor">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-22/src/main.rs:here}}
```

</Listing>

`field_name` ve `field_value` değişkenlerini, `insert` çağrısıyla hash map'e taşındıktan sonra kullanamayız.

Değerlere reference'ları hash map'e eklersek, değerler hash map'e taşınmaz. Reference'ların işaret ettiği değerler, en az hash map geçerli olduğu sürece geçerli olmalıdır. Bu konuları Bölüm 10'da [“Reference'ları Lifetime'larla Doğrulama”][validating-references-with-lifetimes]<!-- ignore --> bölümünde daha ayrıntılı ele alacağız.

### Bir Hash Map'i Güncelleme {#updating-a-hash-map}

Anahtar-değer çiftlerinin sayısı büyüyebilir olsa da, her benzersiz anahtarın bir seferde yalnızca bir değeri olabilir (ancak bunun tersi geçerli değildir: Örneğin, hem Blue takımı hem de Yellow takımı `scores` hash map'inde `10` değerini saklıyor olabilir).

Bir hash map'teki veriyi değiştirmek istediğinizde, bir anahtarın zaten atanmış bir değeri olduğunda bu durumu nasıl ele alacağınıza karar vermeniz gerekir. Eski değeri tamamen göz ardı ederek eski değerin yerine yeni değeri koyabilirsiniz. Eski değeri koruyup yeni değeri yok sayabilir, yeni değeri yalnızca anahtarın zaten bir değeri _yoksa_ ekleyebilirsiniz. Ya da eski değerle yeni değeri birleştirebilirsiniz. Şimdi bunların her birinin nasıl yapılacağına bakalım!

#### Bir Değerin Üzerine Yazma {#overwriting-a-value}

Bir hash map'e bir anahtar ve değer ekler ve ardından aynı anahtarı farklı bir değerle eklersek, o anahtarla ilişkili değerin yerine yenisi yazılır. Listing 8-23'teki kod `insert`'i iki kez çağırsa da, hash map yalnızca tek bir anahtar-değer çifti içerecektir çünkü her iki seferde de Blue takımının anahtarı için değer ekliyoruz.

<Listing number="8-23" caption="Belirli bir anahtarla saklanan bir değerin değiştirilmesi">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-23/src/main.rs:here}}
```

</Listing>

Bu kod `{"Blue": 25}` yazdıracaktır. `10` olan özgün değerin üzerine yazılmıştır.

<!-- Old headings. Do not remove or links may break. -->

<a id="only-inserting-a-value-if-the-key-has-no-value"></a>

#### Yalnızca Anahtar Yoksa Anahtar ve Değer Ekleme {#adding-a-key-and-value-only-if-a-key-isnt-present}

Bir anahtarın hash map içinde bir değerle birlikte zaten var olup olmadığını kontrol etmek ve ardından şu işlemleri yapmak yaygındır: Anahtar hash map içinde varsa, mevcut değer olduğu gibi kalmalıdır; anahtar yoksa, onu ve bu anahtara ait bir değeri ekleyin.

Hash map'lerin bunun için `entry` adında özel bir API'si vardır; bu API kontrol etmek istediğiniz anahtarı parametre olarak alır. `entry` metodunun dönüş değeri, var olabilecek ya da olmayabilecek bir değeri temsil eden `Entry` adlı bir enum'dur. Diyelim ki Yellow takımının anahtarının kendisiyle ilişkili bir değeri olup olmadığını kontrol etmek istiyoruz. Yoksa, `50` değerini eklemek istiyoruz; aynı şey Blue takımı için de geçerli. `entry` API'sini kullanarak kod, Listing 8-24'teki gibi görünür.

<Listing number="8-24" caption="Yalnızca anahtarın zaten bir değeri yoksa ekleme yapmak için `entry` metodunu kullanma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-24/src/main.rs:here}}
```

</Listing>

`Entry` üzerindeki `or_insert` metodu, ilgili `Entry` anahtarı varsa o anahtarın değerine mutable bir reference döndürecek şekilde tanımlanmıştır; yoksa, parametreyi bu anahtar için yeni değer olarak ekler ve yeni değere mutable bir reference döndürür. Bu teknik, mantığı kendimiz yazmaktan çok daha temizdir ve ayrıca borrow checker ile daha iyi çalışır.

Listing 8-24'teki kodu çalıştırmak `{"Yellow": 50, "Blue": 10}` yazdıracaktır. `entry` metoduna yapılan ilk çağrı, Yellow takımı için anahtarı `50` değeriyle ekleyecektir, çünkü Yellow takımının zaten bir değeri yoktur. `entry` metoduna yapılan ikinci çağrı hash map'i değiştirmez, çünkü Blue takımının zaten `10` değeri vardır.

#### Eski Değere Göre Bir Değeri Güncelleme {#updating-a-value-based-on-the-old-value}

Hash map'lerin bir başka yaygın kullanım durumu da bir anahtarın değerini arayıp ardından bu değeri eski değere göre güncellemektir. Örneğin, Listing 8-25 bir metinde her kelimenin kaç kez geçtiğini sayan kodu gösterir. Kelimeleri anahtar olarak kullanan bir hash map kullanır ve o kelimeyi kaç kez gördüğümüzü takip etmek için değeri artırırız. Bir kelimeyi ilk kez görüyorsak, önce `0` değerini ekleriz.

<Listing number="8-25" caption="Kelimeleri ve sayıları saklayan bir hash map kullanarak kelime tekrarlarını sayma">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-25/src/main.rs:here}}
```

</Listing>

Bu kod `{"world": 2, "hello": 1, "wonderful": 1}` yazdırır. Aynı anahtar-değer çiftlerinin farklı bir sırada yazdırıldığını görebilirsiniz: Bir hash map üzerinde iterasyonun keyfi bir sırada gerçekleştiğini [“Bir Hash Map'teki Değerlere Erişme”][access]<!-- ignore --> bölümünden hatırlayın.

`split_whitespace` metodu, `text` içindeki değerin boşluklarla ayrılmış alt slice'ları üzerinde bir iterator döndürür. `or_insert` metodu, belirtilen anahtarın değerine bir mutable reference (`&mut V`) döndürür. Burada bu mutable reference'ı `count` değişkeninde saklarız, dolayısıyla o değere atama yapabilmek için önce `count`'un referansını yıldız (`*`) kullanarak dereference etmemiz gerekir. Mutable reference, `for` döngüsünün sonunda kapsam dışına çıkar; bu nedenle tüm bu değişiklikler güvenlidir ve ödünç alma kuralları tarafından izin verilir.

### Hash Fonksiyonları {#hashing-functions}

Varsayılan olarak `HashMap`, hash tablolarını ilgilendiren hizmet reddi (DoS) saldırılarına karşı direnç sağlayabilen _SipHash_ adlı bir hash fonksiyonu kullanır[^siphash]<!-- ignore -->. Bu, mevcut en hızlı hash algoritması değildir, ancak performanstaki düşüşle birlikte gelen daha iyi güvenlik için yapılan bu ödün buna değer. Kodunuzun profilini çıkarır ve varsayılan hash fonksiyonunun amaçlarınız için çok yavaş olduğunu görürseniz, farklı bir hasher belirterek başka bir fonksiyona geçebilirsiniz. Bir _hasher_, `BuildHasher` trait'ini implemente eden bir türdür. Trait'lerden ve bunları nasıl implemente edeceğinizden [Bölüm 10][traits]<!-- ignore -->'da bahsedeceğiz. Kendi hasher'ınızı sıfırdan implemente etmek zorunda değilsiniz; [crates.io](https://crates.io/)<!-- ignore -->, diğer Rust kullanıcıları tarafından paylaşılan ve birçok yaygın hash algoritmasını implemente eden hasher'lar sağlayan kütüphanelere sahiptir.

[^siphash]: [https://en.wikipedia.org/wiki/SipHash](https://en.wikipedia.org/wiki/SipHash)

## Özet {#summary}

Vector'ler, string'ler ve hash map'ler, verileri depolamanız, erişmeniz ve değiştirmeniz gerektiğinde programlarınızda ihtiyaç duyacağınız büyük miktarda işlevsellik sağlar. Artık çözebilecek donanıma sahip olmanız gereken birkaç alıştırma şunlardır:

1. Bir tamsayı listesi verildiğinde, bir vector kullanarak listenin medyanını (sıralandığında ortadaki pozisyondaki değer) ve modunu (en sık tekrarlanan değer; burada bir hash map faydalı olacaktır) döndürün.
1. String'leri Pig Latin'e dönüştürün. Her kelimenin ilk sessiz harfi kelimenin sonuna taşınır ve _ay_ eklenir; böylece _first_, _irst-fay_ olur. Sesli harfle başlayan kelimelere bunun yerine _hay_ eklenir (_apple_, _apple-hay_ olur). UTF-8 kodlamasıyla ilgili ayrıntıları unutmayın!
1. Bir hash map ve vector'ler kullanarak, kullanıcının bir şirketteki bir departmana çalışan adları eklemesine olanak tanıyan bir metin arayüzü oluşturun; örneğin “Add Sally to Engineering” veya “Add Amir to Sales.” Ardından kullanıcının bir departmandaki tüm kişilerin ya da şirketteki tüm kişilerin departmana göre alfabetik olarak sıralanmış listesini almasına izin verin.

Standart kütüphane API dokümantasyonu, vector'lerin, string'lerin ve hash map'lerin sahip olduğu ve bu alıştırmalar için faydalı olacak metotları açıklar!

İşlemlerin başarısız olabildiği daha karmaşık programlara giriyoruz, bu yüzden hata yönetimini tartışmak için mükemmel bir zaman. Bunu bir sonraki adımda yapacağız!

[validating-references-with-lifetimes]: ch10-03-lifetime-syntax.html#validating-references-with-lifetimes
[access]: #accessing-values-in-a-hash-map
[traits]: ch10-02-traits.html
