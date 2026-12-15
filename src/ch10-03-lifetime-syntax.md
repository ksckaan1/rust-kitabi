## Reference'ları Lifetime'larla Doğrulama {#validating-references-with-lifetimes}

Lifetime'lar, hâlihazırda kullanmakta olduğumuz başka bir generic türüdür. Bir türün istediğimiz davranışı sergilemesini sağlamak yerine lifetime'lar, reference'ların ihtiyaç duyduğumuz süre boyunca geçerli olmasını sağlar.

4. Bölüm'deki [“Reference'lar ve Ödünç Alma”][references-and-borrowing]<!-- ignore --> bölümünde değinmediğimiz bir ayrıntı, Rust'taki her reference'ın bir lifetime'a sahip olmasıdır; bu da o reference'ın geçerli olduğu kapsamdır. Çoğu zaman lifetime'lar örtük ve çıkarımsaldır, tıpkı çoğu zaman türlerin çıkarımsal olması gibi. Türleri yalnızca birden fazla türün mümkün olduğu durumlarda annotate etmemiz gerekir. Benzer şekilde, reference'ların lifetime'ları birkaç farklı biçimde ilişkilendirilebildiğinde lifetime'ları annotate etmemiz gerekir. Rust, runtime'da kullanılan gerçek reference'ların kesinlikle geçerli olacağından emin olmak için bu ilişkileri generic lifetime parametreleriyle annotate etmemizi şart koşar.

Lifetime'ları annotate etmek, diğer çoğu programlama dilinde bulunmayan bir kavramdır bile, dolayısıyla bu size yabancı gelecek. Bu bölümde lifetime'ları tümüyle ele almayacak olsak da, kavrama alışabilmeniz için lifetime sözdizimiyle karşılaşabileceğiniz yaygın durumları tartışacağız.

<!-- Old headings. Do not remove or links may break. -->

<a id="preventing-dangling-references-with-lifetimes"></a>

### Sarkan Referanslar {#dangling-references}

Lifetime'ların temel amacı, sarkan referansları önlemektir; izin verilmiş olsalardı bu referanslar, bir programın amaçladığı veriden farklı bir veriye referans vermesine yol açardı. Dış kapsam ve iç kapsam barındıran Listing 10-16'daki programı ele alalım.

<Listing number="10-16" caption="Değeri kapsamın dışına çıkmış bir referansı kullanma girişimi">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-16/src/main.rs}}
```

</Listing>

> Not: Listing 10-16, 10-17 ve 10-23'teki örnekler, değişkenleri başlangıç değeri vermeden tanımlar; bu nedenle değişken adı dış kapsamda var olur. İlk bakışta bu, Rust'ın null değerlere sahip olmamasıyla çelişiyor gibi görünebilir. Ancak bir değişkeni değer vermeden önce kullanmaya çalışırsak, bir derleme zamanı hatası alırız; bu da Rust'ın gerçekten de null değerlere izin vermediğini gösterir.

Dış kapsam, başlangıç değeri olmayan `r` adlı bir değişken tanımlar; iç kapsam ise başlangıç değeri `5` olan `x` adlı bir değişken tanımlar. İç kapsamın içinde, `r`'nin değerini `x`'e bir referans olarak atamaya çalışırız. Sonra iç kapsam sona erer ve `r`'deki değeri yazdırmaya çalışırız. Bu kod derlenmez, çünkü `r`'nin referans verdiği değer, biz onu kullanmaya çalışmadan önce kapsamın dışına çıkmıştır. İşte hata mesajı:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-16/output.txt}}
```

Hata mesajı, `x` değişkeninin “yeterince uzun yaşamadığını” söyler. Bunun nedeni, iç kapsam 7. satırda sona erdiğinde `x`'in kapsam dışına çıkacak olmasıdır. Ancak `r` dış kapsam için hâlâ geçerlidir; kapsamı daha büyük olduğundan, onun “daha uzun yaşadığını” söyleriz. Rust bu kodun çalışmasına izin verseydi, `r` `x` kapsam dışına çıktığında serbest bırakılan belleğe referans verecekti ve `r` ile yapmaya çalıştığımız hiçbir şey doğru çalışmayacaktı. Peki Rust bu kodun geçersiz olduğunu nasıl belirler? Bir ödünç alma denetleyicisi kullanır.

### Borrow Checker {#the-borrow-checker}

Rust derleyicisi, tüm ödünç almaların geçerli olup olmadığını belirlemek için kapsamları karşılaştıran bir _borrow checker_'a sahiptir. Listing 10-17, Listing 10-16'daki kodun aynısını, ancak değişkenlerin lifetime'larını gösteren açıklamalarla birlikte gösterir.

<Listing number="10-17" caption="`r` ve `x`'in lifetime'larının sırasıyla `'a` ve `'b` olarak adlandırılmış açıklamaları">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-17/src/main.rs}}
```

</Listing>

Burada, `r`'nin lifetime'ını `'a` ile ve `x`'in lifetime'ını `'b` ile açıkladık. Gördüğünüz gibi, içteki `'b` bloğu, dıştaki `'a` lifetime bloğundan çok daha küçüktür. Derleme zamanında Rust iki lifetime'ın boyutunu karşılaştırır ve `r`'nin `'a` lifetime'ına sahip olduğunu, ancak `'b` lifetime'ına sahip bir belleğe referans verdiğini görür. Program reddedilir çünkü `'b`, `'a`'dan daha kısadır: Referansın hedefi, referans kadar uzun yaşamaz.

Listing 10-18, sarkan bir referans (dangling reference) olmayacak şekilde kodu düzeltir ve kod herhangi bir hata olmadan derlenir.

<Listing number="10-18" caption="Verilerin lifetime'ı referanstan daha uzun olduğu için geçerli bir referans">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-18/src/main.rs}}
```

</Listing>

Burada `x`, bu durumda `'a`'dan daha büyük olan `'b` lifetime'ına sahiptir. Bu, `r`'nin `x`'e referans verebileceği anlamına gelir; çünkü Rust, `r` içindeki referansın `x` geçerli olduğu sürece her zaman geçerli olacağını bilir.

Artık referansların lifetime'larının nerede olduğunu ve Rust'ın referansların her zaman geçerli olmasını sağlamak için lifetime'ları nasıl analiz ettiğini bildiğinize göre, fonksiyon parametrelerinde ve dönüş değerlerinde generic lifetime'ları inceleyelim.

### Fonksiyonlarda Generic Lifetime'lar {#generic-lifetimes-in-functions}

İki string slice'ından daha uzun olanını döndüren bir fonksiyon yazacağız. Bu fonksiyon iki string slice alacak ve tek bir string slice döndürecek. `longest` fonksiyonunu uyguladıktan sonra, Listing 10-19'daki kod `The longest string is abcd` yazdırmalıdır.

<Listing number="10-19" file-name="src/main.rs" caption="İki string slice arasından daha uzun olanını bulmak için `longest` fonksiyonunu çağıran bir `main` fonksiyonu">

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-19/src/main.rs}}
```

</Listing>

Fonksiyonun string'ler yerine reference olan string slice'ları almasını istediğimize dikkat edin; çünkü `longest` fonksiyonunun parametrelerinin sahipliğini almasını istemiyoruz. Listing 10-19'da kullandığımız parametrelerin neden istediğimiz parametreler olduğuna dair daha fazla tartışma için Bölüm 4'teki [“Parametre Olarak String Slice'ları”][string-slices-as-parameters]<!-- ignore --> bölümüne bakın.

`longest` fonksiyonunu Listing 10-20'de gösterildiği gibi uygulamaya çalışırsak, derlenmeyecektir.

<Listing number="10-20" file-name="src/main.rs" caption="İki string slice'dan daha uzun olanını döndüren ancak henüz derlenmeyen bir `longest` fonksiyonu uygulaması">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-20/src/main.rs:here}}
```

</Listing>

Bunun yerine, lifetime'lardan bahseden aşağıdaki hatayı alırız:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-20/output.txt}}
```

Yardım metni, dönüş türünün üzerinde bir generic lifetime parametresine ihtiyaç duyduğunu ortaya koyar; çünkü Rust, döndürülen reference'ın `x`'e mi yoksa `y`'ye mi işaret ettiğini söyleyemez. Aslında biz de bilmiyoruz; çünkü bu fonksiyonun gövdesindeki `if` bloğu `x`'e bir reference döndürürken `else` bloğu `y`'ye bir reference döndürür!

Bu fonksiyonu tanımlarken bu fonksiyona aktarılacak somut değerleri bilmeyiz, dolayısıyla `if` durumunun mu yoksa `else` durumunun mu yürütüleceğini bilmeyiz. Ayrıca aktarılacak reference'ların somut lifetime'larını da bilmeyiz; bu yüzden döndürdüğümüz reference'ın her zaman geçerli olup olmayacağını belirlemek için Listing 10-17 ve 10-18'de yaptığımız gibi kapsamlara bakamayız. Borrow checker da bunu belirleyemez; çünkü `x` ve `y`'nin lifetime'larının dönüş değerinin lifetime'ıyla nasıl ilişkili olduğunu bilmez. Bu hatayı düzeltmek için, borrow checker'ın analizini yapabilmesi amacıyla reference'lar arasındaki ilişkiyi tanımlayan generic lifetime parametreleri ekleyeceğiz.

### Lifetime Açıklama Sözdizimi {#lifetime-annotation-syntax}

Lifetime açıklamaları, referansların ne kadar süre yaşadığını değiştirmez. Bunun yerine, lifetime'ları etkilemeden birden fazla referansın lifetime'ları arasındaki ilişkileri tanımlarlar. Tıpkı fonksiyonların imza generic bir tür parametresi belirttiğinde herhangi bir türü kabul edebilmesi gibi, fonksiyonlar da generic bir lifetime parametresi belirterek herhangi bir lifetime'a sahip referansları kabul edebilir.

Lifetime açıklamaları biraz sıra dışı bir sözdizimine sahiptir: Lifetime parametrelerinin adları bir kesme işaretiyle (`'`) başlamalıdır ve generic türler gibi genellikle tamamen küçük harfli ve çok kısadır. Çoğu kişi ilk lifetime açıklaması için `'a` adını kullanır. Lifetime parametre açıklamalarını bir referansın `&` işaretinden sonra, açıklamayı referansın türünden ayırmak için bir boşluk kullanarak yerleştiririz.

İşte bazı örnekler—lifetime parametresi olmayan bir `i32` referansı, `'a` adlı bir lifetime parametresine sahip bir `i32` referansı ve yine `'a` lifetime'ına sahip bir `i32` mutable referansı:

```rust,ignore
&i32        // bir referans
&'a i32     // açık lifetime içeren bir referans
&'a mut i32 // açık lifetime içeren bir mutable referans
```

Tek başına bir lifetime açıklaması pek bir anlam taşımaz, çünkü açıklamalar Rust'a birden fazla referansın generic lifetime parametrelerinin birbiriyle nasıl ilişkili olduğunu anlatmak içindir. `longest` fonksiyonu bağlamında lifetime açıklamalarının birbiriyle nasıl ilişkili olduğunu inceleyelim.

<!-- Old headings. Do not remove or links may break. -->

<a id="lifetime-annotations-in-function-signatures"></a>

### Fonksiyon İmzalarında {#in-function-signatures}

Fonksiyon imzalarında lifetime ek açıklamalarını kullanmak için, generic tür parametrelerinde yaptığımız gibi, generic lifetime parametrelerini fonksiyon adı ile parametre listesi arasındaki açılı parantezlerin içinde bildirmemiz gerekir.

İmzanın şu kısıtı ifade etmesini istiyoruz: Döndürülen reference, her iki parametre de geçerli olduğu sürece geçerli olacaktır. Parametrelerin lifetime'ları ile dönüş değeri arasındaki ilişki budur. Lifetime'a `'a` adını verip Listing 10-21'de gösterildiği gibi her reference'a ekleyeceğiz.

<Listing number="10-21" file-name="src/main.rs" caption="İmzadaki tüm reference'ların aynı `'a` lifetime'ına sahip olması gerektiğini belirten `longest` fonksiyon tanımı">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-21/src/main.rs:here}}
```

</Listing>

Bu kod, Listing 10-19'daki `main` fonksiyonuyla birlikte kullandığımızda derlenmeli ve istediğimiz sonucu üretmelidir.

Fonksiyon imzası artık Rust'a, bir `'a` lifetime'ı için fonksiyonun, her ikisi de en az `'a` lifetime'ı kadar yaşayan string slice'lar olan iki parametre aldığını söyler. Fonksiyon imzası ayrıca Rust'a, fonksiyondan döndürülen string slice'ın da en az `'a` lifetime'ı kadar yaşayacağını söyler. Pratikte bu, `longest` fonksiyonundan döndürülen reference'ın lifetime'ının, fonksiyon argümanlarının başvurduğu değerlerin lifetime'larından küçük olanıyla aynı olduğu anlamına gelir. Bu kod analiz edilirken Rust'ın kullanmasını istediğimiz ilişkiler tam olarak bunlardır.

Unutmayın, bu fonksiyon imzasında lifetime parametrelerini belirttiğimizde, geçirilen ya da döndürülen herhangi bir değerin lifetime'ını değiştirmiyoruz. Bunun yerine, borrow checker'ın bu kısıtlara uymayan değerleri reddetmesi gerektiğini belirtiyoruz. `longest` fonksiyonunun `x` ve `y`'nin tam olarak ne kadar yaşayacağını bilmesi gerekmediğini, yalnızca bu imzayı karşılayacak bir kapsamın `'a` yerine konulabileceğini bilmesi gerektiğini unutmayın.

Fonksiyonlarda lifetime'lara ek açıklama eklerken, ek açıklamalar fonksiyon gövdesine değil, fonksiyon imzasına gider. Lifetime ek açıklamaları, tıpkı imzadaki türler gibi, fonksiyonun sözleşmesinin bir parçası haline gelir. Fonksiyon imzalarının lifetime sözleşmesini içermesi, Rust derleyicisinin yaptığı analizin daha basit olabilmesi anlamına gelir. Bir fonksiyonun ek açıklama biçiminde ya da çağrılma biçiminde bir sorun varsa, derleyici hataları kodumuzun ilgili kısmına ve kısıtlara daha kesin biçimde işaret edebilir. Bunun yerine Rust derleyicisi, lifetime'ların ilişkilerine dair ne kastettiğimiz konusunda daha fazla çıkarım yapsaydı, derleyici belki de yalnızca kodumuzda sorunun kaynağından çok uzaklardaki bir kullanıma işaret edebilirdi.

`longest` fonksiyonuna somut reference'lar geçirdiğimizde, `'a` yerine konan somut lifetime, `x`'in kapsamının `y`'nin kapsamıyla örtüşen kısmıdır. Bir başka deyişle, generic lifetime `'a`, `x` ve `y`'nin lifetime'larından küçük olanına eşit olan somut lifetime'ı alacaktır. Döndürülen reference'a aynı lifetime parametresi `'a` ile ek açıklama eklediğimiz için, döndürülen reference da `x` ve `y`'nin lifetime'larından küçük olanının süresi boyunca geçerli olacaktır.

Şimdi, farklı somut lifetime'lara sahip reference'lar geçirerek lifetime ek açıklamalarının `longest` fonksiyonunu nasıl kısıtladığına bakalım. Listing 10-22 açık bir örnektir.

<Listing number="10-22" file-name="src/main.rs" caption="Farklı somut lifetime'lara sahip `String` değerlerine reference'larla `longest` fonksiyonunun kullanımı">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-22/src/main.rs:here}}
```

</Listing>

Bu örnekte `string1`, dış kapsamın sonuna kadar geçerlidir; `string2`, iç kapsamın sonuna kadar geçerlidir; ve `result`, iç kapsamın sonuna kadar geçerli olan bir şeye başvurur. Bu kodu çalıştırdığınızda borrow checker'ın onayladığını göreceksiniz; derlenecek ve `The longest string is long string is long` çıktısını verecektir.

Şimdi, `result` içindeki reference'ın lifetime'ının iki argümanın küçük olan lifetime'ı olması gerektiğini gösteren bir örnek deneyelim. `result` değişkeninin bildirimini iç kapsamın dışına taşıyacağız, ancak değerin `result` değişkenine atanmasını `string2`'nin bulunduğu kapsamın içinde bırakacağız. Ardından, `result`'ı kullanan `println!`'i iç kapsamın dışına, iç kapsam sona erdikten sonraya taşıyacağız. Listing 10-23'teki kod derlenmeyecektir.

<Listing number="10-23" file-name="src/main.rs" caption="`string2` kapsam dışına çıktıktan sonra `result`'ı kullanmaya çalışmak">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-23/src/main.rs:here}}
```

</Listing>

Bu kodu derlemeye çalıştığımızda şu hatayı alırız:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-23/output.txt}}
```

Hata, `result`'ın `println!` deyimi için geçerli olabilmesi adına `string2`'nin dış kapsamın sonuna kadar geçerli olması gerektiğini gösterir. Rust bunu biliyor çünkü fonksiyon parametrelerinin ve dönüş değerlerinin lifetime'larına aynı `'a` lifetime parametresiyle ek açıklama ekledik.

İnsan olarak bu koda bakıp `string1`'in `string2`'den daha uzun olduğunu ve dolayısıyla `result`'ın `string1`'e bir reference içereceğini görebiliriz. `string1` henüz kapsam dışına çıkmadığı için `string1`'e bir reference `println!` deyimi için hâlâ geçerli olacaktır. Ancak derleyici, bu durumda reference'ın geçerli olduğunu göremez. Rust'a, `longest` fonksiyonundan döndürülen reference'ın lifetime'ının, geçirilen reference'ların lifetime'larından küçük olanıyla aynı olduğunu söyledik. Bu nedenle borrow checker, Listing 10-23'teki kodu geçersiz bir reference'a sahip olma olasılığı nedeniyle reddeder.

`longest` fonksiyonuna geçirilen reference'ların değerlerini ve lifetime'larını ve döndürülen reference'ın nasıl kullanıldığını değiştiren daha fazla deney tasarlamayı deneyin. Deneylerinizin borrow checker'ı geçip geçmeyeceğine dair derlemeden önce varsayımlar oluşturun; sonra haklı olup olmadığınızı kontrol edin!

<!-- Old headings. Do not remove or links may break. -->

<a id="thinking-in-terms-of-lifetimes"></a>

### İlişkiler {#relationships}

Lifetime parametrelerini belirtme şekliniz, fonksiyonunuzun ne yaptığına bağlıdır. Örneğin, `longest` fonksiyonunun implementasyonunu, en uzun string slice yerine her zaman ilk parametreyi döndürecek şekilde değiştirseydik, `y` parametresi için bir lifetime belirtmemiz gerekmeyecekti. Aşağıdaki kod derlenecektir:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-08-only-one-reference-with-lifetime/src/main.rs:here}}
```

</Listing>

`x` parametresi ve dönüş türü için bir `'a` lifetime parametresi belirttik, ancak `y` parametresi için belirtmedik; çünkü `y`'nin lifetime'ı, `x`'in lifetime'ı ya da dönüş değeriyle herhangi bir ilişkiye sahip değildir.

Bir fonksiyondan reference döndürürken, dönüş türünün lifetime parametresinin parametrelerden birinin lifetime parametresiyle eşleşmesi gerekir. Döndürülen reference parametrelerden birine _işaret etmiyorsa_, bu fonksiyon içinde oluşturulmuş bir değere işaret etmelidir. Ancak bu, dangling reference olur; çünkü değer fonksiyonun sonunda kapsam dışına çıkacaktır. Derlenmeyecek bu `longest` fonksiyonu denemesini ele alalım:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-09-unrelated-lifetime/src/main.rs:here}}
```

</Listing>

Burada, dönüş türü için bir `'a` lifetime parametresi belirtmiş olsak da, dönüş değerinin lifetime'ı parametrelerin lifetime'ıyla hiçbir şekilde ilişkili olmadığından bu implementasyon derlenemeyecektir. Aldığımız hata mesajı şöyledir:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-09-unrelated-lifetime/output.txt}}
```

Sorun, `result`'ın kapsam dışına çıkması ve `longest` fonksiyonunun sonunda temizlenmesidir. Ayrıca fonksiyondan `result`'a bir reference döndürmeye çalışıyoruz. Dangling reference'ı değiştirecek lifetime parametreleri belirtmemizin hiçbir yolu yoktur ve Rust dangling reference oluşturmamıza izin vermeyecektir. Bu durumda en iyi düzeltme, reference yerine sahiplenilmiş (owned) bir veri türü döndürmek olurdu; böylece değeri temizleme sorumluluğu çağıran fonksiyonda olur.

Sonuç olarak lifetime sözdizimi, fonksiyonların çeşitli parametrelerinin ve dönüş değerlerinin lifetime'larını birbirine bağlamakla ilgilidir. Bir kez bağlandıklarında, Rust bellek açısından güvenli işlemlere izin vermek ve dangling pointer oluşturacak ya da bellek güvenliğini başka bir şekilde ihlal edecek işlemlere izin vermemek için yeterli bilgiye sahip olur.

<!-- Old headings. Do not remove or links may break. -->

<a id="lifetime-annotations-in-struct-definitions"></a>

### Struct Tanımlarında {#in-struct-definitions}

Şimdiye kadar tanımladığımız struct'ların hepsi sahipli türler tutuyor. Struct'ları referans tutacak şekilde tanımlayabiliriz, ancak bu durumda struct tanımındaki her referansa bir lifetime annotation eklememiz gerekir. Listing 10-24'te, string slice tutan `ImportantExcerpt` adlı bir struct yer alıyor.

<Listing number="10-24" file-name="src/main.rs" caption="Referans tutan ve lifetime annotation gerektiren bir struct">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-24/src/main.rs}}
```

</Listing>

Bu struct, referans olan bir string slice tutan tek bir `part` alanına sahip. Generic veri türlerinde olduğu gibi, lifetime parametresini struct tanımının gövdesinde kullanabilmek için generic lifetime parametresinin adını struct'ın adından sonra açılı parantezler içinde bildiririz. Bu annotation, bir `ImportantExcerpt` örneğinin `part` alanında tuttuğu referanstan daha uzun yaşayamayacağı anlamına gelir.

Buradaki `main` fonksiyonu, `novel` değişkeninin sahip olduğu `String`'in ilk cümlesine bir referans tutan `ImportantExcerpt` struct'ının bir örneğini oluşturur. `novel` içindeki veriler, `ImportantExcerpt` örneği oluşturulmadan önce var olur. Ayrıca `novel`, `ImportantExcerpt` kapsam dışına çıktıktan sonra kapsam dışına çıkar; dolayısıyla `ImportantExcerpt` örneğindeki referans geçerlidir.

### Lifetime Elision {#lifetime-elision}

Her reference'ın bir lifetime'ı olduğunu ve reference kullanan fonksiyonlar veya struct'lar için lifetime parametreleri belirtmeniz gerektiğini öğrendiniz. Ancak Listing 4-9'da, Listing 10-25'te tekrar gösterilen ve lifetime annotasyonları olmadan derlenen bir fonksiyonumuz vardı.

<Listing number="10-25" file-name="src/lib.rs" caption="Listing 4-9'da tanımladığımız, parametresi ve dönüş türü reference olmasına rağmen lifetime annotasyonları olmadan derlenen bir fonksiyon">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-25/src/main.rs:here}}
```

</Listing>

Bu fonksiyonun lifetime annotasyonları olmadan derlenmesinin nedeni tarihseldir: Rust'ın erken sürümlerinde (1.0 öncesi), her reference açık bir lifetime gerektirdiğinden bu kod derlenmezdi. O zamanlar fonksiyon imzası şöyle yazılırdı:

```rust,ignore
fn first_word<'a>(s: &'a str) -> &'a str {
```

Çok fazla Rust kodu yazdıktan sonra Rust ekibi, Rust programcılarının belirli durumlarda aynı lifetime annotasyonlarını tekrar tekrar girdiğini fark etti. Bu durumlar öngörülebilirdi ve birkaç deterministik kalıbı izliyordu. Geliştiriciler bu kalıpları derleyicinin koduna programladı; böylece borrow checker bu durumlarda lifetime'ları çıkarımlayabiliyor ve açık annotasyonlara ihtiyaç duymuyordu.

Rust tarihinin bu kısmı önemlidir, çünkü daha fazla deterministik kalıbın ortaya çıkması ve derleyiciye eklenmesi mümkündür. Gelecekte daha da az lifetime annotasyonu gerekebilir.

Rust'ın reference analizine programlanan kalıplara _lifetime elision rules_ denir. Bunlar programcıların uyması gereken kurallar değildir; derleyicinin dikkate alacağı belirli durumlar kümesidir ve kodunuz bu durumlara uyuyorsa lifetime'ları açıkça yazmanız gerekmez.

Elision kuralları tam bir çıkarım sağlamaz. Rust kuralları uyguladıktan sonra reference'ların hangi lifetime'lara sahip olduğu konusunda hâlâ belirsizlik varsa derleyici, kalan reference'ların lifetime'ının ne olması gerektiğini tahmin etmez. Tahmin etmek yerine, lifetime annotasyonları ekleyerek çözebileceğiniz bir hata verir.

Fonksiyon veya metot parametrelerindeki lifetime'lara _input lifetimes_, dönüş değerlerindeki lifetime'lara ise _output lifetimes_ denir.

Açık annotasyonlar yokken derleyici, reference'ların lifetime'larını belirlemek için üç kural kullanır. Birinci kural input lifetimes için, ikinci ve üçüncü kurallar ise output lifetimes için geçerlidir. Derleyici üç kuralın sonuna geldiğinde hâlâ lifetime'larını belirleyemediği reference'lar varsa bir hatayla durur. Bu kurallar `impl` bloklarının yanı sıra `fn` tanımları için de geçerlidir.

Birinci kural, derleyicinin reference olan her parametreye bir lifetime parametresi atamasıdır. Başka bir deyişle, tek parametreli bir fonksiyon bir lifetime parametresi alır: `fn foo<'a>(x: &'a i32)`; iki parametreli bir fonksiyon iki ayrı lifetime parametresi alır: `fn foo<'a, 'b>(x: &'a i32, y: &'b i32)`; ve böyle devam eder.

İkinci kural, tam olarak bir input lifetime parametresi varsa bu lifetime'ın tüm output lifetime parametrelerine atanmasıdır: `fn foo<'a>(x: &'a i32) -> &'a i32`.

Üçüncü kural, birden fazla input lifetime parametresi varsa ancak bu bir metot olduğu için bunlardan biri `&self` veya `&mut self` ise `self`'in lifetime'ının tüm output lifetime parametrelerine atanmasıdır. Bu üçüncü kural, daha az sembol gerektiğinden metotları okumayı ve yazmayı çok daha hoş hale getirir.

Kendimizi derleyici yerine koyalım. Listing 10-25'teki `first_word` fonksiyonunun imzasındaki reference'ların lifetime'larını belirlemek için bu kuralları uygulayacağız. İmza, reference'larla ilişkilendirilmiş hiçbir lifetime olmadan başlıyor:

```rust,ignore
fn first_word(s: &str) -> &str {
```

Ardından derleyici, her parametrenin kendi lifetime'ını almasını belirten birinci kuralı uygular. Her zamanki gibi buna `'a` diyeceğiz, dolayısıyla imza artık şöyle:

```rust,ignore
fn first_word<'a>(s: &'a str) -> &str {
```

Tam olarak bir input lifetime olduğu için ikinci kural uygulanır. İkinci kural, tek input parametresinin lifetime'ının output lifetime'a atanmasını belirtir, dolayısıyla imza artık şöyle:

```rust,ignore
fn first_word<'a>(s: &'a str) -> &'a str {
```

Artık bu fonksiyon imzasındaki tüm reference'ların lifetime'ları vardır ve derleyici, programcının bu fonksiyon imzasındaki lifetime'ları annotasyonlamasına gerek kalmadan analizine devam edebilir.

Başka bir örneğe bakalım; bu kez Listing 10-20'de üzerinde çalışmaya başladığımızda hiç lifetime parametresi olmayan `longest` fonksiyonunu kullanacağız:

```rust,ignore
fn longest(x: &str, y: &str) -> &str {
```

Birinci kuralı uygulayalım: Her parametre kendi lifetime'ını alır. Bu kez bir yerine iki parametremiz var, dolayısıyla iki lifetime'ımız var:

```rust,ignore
fn longest<'a, 'b>(x: &'a str, y: &'b str) -> &str {
```

İkinci kuralın uygulanmadığını görebilirsiniz, çünkü birden fazla input lifetime var. Üçüncü kural da uygulanmaz, çünkü `longest` bir metot değil fonksiyondur, dolayısıyla parametrelerin hiçbiri `self` değildir. Üç kuralın tümünü işledikten sonra hâlâ dönüş türünün lifetime'ının ne olduğunu belirleyemedik. Listing 10-20'deki kodu derlemeye çalışırken hata almamızın nedeni budur: Derleyici lifetime elision kurallarını işledi ancak yine de imzadaki reference'ların tüm lifetime'larını belirleyemedi.

Üçüncü kural gerçekten yalnızca metot imzalarında uygulandığından, üçüncü kuralın metot imzalarında lifetime'ları neden çok sık annotasyonlamamız gerekmediği anlamına geldiğini görmek için sırada bu bağlamdaki lifetime'lara bakacağız.

<!-- Old headings. Do not remove or links may break. -->

<a id="lifetime-annotations-in-method-definitions"></a>

### Metot Tanımlarında {#in-method-definitions}

lifetime parametrelerine sahip bir struct üzerinde metotları implement ettiğimizde, Listing 10-11'de gösterildiği gibi, generic tür parametreleriyle aynı sözdizimini kullanırız. lifetime parametrelerini nerede tanımlayıp kullanacağımız, bunların struct alanlarıyla mı yoksa metot parametreleri ve dönüş değerleriyle mi ilişkili olduğuna bağlıdır.

struct alanlarına ait lifetime adlarının her zaman `impl` anahtar kelimesinden sonra tanımlanması ve ardından struct'ın adından sonra kullanılması gerekir; çünkü bu lifetime'lar struct'ın türünün bir parçasıdır.

`impl` bloğu içindeki metot imzalarında, reference'lar struct alanlarındaki reference'ların lifetime'ına bağlı olabilir ya da bağımsız olabilir. Ayrıca lifetime elision kuralları çoğu zaman metot imzalarında lifetime ek açıklamalarının gerekli olmamasını sağlar. Listing 10-24'te tanımladığımız `ImportantExcerpt` adlı struct'ı kullanan bazı örneklere bakalım.

Önce, tek parametresi `self`'e bir reference olan ve dönüş değeri herhangi bir şeye reference olmayan bir `i32` olan `level` adlı bir metodu kullanacağız:

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-10-lifetimes-on-methods/src/main.rs:1st}}
```

`impl` sonrasındaki lifetime parametre tanımı ve tür adından sonraki kullanımı zorunludur; ancak ilk elision kuralı nedeniyle `self`'e olan reference'ın lifetime'ını ek açıklamayla belirtmemiz gerekmez.

Üçüncü lifetime elision kuralının uygulandığı bir örnek şöyledir:

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-10-lifetimes-on-methods/src/main.rs:3rd}}
```

İki girdi lifetime'ı vardır; bu yüzden Rust ilk lifetime elision kuralını uygular ve hem `&self` hem de `announcement` için kendi lifetime'larını verir. Ardından, parametrelerden biri `&self` olduğundan, dönüş türü `&self`'in lifetime'ını alır ve böylece tüm lifetime'lar hesaba katılmış olur.

### Static Lifetime {#the-static-lifetime}

Tartışmamız gereken özel bir lifetime vardır: `'static`. Bu, etkilenen reference'ın programın tüm süresi boyunca _yaşayabileceğini_ belirtir. Tüm string literal'leri `'static` lifetime'ına sahiptir; bunu şu şekilde işaretleyebiliriz:

```rust
let s: &'static str = "I have a static lifetime.";
```

Bu string'in metni doğrudan programın binary'sinde saklanır ve her zaman kullanılabilirdir. Dolayısıyla tüm string literal'lerinin lifetime'ı `'static` olur.

Hata mesajlarında `'static` lifetime'ını kullanmanız yönünde öneriler görebilirsiniz. Ancak bir reference için lifetime olarak `'static` belirtmeden önce, sahip olduğunuz reference'ın gerçekten programınızın tüm ömrü boyunca yaşayıp yaşamadığını ve bunu isteyip istemediğinizi düşünün. Çoğu zaman, `'static` lifetime'ını öneren bir hata mesajı, dangling bir reference oluşturmaya çalışmaktan ya da mevcut lifetime'lar arasındaki uyumsuzluktan kaynaklanır. Bu gibi durumlarda çözüm, `'static` lifetime'ını belirtmek değil, bu sorunları düzeltmektir.

<!-- Old headings. Do not remove or links may break. -->

<a id="generic-type-parameters-trait-bounds-and-lifetimes-together"></a>

## Generic Type Parametreleri, Trait Bound'ları ve Lifetime'lar {#generic-type-parameters-trait-bounds-and-lifetimes}

Generic type parametrelerini, trait bound'larını ve lifetime'ları tek bir fonksiyonda belirtmenin sözdizimine kısaca bir göz atalım!

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-11-generics-traits-and-lifetimes/src/main.rs:here}}
```

Bu, Listing 10-21'deki, iki string slice arasından daha uzun olanını döndüren `longest` fonksiyonudur. Ancak şimdi, `where` clause'unda belirtildiği üzere `Display` trait'ini implement eden herhangi bir tür tarafından doldurulabilecek, `T` generic türünde `ann` adlı ekstra bir parametresi vardır. Bu ekstra parametre `{}` kullanılarak yazdırılacaktır; `Display` trait bound'unun gerekli olmasının nedeni de budur. Lifetime'lar bir tür generic olduğundan, lifetime parametresi `'a` ile generic tür parametresi `T`'nin bildirimleri fonksiyon adından sonraki açılı parantezlerin içindeki aynı listede yer alır.

## Özet {#summary}

Bu bölümde çok şey ele aldık! Artık generic tür parametrelerini, trait'leri ve trait bound'larını ve generic lifetime parametrelerini bildiğinize göre, birçok farklı durumda çalışan ve tekrar içermeyen kod yazmaya hazırsınız. Generic tür parametreleri, kodu farklı türlere uygulamanıza olanak tanır. Trait'ler ve trait bound'ları, türler generic olsa bile kodun ihtiyaç duyduğu davranışa sahip olmalarını sağlar. Esnek kodun herhangi bir dangling reference'a sahip olmamasını sağlamak için lifetime annotation'larını nasıl kullanacağınızı öğrendiniz. Ve tüm bu analiz derleme zamanında gerçekleşir, bu da çalışma zamanı performansını etkilemez!

İster inanın ister inanmayın, bu bölümde ele aldığımız konularda öğrenilecek çok daha fazla şey var: Bölüm 18, trait'leri kullanmanın başka bir yolu olan trait object'lerini ele alıyor. Yalnızca çok ileri düzey senaryolarda ihtiyaç duyacağınız, lifetime annotation'larını içeren daha karmaşık senaryolar da var; bunlar için [Rust Reference][reference] kitabını okumalısınız. Ancak sırada, kodunuzun olması gerektiği gibi çalıştığından emin olabilmeniz için Rust'ta nasıl test yazacağınızı öğreneceksiniz.

[references-and-borrowing]: ch04-02-references-and-borrowing.html#references-and-borrowing
[string-slices-as-parameters]: ch04-03-slices.html#string-slices-as-parameters
[reference]: ../reference/trait-bounds.html
