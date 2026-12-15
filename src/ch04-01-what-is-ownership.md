## Sahiplik Nedir? {#what-is-ownership}

_Sahiplik_, bir Rust programının belleği nasıl yönettiğini düzenleyen bir dizi kuraldır. Tüm programlar çalışırken bir bilgisayarın belleğini kullanma biçimini yönetmek zorundadır. Bazı dillerde, program çalışırken artık kullanılmayan belleği düzenli olarak arayan garbage collection bulunur; diğer dillerde ise programcının belleği açıkça ayırması ve serbest bırakması gerekir. Rust üçüncü bir yaklaşım kullanır: Bellek, derleyicinin denetlediği bir dizi kurala sahip bir sahiplik sistemi aracılığıyla yönetilir. Kurallardan herhangi biri ihlal edilirse program derlenmez. Sahiplik özelliklerinin hiçbiri programınızı çalışırken yavaşlatmaz.

Sahiplik birçok programcı için yeni bir kavram olduğundan, alışmak biraz zaman alır. İyi haber şu ki Rust ve sahiplik sistemi kuralları konusunda deneyim kazandıkça, güvenli ve verimli kod geliştirmeyi doğal olarak daha kolay bulacaksınız. Devam edin!

Sahipliği anladığınızda, Rust'ı benzersiz kılan özellikleri anlamak için sağlam bir temele sahip olacaksınız. Bu bölümde, çok yaygın bir veri yapısına odaklanan bazı örnekler üzerinden çalışarak sahipliği öğreneceksiniz: string'ler.

> ### Stack ve Heap {#the-stack-and-the-heap}
>
> Birçok programlama dili, stack ve heap hakkında çok sık düşünmenizi gerektirmez. Ancak Rust gibi bir sistem programlama dilinde, bir değerin stack'te mi yoksa heap'te mi olduğu dilin nasıl davrandığını ve neden belirli kararlar almanız gerektiğini etkiler. Sahipliğin bazı bölümleri bu bölümün ilerleyen kısımlarında stack ve heap ile ilişkili olarak açıklanacak; bu nedenle burada hazırlık olarak kısa bir açıklama bulunuyor.
>
> Hem stack hem de heap, çalışma zamanında kodunuzun kullanımına açık bellek parçalarıdır, ancak farklı şekillerde yapılandırılmışlardır. Stack, değerleri aldığı sırayla depolar ve değerleri bunun tersi sırayla kaldırır. Buna _son giren, ilk çıkar (LIFO)_ denir. Bir tabak yığınını düşünün: Daha fazla tabak eklediğinizde onları yığının üstüne koyarsınız ve bir tabağa ihtiyaç duyduğunuzda en üsttekini alırsınız. Ortadan veya alttan tabak eklemek ya da çıkarmak o kadar iyi işlemez! Veri eklemeye _stack'e push etmek_, veri kaldırmaya ise _stack'ten pop etmek_ denir. Stack'te depolanan tüm verilerin bilinen ve sabit bir boyutu olmalıdır. Derleme zamanında boyutu bilinmeyen veya boyutu değişebilecek veriler bunun yerine heap'te depolanmalıdır.
>
> Heap daha az düzenlidir: Heap'e veri koyduğunuzda belirli bir miktar alan talep edersiniz. Bellek allocator'ı, heap'te yeterince büyük boş bir yer bulur, orayı kullanımda olarak işaretler ve o konumun adresi olan bir _pointer_ döndürür. Bu sürece _heap'te ayırma (allocating on the heap)_ denir ve bazen yalnızca _ayırma_ olarak kısaltılır (stack'e değer push etmek ayırma sayılmaz). Heap'e işaret eden pointer bilinen ve sabit bir boyutta olduğundan, pointer'ı stack'te depolayabilirsiniz; ancak gerçek veriyi istediğinizde pointer'ı takip etmeniz gerekir. Bir restoranda oturduğunuzu düşünün. İçeri girdiğinizde grubunuzdaki kişi sayısını söylersiniz; ev sahibi herkese uygun boş bir masa bulur ve sizi oraya götürür. Grubunuzdan biri geç gelirse, nereye oturduğunuzu sorarak sizi bulabilir.
>
> Stack'e push etmek heap'te ayırmaktan daha hızlıdır, çünkü allocator'ın yeni veri depolayacak bir yer araması hiç gerekmez; o konum her zaman stack'in en üstündedir. Buna karşılık heap'te alan ayırmak daha fazla iş gerektirir, çünkü allocator önce veriyi tutacak kadar büyük bir alan bulmalı, ardından bir sonraki ayırmaya hazırlanmak için kayıt tutma işlemlerini yapmalıdır.
>
> Heap'teki verilere erişmek genellikle stack'teki verilere erişmekten daha yavaştır, çünkü oraya ulaşmak için bir pointer'ı takip etmeniz gerekir. Çağdaş işlemciler bellekte daha az sıçrama yaparsa daha hızlıdır. Benzetmeye devam edersek, bir restoranda birçok masadan sipariş alan bir garsonyi düşünün. Bir sonraki masaya geçmeden önce bir masadaki tüm siparişleri almak en verimlisidir. A masasından sipariş almak, ardından B masasından sipariş almak, sonra tekrar A'dan ve yine B'den almak çok daha yavaş bir süreç olur. Aynı şekilde bir işlemci, birbirine uzak (heap'te olabileceği gibi) veriler yerine birbirine yakın (stack'te olduğu gibi) veriler üzerinde çalışırsa genellikle işini daha iyi yapar.
>
> Kodunuz bir fonksiyonu çağırdığında, fonksiyona aktarılan değerler (potansiyel olarak heap'teki verilere işaret eden pointer'lar dahil) ve fonksiyonun yerel değişkenleri stack'e push edilir. Fonksiyon sona erdiğinde bu değerler stack'ten pop edilir.
>
> Kodun hangi bölümlerinin heap'teki hangi verileri kullandığını takip etmek, heap'teki yinelenen veri miktarını en aza indirmek ve alanın tükenmemesi için heap'teki kullanılmayan verileri temizlemek, sahipliğin ele aldığı sorunlardır. Sahipliği anladığınızda, stack ve heap hakkında çok sık düşünmeniz gerekmeyecek. Ancak sahipliğin temel amacının heap verilerini yönetmek olduğunu bilmek, neden bu şekilde çalıştığını açıklamaya yardımcı olabilir.

### Sahiplik Kuralları {#ownership-rules}

Öncelikle sahiplik kurallarına bir göz atalım. Bu kuralları, onları örnekleyen örnekler üzerinde çalışırken aklınızda tutun:

- Rust'ta her değerin bir _sahibi_ vardır.
- Aynı anda yalnızca bir sahip olabilir.
- Sahip kapsam dışına çıktığında değer drop edilir.

### Değişken Kapsamı {#variable-scope}

Artık temel Rust sözdizimini geride bıraktığımıza göre, örneklerde `fn main() {` kodunun tamamını eklemeyeceğiz; dolayısıyla takip ediyorsanız aşağıdaki örnekleri elinizle bir `main` fonksiyonunun içine koyduğunuzdan emin olun. Böylece örneklerimiz biraz daha kısa olacak ve şablon kodu yerine asıl ayrıntılara odaklanmamızı sağlayacak.

Sahipliğe dair ilk örnek olarak bazı değişkenlerin kapsamına bakacağız. Bir _kapsam_, bir öğenin geçerli olduğu program içindeki aralıktır. Şu değişkeni ele alalım:

```rust
let s = "hello";
```

`s` değişkeni bir string literal'e işaret eder; burada string'in değeri programımızın metnine sabit olarak yazılmıştır. Değişken, bildirildiği noktadan itibaren geçerlidir ve geçerliliği mevcut kapsamın sonuna kadar sürer. Listing 4-1, `s` değişkeninin hangi bölgede geçerli olacağını yorumlarla belirten bir program gösterir.

<Listing number="4-1" caption="Bir değişken ve geçerli olduğu kapsam">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-01/src/main.rs:here}}
```

</Listing>

Başka bir deyişle, burada iki önemli zaman noktası vardır:

- `s` kapsama _girdiğinde_ geçerli olur.
- Kapsamın _dışına çıkana_ kadar geçerli kalır.

Bu noktada kapsamlar ile değişkenlerin ne zaman geçerli olduğu arasındaki ilişki, diğer programlama dillerindekine benzer. Şimdi bu anlayışın üzerine `String` türünü ekleyerek devam edeceğiz.

### `String` Türü {#the-string-type}

Sahiplik kurallarını göstermek için, Bölüm 3'ün [“Veri Türleri”][data-types]<!-- ignore --> bölümünde ele aldığımızdan daha karmaşık bir veri türüne ihtiyacımız var. Daha önce ele alınan türler bilinen bir boyuta sahiptir, stack'te depolanabilir ve kapsamları sona erdiğinde stack'ten çıkarılabilir ve kodun başka bir kısmının aynı değeri farklı bir kapsamda kullanması gerekirse yeni, bağımsız bir örnek oluşturmak için hızlıca ve zahmetsizce kopyalanabilir. Ancak biz heap'te depolanan verilere bakmak ve Rust'ın bu verileri ne zaman temizleyeceğini nasıl bildiğini keşfetmek istiyoruz; `String` türü de bunun için harika bir örnek.

`String`'in sahiplikle ilgili kısımlarına odaklanacağız. Bu yönler, standart kütüphane tarafından sağlansın ya da sizin tarafınızdan oluşturulsun, diğer karmaşık veri türleri için de geçerlidir. `String`'in sahiplikle ilgili olmayan yönlerini [Bölüm 8][ch8]<!-- ignore -->'de ele alacağız.

String literal'lerini zaten gördük; burada bir string değeri programımıza sabit kodlanır. String literal'leri kullanışlıdır, ancak metin kullanmak isteyebileceğimiz her duruma uygun değildir. Bunun bir nedeni değiştirilemez olmalarıdır. Bir diğeri ise kodumuzu yazarken her string değerinin bilinemeyeceğidir: Örneğin, kullanıcı girdisini alıp saklamak istersek ne olur? İşte bu durumlar için Rust'ta `String` türü vardır. Bu tür, heap'te tahsis edilen verileri yönetir ve bu sayede derleme zamanında bizim için bilinmeyen miktarda metni depolayabilir. Bir string literal'inden `from` fonksiyonunu kullanarak şu şekilde bir `String` oluşturabilirsiniz:

```rust
let s = String::from("hello");
```

Çift iki nokta üst üste `::` operatörü, bu belirli `from` fonksiyonunu `string_from` gibi bir ad kullanmak yerine `String` türü altında ad alanına yerleştirmemizi sağlar. Bu sözdizimini Bölüm 5'in [“Metotlar”][methods]<!--
ignore --> bölümünde ve Bölüm 7'de modüllerle ad alanları hakkında konuşurken [“Modül Ağacındaki Bir Öğeye Başvurmak İçin Yollar”][paths-module-tree]<!-- ignore --> kısmında daha ayrıntılı ele alacağız.

Bu tür bir string _değiştirilebilir_:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-01-can-mutate-string/src/main.rs:here}}
```

Peki burada fark nedir? Neden `String` değiştirilebilirken literal'ler değiştirilemez? Fark, bu iki türün bellekle nasıl başa çıktığındadır.

### Bellek ve Tahsis {#memory-and-allocation}

Bir string literal söz konusu olduğunda, içeriğini derleme zamanında biliriz; bu nedenle metin doğrudan nihai çalıştırılabilir dosyaya sabit kodlanır. String literal'lerin hızlı ve verimli olmasının nedeni budur. Ancak bu özellikler yalnızca string literal'ün değiştirilemezliğinden gelir. Ne yazık ki, boyutu derleme zamanında bilinmeyen ve program çalışırken değişebilecek her metin parçası için ikili dosyaya bir bellek bloğu koyamayız.

`String` türüyle, değiştirilebilir ve büyüyebilir bir metin parçasını desteklemek için, içeriği tutacak miktarda, derleme zamanında bilinmeyen bir belleği heap üzerinde ayırmamız gerekir. Bu şu anlama gelir:

- Bellek, çalışma zamanında bellek ayırıcıdan talep edilmelidir.
- `String`'imizle işimiz bittiğinde bu belleği ayırıcıya geri vermenin bir yoluna ihtiyacımız vardır.

İlk kısmı biz yaparız: `String::from` çağırdığımızda, uygulaması ihtiyaç duyduğu belleği talep eder. Bu, programlama dillerinde neredeyse evrenseldir.

Ancak ikinci kısım farklıdır. _Çöp toplayıcı (GC)_ içeren dillerde, GC artık kullanılmayan belleği takip eder ve temizler; bizim bunu düşünmemiz gerekmez. GC'si olmayan çoğu dilde, belleğin artık kullanılmadığı zamanı belirlemek ve tıpkı talep ederken yaptığımız gibi, açıkça serbest bırakmak için kod çağırmak bizim sorumluluğumuzdadır. Bunu doğru yapmak tarihsel olarak zor bir programlama problemi olmuştur. Unutursak belleği israf ederiz. Çok erken yaparsak geçersiz bir değişkenimiz olur. İki kez yaparsak bu da bir hatadır. Tam olarak bir `allocate` işlemini tam olarak bir `free` işlemiyle eşleştirmemiz gerekir.

Rust farklı bir yol izler: Bellek, ona sahip olan değişken kapsam dışına çıktığında otomatik olarak geri verilir. İşte Listing 4-1'deki kapsam örneğimizin, string literal yerine `String` kullanan bir sürümü:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-02-string-scope/src/main.rs:here}}
```

`String`'imizin ihtiyaç duyduğu belleği ayırıcıya geri verebileceğimiz doğal bir nokta vardır: `s` kapsam dışına çıktığında. Bir değişken kapsam dışına çıktığında, Rust bizim için özel bir fonksiyon çağırır. Bu fonksiyona `drop` denir ve `String`'in yazarının belleği geri vermek için kodu buraya koyabileceği yerdir. Rust, kapanış süslü parantezinde `drop`'u otomatik olarak çağırır.

> Not: C++'ta, bir öğenin lifetime'ı sonunda kaynakları serbest bırakma şeklindeki bu desene bazen _Resource Acquisition Is Initialization (RAII)_ denir.
> RAII desenlerini kullandıysanız Rust'taki `drop` fonksiyonu size tanıdık gelecektir.

Bu desen, Rust kodunun yazılış biçimi üzerinde derin bir etkiye sahiptir. Şu anda basit görünebilir; ancak heap üzerinde ayırdığımız verileri birden fazla değişkenin kullanmasını istediğimiz daha karmaşık durumlarda kodun davranışı beklenmedik olabilir. Şimdi bu durumlardan bazılarını inceleyelim.

<!-- Old headings. Do not remove or links may break. -->

<a id="ways-variables-and-data-interact-move"></a>

#### Değişkenler ve Verinin Move ile Etkileşimi {#variables-and-data-interacting-with-move}

Rust'ta birden fazla değişken aynı veriyle farklı şekillerde etkileşime girebilir.
Listing 4-2 bir tamsayı kullanan bir örnek gösterir.

<Listing number="4-2" caption="`x` değişkeninin tamsayı değerini `y`'ye atama">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-02/src/main.rs:here}}
```

</Listing>

Bunun ne yaptığını muhtemelen tahmin edebiliriz: “`5` değerini `x`'e bağla; ardından `x`'teki değerin bir kopyasını oluştur ve `y`'ye bağla.” Artık `x` ve `y` olmak üzere iki değişkenimiz var ve ikisi de `5`'e eşit. Gerçekten de olan budur, çünkü tamsayılar bilinen, sabit boyutlu basit değerlerdir ve bu iki `5` değeri stack'e itilir.

Şimdi `String` sürümüne bakalım:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-03-string-move/src/main.rs:here}}
```

Bu çok benzer görünüyor, bu yüzden çalışma şeklinin aynı olacağını varsayabiliriz: Yani ikinci satır `s1`'deki değerin bir kopyasını oluşturup `s2`'ye bağlar. Ancak tam olarak olan bu değildir.

Kaputun altında `String`'e ne olduğunu görmek için Şekil 4-1'e bir göz atın. Bir `String` solda gösterilen üç parçadan oluşur: string'in içeriğini tutan belleğe bir pointer, bir length ve bir capacity. Bu veri grubu stack'te saklanır. Sağda ise içeriği tutan heap'teki bellek bulunur.

<img alt="İki tablo: ilk tablo, stack üzerindeki s1'in gösterimini içerir; bu gösterim uzunluğu (5), kapasitesi (5) ve ikinci tablodaki ilk değere bir pointer'dan oluşur. İkinci tablo, heap üzerindeki string verisinin bayt bayt gösterimini içerir." src="img/trpl04-01.svg" class="center"
style="width: 50%;" />

<span class="caption">Şekil 4-1: `s1`'e bağlı `"hello"` değerini tutan bir `String`'in bellekteki gösterimi</span>

Length, `String`'in içeriğinin şu anda kaç bayt bellek kullandığıdır. Capacity ise `String`'in ayırıcıdan (allocator) aldığı toplam bellek miktarıdır (bayt cinsinden). Length ile capacity arasındaki fark önemlidir, ancak bu bağlamda değil, bu yüzden şimdilik capacity'yi yok saymak sorun değil.

`s1`'i `s2`'ye atadığımızda, `String` verisi kopyalanır; yani stack'teki pointer'ı, length'i ve capacity'yi kopyalarız. Pointer'ın işaret ettiği heap'teki veriyi kopyalamayız. Başka bir deyişle, bellekteki veri gösterimi Şekil 4-2'deki gibi görünür.

<img alt="Üç tablo: sırasıyla stack üzerindeki bu string'leri temsil eden s1 ve s2 tabloları; ikisi de heap üzerindeki aynı string verisini işaret eder." src="img/trpl04-02.svg" class="center" style="width: 50%;" />

<span class="caption">Şekil 4-2: `s1`'in pointer, length ve capacity'sinin bir kopyasına sahip olan `s2` değişkeninin bellekteki gösterimi</span>

Gösterim, Rust heap verisini de kopyalasaydı belleğin görüneceği Şekil 4-3 gibi _değildir_. Rust bunu yapsaydı, heap'teki veri büyükse `s2 = s1` işlemi çalışma zamanı performansı açısından çok pahalı olabilirdi.

<img alt="Dört tablo: s1 ve s2 için stack verisini temsil eden iki tablo ve her biri heap üzerindeki kendi string verisi kopyasını işaret eder." src="img/trpl04-03.svg" class="center" style="width: 50%;" />

<span class="caption">Şekil 4-3: Rust heap verisini de kopyalasaydı `s2 = s1`'in yapabileceği başka bir olasılık</span>

Daha önce, bir değişken kapsam dışına çıktığında Rust'ın `drop` fonksiyonunu otomatik olarak çağırdığını ve o değişken için heap belleğini temizlediğini söylemiştik. Ancak Şekil 4-2 her iki veri pointer'ının da aynı konumu işaret ettiğini gösterir. Bu bir sorundur: `s2` ve `s1` kapsam dışına çıktığında ikisi de aynı belleği serbest bırakmaya çalışacaktır. Bu, _double free_ hatası olarak bilinir ve daha önce bahsettiğimiz bellek güvenliği hatalarından biridir. Belleği iki kez serbest bırakmak bellek bozulmasına yol açabilir ve bu da potansiyel olarak güvenlik açıklarına neden olabilir.

Bellek güvenliğini sağlamak için `let s2 = s1;` satırından sonra Rust, `s1`'i artık geçerli değil olarak kabul eder. Bu nedenle, `s1` kapsam dışına çıktığında Rust'ın herhangi bir şeyi serbest bırakması gerekmez. `s2` oluşturulduktan sonra `s1`'i kullanmaya çalıştığınızda ne olduğuna bakın; çalışmayacaktır:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-04-cant-use-after-move/src/main.rs:here}}
```

Geçersiz hale getirilmiş reference'ı kullanmanızı Rust engellediği için bunun gibi bir hata alırsınız:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-04-cant-use-after-move/output.txt}}
```

Başka dillerle çalışırken _shallow copy_ ve _deep copy_ terimlerini duyduysanız, veriyi kopyalamadan pointer'ı, length'i ve capacity'yi kopyalama kavramı kulağa shallow copy yapmak gibi gelir. Ancak Rust ilk değişkeni de geçersiz hale getirdiği için buna shallow copy denmesi yerine _move_ olarak bilinir. Bu örnekte `s1`'in `s2`'ye _move_ edildiğini söyleriz. Dolayısıyla gerçekte olan şey Şekil 4-4'te gösterilir.

<img alt="Üç tablo: sırasıyla stack üzerindeki bu string'leri temsil eden s1 ve s2 tabloları; ikisi de heap üzerindeki aynı string verisini işaret eder. s1 artık geçerli olmadığı için s1 tablosu grileştirilmiştir; heap verisine erişmek için yalnızca s2 kullanılabilir." src="img/trpl04-04.svg" class="center" style="width: 50%;" />

<span class="caption">Şekil 4-4: `s1` geçersiz hale getirildikten sonra bellekteki gösterim</span>

Bu, sorunumuzu çözer! Yalnızca `s2` geçerli olduğundan, kapsam dışına çıktığında belleği tek başına serbest bırakacaktır ve işimiz biter.

Ek olarak, bunun ima ettiği bir tasarım tercihi vardır: Rust, verinizin “derin” (deep) kopyalarını asla otomatik olarak oluşturmaz. Bu nedenle, herhangi bir _otomatik_ kopyalamanın çalışma zamanı performansı açısından ucuz olduğu varsayılabilir.

#### Kapsam ve Atama {#scope-and-assignment}

Aynı durumun tersi, kapsam, sahiplik ve `drop` fonksiyonu aracılığıyla belleğin serbest bırakılması arasındaki ilişki için de geçerlidir. Mevcut bir değişkene tamamen yeni bir değer atadığınızda Rust, `drop` fonksiyonunu çağıracak ve özgün değerin belleğini hemen serbest bırakacaktır. Örneğin şu kodu ele alalım:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-04b-replacement-drop/src/main.rs:here}}
```

Başlangıçta bir `s` değişkeni tanımlıyoruz ve onu `"hello"` değerine sahip bir `String`e bağlıyoruz. Ardından hemen `"ahoy"` değerine sahip yeni bir `String` oluşturup bunu `s`e atıyoruz. Bu noktada, heap üzerindeki özgün değere hiçbir şey atıfta bulunmuyordur. Şekil 4-5, stack ve heap verilerinin bu andaki durumunu gösterir:

<img alt="Bir tablo, stack üzerindeki string değerini temsil ediyor ve heap üzerindeki ikinci string verisine (ahoy) işaret ediyor; özgün string verisi (hello) ise artık erişilemediği için grileştirilmiş durumda."
src="img/trpl04-05.svg" class="center" style="width: 50%;" />

<span class="caption">Şekil 4-5: Başlangıçtaki değer tamamen değiştirildikten sonra bellekteki gösterim</span>

Dolayısıyla özgün string hemen kapsam dışına çıkar. Rust onun üzerinde `drop` fonksiyonunu çalıştıracak ve belleği hemen serbest bırakılacaktır. Sondaki değeri yazdırdığımızda `"ahoy, world!"` olur.

<!-- Old headings. Do not remove or links may break. -->

<a id="ways-variables-and-data-interact-clone"></a>

#### Değişkenler ve Clone ile Etkileşen Veriler {#variables-and-data-interacting-with-clone}

`String`'in yalnızca stack verisini değil, heap verisini de _gerçekten_ derinlemesine kopyalamak istiyorsak, `clone` adı verilen yaygın bir metodu kullanabiliriz. Metot sözdizimini 5. Bölüm'de ele alacağız, ancak metotlar birçok programlama dilinde yaygın bir özellik olduğundan, bunları daha önce görmüş olabilirsiniz.

İşte `clone` metodunun iş başındaki bir örneği:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-05-clone/src/main.rs:here}}
```

Bu gayet iyi çalışır ve Şekil 4-3'te gösterilen davranışı açıkça üretir; burada heap verisi _gerçekten_ kopyalanır.

Bir `clone` çağrısı gördüğünüzde, rastgele bir kodun yürütüldüğünü ve bu kodun maliyetli olabileceğini bilirsiniz. Bu, farklı bir şeyin olup bittiğine dair görsel bir göstergedir.

#### Yalnızca Stack'te Bulunan Veriler: Copy {#stack-only-data-copy}

Henüz konuşmadığımız bir başka incelik daha var. Bir kısmı Listing 4-2'de gösterilen bu tam sayı kullanan kod çalışır ve geçerlidir:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-06-copy/src/main.rs:here}}
```

Ancak bu kod, az önce öğrendiklerimizle çelişiyor gibi görünüyor: `clone` çağrımız yok, buna rağmen `x` hâlâ geçerli ve `y`'nin içine taşınmamış.

Bunun nedeni, derleme zamanında boyutu bilinen tam sayılar gibi türlerin tamamen stack'te saklanmasıdır, dolayısıyla gerçek değerlerin kopyalarını almak hızlıdır. Bu da `y` değişkenini oluşturduktan sonra `x`'in geçerli kalmasını engellemek istememiz için hiçbir neden olmadığı anlamına gelir. Başka bir deyişle, burada derin ve yüzeysel kopyalama arasında bir fark yoktur; bu nedenle `clone` çağırmak olağan yüzeysel kopyalamadan farklı bir şey yapmaz ve onu atlayabiliriz.

Rust'ın, tam sayıların olduğu gibi stack'te saklanan türlerin üzerine yerleştirebileceğimiz `Copy` trait'i adında özel bir annotation'u vardır (trait'ler hakkında daha fazlasını [10. Bölüm][traits]<!-- ignore -->'de konuşacağız). Bir tür `Copy` trait'ini implement ediyorsa, onu kullanan değişkenler taşınmaz, aksine basitçe kopyalanır ve başka bir değişkene atandıktan sonra da geçerli kalır.

Bir tür ya da parçalarından herhangi biri `Drop` trait'ini implement etmişse, Rust o türü `Copy` ile işaretlememize izin vermez. Değer kapsam dışına çıktığında türün özel bir şey yapması gerekiyorsa ve bu türe `Copy` annotation'unu eklersek, derleme zamanı hatası alırız. Trait'i implement etmek için türünüze `Copy` annotation'unu nasıl ekleyeceğinizi öğrenmek için Ek C'deki [“Türetilebilir Trait'ler”][derivable-traits]<!-- ignore --> bölümüne bakın.

Peki, hangi türler `Copy` trait'ini implement eder? Emin olmak için ilgili türün dokümantasyonuna bakabilirsiniz, ancak genel bir kural olarak, herhangi bir basit skaler değer grubu `Copy`'yi implement edebilirken, bellek tahsisi gerektiren ya da bir tür kaynak olan hiçbir şey `Copy`'yi implement edemez. `Copy`'yi implement eden türlerden bazıları şunlardır:

- `u32` gibi tüm tam sayı türleri.
- `true` ve `false` değerlerine sahip Boolean türü `bool`.
- `f64` gibi tüm kayan noktalı türler.
- Karakter türü `char`.
- Yalnızca `Copy`'yi de implement eden türleri içeriyorlarsa tuple'lar. Örneğin `(i32, i32)` `Copy`'yi implement eder, ancak `(i32, String)` implement etmez.

### Sahiplik ve Fonksiyonlar {#ownership-and-functions}

Bir değeri fonksiyona geçirme mekaniği, bir değeri değişkene atama mekaniğine benzer. Bir değişkeni fonksiyona geçirmek, tıpkı atamada olduğu gibi, değeri taşır veya kopyalar. Liste 4-3'te, değişkenlerin kapsama girip çıktığı yerleri gösteren bazı açıklamalarla birlikte bir örnek yer alır.

<Listing number="4-3" file-name="src/main.rs" caption="Sahiplik ve kapsam açıklamalı fonksiyonlar">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-03/src/main.rs}}
```

</Listing>

`takes_ownership` çağrısından sonra `s`'i kullanmaya çalışsaydık, Rust derleme zamanı hatası verirdi. Bu statik kontroller bizi hatalardan korur. `s` ve `x`'i kullanan bazı kodları `main`'e eklemeyi deneyin; böylece onları nerede kullanabileceğinizi ve sahiplik kurallarının bunu nerede engellediğini görebilirsiniz.

### Dönüş Değerleri ve Kapsam {#return-values-and-scope}

Değer döndürmek de sahipliği aktarabilir. Liste 4-4, bir değer döndüren bir fonksiyon örneği gösterir; bu örnekte Liste 4-3'tekine benzer açıklamalar yer alır.

<Listing number="4-4" file-name="src/main.rs" caption="Dönüş değerlerinin sahipliğini aktarma">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-04/src/main.rs}}
```

</Listing>

Bir değişkenin sahipliği her seferinde aynı kalıbı izler: Bir değeri başka bir değişkene atamak onu taşır. Heap üzerinde veri içeren bir değişken kapsam dışına çıktığında, verinin sahipliği başka bir değişkene taşınmadıysa değer `drop` tarafından temizlenir.

Bu işe yarasa da, her fonksiyonda sahipliği alıp sonra geri döndürmek biraz yorucudur. Peki ya bir fonksiyonun bir değeri kullanmasına izin vermek ama sahipliğini almamasını istersek? Geçirdiğimiz her şeyin, tekrar kullanmak istediğimizde geri de geçirilmesi gerekmesi oldukça can sıkıcıdır; üstelik fonksiyon gövdesinden çıkan ve döndürmek isteyebileceğimiz veriler de cabası.

Rust, Liste 4-5'te gösterildiği gibi, tuple kullanarak birden fazla değer döndürmemize izin verir.

<Listing number="4-5" file-name="src/main.rs" caption="Parametrelerin sahipliğini döndürme">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-05/src/main.rs}}
```

</Listing>

Ancak bu, yaygın olması gereken bir kavram için fazla tören ve çok fazla iştir. Neyse ki Rust, sahipliği aktarmadan bir değeri kullanmamızı sağlayan bir özelliğe sahiptir: reference'lar.

[data-types]: ch03-02-data-types.html#data-types
[ch8]: ch08-02-strings.html
[traits]: ch10-02-traits.html
[derivable-traits]: appendix-03-derivable-traits.html
[methods]: ch05-03-method-syntax.html#methods
[paths-module-tree]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
