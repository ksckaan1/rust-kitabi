## Nesne Yönelimli Dillerin Özellikleri {#characteristics-of-object-oriented-languages}

Programlama topluluğunda bir dilin nesne yönelimli sayılabilmesi için hangi özelliklere sahip olması gerektiği konusunda bir görüş birliği yoktur. Rust, OOP dahil olmak üzere pek çok programlama paradigmasından etkilenmiştir; örneğin 13. Bölüm'de fonksiyonel programlamadan gelen özellikleri incelemiştik. Savunulabileceği üzere OOP dilleri belirli ortak özellikleri paylaşır: nesneler, kapsülleme ve kalıtım. Gelip bu özelliklerin her birinin ne anlama geldiğine ve Rust'ın bunları destekleyip desteklemediğine bakalım.

### Nesneler Veri ve Davranış İçerir {#objects-contain-data-and-behavior}

Erich Gamma, Richard Helm, Ralph Johnson ve John Vlissides tarafından yazılan (Addison-Wesley, 1994) ve günlük dilde _The Gang of Four_ kitabı olarak anılan _Design Patterns: Elements of Reusable Object-Oriented Software_ kitabı, nesne yönelimli tasarım desenlerinin bir kataloğudur. OOP'yi şu şekilde tanımlar:

> Nesne yönelimli programlar nesnelerden oluşur. Bir **nesne**, hem veriyi hem de bu veri üzerinde çalışan yordamları bir araya paketler. Yordamlar tipik olarak **metotlar** veya **işlemler** olarak adlandırılır.

Bu tanımı kullanarak Rust'ın nesne yönelimli olduğunu söyleyebiliriz: Struct'lar ve enum'lar veriye sahiptir ve `impl` blokları struct'lar ve enum'lar üzerinde metotlar sağlar. Metotları olan struct'lar ve enum'lar _nesne olarak adlandırılmasa_ da Gang of Four'ın nesne tanımına göre aynı işlevselliği sağlarlar.

### Uygulama Ayrıntılarını Gizleyen Kapsülleme {#encapsulation-that-hides-implementation-details}

OOP ile sıklıkla ilişkilendirilen bir başka yön de _kapsülleme_ fikridir; bu, bir nesnenin uygulama ayrıntılarına o nesneyi kullanan kod tarafından erişilememesi anlamına gelir. Dolayısıyla bir nesneyle etkileşim kurmanın tek yolu, onun genel API'sidir; nesneyi kullanan kod, nesnenin iç kısımlarına uzanıp verileri veya davranışı doğrudan değiştirememelidir. Bu, programcının nesneyi kullanan kodu değiştirmeye gerek kalmadan bir nesnenin iç kısımlarını değiştirmesine ve yeniden düzenlemesine olanak tanır.

Bölüm 7'de kapsüllemenin nasıl kontrol edileceğini tartışmıştık: Kodumuzdaki hangi modüllerin, türlerin, fonksiyonların ve metotların genel olması gerektiğine `pub` anahtar kelimesiyle karar verebiliriz; varsayılan olarak diğer her şey özeldir. Örneğin, `i32` değerlerinden oluşan bir vektör içeren bir alana sahip `AveragedCollection` adlı bir struct tanımlayabiliriz. Struct ayrıca vektördeki değerlerin ortalamasını içeren bir alana da sahip olabilir; bu, ortalamanın her ihtiyaç duyulduğunda talep üzerine hesaplanmak zorunda olmadığı anlamına gelir. Başka bir deyişle, `AveragedCollection` hesaplanan ortalamayı bizim için önbelleğe alacaktır. Listing 18-1'de `AveragedCollection` struct'ının tanımı yer alır.

<Listing number="18-1" file-name="src/lib.rs" caption="Bir tam sayı listesi ile koleksiyondaki öğelerin ortalamasını tutan bir `AveragedCollection` struct'ı">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-01/src/lib.rs}}
```

</Listing>

Struct `pub` olarak işaretlenmiştir, böylece başka kodlar onu kullanabilir; ancak struct içindeki alanlar özel kalır. Bu durumda bu önemlidir, çünkü listeye bir değer eklendiğinde veya listeden bir değer çıkarıldığında ortalamanın da güncellenmesini sağlamak isteriz. Bunu, Listing 18-2'de gösterildiği gibi struct üzerinde `add`, `remove` ve `average` metotlarını uygulayarak yaparız.

<Listing number="18-2" file-name="src/lib.rs" caption="`AveragedCollection` üzerindeki genel `add`, `remove` ve `average` metotlarının uygulamaları">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-02/src/lib.rs:here}}
```

</Listing>

Genel `add`, `remove` ve `average` metotları, bir `AveragedCollection` örneğindeki verilere erişmenin veya bu verileri değiştirmenin tek yoludur. `add` metoduyla `list`'e bir öğe eklendiğinde veya `remove` metoduyla listeden bir öğe çıkarıldığında, her birinin uygulaması, `average` alanını da güncellemekle ilgilenen özel `update_average` metodunu çağırır.

`list` ve `average` alanlarını özel bırakırız; böylece dış kodun `list` alanına doğrudan öğe eklemesinin veya bu alandan öğe çıkarmasının hiçbir yolu olmaz; aksi takdirde `list` değiştiğinde `average` alanı senkronsuz hale gelebilir. `average` metodu, `average` alanındaki değeri döndürür ve dış kodun `average` değerini okumasına izin verirken onu değiştirmesine izin vermez.

`AveragedCollection` struct'ının uygulama ayrıntılarını kapsüllediğimiz için gelecekte veri yapısı gibi yönleri kolayca değiştirebiliriz. Örneğin, `list` alanı için `Vec<i32>` yerine bir `HashSet<i32>` kullanabiliriz. `add`, `remove` ve `average` genel metotlarının imzaları aynı kaldığı sürece, `AveragedCollection`'ı kullanan kodun değişmesi gerekmeyecektir. Bunun yerine `list`'i genel yapsaydık, bu durum mutlaka geçerli olmazdı: `HashSet<i32>` ve `Vec<i32>`, öğe ekleme ve çıkarma için farklı metotlara sahiptir; dolayısıyla dış kod `list`'i doğrudan değiştiriyorsa büyük olasılıkla değişmesi gerekirdi.

Kapsülleme, bir dilin nesne yönelimli sayılması için gerekli bir yön ise, Rust bu gereksinimi karşılar. Kodun farklı kısımları için `pub` kullanma ya da kullanmama seçeneği, uygulama ayrıntılarının kapsüllenmesini sağlar.

### Bir Tür Sistemi ve Kod Paylaşımı Olarak Kalıtım {#inheritance-as-a-type-system-and-as-code-sharing}

_Kalıtım_, bir nesnenin başka bir nesnenin tanımındaki öğeleri devralabildiği bir mekanizmadır; böylece ebeveyn nesnenin verilerini ve davranışını, siz bunları yeniden tanımlamak zorunda kalmadan elde edersiniz.

Bir dilin nesne yönelimli olabilmesi için mutlaka kalıtıma sahip olması gerekiyorsa, Rust böyle bir dil değildir. Bir macro kullanmadan, ebeveyn struct'ın alanlarını ve metot implementasyonlarını devralan bir struct tanımlamanın hiçbir yolu yoktur.

Bununla birlikte, programlama araç kutunuzda kalıtım olmaya alışkınsanız, kalıtıma başvurma nedeninize bağlı olarak Rust'ta başka çözümler kullanabilirsiniz.

Kalıtımı iki temel nedenle tercih edersiniz. Bunlardan biri kod yeniden kullanımıdır: Bir tür için belirli bir davranışı implemente edebilirsiniz ve kalıtım, bu implementasyonu farklı bir tür için yeniden kullanmanıza olanak tanır. Rust kodunda bunu sınırlı bir şekilde, varsayılan trait metot implementasyonlarını kullanarak yapabilirsiniz; nitekim Listing 10-14'te `Summary` trait'i üzerinde `summarize` metodunun varsayılan bir implementasyonunu eklediğimizde bunu görmüştünüz. `Summary` trait'ini implemente eden herhangi bir türde, ek bir kod yazmadan `summarize` metodu kullanılabilir olur. Bu durum, bir metodun implementasyonuna sahip olan bir ebeveyn sınıf ile aynı metodun implementasyonuna sahip olan ve ondan kalıtım alan bir alt sınıfın durumuna benzer. `Summary` trait'ini implemente ederken `summarize` metodunun varsayılan implementasyonunu da override edebiliriz; bu da bir ebeveyn sınıftan kalıtım alınan bir metodun implementasyonunu override eden bir alt sınıfın durumuna benzer.

Kalıtımı kullanmanın diğer nedeni tür sistemiyle ilgilidir: bir alt türün, ebeveyn türün kullanıldığı yerlerde kullanılabilmesini sağlamak. Buna _polimorfizm_ de denir; bu, belirli özellikleri paylaşan birden çok nesneyi çalışma zamanında birbirinin yerine koyabileceğiniz anlamına gelir.

> ### Polimorfizm {#polymorphism}
>
> Birçok insan için polimorfizm, kalıtımla eş anlamlıdır. Ancak aslında bu, birden çok türdeki verilerle çalışabilen kodu ifade eden daha genel bir kavramdır. Kalıtımda bu türler genellikle alt sınıflardır.
>
> Rust ise farklı olası türler üzerinde soyutlama yapmak için generic'leri ve bu türlerin neler sağlaması gerektiğine dair kısıtlar koymak için trait bound'ları kullanır. Buna bazen _sınırlandırılmış parametrik polimorfizm_ de denir.

Rust, kalıtım sunmayarak farklı bir dizi ödünleşim tercih etmiştir. Kalıtım, çoğu zaman gerekenden daha fazla kod paylaşma riski taşır. Alt sınıflar ebeveyn sınıflarının tüm özelliklerini her zaman paylaşmamalıdır, ancak kalıtımda bunu yaparlar. Bu, bir programın tasarımını daha az esnek hale getirebilir. Ayrıca, alt sınıf için geçerli olmayan ya da alt sınıfta anlam ifade etmeyen veya hatalara yol açan metotların alt sınıflar üzerinde çağrılabilmesi olasılığını da beraberinde getirir. Bunlara ek olarak, bazı diller yalnızca _tek kalıtıma_ (single inheritance; yani bir alt sınıfın yalnızca tek bir sınıftan kalıtım alabilmesi) izin verir ve bu da bir programın tasarımının esnekliğini daha da kısıtlar.

Bu nedenlerle Rust, çalışma zamanında polimorfizmi elde etmek için kalıtım yerine trait object'lerini kullanma gibi farklı bir yaklaşım benimser. Gelin trait object'lerin nasıl çalıştığına bakalım.
