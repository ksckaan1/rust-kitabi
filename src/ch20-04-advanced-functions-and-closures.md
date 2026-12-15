## İleri Düzey Fonksiyonlar ve Closure'lar {#advanced-functions-and-closures}

Bu bölüm, fonksiyon işaretçileri ve closure döndürme de dahil olmak üzere fonksiyonlar ve closure'larla ilgili bazı ileri düzey özellikleri inceler.

### Fonksiyon İşaretçileri {#function-pointers}

Closure'ları fonksiyonlara nasıl aktaracağımızı konuşmuştuk; normal fonksiyonları da fonksiyonlara aktarabilirsiniz! Bu teknik, yeni bir closure tanımlamak yerine önceden tanımladığınız bir fonksiyonu aktarmak istediğinizde kullanışlıdır. Fonksiyonlar `fn` türüne (küçük _f_ ile) zorlanır; `Fn` closure trait'iyle karıştırılmamalıdır. `fn` türüne _fonksiyon işaretçisi_ denir. Fonksiyonları fonksiyon işaretçileriyle aktarmak, fonksiyonları diğer fonksiyonlara argüman olarak kullanmanıza olanak tanır.

Bir parametrenin fonksiyon işaretçisi olduğunu belirtme sözdizimi, Listing 20-28'de gösterildiği gibi closure'larınkine benzer; burada parametresine 1 ekleyen `add_one` adlı bir fonksiyon tanımladık. `do_twice` fonksiyonu iki parametre alır: `i32` parametresi alıp `i32` döndüren herhangi bir fonksiyona işaretçi olan bir fonksiyon işaretçisi ve bir `i32` değeri. `do_twice` fonksiyonu `f` fonksiyonunu iki kez çağırır, ona `arg` değerini aktarır, ardından iki fonksiyon çağrısı sonucunu birbirine ekler. `main` fonksiyonu, `do_twice`'ı `add_one` ve `5` argümanlarıyla çağırır.

<Listing number="20-28" file-name="src/main.rs" caption="Bir argüman olarak fonksiyon işaretçisini kabul etmek için `fn` türünü kullanma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-28/src/main.rs}}
```

</Listing>

Bu kod `The answer is: 12` yazdırır. `do_twice` içindeki `f` parametresinin, `i32` türünde bir parametre alıp `i32` döndüren bir `fn` olduğunu belirtiriz. Ardından `do_twice`'ın gövdesinde `f`'yi çağırabiliriz. `main` içinde, `do_twice`'a ilk argüman olarak `add_one` fonksiyon adını aktarabiliriz.

Closure'ların aksine, `fn` bir trait değil bir türdür; bu nedenle `fn`'i, `Fn` trait'lerinden birini trait bound olarak kullanan bir generic tür parametresi tanımlamak yerine doğrudan parametre türü olarak belirtiriz.

Fonksiyon işaretçileri üç closure trait'inin tamamını (`Fn`, `FnMut` ve `FnOnce`) implement eder; bu da bir fonksiyon işaretçisini her zaman closure bekleyen bir fonksiyona argüman olarak aktarabileceğiniz anlamına gelir. Fonksiyonlarınızın hem fonksiyonları hem de closure'ları kabul edebilmesi için fonksiyonları bir generic tür ve closure trait'lerinden biriyle yazmak en iyisidir.

Bununla birlikte, yalnızca `fn`'i kabul edip closure'ları kabul etmek istemeyeceğiniz bir örnek, closure'lara sahip olmayan harici kodla arayüz oluştururken ortaya çıkar: C fonksiyonları fonksiyonları argüman olarak kabul edebilir, ancak C'de closure yoktur.

Satır içinde tanımlanmış bir closure ya da adlandırılmış bir fonksiyonu kullanabileceğiniz bir örnek olarak, standart kütüphanedeki `Iterator` trait'i tarafından sağlanan `map` metodunun bir kullanımına bakalım. Bir sayı vector'ünü string vector'üne dönüştürmek için `map` metodunu kullanmak üzere, Listing 20-29'daki gibi bir closure kullanabiliriz.

<Listing number="20-29" caption="Sayıları string'lere dönüştürmek için `map` metoduyla bir closure kullanma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-29/src/main.rs:here}}
```

</Listing>

Ya da closure yerine `map`'e argüman olarak bir fonksiyonu adlandırabiliriz. Listing 20-30 bunun nasıl görüneceğini gösterir.

<Listing number="20-30" caption="Sayıları string'lere dönüştürmek için `map` metoduyla `String::to_string` fonksiyonunu kullanma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-30/src/main.rs:here}}
```

</Listing>

`to_string` adında birden fazla fonksiyon bulunduğundan, [“İleri Düzey Trait'ler”][advanced-traits]<!-- ignore --> bölümünde konuştuğumuz tam nitelikli sözdizimini kullanmamız gerektiğine dikkat edin.

Burada, standart kütüphanenin `Display` implement eden her tür için implement ettiği `ToString` trait'inde tanımlanan `to_string` fonksiyonunu kullanıyoruz.

Bölüm 6'daki [“Enum Değerleri”][enum-values]<!-- ignore --> bölümünden hatırlayın: tanımladığımız her enum variant'ının adı aynı zamanda bir başlatıcı fonksiyon haline gelir. Bu başlatıcı fonksiyonları closure trait'lerini implement eden fonksiyon işaretçileri olarak kullanabiliriz; bu da Listing 20-31'de görüldüğü gibi başlatıcı fonksiyonları closure alan metotlara argüman olarak belirtebileceğimiz anlamına gelir.

<Listing number="20-31" caption="Sayılardan bir `Status` örneği oluşturmak için `map` metoduyla bir enum başlatıcısı kullanma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-31/src/main.rs:here}}
```

</Listing>

Burada, `Status::Value`'nun başlatıcı fonksiyonunu kullanarak, `map`'in çağrıldığı aralıktaki her `u32` değeri için `Status::Value` örnekleri oluştururuz. Bazı insanlar bu stili, bazıları ise closure kullanmayı tercih eder. Aynı koda derlenirler, bu yüzden size daha net olan stili kullanın.

### Closure'ları Döndürmek {#returning-closures}

Closure'lar trait'lerle temsil edilir; bu da closure'ları doğrudan döndüremeyeceğiniz anlamına gelir. Bir trait döndürmek isteyebileceğiniz çoğu durumda, bunun yerine trait'i implement eden somut türü fonksiyonun dönüş değeri olarak kullanabilirsiniz. Ancak closure'larla bunu genellikle yapamazsınız çünkü döndürülebilir somut bir türleri yoktur; örneğin, closure kapsamından herhangi bir değer yakalıyorsa, dönüş türü olarak fonksiyon işaretçisi `fn` kullanmanıza izin verilmez.

Bunun yerine, genellikle 10. Bölüm'de öğrendiğimiz `impl Trait` sözdizimini kullanırsınız. `Fn`, `FnOnce` ve `FnMut` kullanarak herhangi bir fonksiyon türünü döndürebilirsiniz. Örneğin, Listing 20-32'deki kod sorunsuz derlenecektir.

<Listing number="20-32" caption="`impl Trait` sözdizimini kullanarak bir fonksiyondan closure döndürme">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-32/src/lib.rs}}
```

</Listing>

Ancak, 13. Bölüm'deki [“Closure Türlerini Çıkarsama ve Açıklama”][closure-types]<!-- ignore --> kısmında belirttiğimiz gibi, her closure aynı zamanda kendine özgü ayrı bir türdür. Aynı imzaya sahip ancak farklı implementasyonlara sahip birden fazla fonksiyonla çalışmanız gerekiyorsa, onlar için bir trait object kullanmanız gerekir. Listing 20-33'te gösterilene benzer bir kod yazarsanız ne olacağını düşünün.

<Listing file-name="src/main.rs" number="20-33" caption="`impl Fn` türleri döndüren fonksiyonlarla tanımlanan closure'lardan oluşan bir `Vec<T>` oluşturma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-33/src/main.rs}}
```

</Listing>

Burada her ikisi de `impl Fn(i32) -> i32` döndüren `returns_closure` ve `returns_initialized_closure` olmak üzere iki fonksiyonumuz var. Döndürdükleri closure'ların aynı trait'i implement etseler bile farklı olduklarına dikkat edin. Bunu derlemeye çalışırsak, Rust bunun çalışmayacağını bize bildirir:

```text
{{#include ../listings/ch20-advanced-features/listing-20-33/output.txt}}
```

Hata mesajı bize, bir `impl Trait` döndürdüğümüzde Rust'ın benzersiz bir _opaque type_ oluşturduğunu söyler; bu, Rust'ın bizim için oluşturduğu şeyin ayrıntılarını göremediğimiz ve Rust'ın kendimiz yazmak için üreteceği türü tahmin edemediğimiz bir türdür. Dolayısıyla, bu fonksiyonlar aynı trait'i, `Fn(i32) -> i32`'yi implement eden closure'lar döndürse bile, Rust'ın her biri için ürettiği opaque türler farklıdır. (Bu, 17. Bölüm'de [“`Pin` Türü ve `Unpin` Trait'i”][future-types]<!-- ignore --> bölümünde gördüğümüz gibi, farklı async bloklar aynı çıktı türüne sahip olsalar bile Rust'ın onlar için farklı somut türler üretmesine benzer.) Bu sorunun bir çözümünü artık birkaç kez gördük: Listing 20-34'te olduğu gibi bir trait object kullanabiliriz.

<Listing number="20-34" caption="Aynı türe sahip olmaları için `Box<dyn Fn>` döndüren fonksiyonlarla tanımlanan closure'lardan oluşan bir `Vec<T>` oluşturma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-34/src/main.rs:here}}
```

</Listing>

Bu kod sorunsuz derlenecektir. Trait object'ler hakkında daha fazla bilgi için 18. Bölüm'deki [“Paylaşılan Davranışı Soyutlamak İçin Trait Object'leri Kullanma”][trait-objects]<!-- ignore --> bölümüne başvurun.

Şimdi macro'lara bakalım!

[advanced-traits]: ch20-02-advanced-traits.html#advanced-traits
[enum-values]: ch06-01-defining-an-enum.html#enum-values
[closure-types]: ch13-01-closures.html#closure-type-inference-and-annotation
[future-types]: ch17-03-more-futures.html
[trait-objects]: ch18-02-trait-objects.html
