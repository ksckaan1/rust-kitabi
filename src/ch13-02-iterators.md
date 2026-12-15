## Iterator'lar ile Bir Dizi Öğeyi İşleme {#processing-a-series-of-items-with-iterators}

Iterator deseni, bir öğe dizisi üzerinde sırayla bazı görevleri gerçekleştirmenizi sağlar. Bir iterator, her öğe üzerinde yineleme mantığından ve dizinin ne zaman sona erdiğini belirlemekten sorumludur. Iterator'ları kullandığınızda, bu mantığı kendiniz yeniden uygulamak zorunda kalmazsınız.

Rust'ta iterator'lar _lazy_'dir; yani iterator'ı tüketen ve onu kullanıp bitiren metotları çağırana kadar hiçbir etkileri yoktur. Örneğin, Listing 13-10'daki kod, `Vec<T>` üzerinde tanımlı `iter` metodunu çağırarak `v1` vektöründeki öğeler üzerinde bir iterator oluşturur. Bu kod tek başına yararlı hiçbir şey yapmaz.

<Listing number="13-10" file-name="src/main.rs" caption="Bir iterator oluşturma">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-10/src/main.rs:here}}
```

</Listing>

Iterator `v1_iter` değişkeninde saklanır. Bir iterator oluşturduktan sonra onu çeşitli şekillerde kullanabiliriz. Listing 3-5'te, bir diziyi `for` döngüsü kullanarak yinelemiş ve öğelerinin her biri üzerinde bir miktar kod çalıştırmıştık. Kaputun altında bu, örtük olarak bir iterator oluşturup sonra onu tüketiyordu; ancak bunun tam olarak nasıl çalıştığını şimdiye kadar ayrıntılı olarak ele almamıştık.

Listing 13-11'deki örnekte, iterator'ın oluşturulmasını `for` döngüsündeki kullanımından ayırıyoruz. `for` döngüsü `v1_iter` içindeki iterator ile çağrıldığında, iterator'daki her öğe döngünün bir yinelemesinde kullanılır ve bu da her değeri yazdırır.

<Listing number="13-11" file-name="src/main.rs" caption="Bir `for` döngüsünde iterator kullanma">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-11/src/main.rs:here}}
```

</Listing>

Standart kütüphaneleri tarafından sağlanan iterator'ları olmayan dillerde, bu aynı işlevselliği büyük olasılıkla bir değişkeni 0 indeksinden başlatıp, bir değer elde etmek için vektörde indeksleme amacıyla o değişkeni kullanarak ve vektördeki toplam öğe sayısına ulaşana kadar döngü içinde değişkenin değerini artırarak yazardınız.

Iterator'lar tüm bu mantığı sizin için halleder ve bozma ihtimaliniz olan tekrar eden kodu azaltır. Iterator'lar, yalnızca vektörler gibi indeksleyebildiğiniz veri yapılarıyla değil, birçok farklı türde diziyle aynı mantığı kullanma esnekliği verir. Iterator'ların bunu nasıl yaptığını inceleyelim.

### `Iterator` Trait'i ve `next` Metodu {#the-iterator-trait-and-the-next-method}

Tüm iterator'lar, standart kütüphanede tanımlanan `Iterator` adlı bir trait'i implement eder. Trait'in tanımı şöyle görünür:

```rust
pub trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;

    // varsayılan implementasyonlara sahip metotlar atlandı
}
```

Bu tanımın bazı yeni sözdizimleri kullandığına dikkat edin: bu trait'e bir associated type tanımlayan `type Item` ve `Self::Item`. Associated type'ları 20. Bölüm'de derinlemesine konuşacağız. Şimdilik bilmeniz gereken tek şey, bu kodun `Iterator` trait'ini implement etmenin bir `Item` türü de tanımlamanızı gerektirdiğini ve bu `Item` türünün `next` metodunun dönüş türünde kullanıldığını söylediğidir. Başka bir deyişle, `Item` türü iterator'dan döndürülen tür olacaktır.

`Iterator` trait'i, implement edenlerden yalnızca bir metot tanımlamasını ister: iterator'ın her seferinde bir öğesini `Some` içine sararak döndüren ve iterasyon bittiğinde `None` döndüren `next` metodu.

`next` metodunu iterator'lar üzerinde doğrudan çağırabiliriz; Listing 13-12, vektörden oluşturulan iterator üzerinde `next`'e yapılan tekrarlı çağrıların hangi değerleri döndürdüğünü gösterir.

<Listing number="13-12" file-name="src/lib.rs" caption="Bir iterator üzerinde `next` metodunu çağırma">

```rust,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-12/src/lib.rs:here}}
```

</Listing>

`v1_iter`'ı mutable yapmamız gerektiğine dikkat edin: Bir iterator üzerinde `next` metodunu çağırmak, iterator'ın dizide nerede olduğunu takip etmek için kullandığı iç durumu değiştirir. Başka bir deyişle, bu kod iterator'ı _tüketir_, yani kullanıp bitirir. `next`'e yapılan her çağrı iterator'dan bir öğeyi yer. `for` döngüsü kullandığımızda `v1_iter`'ı mutable yapmamıza gerek yoktu, çünkü döngü `v1_iter`'ın sahipliğini almış ve onu arka planda mutable hale getirmişti.

Ayrıca `next` çağrılarından elde ettiğimiz değerlerin, vektördeki değerlere yönelik değiştirilemez reference'lar olduğuna da dikkat edin. `iter` metodu, değiştirilemez reference'lar üzerinde bir iterator üretir. `v1`'in sahipliğini alan ve sahiplik kazanılmış değerleri döndüren bir iterator oluşturmak istiyorsak, `iter` yerine `into_iter` çağırabiliriz. Benzer şekilde, değiştirilebilir reference'lar üzerinde iterasyon yapmak istiyorsak, `iter` yerine `iter_mut` çağırabiliriz.

### Iterator'ı Tüketen Metotlar {#methods-that-consume-the-iterator}

`Iterator` trait'i, standart kütüphane tarafından sağlanan varsayılan implementasyonlara sahip bir dizi farklı metoda sahiptir; bu metotlar hakkında bilgi edinmek için standart kütüphane API dokümantasyonunda `Iterator` trait'ine bakabilirsiniz. Bu metotlardan bazıları tanımlarında `next` metodunu çağırır; bu nedenle `Iterator` trait'ini implement ederken `next` metodunu implement etmeniz gerekir.

`next` metodunu çağıran metotlara _tüketen adaptörler_ denir, çünkü bunları çağırmak iterator'ı tüketir. Bir örnek, iterator'ın sahipliğini alan ve `next` metodunu tekrar tekrar çağırarak öğeler arasında yineleyen, böylece iterator'ı tüketen `sum` metodudur. Yineleme sırasında her öğeyi bir toplama ekler ve yineleme tamamlandığında toplamı döndürür. Listing 13-13, `sum` metodunun kullanımını gösteren bir test içerir.

<Listing number="13-13" file-name="src/lib.rs" caption="Iterator'daki tüm öğelerin toplamını almak için `sum` metodunu çağırma">

```rust,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-13/src/lib.rs:here}}
```

</Listing>

`sum` çağrısından sonra `v1_iter`'ı kullanmamıza izin verilmez, çünkü `sum` üzerinde çağrıldığı iterator'ın sahipliğini alır.

### Başka Iterator Üreten Metotlar {#methods-that-produce-other-iterators}

_Iterator adapter’ları_, `Iterator` trait’i üzerinde tanımlanan ve iterator’ı tüketmeyen metotlardır. Bunun yerine, orijinal iterator’ın bazı yönlerini değiştirerek farklı iterator’lar üretirler.

Listing 13-14, bir closure alan ve öğeler üzerinde iterasyon yapılırken bu closure’ı her öğe için çağıran iterator adapter metodu `map`’in çağrılmasına bir örnek gösterir. `map` metodu, değiştirilmiş öğeleri üreten yeni bir iterator döndürür. Buradaki closure, vector’deki her öğenin 1 artırılacağı yeni bir iterator oluşturur.

<Listing number="13-14" file-name="src/main.rs" caption="Yeni bir iterator oluşturmak için iterator adapter’ı `map`’in çağrılması">

```rust,not_desired_behavior
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-14/src/main.rs:here}}
```

</Listing>

Ancak bu kod bir uyarı üretir:

```console
{{#include ../listings/ch13-functional-features/listing-13-14/output.txt}}
```

Listing 13-14’teki kod hiçbir şey yapmaz; belirttiğimiz closure hiçbir zaman çağrılmaz. Uyarı bize bunun nedenini hatırlatır: Iterator adapter’ları tembeldir ve burada iterator’ı tüketmemiz gerekir.

Bu uyarıyı düzeltmek ve iterator’ı tüketmek için, Listing 12-1’de `env::args` ile kullandığımız `collect` metodunu kullanacağız. Bu metot iterator’ı tüketir ve elde edilen değerleri bir koleksiyon veri türünde toplar.

Listing 13-15’te, `map` çağrısından dönen iterator üzerinde iterasyon yapmanın sonuçlarını bir vector’de topluyoruz. Bu vector, orijinal vector’deki her öğenin 1 artırılmış halini içerecektir.

<Listing number="13-15" file-name="src/main.rs" caption="Yeni bir iterator oluşturmak için `map` metodunu, ardından yeni iterator’ı tüketip bir vector oluşturmak için `collect` metodunu çağırma">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-15/src/main.rs:here}}
```

</Listing>

`map` bir closure aldığı için her öğe üzerinde gerçekleştirmek istediğimiz herhangi bir işlemi belirtebiliriz. Bu, closure’ların `Iterator` trait’inin sağladığı iterasyon davranışını yeniden kullanırken bazı davranışları nasıl özelleştirmenize izin verdiğine dair harika bir örnektir.

Karmaşık işlemleri okunaklı bir biçimde gerçekleştirmek için iterator adapter’larına yapılan birden fazla çağrıyı zincirleyebilirsiniz. Ancak tüm iterator’lar tembel olduğundan, iterator adapter’larına yapılan çağrılardan sonuç almak için tüketen adapter metotlarından birini çağırmanız gerekir.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-closures-that-capture-their-environment"></a>

### Ortamlarını Yakalayan Closure'lar {#closures-that-capture-their-environment}

Birçok iterator adaptörü closure'ları argüman olarak alır ve genellikle iterator adaptörlerine argüman olarak belirteceğimiz closure'lar, ortamlarını yakalayan closure'lar olur.

Bu örnekte, bir closure alan `filter` metodunu kullanacağız. Closure iterator'dan bir öğe alır ve bir `bool` döndürür. Closure `true` döndürürse, değer `filter` tarafından üretilen iterator'a dahil edilir. Closure `false` döndürürse, değer dahil edilmez.

Listing 13-16'da, ortamından `shoe_size` değişkenini yakalayan bir closure ile `filter` kullanarak bir `Shoe` struct örneği koleksiyonu üzerinde iterasyon yapıyoruz. Yalnızca belirtilen boyuttaki ayakkabıları döndürecektir.

<Listing number="13-16" file-name="src/lib.rs" caption="`shoe_size` değişkenini yakalayan bir closure ile `filter` metodunun kullanılması">

```rust,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-16/src/lib.rs}}
```

</Listing>

`shoes_in_size` fonksiyonu, bir ayakkabı vektörünün sahipliğini ve bir ayakkabı boyutunu parametre olarak alır. Yalnızca belirtilen boyuttaki ayakkabıları içeren bir vektör döndürür.

`shoes_in_size` gövdesinde, vektörün sahipliğini alan bir iterator oluşturmak için `into_iter` çağırıyoruz. Ardından, o iterator'ı yalnızca closure'ın `true` döndürdüğü öğeleri içeren yeni bir iterator'a uyarlamak için `filter` çağırıyoruz.

Closure, ortamdan `shoe_size` parametresini yakalar ve değeri her ayakkabının boyutuyla karşılaştırarak yalnızca belirtilen boyuttaki ayakkabıları tutar. Son olarak, `collect` çağırmak, uyarlanmış iterator tarafından döndürülen değerleri fonksiyon tarafından döndürülen bir vektörde toplar.

Test, `shoes_in_size` çağırdığımızda yalnızca belirttiğimiz değerle aynı boyuttaki ayakkabıları geri aldığımızı gösterir.
