## Struct Kullanan Örnek Bir Program {#an-example-program-using-structs}

Struct'ları ne zaman kullanmak isteyebileceğimizi anlamak için bir dikdörtgenin alanını hesaplayan bir program yazalım. Önce tek tek değişkenler kullanarak başlayacak, ardından struct kullanana kadar programı yeniden düzenleyeceğiz.

Cargo ile _rectangles_ adında yeni bir binary proje oluşturalım. Bu proje, piksel cinsinden belirtilen bir dikdörtgenin genişliğini ve yüksekliğini alıp dikdörtgenin alanını hesaplayacak. Liste 5-8, projemizin _src/main.rs_ dosyasında bunu yapmanın bir yolunu gösteren kısa bir program içeriyor.

<Listing number="5-8" file-name="src/main.rs" caption="Ayrı genişlik ve yükseklik değişkenleriyle belirtilen bir dikdörtgenin alanını hesaplama">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-08/src/main.rs:all}}
```

</Listing>

Şimdi bu programı `cargo run` ile çalıştırın:

```console
{{#include ../listings/ch05-using-structs-to-structure-related-data/listing-05-08/output.txt}}
```

Bu kod, `area` fonksiyonunu her bir boyutla çağırarak dikdörtgenin alanını bulmayı başarır; ancak bu kodu daha anlaşılır ve okunabilir hale getirmek için yapabileceğimiz daha fazla şey var.

Bu koddaki sorun, `area` fonksiyonunun imzasında açıkça görülür:

```rust,ignore
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-08/src/main.rs:here}}
```

`area` fonksiyonunun tek bir dikdörtgenin alanını hesaplaması beklenir, ancak yazdığımız fonksiyonun iki parametresi vardır ve programımızın hiçbir yerinde bu parametrelerin birbiriyle ilişkili olduğu açık değildir. Genişlik ve yüksekliği birlikte gruplamak daha okunabilir ve daha yönetilebilir olurdu. Bunu yapmanın bir yolunu 3. Bölüm'ün [“Tuple Türü”][the-tuple-type]<!-- ignore --> kısmında zaten tartışmıştık: tuple kullanarak.

### Tuple'larla Yeniden Düzenleme {#refactoring-with-tuples}

Listing 5-9, programımızın tuple kullanan başka bir sürümünü gösteriyor.

<Listing number="5-9" file-name="src/main.rs" caption="Dikdörtgenin genişliğini ve yüksekliğini bir tuple ile belirtme">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-09/src/main.rs}}
```

</Listing>

Bir açıdan bu program daha iyidir. Tuple'lar biraz yapı eklememize izin verir ve artık yalnızca tek bir argüman aktarıyoruz. Ancak başka bir açıdan bu sürüm daha az nettir: Tuple'lar öğelerine ad vermez, bu yüzden tuple'ın parçalarına indeksle erişmemiz gerekir; bu da hesaplamamızı daha az belirgin hale getirir.

Genişlik ile yüksekliğin karıştırılması alan hesabı için sorun yaratmazdı, ama dikdörtgeni ekrana çizmek isteseydik bu önemli olurdu! `width` değerinin tuple indeksi `0`, `height` değerinin ise tuple indeksi `1` olduğunu akılda tutmamız gerekirdi. Başka biri bizim kodumuzu kullanacak olsa, bunu çözmesi ve akılda tutması çok daha zor olurdu. Verimizin anlamını kodumuzda aktarmadığımız için artık hata yapmak daha kolay.

<!-- Old headings. Do not remove or links may break. -->

<a id="refactoring-with-structs-adding-more-meaning"></a>

### Struct'lar ile Yeniden Düzenleme {#refactoring-with-structs}

Veriye etiketler ekleyerek anlam katmak için struct'ları kullanırız. Kullanmakta olduğumuz tuple'ı, hem bütünün hem de parçaların adlarını içeren bir struct'a dönüştürebiliriz; Listing 5-10'da gösterildiği gibi.

<Listing number="5-10" file-name="src/main.rs" caption="Bir `Rectangle` struct'ı tanımlama">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-10/src/main.rs}}
```

</Listing>

Burada bir struct tanımladık ve ona `Rectangle` adını verdik. Süslü parantezlerin içinde alanları `width` ve `height` olarak tanımladık; her ikisinin de türü `u32`. Ardından `main` içinde, genişliği `30` ve yüksekliği `50` olan belirli bir `Rectangle` instance'ı oluşturduk.

`area` fonksiyonumuz artık tek bir parametreyle tanımlı; bu parametreye `rectangle` adını verdik ve türü, bir `Rectangle` struct instance'ına yönelik değiştirilemez bir borrow. Bölüm 4'te de belirtildiği gibi, struct'ın sahipliğini almak yerine onu ödünç almak istiyoruz. Bu sayede `main` sahipliğini korur ve `rect1`'i kullanmaya devam edebilir; fonksiyon imzasında ve fonksiyonu çağırdığımız yerde `&` kullanmamızın nedeni de budur.

`area` fonksiyonu `Rectangle` instance'ının `width` ve `height` alanlarına erişir (ödünç alınmış bir struct instance'ının alanlarına erişmenin alan değerlerini taşımadığına dikkat edin; struct'ların ödünç alınmış hallerini sık sık görmenizin nedeni budur). `area` için fonksiyon imzamız artık tam olarak ne demek istediğimizi söylüyor: `Rectangle`'ın `width` ve `height` alanlarını kullanarak alanını hesapla. Bu, width ve height'ın birbiriyle ilişkili olduğunu iletir ve değerlere `0` ve `1` tuple indeks değerlerini kullanmak yerine açıklayıcı adlar verir. Bu, netlik açısından kazançlı bir durumdur.

<!-- Old headings. Do not remove or links may break. -->

<a id="adding-useful-functionality-with-derived-traits"></a>

### Türetilmiş Trait'lerle İşlevsellik Ekleme {#adding-functionality-with-derived-traits}

Programımızda hata ayıklarken bir `Rectangle` örneğini yazdırabilmek ve tüm alanlarının değerlerini görebilmek faydalı olurdu. Listing 5-11, önceki bölümlerde kullandığımız gibi [`println!` macro][println]<!-- ignore --> kullanmayı dener. Ancak bu çalışmayacaktır.

<Listing number="5-11" file-name="src/main.rs" caption="Bir `Rectangle` örneğini yazdırmayı deneme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-11/src/main.rs}}
```

</Listing>

Bu kodu derlediğimizde, şu temel mesajı içeren bir hata alırız:

```text
{{#include ../listings/ch05-using-structs-to-structure-related-data/listing-05-11/output.txt:3}}
```

`println!` macro'su birçok türde biçimlendirme yapabilir ve varsayılan olarak süslü parantezler `println!`'e `Display` olarak bilinen biçimlendirmeyi kullanmasını söyler: doğrudan son kullanıcı kullanımına yönelik çıktı. Şimdiye kadar gördüğümüz ilkel türler varsayılan olarak `Display`'i uygular, çünkü bir `1`'i veya başka herhangi bir ilkel türü kullanıcıya göstermek için isteyeceğiniz tek bir yol vardır. Ancak struct'larda, `println!`'in çıktıyı nasıl biçimlendirmesi gerektiği daha az açıktır, çünkü daha fazla görüntüleme olasılığı vardır: Virgül ister misiniz, istemez misiniz? Süslü parantezleri yazdırmak ister misiniz? Tüm alanlar gösterilmeli mi? Bu belirsizlik nedeniyle Rust ne istediğimizi tahmin etmeye çalışmaz ve struct'ların `println!` ile `{}` yer tutucusuyla kullanılabilecek sağlanmış bir `Display` uygulaması yoktur.

Hataları okumaya devam edersek, şu yardımcı notu buluruz:

```text
{{#include ../listings/ch05-using-structs-to-structure-related-data/listing-05-11/output.txt:9:10}}
```

Hadi deneyelim! `println!` macro çağrısı artık `println!("rect1 is {rect1:?}");` gibi görünecektir. Süslü parantezlerin içine `:?` belirtecini koymak, `println!`'e `Debug` adlı bir çıktı biçimi kullanmak istediğimizi söyler. `Debug` trait'i, kodumuzda hata ayıklarken değerini görebilmemiz için struct'ımızı geliştiriciler için faydalı bir şekilde yazdırmamızı sağlar.

Kodu bu değişiklikle derleyin. Tüh! Hâlâ bir hata alıyoruz:

```text
{{#include ../listings/ch05-using-structs-to-structure-related-data/output-only-01-debug/output.txt:3}}
```

Ama yine de derleyici bize yardımcı bir not verir:

```text
{{#include ../listings/ch05-using-structs-to-structure-related-data/output-only-01-debug/output.txt:9:10}}
```

Rust, hata ayıklama bilgilerini yazdırma işlevini _gerçekten de_ içerir, ancak bu işlevi struct'ımız için kullanılabilir hale getirmek için açıkça etkinleştirmemiz gerekir. Bunu yapmak için, Listing 5-12'de gösterildiği gibi, struct tanımından hemen önce dış attribute `#[derive(Debug)]` ekleriz.

<Listing number="5-12" file-name="src/main.rs" caption="`Debug` trait'ini türetmek için attribute ekleme ve `Rectangle` örneğini debug biçimlendirmesi kullanarak yazdırma">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-12/src/main.rs}}
```

</Listing>

Şimdi programı çalıştırdığımızda hiçbir hata almayız ve şu çıktıyı görürüz:

```console
{{#include ../listings/ch05-using-structs-to-structure-related-data/listing-05-12/output.txt}}
```

Güzel! En hoş çıktı değil, ancak bu örneğin tüm alanlarının değerlerini gösterir; bu da hata ayıklama sırasında kesinlikle yardımcı olur. Daha büyük struct'larımız olduğunda, okunması biraz daha kolay bir çıktıya sahip olmak faydalıdır; bu durumlarda `println!` string'inde `{:?}` yerine `{:#?}` kullanabiliriz. Bu örnekte, `{:#?}` stilini kullanmak şu çıktıyı verecektir:

```console
{{#include ../listings/ch05-using-structs-to-structure-related-data/output-only-02-pretty-debug/output.txt}}
```

Bir değeri `Debug` biçimini kullanarak yazdırmanın başka bir yolu, bir ifadenin sahipliğini alan (bir reference alan `println!`'in aksine), kodunuzda o `dbg!` macro çağrısının gerçekleştiği dosya ve satır numarasını, ifadenin sonuç değeriyle birlikte yazdıran ve değerin sahipliğini geri döndüren [`dbg!` macro][dbg]<!-- ignore --> kullanmaktır.

> Not: `dbg!` macro'sunu çağırmak, standart çıktı konsol akışına (`stdout`) yazdıran `println!`'in aksine, standart hata konsol akışına (`stderr`) yazdırır. `stderr` ve `stdout` hakkında daha fazlasını 12. Bölüm'deki [“Hataları Standart Hataya Yönlendirme” bölümünde][err]<!-- ignore --> anlatacağız.

`width` alanına atanan değerle ve `rect1` içindeki tüm struct'ın değeriyle ilgilendiğimiz bir örnek:

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-05-dbg-macro/src/main.rs}}
```

`dbg!`'i `30 * scale` ifadesinin etrafına koyabiliriz ve `dbg!` ifadenin değerinin sahipliğini geri döndürdüğü için `width` alanı, orada `dbg!` çağrısı yokmuş gibi aynı değeri alacaktır. `dbg!`'in `rect1`'in sahipliğini almasını istemiyoruz, bu yüzden bir sonraki çağrıda `rect1`'e bir reference kullanıyoruz. Bu örneğin çıktısı şöyle görünür:

```console
{{#include ../listings/ch05-using-structs-to-structure-related-data/no-listing-05-dbg-macro/output.txt}}
```

Çıktının ilk kısmının, `30 * scale` ifadesinde hata ayıkladığımız _src/main.rs_ dosyasının 10. satırından geldiğini ve bunun sonuç değerinin `60` olduğunu görebiliriz (tamsayılar için uygulanan `Debug` biçimlendirmesi yalnızca değerlerini yazdırmaktır). _src/main.rs_ dosyasının 14. satırındaki `dbg!` çağrısı, `Rectangle` struct'ı olan `&rect1`'in değerini verir. Bu çıktı, `Rectangle` türünün hoş `Debug` biçimlendirmesini kullanır. Kodunuzun ne yaptığını anlamaya çalışırken `dbg!` macro'su gerçekten çok yardımcı olabilir!

`Debug` trait'ine ek olarak Rust, özel türlerimize faydalı davranışlar ekleyebilen `derive` attribute'uyla kullanmamız için bize bir dizi trait sağlamıştır. Bu trait'ler ve davranışları [Ek C][app-c]<!--
ignore -->'de listelenmiştir. Bu trait'leri özel davranışlarla nasıl implement edeceğimizi ve ayrıca kendi trait'lerinizi nasıl oluşturacağınızı 10. Bölüm'de ele alacağız. `derive` dışında da birçok attribute vardır; daha fazla bilgi için [Rust Reference'ın “Attributes” bölümüne][attributes] bakın.

`area` fonksiyonumuz çok özeldir: Yalnızca dikdörtgenlerin alanını hesaplar. Bu davranışı `Rectangle` struct'ımıza daha sıkı bağlamak faydalı olurdu çünkü başka herhangi bir türle çalışmayacaktır. Bu kodu, `area` fonksiyonunu `Rectangle` türümüzde tanımlı bir `area` method'una dönüştürerek nasıl yeniden düzenlemeye devam edebileceğimize bakalım.

[the-tuple-type]: ch03-02-data-types.html#the-tuple-type
[app-c]: appendix-03-derivable-traits.md
[println]: ../std/macro.println.html
[dbg]: ../std/macro.dbg.html
[err]: ch12-06-writing-to-stderr-instead-of-stdout.html
[attributes]: ../reference/attributes.html
