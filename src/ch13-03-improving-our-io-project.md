## G/Ç Projemizi İyileştirme {#improving-our-io-project}

Iterator'lar hakkındaki bu yeni bilgimizle, 12. bölümdeki G/Ç projemizi iterator'ları kullanarak kodun bazı yerlerini daha net ve daha kısa hale getirecek şekilde iyileştirebiliriz. Iterator'ların `Config::build` fonksiyonu ile `search` fonksiyonu uygulamamızı nasıl iyileştirebileceğine bakalım.

### Bir Iterator Kullanarak `clone` İşlemini Kaldırma {#removing-a-clone-using-an-iterator}

Listing 12-6'da, `String` değerlerinden oluşan bir slice alıp slice içinde indeksleme yaparak ve değerleri klonlayarak `Config` struct'ının bir örneğini oluşturan kod eklemiştik; bu sayede `Config` struct'ı bu değerlerin sahibi olabiliyordu. Listing 13-17'de, `Config::build` fonksiyonunun Listing 12-23'teki halini yeniden oluşturduk.

<Listing number="13-17" file-name="src/main.rs" caption="Listing 12-23'teki `Config::build` fonksiyonunun yeniden oluşturulması">

```rust,ignore
{{#rustdoc_include ../listings/ch13-functional-features/listing-12-23-reproduced/src/main.rs:ch13}}
```

</Listing>

O zaman, verimsiz `clone` çağrıları için endişelenmememizi söylemiştik çünkü bunları gelecekte kaldıracaktık. İşte, o zaman şimdi geldi!

Burada `clone` işlemine ihtiyaç duymuştuk çünkü `args` parametresinde `String` öğeleri içeren bir slice vardı, ancak `build` fonksiyonu `args`ın sahibi değildi. Bir `Config` örneğinin sahipliğini döndürebilmek için, `Config` örneğinin değerlerinin sahibi olabilmesi adına `Config`ın `query` ve `file_path` alanlarındaki değerleri klonlamamız gerekiyordu.

Iterator'lar hakkındaki yeni bilgimizle, `build` fonksiyonunu bir slice ödünç almak yerine argüman olarak bir iterator'ın sahipliğini alacak şekilde değiştirebiliriz. Slice'ın uzunluğunu kontrol eden ve belirli konumlarda indeksleme yapan kod yerine iterator işlevselliğini kullanacağız. Bu, değerlere iterator üzerinden erişileceği için `Config::build` fonksiyonunun ne yaptığını netleştirecektir.

`Config::build` iterator'ın sahipliğini alıp ödünç alan indeksleme işlemlerini kullanmayı bıraktığında, `clone` çağırıp yeni bir tahsis yapmak yerine `String` değerlerini iterator'dan `Config` içine taşıyabiliriz.

#### Döndürülen Iterator'ı Doğrudan Kullanmak {#using-the-returned-iterator-directly}

I/O projenizin _src/main.rs_ dosyasını açın; dosya şöyle görünmelidir:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch13-functional-features/listing-12-24-reproduced/src/main.rs:ch13}}
```

Önce Listing 12-24'teki `main` fonksiyonunun başlangıcını, bu sefer bir iterator kullanan Listing 13-18'deki kodla değiştireceğiz. `Config::build`'i de güncelleyene kadar bu kod derlenmeyecektir.

<Listing number="13-18" file-name="src/main.rs" caption="`env::args`'ın dönüş değerini `Config::build`'e geçirmek">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-18/src/main.rs:here}}
```

</Listing>

`env::args` fonksiyonu bir iterator döndürür! Artık iterator değerlerini bir vektörde toplayıp `Config::build`'e bir slice geçirmek yerine, `env::args`'tan döndürülen iterator'ın sahipliğini doğrudan `Config::build`'e geçiriyoruz.

Sırada `Config::build`'in tanımını güncellemek var. `Config::build`'in imzasını Listing 13-19'daki gibi görünecek şekilde değiştirelim. Fonksiyon gövdesini de güncellememiz gerektiği için bu hâlâ derlenmeyecektir.

<Listing number="13-19" file-name="src/main.rs" caption="`Config::build`'in imzasını bir iterator beklecek şekilde güncellemek">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-19/src/main.rs:here}}
```

</Listing>

`env::args` fonksiyonu için standart kütüphane belgeleri, döndürdüğü iterator'ın türünün `std::env::Args` olduğunu, bu türün `Iterator` trait'ini implemente ettiğini ve `String` değerleri döndürdüğünü gösterir.

`Config::build` fonksiyonunun imzasını, `args` parametresinin `&[String]` yerine `impl Iterator<Item = String>` trait bound'larına sahip generic bir türe sahip olması için güncelledik. Bölüm 10'daki [“Trait'leri Parametre Olarak Kullanmak”][impl-trait]<!-- ignore --> bölümünde ele aldığımız bu `impl Trait` söz dizimi kullanımı, `args`'ın `Iterator` trait'ini implemente eden ve `String` öğeleri döndüren herhangi bir tür olabileceği anlamına gelir.

`args`'ın sahipliğini aldığımız ve üzerinde iterasyon yaparak `args`'ı mutasyona uğratacağımız için, `args` parametresinin belirtimine `mut` anahtar kelimesini ekleyerek onu mutable hâle getirebiliriz.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-iterator-trait-methods-instead-of-indexing"></a>

#### `Iterator` Trait Metotlarını Kullanmak {#using-iterator-trait-methods}

Şimdi `Config::build` fonksiyonunun gövdesini düzelteceğiz. `args` bir
`Iterator` trait'ini implemente ettiği için üzerinde `next` metodunu
çağırabileceğimizi biliyoruz! Listing 13-20, Listing 12-23'teki kodu `next`
metodunu kullanacak şekilde günceller.

<Listing number="13-20" file-name="src/main.rs" caption="`Config::build` gövdesini iterator metotları kullanacak şekilde değiştirme">

```rust,ignore,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-20/src/main.rs:here}}
```

</Listing>

`env::args` dönüş değerindeki ilk değerin programın adı olduğunu unutmayın. Bunu
yok sayıp bir sonraki değere geçmek istiyoruz; bu yüzden önce `next`'i çağırıp
dönüş değeriyle hiçbir şey yapmıyoruz. Ardından `Config`'in `query` alanına
koymak istediğimiz değeri almak için `next`'i çağırıyoruz. `next` bir `Some`
döndürürse değeri çıkarmak için bir `match` kullanıyoruz. `None` döndürürse bu,
yeterli argüman verilmediği anlamına gelir ve bir `Err` değeriyle erken dönüş
yaparız. Aynı şeyi `file_path` değeri için de yapıyoruz.

<!-- Old headings. Do not remove or links may break. -->

<a id="making-code-clearer-with-iterator-adapters"></a>

### Iterator Adapter'larıyla Kodu Netleştirmek {#clarifying-code-with-iterator-adapters}

I/O projemizdeki `search` fonksiyonunda da iterator'lardan yararlanabiliriz; bu fonksiyon, Listing 12-19'daki haliyle Listing 13-21'de yeniden verilmiştir.

<Listing number="13-21" file-name="src/lib.rs" caption="Listing 12-19'daki `search` fonksiyonunun uygulaması">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-19/src/lib.rs:ch13}}
```

</Listing>

Bu kodu iterator adapter metotlarını kullanarak daha kısa bir şekilde yazabiliriz. Bunu yapmak, değiştirilebilir bir ara `results` vector'ına sahip olmaktan da kaçınmamızı sağlar. Fonksiyonel programlama stili, kodu daha net hale getirmek için değiştirilebilir durum miktarını en aza indirmeyi tercih eder. Değiştirilebilir durumu ortadan kaldırmak, `results` vector'ına eşzamanlı erişimi yönetmek zorunda kalmayacağımız için gelecekte aramanın paralel olarak gerçekleşmesini sağlayacak bir geliştirmeye imkân tanıyabilir. Listing 13-22 bu değişikliği göstermektedir.

<Listing number="13-22" file-name="src/lib.rs" caption="`search` fonksiyonunun uygulamasında iterator adapter metotlarını kullanmak">

```rust,ignore
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-22/src/lib.rs:here}}
```

</Listing>

`search` fonksiyonunun amacının, `contents` içinde `query` içeren tüm satırları döndürmek olduğunu hatırlayın. Listing 13-16'daki `filter` örneğine benzer şekilde, bu kod yalnızca `line.contains(query)` ifadesinin `true` döndürdüğü satırları tutmak için `filter` adapter'ını kullanır. Ardından eşleşen satırları `collect` ile başka bir vector'a toplarız. Çok daha basit! Aynı değişikliği `search_case_insensitive` fonksiyonunda da iterator metotlarını kullanacak şekilde yapmaktan çekinmeyin.

Daha ileri bir iyileştirme için `collect` çağrısını kaldırıp dönüş türünü `impl Iterator<Item = &'a str>` olarak değiştirerek `search` fonksiyonundan bir iterator döndürebilirsiniz; böylece fonksiyon bir iterator adapter'ına dönüşür. Testleri de güncellemeniz gerekeceğini unutmayın! Bu değişikliği yapmadan önce ve sonra `minigrep` aracınızla büyük bir dosyada arama yaparak davranıştaki farkı gözlemleyin. Bu değişiklikten önce program, tüm sonuçları toplayana kadar herhangi bir sonuç yazdırmayacaktır; ancak değişiklikten sonra, `run` fonksiyonundaki `for` döngüsü iterator'ın lazy olma özelliğinden yararlanabildiği için her eşleşen satır bulunduğunda sonuçlar yazdırılacaktır.

<!-- Old headings. Do not remove or links may break. -->

<a id="choosing-between-loops-or-iterators"></a>

### Döngüler ile Iterator'lar Arasında Seçim Yapmak {#choosing-between-loops-and-iterators}

Sıradaki mantıksal soru, kendi kodunuzda hangi stili seçmeniz gerektiği ve nedenidir: Listing 13-21'deki orijinal uygulama mı, yoksa Listing 13-22'deki iterator kullanan sürüm mü (iterator'ı döndürmek yerine tüm sonuçları toplayıp sonra döndürdüğümüzü varsayarsak). Çoğu Rust programcısı iterator stilini kullanmayı tercih eder. İlk başta alışmak biraz daha zordur, ancak çeşitli iterator adapter'larının ne yaptığına dair bir his geliştirdiğinizde iterator'ları anlamak daha kolay hale gelebilir. Döngünün çeşitli parçalarıyla uğraşıp yeni vektörler oluşturmak yerine kod, döngünün üst düzey amacına odaklanır. Bu, yaygın kodu bir miktar soyutlayarak bu koda özgü kavramları görmeyi kolaylaştırır; örneğin iterator içindeki her öğenin geçmesi gereken filtreleme koşulu gibi.

Ancak iki uygulama gerçekten eşdeğer mi? Sezgisel varsayım, düşük seviyeli döngünün daha hızlı olacağı yönünde olabilir. Gelin performans konusunu konuşalım.

[impl-trait]: ch10-02-traits.html#traits-as-parameters
