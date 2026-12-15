## Generic Veri Türleri {#generic-data-types}

Generic'leri, fonksiyon imzaları veya struct'lar gibi öğeler için tanımlar oluşturmak üzere kullanırız; böylece bu tanımları birçok farklı somut veri türüyle kullanabiliriz. Önce generic'lerle fonksiyonların, struct'ların, enum'ların ve metotların nasıl tanımlanacağına bakalım. Ardından generic'lerin kod performansını nasıl etkilediğini ele alacağız.

### Fonksiyon Tanımlarında {#in-function-definitions}

Generic kullanan bir fonksiyon tanımlarken, generic'leri normalde parametrelerin ve dönüş değerinin veri türlerini belirteceğimiz yerde, fonksiyonun imzasına koyarız. Bunu yapmak kodumuzu daha esnek hale getirir ve kod tekrarını önlerken fonksiyonumuzu çağıranlara daha fazla işlevsellik sunar.

`largest` fonksiyonumuzla devam edelim: Listing 10-4, ikisi de bir slice içindeki en büyük değeri bulan iki fonksiyon gösterir. Ardından bunları generic kullanan tek bir fonksiyonda birleştireceğiz.

<Listing number="10-4" file-name="src/main.rs" caption="Yalnızca adları ve imzalarındaki türler bakımından farklılık gösteren iki fonksiyon">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-04/src/main.rs:here}}
```

</Listing>

`largest_i32` fonksiyonu, Listing 10-3'te çıkardığımız ve bir slice içindeki en büyük `i32` değerini bulan fonksiyondur. `largest_char` fonksiyonu ise bir slice içindeki en büyük `char` değerini bulur. Fonksiyon gövdeleri aynı koda sahiptir; bu nedenle tek bir fonksiyona bir generic tür parametresi ekleyerek tekrarı ortadan kaldıralım.

Yeni ve tek bir fonksiyondaki türleri parametreleştirmek için, tıpkı bir fonksiyonun değer parametrelerinde yaptığımız gibi, tür parametresini adlandırmamız gerekir. Tür parametresi adı olarak herhangi bir tanımlayıcı kullanabilirsiniz. Ancak `T` kullanacağız; çünkü Rust'ta tür parametresi adları geleneksel olarak kısadır, çoğunlukla tek bir harftir ve Rust'ın tür adlandırma geleneği UpperCamelCase'tir. _type_ sözcüğünün kısaltması olan `T`, çoğu Rust programcısının varsayılan tercihidir.

Bir parametreyi fonksiyonun gövdesinde kullandığımızda, derleyicinin bu adın ne anlama geldiğini bilmesi için parametre adını imzada bildirmemiz gerekir. Benzer şekilde, bir tür parametresi adını bir fonksiyon imzasında kullandığımızda, bu adı kullanmadan önce tür parametresi adını bildirmemiz gerekir. Generic `largest` fonksiyonunu tanımlamak için tür adı bildirimlerini fonksiyonun adı ile parametre listesi arasında, açılı ayraçların (`<>`) içine şöyle yerleştiririz:

```rust,ignore
fn largest<T>(list: &[T]) -> &T {
```

Bu tanımı “`largest` fonksiyonu bir `T` türü üzerinden generiktir.” şeklinde okuruz. Bu fonksiyonun, `T` türündeki değerlerden oluşan bir slice olan `list` adında bir parametresi vardır. `largest` fonksiyonu, aynı `T` türünden bir değere reference döndürecektir.

Listing 10-5, imzasında generic veri türünü kullanan birleştirilmiş `largest` fonksiyon tanımını gösterir. Listing ayrıca fonksiyonu `i32` değerlerinden oluşan bir slice ile ya da `char` değerleriyle nasıl çağırabileceğimizi de gösterir. Bu kodun henüz derlenmeyeceğini unutmayın.

<Listing number="10-5" file-name="src/main.rs" caption="Generic tür parametrelerini kullanan `largest` fonksiyonu; bu henüz derlenmez">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-05/src/main.rs}}
```

</Listing>

Bu kodu şu anda derlersek şu hatayı alırız:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-05/output.txt}}
```

Yardım metni, bir trait olan `std::cmp::PartialOrd` konusundan bahseder ve bir sonraki bölümde trait'lerden söz edeceğiz. Şimdilik şunu bilin: Bu hata, `largest` fonksiyonunun gövdesinin `T` olabilecek tüm olası türler için çalışmayacağını belirtir. Gövdede `T` türündeki değerleri karşılaştırmak istediğimizden, yalnızca değerleri sıralanabilen türleri kullanabiliriz. Karşılaştırmaları etkinleştirmek için standart kitaplıkta, türler üzerinde implement edebileceğiniz `std::cmp::PartialOrd` trait'i bulunur (bu trait hakkında daha fazlası için Ek C'ye bakın). Listing 10-5'i düzeltmek için yardım metninin önerisini izleyebilir ve `T` için geçerli türleri yalnızca `PartialOrd` implement edenlerle sınırlayabiliriz. O zaman listing derlenecektir; çünkü standart kitaplık hem `i32` hem de `char` üzerinde `PartialOrd` implement eder.

### Struct Tanımlarında {#in-struct-definitions}

Ayrıca, `<>` sözdizimini kullanarak struct'ları bir veya daha fazla alanda genel bir tür parametresi kullanacak şekilde tanımlayabiliriz. Listing 10-6, herhangi bir türde `x` ve `y` koordinat değerlerini tutan bir `Point<T>` struct'ı tanımlar.

<Listing number="10-6" file-name="src/main.rs" caption="`T` türünde `x` ve `y` değerlerini tutan bir `Point<T>` struct'ı">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-06/src/main.rs}}
```

</Listing>

Struct tanımlarında genel türleri kullanma sözdizimi, fonksiyon tanımlarında kullanılan sözdizimine benzer. İlk olarak, tür parametresinin adını struct'ın adından hemen sonra açılı parantez içinde bildiririz. Ardından, struct tanımında somut veri türleri belirteceğimiz yerde genel türü kullanırız.

`Point<T>`'yi tanımlamak için yalnızca tek bir genel tür kullandığımız için, bu tanımın `Point<T>` struct'ının bir `T` türü üzerinde genel olduğunu ve `x` ile `y` alanlarının _her ikisinin de_ aynı türde olduğunu, bu tür ne olursa olsun, söylediğini unutmayın. Listing 10-7'deki gibi farklı türlerde değerlere sahip bir `Point<T>` örneği oluşturursak kodumuz derlenmez.

<Listing number="10-7" file-name="src/main.rs" caption="`x` ve `y` alanları aynı türde olmalıdır çünkü ikisi de aynı genel veri türüne (`T`) sahiptir.">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-07/src/main.rs}}
```

</Listing>

Bu örnekte, `5` tamsayı değerini `x`'e atadığımızda, derleyiciye bu `Point<T>` örneği için genel `T` türünün bir tamsayı olacağını bildiririz. Ardından, `x` ile aynı türe sahip olacak şekilde tanımladığımız `y` için `4.0` belirttiğimizde, bunun gibi bir tür uyuşmazlığı hatası alırız:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-07/output.txt}}
```

`x` ve `y`'nin her ikisinin de genel olduğu ancak farklı türlerde olabildiği bir `Point` struct'ı tanımlamak için birden fazla genel tür parametresi kullanabiliriz. Örneğin, Listing 10-8'de `Point` tanımını, `x`'in `T` türünde ve `y`'nin `U` türünde olduğu `T` ve `U` türleri üzerinde genel olacak şekilde değiştiririz.

<Listing number="10-8" file-name="src/main.rs" caption="`x` ve `y`'nin farklı türlerde değerler olabilmesi için iki tür üzerinde genel bir `Point<T, U>`">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-08/src/main.rs}}
```

</Listing>

Artık gösterilen tüm `Point` örneklerine izin verilir! Bir tanımda istediğiniz kadar genel tür parametresi kullanabilirsiniz, ancak birkaç taneden fazlasını kullanmak kodunuzu okunması zor hale getirir. Kodunuzda çok sayıda genel türe ihtiyaç duyduğunuzu fark ederseniz, bu kodunuzun daha küçük parçalara yeniden yapılandırılması gerektiğine işaret edebilir.

### Enum Tanımlarında {#in-enum-definitions}

struct'larda yaptığımız gibi, enum'ları da variant'larında generic veri türlerini tutacak şekilde tanımlayabiliriz. Standart kütüphanenin sağladığı ve 6. Bölüm'de kullandığımız `Option<T>` enum'una bir kez daha bakalım:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Bu tanım artık size daha anlamlı gelmelidir. Görebileceğiniz gibi, `Option<T>` enum'u `T` türü üzerine generic'tir ve iki variant'a sahiptir: `T` türünde bir değer tutan `Some` ve herhangi bir değer tutmayan `None` variant'ı. `Option<T>` enum'unu kullanarak isteğe bağlı bir değerin soyut kavramını ifade edebiliriz ve `Option<T>` generic olduğundan, bu soyutlamayı isteğe bağlı değerin türü ne olursa olsun kullanabiliriz.

Enum'lar birden fazla generic tür de kullanabilir. 9. Bölüm'de kullandığımız `Result` enum'unun tanımı bir örnektir:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Result` enum'u `T` ve `E` olmak üzere iki tür üzerine generic'tir ve iki variant'a sahiptir: `T` türünde bir değer tutan `Ok` ve `E` türünde bir değer tutan `Err`. Bu tanım, başarılı olabilecek (bir tür `T` değeri döndüren) veya başarısız olabilecek (bir tür `E` hatası döndüren) bir işlemimiz olduğunda `Result` enum'unu kullanmayı kolaylaştırır. Aslında, Listing 9-3'te bir dosyayı açmak için kullandığımız şey budur; burada dosya başarıyla açıldığında `T`, `std::fs::File` türüyle dolduruldu ve dosyayı açarken sorunlar olduğunda `E`, `std::io::Error` türüyle dolduruldu.

Kodunuzda yalnızca tuttukları değerlerin türlerinde farklılık gösteren birden fazla struct veya enum tanımı içeren durumları fark ettiğinizde, bunun yerine generic türler kullanarak tekrardan kaçınabilirsiniz.

### Metot Tanımlarında {#in-method-definitions}

5. Bölüm'de yaptığımız gibi struct ve enum'lar üzerinde metotlar uygulayabilir ve tanımlarında generic türleri de kullanabiliriz. Listing 10-9, Listing 10-6'da tanımladığımız `Point<T>` struct'ını ve üzerinde uygulanmış `x` adlı bir metodu gösterir.

<Listing number="10-9" file-name="src/main.rs" caption="`Point<T>` struct'ı üzerinde, `T` türündeki `x` alanına bir reference döndüren `x` adlı bir metodu uygulama">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-09/src/main.rs}}
```

</Listing>

Burada `Point<T>` üzerinde, `x` alanındaki veriye bir reference döndüren `x` adlı bir metot tanımladık.

`T`'yi `impl`'den hemen sonra bildirmemiz gerektiğine dikkat edin; böylece `T`'yi `Point<T>` türü üzerinde metotlar uyguladığımızı belirtmek için kullanabiliriz. `T`'yi `impl`'den sonra generic bir tür olarak bildirerek Rust, `Point` içindeki açılı parantezlerde yer alan türün somut bir tür değil, generic bir tür olduğunu tanıyabilir. Bu generic parametre için struct tanımında bildirilen generic parametreden farklı bir ad seçebilirdik, ancak aynı adı kullanmak gelenekseldir. Generic bir tür bildiren bir `impl` içinde bir metot yazarsanız, bu metot, generic türün yerine hangi somut tür gelirse gelsin, türün her örneği üzerinde tanımlanmış olur.

Metotları tür üzerinde tanımlarken generic türlere kısıtlamalar da belirtebiliriz. Örneğin, herhangi bir generic türe sahip `Point<T>` örnekleri yerine yalnızca `Point<f32>` örnekleri üzerinde metotlar uygulayabiliriz. Listing 10-10'da somut `f32` türünü kullanıyoruz; bu, `impl`'den sonra herhangi bir tür bildirmediğimiz anlamına gelir.

<Listing number="10-10" file-name="src/main.rs" caption="Generic tür parametresi `T` için belirli bir somut türe sahip bir struct'a uygulanan bir `impl` bloğu">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-10/src/main.rs:here}}
```

</Listing>

Bu kod, `Point<f32>` türünün bir `distance_from_origin` metoduna sahip olacağı anlamına gelir; `T`'nin `f32` türünde olmadığı diğer `Point<T>` örneklerinde bu metot tanımlı olmayacaktır. Metot, noktamızın (0.0, 0.0) koordinatlarındaki noktadan ne kadar uzakta olduğunu ölçer ve yalnızca floating-point türlerinde bulunan matematiksel işlemleri kullanır.

Bir struct tanımındaki generic tür parametreleri, aynı struct'ın metot imzalarında kullandıklarınızla her zaman aynı değildir. Listing 10-11, örneği daha anlaşılır kılmak için `Point` struct'ı için `X1` ve `Y1`, `mixup` metot imzası için ise `X2` ve `Y2` generic türlerini kullanır. Metot, `x` değeri `self` `Point`'inden (türü `X1`) ve `y` değeri aktarılan `Point`'ten (türü `Y2`) alınan yeni bir `Point` örneği oluşturur.

<Listing number="10-11" file-name="src/main.rs" caption="Struct tanımındakinden farklı generic türler kullanan bir metot">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-11/src/main.rs}}
```

</Listing>

`main` içinde, `x` için `i32` (değeri `5`) ve `y` için `f64` (değeri `10.4`) olan bir `Point` tanımladık. `p2` değişkeni, `x` için bir string slice (değeri `"Hello"`) ve `y` için bir `char` (değeri `c`) olan bir `Point` struct'ıdır. `p1` üzerinde `p2` argümanıyla `mixup` çağırmak bize `p3` değerini verir; `x` değeri `p1`'den geldiği için bu değerin `x` alanı `i32` olacaktır. `p3` değişkeninin `y` alanı ise `y` değeri `p2`'den geldiği için `char` olacaktır. `println!` macro çağrısı `p3.x = 5, p3.y = c` yazdıracaktır.

Bu örneğin amacı, bazı generic parametrelerin `impl` ile ve bazılarının metot tanımıyla bildirildiği bir durumu göstermektir. Burada `X1` ve `Y1` generic parametreleri struct tanımıyla birlikte gittikleri için `impl`'den sonra bildirilmiştir. `X2` ve `Y2` generic parametreleri ise yalnızca metotla ilgili oldukları için `fn mixup`'tan sonra bildirilmiştir.

### Generic Kullanan Kodun Performansı {#performance-of-code-using-generics}

Generic tür parametreleri kullanıldığında bir çalışma zamanı maliyeti olup olmadığını merak ediyor olabilirsiniz. İyi haber şu ki generic türler kullanmak, programınızın somut türlerle olduğundan herhangi bir şekilde daha yavaş çalışmasına neden olmaz.

Rust bunu, generic kullanan kodun derleme zamanında monomorfizasyonunu gerçekleştirerek başarır. _Monomorfizasyon_, derlendiğinde kullanılan somut türleri doldurarak generic kodu belirli koda dönüştürme sürecidir. Bu süreçte derleyici, Listing 10-5'te generic fonksiyonu oluşturmak için kullandığımız adımların tam tersini yapar: Derleyici generic kodun çağrıldığı tüm yerlere bakar ve generic kodun çağrıldığı somut türler için kod üretir.

Bunun nasıl çalıştığına standart kütüphanenin generic `Option<T>` enum'unu kullanarak bakalım:

```rust
let integer = Some(5);
let float = Some(5.0);
```

Rust bu kodu derlediğinde monomorfizasyon gerçekleştirir. Bu süreçte derleyici `Option<T>` örneklerinde kullanılan değerleri okur ve iki tür `Option<T>` belirler: Biri `i32`, diğeri `f64`. Böylece `Option<T>`'nin generic tanımını `i32` ve `f64` için özelleşmiş iki tanıma genişletir ve böylece generic tanımı belirli olanlarla değiştirir.

Kodun monomorfize edilmiş hali aşağıdakine benzer (derleyici, burada açıklama amacıyla kullandığımızdan farklı adlar kullanır):

<Listing file-name="src/main.rs">

```rust
enum Option_i32 {
    Some(i32),
    None,
}

enum Option_f64 {
    Some(f64),
    None,
}

fn main() {
    let integer = Option_i32::Some(5);
    let float = Option_f64::Some(5.0);
}
```

</Listing>

Generic `Option<T>`, derleyici tarafından oluşturulan belirli tanımlarla değiştirilir. Rust generic kodu her örnekte türü belirten koda derlediği için generic kullanmanın çalışma zamanı maliyeti yoktur. Kod çalıştığında, her tanımı elle kopyalamış olsaydık nasıl davranacaksa tam olarak öyle davranır. Monomorfizasyon süreci, Rust'ın generic'lerini çalışma zamanında son derece verimli kılar.
