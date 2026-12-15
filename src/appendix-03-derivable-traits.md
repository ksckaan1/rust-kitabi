## Ek C: Türetilebilen Trait'ler {#appendix-c-derivable-traits}

Kitabın çeşitli yerlerinde, bir struct veya enum tanımına uygulayabileceğiniz `derive` attribute'undan söz ettik. `derive` attribute'u, `derive` sözdizimiyle işaretlediğiniz tür üzerinde, kendi varsayılan implementasyonuna sahip bir trait'i implement edecek kod üretir.

Bu ekte, standart kütüphanede `derive` ile kullanabileceğiniz tüm trait'lerin bir başvuru listesini sunuyoruz. Her bölüm şunları ele alır:

- Bu trait'i derive etmenin hangi operatörlere ve metotlara olanak sağlayacağı
- `derive` tarafından sağlanan trait implementasyonunun ne yaptığı
- Trait'i implement etmenin tür hakkında ne anlama geldiği
- Trait'i implement etmeye izin verilen veya verilmeyen koşullar
- Trait'i gerektiren işlem örnekleri

`derive` attribute'unun sunduğundan farklı bir davranış istiyorsanız, bunları elle nasıl implement edeceğinize dair ayrıntılar için her trait'in [standart kütüphane dokümantasyonuna](../std/index.html)<!-- ignore --> başvurun.

Burada listelenen trait'ler, standart kütüphanede tanımlanmış olup türlerinizde `derive` kullanılarak implement edilebilen tek trait'lerdir. Standart kütüphanede tanımlanan diğer trait'lerin makul bir varsayılan davranışı yoktur; bu nedenle bunları, başarmaya çalıştığınız şeye uygun düşen biçimde implement etmek size kalır.

Derive edilemeyen bir trait örneği, son kullanıcılar için biçimlendirmeyi yöneten `Display`'tir. Bir türü son kullanıcıya göstermenin uygun yolunu her zaman düşünmelisiniz. Son kullanıcının türün hangi bölümlerini görmesine izin verilmelidir? Hangi bölümleri onlar için anlamlı olur? Verinin hangi biçimi onlar için en anlamlı olur? Rust derleyicisi bu anlayışa sahip değildir; bu yüzden sizin için uygun bir varsayılan davranış sağlayamaz.

Bu ekte sunulan türetilebilir trait'ler listesi kapsamlı değildir: Kütüphaneler kendi trait'leri için `derive` implement edebilir; bu da `derive` ile kullanabileceğiniz trait'ler listesini gerçekten ucu açık hale getirir. `derive` implement etmek, 20. Bölüm'deki [“Özel `derive` Macro'ları”][custom-derive-macros]<!-- ignore --> bölümünde ele alınan prosedürel macro kullanmayı içerir.

### Programcı Çıktısı için `Debug` {#debug-for-programmer-output}

`Debug` trait'i, format string'lerde debug biçimlendirmesini etkinleştirir; bunu `{}` yer tutucularının içine `:?` ekleyerek belirtirsiniz.

`Debug` trait'i, hata ayıklama amacıyla bir türün örneklerini yazdırmanıza olanak tanır; böylece siz ve türünüzü kullanan diğer programcılar, programın yürütülmesi sırasında belirli bir noktada bir örneği inceleyebilirsiniz.

`Debug` trait'i, örneğin `assert_eq!` macro'sunun kullanımında gereklidir. Bu macro, eşitlik doğrulaması başarısız olursa argüman olarak verilen örneklerin değerlerini yazdırır; böylece programcılar iki örneğin neden eşit olmadığını görebilir.

### Eşitlik Karşılaştırmaları için `PartialEq` ve `Eq` {#partialeq-and-eq-for-equality-comparisons}

`PartialEq` trait'i, bir türün örneklerini eşitlik açısından karşılaştırmanıza olanak tanır ve `==` ile `!=` operatörlerinin kullanılmasını sağlar.

`PartialEq` türetmek `eq` metodunu uygular. `PartialEq` struct'lar üzerinde türetildiğinde, iki örnek yalnızca _tüm_ alanları eşitse eşittir; _herhangi_ bir alanı eşit değilse örnekler eşit değildir. enum'lar üzerinde türetildiğinde ise her varyant kendisine eşittir ve diğer varyantlara eşit değildir.

`PartialEq` trait'i, örneğin bir türün iki örneğini eşitlik açısından karşılaştırabilmesi gereken `assert_eq!` macro'sunun kullanımında gereklidir.

`Eq` trait'inin hiç metodu yoktur. Amacı, işaretlenen türün her değeri için bu değerin kendisine eşit olduğunu belirtmektir. `Eq` trait'i yalnızca `PartialEq`'ı da uygulayan türlere uygulanabilir; ancak `PartialEq`'ı uygulayan tüm türler `Eq`'ı uygulayamaz. Bunun bir örneği kayan noktalı sayı türleridir: Kayan noktalı sayıların uygulaması, sayı olmayan (`NaN`) değerinin iki örneğinin birbirine eşit olmadığını belirtir.

`Eq` trait'inin gerekli olduğu bir örnek, `HashMap<K, V>` içindeki anahtarlardır; çünkü bu sayede `HashMap<K, V>` iki anahtarın aynı olup olmadığını anlayabilir.

### Sıralama Karşılaştırmaları için `PartialOrd` ve `Ord` {#partialord-and-ord-for-ordering-comparisons}

`PartialOrd` trait'i, bir türün örneklerini sıralama amacıyla karşılaştırmanıza olanak tanır. `PartialOrd`'u implement eden bir tür, `<`, `>`, `<=` ve `>=` operatörleriyle kullanılabilir. `PartialOrd` trait'ini yalnızca `PartialEq`'yi de implement eden türlere uygulayabilirsiniz.

`PartialOrd` türetmek `partial_cmp` metodunu implement eder; bu metod, verilen değerler bir sıralama oluşturmadığında `None` olacak bir `Option<Ordering>` döndürür. O türün değerlerinin çoğu karşılaştırılabilse bile sıralama oluşturmayan bir değer örneği, `NaN` kayan noktalı değeridir. `partial_cmp`'i herhangi bir kayan noktalı sayı ve `NaN` kayan noktalı değeriyle çağırmak `None` döndürür.

struct'larda türetildiğinde, `PartialOrd` iki örneği, her alandaki değeri alanların struct tanımında göründüğü sırayla karşılaştırarak karşılaştırır. enum'larda türetildiğinde ise enum tanımında daha önce bildirilen varyantlar, daha sonra listelenen varyantlardan daha küçük kabul edilir.

`PartialOrd` trait'i, örneğin bir aralık ifadesiyle belirtilen aralıkta rastgele bir değer üreten `rand` crate'indeki `gen_range` metodu için gereklidir.

`Ord` trait'i, ek açıklama yapılan türün herhangi iki değeri için geçerli bir sıralamanın var olacağını bilmenizi sağlar. `Ord` trait'i, geçerli bir sıralama her zaman mümkün olacağından `Option<Ordering>` yerine `Ordering` döndüren `cmp` metodunu implement eder. `Ord` trait'ini yalnızca `PartialOrd` ve `Eq`'yi de implement eden türlere uygulayabilirsiniz (`Eq` ise `PartialEq` gerektirir). struct'larda ve enum'larda türetildiğinde, `cmp` `PartialOrd` ile türetilmiş `partial_cmp` implementasyonuyla aynı şekilde davranır.

`Ord`'un gerektiği bir örnek, verileri değerlerin sıralama düzenine göre depolayan bir veri yapısı olan `BTreeSet<T>` içinde değerlerin saklanmasıdır.

### Değerleri Çoğaltmak için `Clone` ve `Copy` {#clone-and-copy-for-duplicating-values}

`Clone` trait'i, bir değerin açıkça derin bir kopyasını oluşturmanıza olanak tanır ve çoğaltma süreci rastgele kod çalıştırmayı ve heap verilerini kopyalamayı içerebilir. `Clone` hakkında daha fazla bilgi için 4. Bölüm'deki [“Değişkenler ve Clone ile Etkileşen Veriler”][variables-and-data-interacting-with-clone]<!-- ignore --> bölümüne bakın.

`Clone` türetmek `clone` metodunu uygular; bu metot tüm tür için uygulandığında türün her bir parçasında `clone` çağırır. Bu, `Clone` türetebilmek için türdeki tüm alanların veya değerlerin de `Clone` uygulaması gerektiği anlamına gelir.

`Clone`'a ihtiyaç duyulan bir örnek, bir slice üzerinde `to_vec` metodunu çağırmaktır. Slice, içerdiği tür örneklerine sahip değildir, ancak `to_vec`'ten döndürülen vektörün kendi örneklerine sahip olması gerekir; bu nedenle `to_vec` her bir öğede `clone` çağırır. Dolayısıyla slice'ta saklanan tür `Clone` uygulamalıdır.

`Copy` trait'i, bir değeri yalnızca stack'te saklanan bitleri kopyalayarak çoğaltmanıza olanak tanır; rastgele kod gerekmez. `Copy` hakkında daha fazla bilgi için 4. Bölüm'deki [“Yalnızca Stack'te Bulunan Veriler: Copy”][stack-only-data-copy]<!-- ignore --> bölümüne bakın.

`Copy` trait'i, programcıların bu metotları aşırı yüklemesini ve rastgele kod çalıştırılmadığı varsayımını ihlal etmesini önlemek için hiçbir metot tanımlamaz. Böylece tüm programcılar bir değerin kopyalanmasının çok hızlı olacağını varsayabilir.

Parçalarının tümü `Copy` uygulayan herhangi bir türde `Copy` türetebilirsiniz. `Copy` uygulayan bir tür aynı zamanda `Clone` da uygulamalıdır, çünkü `Copy` uygulayan bir türün `Copy` ile aynı görevi yapan önemsiz bir `Clone` uygulaması vardır.

`Copy` trait'i nadiren gerekir; `Copy` uygulayan türler için optimizasyonlar mevcuttur, yani `clone` çağırmanız gerekmez, bu da kodu daha öz hale getirir.

`Copy` ile mümkün olan her şeyi `Clone` ile de başarabilirsiniz, ancak kod daha yavaş olabilir veya bazı yerlerde `clone` kullanmanız gerekebilir.

### Değeri Sabit Boyutlu Bir Değere Eşlemek için `Hash` {#hash-for-mapping-a-value-to-a-value-of-fixed-size}

`Hash` trait'i, keyfi boyuttaki bir türün örneğini alıp bir hash fonksiyonu kullanarak bu örneği sabit boyutlu bir değere eşlemenize olanak tanır. `Hash` türetmek `hash` metodunu uygular. `hash` metodunun türetilmiş uygulaması, türün her bir parçası üzerinde `hash` çağırmanın sonucunu birleştirir; bu da `Hash` türetmek için tüm alanların veya değerlerin de `Hash` uygulaması gerektiği anlamına gelir.

`Hash`'in gerekli olduğu bir örnek, verileri verimli şekilde depolamak için anahtarları bir `HashMap<K, V>` içinde saklamaktır.

### Varsayılan Değerler için `Default` {#default-for-default-values}

`Default` trait'i, bir tür için varsayılan değer oluşturmanıza olanak tanır. `Default` türetmek `default` fonksiyonunu uygular. `default` fonksiyonunun türetilmiş uygulaması, türün her bir parçası üzerinde `default` fonksiyonunu çağırır; bu da `Default` türetmek için türdeki tüm alanların veya değerlerin de `Default` uygulaması gerektiği anlamına gelir.

`Default::default` fonksiyonu, Bölüm 5'teki [“Diğer Örneklerden Struct Update Sözdizimiyle Örnek Oluşturma”][creating-instances-from-other-instances-with-struct-update-syntax]<!--
ignore --> bölümünde ele alınan struct update sözdizimi ile birlikte yaygın olarak kullanılır. Bir struct'ın birkaç alanını özelleştirebilir, ardından `..Default::default()` kullanarak kalan alanlar için varsayılan bir değer ayarlayıp kullanabilirsiniz.

Örneğin `Option<T>` örneklerinde `unwrap_or_default` metodunu kullandığınızda `Default` trait'i gereklidir. `Option<T>` `None` ise `unwrap_or_default` metodu, `Option<T>` içinde saklanan `T` türü için `Default::default` sonucunu döndürür.

[creating-instances-from-other-instances-with-struct-update-syntax]: ch05-01-defining-structs.html#creating-instances-from-other-instances-with-struct-update-syntax
[stack-only-data-copy]: ch04-01-what-is-ownership.html#stack-only-data-copy
[variables-and-data-interacting-with-clone]: ch04-01-what-is-ownership.html#variables-and-data-interacting-with-clone
[custom-derive-macros]: ch20-05-macros.html#custom-derive-macros
