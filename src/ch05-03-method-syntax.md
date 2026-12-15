## Metotlar {#methods}

Metotlar fonksiyonlara benzer: Onları `fn` anahtar kelimesi ve bir adla bildiririz, parametreleri ve bir dönüş değeri olabilir ve başka bir yerden çağrıldıklarında çalışan bir miktar kod içerirler. Fonksiyonlardan farklı olarak metotlar bir struct'ın (veya sırasıyla [6. Bölüm][enums]<!-- ignore --> ve [18. Bölüm][trait-objects]<!-- ignore -->'de ele aldığımız bir enum'un ya da trait object'in) bağlamı içinde tanımlanır ve ilk parametreleri her zaman, metodun üzerinde çağrıldığı struct örneğini temsil eden `self`'tir.

<!-- Old headings. Do not remove or links may break. -->

<a id="defining-methods"></a>

### Metot Sözdizimi {#method-syntax}

Şimdi parametre olarak bir `Rectangle` örneği alan `area` fonksiyonunu değiştirelim ve bunun yerine `Rectangle` struct'ı üzerinde tanımlanmış bir `area` metodu yapalım; Listing 5-13'te gösterildiği gibi.

<Listing number="5-13" file-name="src/main.rs" caption="`Rectangle` struct'ı üzerinde bir `area` metodu tanımlama">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-13/src/main.rs}}
```

</Listing>

Fonksiyonu `Rectangle` bağlamı içinde tanımlamak için `Rectangle` için bir `impl` (implementation) bloğu başlatırız. Bu `impl` bloğunun içindeki her şey `Rectangle` türüyle ilişkilendirilecektir. Ardından `area` fonksiyonunu `impl` süslü parantezlerinin içine taşır ve ilk (ve bu durumda tek) parametreyi hem imzada hem de gövdenin her yerinde `self` olacak şekilde değiştiririz. `main` içinde `area` fonksiyonunu çağırıp `rect1`'i bağımsız değişken olarak geçtiğimiz yerde, bunun yerine `Rectangle` örneğimiz üzerinde `area` metodunu çağırmak için _metot sözdizimini_ kullanabiliriz. Metot sözdizimi bir örneğin ardından gelir: Bir nokta, ardından metot adı, parantezler ve varsa bağımsız değişkenleri ekleriz.

`area` imzasında `rectangle: &Rectangle` yerine `&self` kullanırız. `&self` aslında `self: &Self`'in kısaltmasıdır. Bir `impl` bloğu içinde `Self` türü, `impl` bloğunun hangi tür için olduysa o türün diğer adıdır. Metotların ilk parametreleri olarak `Self` türünde `self` adlı bir parametreye sahip olması gerekir; bu yüzden Rust ilk parametre konumunda yalnızca `self` adını kullanarak bunu kısaltmanıza izin verir. Bu metodun `Self` örneğini ödünç aldığını belirtmek için `self` kısaltmasının önüne hâlâ `&` koymamız gerektiğine dikkat edin; tıpkı `rectangle: &Rectangle`'ta yaptığımız gibi. Metotlar herhangi bir parametrede olduğu gibi `self`'in sahipliğini alabilir, `self`'i burada yaptığımız gibi değiştirilemez olarak ödünç alabilir veya `self`'i değiştirilebilir olarak ödünç alabilir.

Burada `&self`'i seçmemizin nedeni, fonksiyon sürümünde `&Rectangle` kullanmamızın nedeniyle aynıdır: Sahipliği almak istemiyoruz ve yalnızca struct içindeki veriyi okumak istiyoruz, ona yazmak değil. Metodun yaptığı işin bir parçası olarak metodun üzerinde çağrıldığı örneği değiştirmek isteseydik ilk parametre olarak `&mut self` kullanırdık. İlk parametre olarak yalnızca `self` kullanarak örneğin sahipliğini alan bir metoda sahip olmak nadirdir; bu teknik genellikle metot `self`'i başka bir şeye dönüştürdüğünde ve dönüşümden sonra çağıranın özgün örneği kullanmasını engellemek istediğinizde kullanılır.

Metotları fonksiyonlar yerine kullanmanın, metot sözdizimi sağlamanın ve her metodun imzasında `self` türünü tekrarlamak zorunda kalmamanın yanı sıra asıl nedeni düzenlemedir. Bir türün örneğiyle yapabildiğimiz her şeyi, kodumuzun gelecekteki kullanıcılarının `Rectangle`'ın yeteneklerini sunduğumuz kütüphanenin çeşitli yerlerinde aramasını sağlamak yerine tek bir `impl` bloğunda toplamış oluruz.

Bir metoda struct'ın alanlarından biriyle aynı adı vermeyi seçebileceğimize dikkat edin. Örneğin `Rectangle` üzerinde `width` adlı bir metot da tanımlayabiliriz:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-06-method-field-interaction/src/main.rs:here}}
```

</Listing>

Burada, örneğin `width` alanındaki değer `0`'dan büyükse `true`, değer `0` ise `false` döndürmesini sağlayacak şekilde `width` metodunu tanımlamayı seçiyoruz: Aynı ada sahip bir metodun içindeki bir alanı herhangi bir amaçla kullanabiliriz. `main` içinde `rect1.width`'i parantezlerle izlediğimizde Rust `width` metodunu kastettiğimizi bilir. Parantez kullanmadığımızda Rust `width` alanını kastettiğimizi bilir.

Sıklıkla, ama her zaman değil, bir metoda bir alanla aynı adı verdiğimizde onun yalnızca alandaki değeri döndürmesini ve başka bir şey yapmamasını isteriz. Bu tür metotlara _getter_ denir ve Rust, bazı diğer dillerde olduğu gibi struct alanları için bunları otomatik olarak uygulamaz. Getter'lar kullanışlıdır çünkü alanı private, metodu ise public yapabilir ve böylece türün public API'sinin bir parçası olarak o alana salt okunur erişim sağlayabilirsiniz. Public ve private'ın ne olduğunu ve bir alanı ya da metodu public veya private olarak nasıl işaretleyeceğinizi [7. Bölüm][public]<!-- ignore -->'de ele alacağız.

> ### `->` Operatörü Nerede? {#wheres-the---operator}
>
> C ve C++'ta metotları çağırmak için iki farklı operatör kullanılır: Nesne üzerinde doğrudan bir metot çağırıyorsanız `.`, nesneye işaret eden bir pointer üzerinde metodu çağırıyorsanız ve önce pointer'ın dereference edilmesi gerekiyorsa `->` kullanırsınız. Başka bir deyişle, `object` bir pointer'sa `object->something()` ifadesi `(*object).something()` ifadesine benzer.
>
> Rust'ın `->` operatörünün bir karşılığı yoktur; bunun yerine Rust'ın _otomatik referanslama ve dereferanslama_ adlı bir özelliği vardır. Metot çağırmak, Rust'ta bu davranışa sahip olan az sayıdaki yerden biridir.
>
> Şöyle çalışır: `object.something()` ile bir metot çağırdığınızda Rust, `object`'in metodun imzasıyla eşleşmesi için otomatik olarak `&`, `&mut` veya `*` ekler. Başka bir deyişle, aşağıdakiler aynıdır:
>
> <!-- CAN'T EXTRACT SEE BUG https://github.com/rust-lang/mdBook/issues/1127 -->
>
> ```rust
> # #[derive(Debug,Copy,Clone)]
> # struct Point {
> #     x: f64,
> #     y: f64,
> # }
> #
> # impl Point {
> #    fn distance(&self, other: &Point) -> f64 {
> #        let x_squared = f64::powi(other.x - self.x, 2);
> #        let y_squared = f64::powi(other.y - self.y, 2);
> #
> #        f64::sqrt(x_squared + y_squared)
> #    }
> # }
> # let p1 = Point { x: 0.0, y: 0.0 };
> # let p2 = Point { x: 5.0, y: 6.5 };
> p1.distance(&p2);
> (&p1).distance(&p2);
> ```
>
> İlki çok daha temiz görünüyor. Bu otomatik referanslama davranışı, metotların net bir alıcısı—`self`'in türü—olması nedeniyle çalışır. Bir metodun alıcısı ve adı verildiğinde Rust, metodun veriyi okuduğunu (`&self`), değiştirdiğini (`&mut self`) mi yoksa tükettiğini (`self`) mi kesin olarak anlayabilir. Rust'ın metot alıcıları için ödünç almayı örtük hale getirmesi, sahipliği pratikte ergonomik kılmanın büyük bir parçasıdır.

### Daha Fazla Parametreli Metotlar {#methods-with-more-parameters}

`Rectangle` struct'ına ikinci bir metot ekleyerek metot kullanımını pratik edelim. Bu sefer bir `Rectangle` örneğinin başka bir `Rectangle` örneğini parametre almasını ve ikinci `Rectangle` `self` (ilk `Rectangle`) içine tamamen sığıyorsa `true`, aksi halde `false` döndürmesini istiyoruz. Yani, `can_hold` metodunu tanımladığımızda Listing 5-14'te gösterilen programı yazabilmek istiyoruz.

<Listing number="5-14" file-name="src/main.rs" caption="Henüz yazılmamış `can_hold` metodunu kullanmak">

```rust,ignore
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-14/src/main.rs}}
```

</Listing>

Beklenen çıktı aşağıdaki gibi olacaktır, çünkü `rect2`'nin her iki boyutu da `rect1`'in boyutlarından küçüktür, ancak `rect3` `rect1`'den daha geniştir:

```text
Can rect1 hold rect2? true
Can rect1 hold rect3? false
```

Bir metot tanımlamak istediğimizi biliyoruz, dolayısıyla metot `impl Rectangle` bloğunun içinde olacaktır. Metodun adı `can_hold` olacak ve parametre olarak başka bir `Rectangle`'ın değiştirilemez ödüncünü alacaktır. Metodu çağıran koda bakarak parametrenin türünün ne olacağını anlayabiliriz: `rect1.can_hold(&rect2)` çağrısı, `Rectangle` örneği olan `rect2`'ye değiştirilemez bir ödünç olan `&rect2`'yi geçirir. Bu mantıklıdır, çünkü `rect2`'yi yalnızca okumamız gerekir (yazmak isteseydik değiştirilebilir bir ödünç almamız gerekirdi) ve `can_hold` metodunu çağırdıktan sonra tekrar kullanabilmek için `rect2`'nin sahipliğinin `main`'de kalmasını isteriz. `can_hold` metodunun dönüş değeri bir Boolean olacak ve uygulama, `self`'in genişlik ve yüksekliğinin diğer `Rectangle`'ın sırasıyla genişlik ve yüksekliğinden büyük olup olmadığını kontrol edecektir. Yeni `can_hold` metodunu, Listing 5-15'te gösterildiği gibi Listing 5-13'teki `impl` bloğuna ekleyelim.

<Listing number="5-15" file-name="src/main.rs" caption="Başka bir `Rectangle` örneğini parametre olarak alan `can_hold` metodunu `Rectangle` üzerinde uygulamak">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-15/src/main.rs:here}}
```

</Listing>

Bu kodu Listing 5-14'teki `main` fonksiyonuyla çalıştırdığımızda istediğimiz çıktıyı alırız. Metotlar, `self` parametresinden sonra imzaya eklediğimiz birden fazla parametre alabilir ve bu parametreler fonksiyonlardaki parametreler gibi çalışır.

### İlişkili Fonksiyonlar {#associated-functions}

Bir `impl` bloğu içinde tanımlanan tüm fonksiyonlara _ilişkili fonksiyonlar_
denir, çünkü `impl` sonrasında adı geçen türle ilişkilidirler. İlk parametresi
`self` olmayan (ve dolayısıyla metot olmayan) ilişkili fonksiyonlar
tanımlayabiliriz, çünkü bu fonksiyonların üzerinde çalışmak için türün bir
örneğine ihtiyacı yoktur. Bunun gibi bir fonksiyonu zaten kullandık: `String`
türünde tanımlı olan `String::from` fonksiyonu.

Metot olmayan ilişkili fonksiyonlar genellikle struct'ın yeni bir örneğini
döndürecek yapıcılar için kullanılır. Bunlara sıklıkla `new` adı verilir, ancak
`new` özel bir isim değildir ve dile gömülü değildir. Örneğin, tek bir boyut
parametresi alan ve bu parametreyi hem genişlik hem de yükseklik olarak kullanan
`square` adında bir ilişkili fonksiyon sağlamayı seçebiliriz; böylece aynı değeri
iki kez belirtmek yerine kare bir `Rectangle` oluşturmak daha kolay olur:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-03-associated-functions/src/main.rs:here}}
```

Dönüş türündeki ve fonksiyonun gövdesindeki `Self` anahtar kelimeleri, `impl`
anahtar kelimesinden sonra görünen türün takma adlarıdır; bu durumda bu tür
`Rectangle`'tır.

Bu ilişkili fonksiyonu çağırmak için struct adıyla `::` sözdizimini kullanırız;
`let sq = Rectangle::square(3);` bunun bir örneğidir. Bu fonksiyon struct'ın ad
alanı içine yerleştirilir: `::` sözdizimi hem ilişkili fonksiyonlar hem de
modüller tarafından oluşturulan ad alanları için kullanılır. Modülleri [Bölüm
7][modules]<!-- ignore -->'de tartışacağız.

### Birden Fazla `impl` Bloğu {#multiple-impl-blocks}

Her struct'ın birden fazla `impl` bloğuna sahip olmasına izin verilir. Örneğin, Liste
5-15, her bir metodu kendi `impl` bloğunda bulunan Liste 5-16'da gösterilen kodla
eşdeğerdir.

<Listing number="5-16" caption="Liste 5-15'in birden fazla `impl` bloğu kullanılarak yeniden yazılması">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-16/src/main.rs:here}}
```

</Listing>

Burada bu metotları birden fazla `impl` bloğuna ayırmanın bir nedeni yoktur,
ancak bu geçerli bir sözdizimidir. Birden fazla `impl` bloğunun yararlı olduğu bir
durumu, generic türleri ve trait'leri ele aldığımız Bölüm 10'da göreceğiz.

## Özet {#summary}

Struct'lar, alanınız için anlamlı olan özel türler oluşturmanıza olanak tanır.
Struct'ları kullanarak, birbiriyle ilişkili veri parçalarını birbirine bağlı
tutabilir ve kodunuzu anlaşılır kılmak için her parçayı adlandırabilirsiniz.
`impl` bloklarında, türünüzle ilişkili fonksiyonlar tanımlayabilirsiniz ve metotlar,
struct'larınızın örneklerinin sahip olduğu davranışı belirtmenize olanak tanıyan
bir tür ilişkili fonksiyondur.

Ancak struct'lar özel türler oluşturmanın tek yolu değildir: Alet çantanıza bir
araç daha eklemek için Rust'ın enum özelliğine dönelim.

[enums]: ch06-00-enums.html
[trait-objects]: ch18-02-trait-objects.md
[public]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html#exposing-paths-with-the-pub-keyword
[modules]: ch07-02-defining-modules-to-control-scope-and-privacy.html
