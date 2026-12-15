## Reference'lar ve Ödünç Alma {#references-and-borrowing}

Listing 4-5'teki tuple kodundaki sorun, `calculate_length` çağrısından sonra `String`'i hâlâ kullanabilmemiz için `String`'i çağıran fonksiyona geri döndürmemiz gerektiğidir; çünkü `String`, `calculate_length` içine taşınmıştı. Bunun yerine `String` değerine bir reference sağlayabiliriz. Bir reference, takip ederek o adreste saklanan veriye erişebildiğimiz bir adres olması bakımından pointer'a benzer; bu verinin sahibi başka bir değişkendir. Bir pointer'dan farklı olarak, bir reference'ın o reference'ın yaşam süresi boyunca belirli bir türdeki geçerli bir değeri işaret etmesi garanti edilir.

Bir nesneye reference alan bir `calculate_length` fonksiyonunu, değerin sahipliğini almak yerine parametre olarak nasıl tanımlayıp kullanacağınız aşağıda gösterilmiştir:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-07-reference/src/main.rs:all}}
```

</Listing>

İlk olarak, değişken bildirimindeki ve fonksiyon dönüş değerindeki tuple kodunun tamamının artık olmadığına dikkat edin. İkinci olarak, `calculate_length` fonksiyonuna `&s1` aktardığımızı ve tanımında `String` yerine `&String` aldığımızı unutmayın. Bu ampersand işaretleri reference'ları temsil eder ve bir değerin sahipliğini almadan ona reference vermenize olanak tanır. Şekil 4-6 bu kavramı gösterir.

<img alt="Üç tablo: s için olan tablo, s1 için olan tabloya yalnızca bir pointer içerir. s1 için olan tablo, s1'in stack verisini içerir ve heap'teki string verisine işaret eder." src="img/trpl04-06.svg" class="center" />

<span class="caption">Şekil 4-6: `String` `s1`'e işaret eden `&String` `s` diyagramı</span>

> Not: `&` kullanarak reference almanın tersi, dereference operatörü olan `*` ile gerçekleştirilen _dereferencing_'tir. Bölüm 8'de dereference operatörünün bazı kullanımlarını görecek, Bölüm 15'te ise dereferencing'in ayrıntılarını tartışacağız.

Buradaki fonksiyon çağrısına daha yakından bakalım:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-07-reference/src/main.rs:here}}
```

`&s1` sözdizimi, `s1`'in değerine _işaret eden_ ancak ona sahip olmayan bir reference oluşturmamızı sağlar. Reference bu değere sahip olmadığından, reference kullanılmayı bıraktığında işaret ettiği değer drop edilmez.

Benzer şekilde, fonksiyonun imzası, `s` parametresinin türünün bir reference olduğunu belirtmek için `&` kullanır. Biraz açıklayıcı not ekleyelim:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-08-reference-with-annotations/src/main.rs:here}}
```

`s` değişkeninin geçerli olduğu kapsam, herhangi bir fonksiyon parametresinin kapsamıyla aynıdır; ancak `s`'in kullanımı sona erdiğinde reference'ın işaret ettiği değer drop edilmez, çünkü `s`'in sahipliği yoktur. Fonksiyonlar gerçek değerler yerine parametre olarak reference'lar aldığında, sahipliği geri vermek için değerleri döndürmemiz gerekmez; çünkü hiçbir zaman sahibi olmadık.

Bir reference oluşturma eylemine _ödünç alma_ deriz. Gerçek hayatta olduğu gibi, bir kişi bir şeye sahipse ondan ödünç alabilirsiniz. İşiniz bittiğinde onu geri vermeniz gerekir. Ona sahip değilsinizdir.

Peki, ödünç aldığımız bir şeyi değiştirmeye çalışırsak ne olur? Listing 4-6'daki kodu deneyin. Spoiler uyarısı: Çalışmaz!

<Listing number="4-6" file-name="src/main.rs" caption="Ödünç alınan bir değeri değiştirmeye çalışmak">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-06/src/main.rs}}
```

</Listing>

İşte hata:

```console
{{#include ../listings/ch04-understanding-ownership/listing-04-06/output.txt}}
```

Değişkenler varsayılan olarak immutable olduğu gibi, reference'lar da öyledir. Reference'ımız olan bir şeyi değiştirmemize izin verilmez.

### Değiştirilebilir Referanslar {#mutable-references}

4-6 numaralı Listing'deki kodu, ödünç alınan bir değeri değiştirmemize izin verecek şekilde, bunun yerine bir _değiştirilebilir referans_ kullanan birkaç küçük değişiklikle düzeltebiliriz:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-09-fixes-listing-04-06/src/main.rs}}
```

</Listing>

İlk olarak, `s`'i `mut` yapıyoruz. Ardından, `change` fonksiyonunu çağırdığımız yerde `&mut s` ile bir değiştirilebilir referans oluşturuyor ve fonksiyon imzasını `some_string: &mut String` ile bir değiştirilebilir referans kabul edecek şekilde güncelliyoruz. Bu, `change` fonksiyonunun ödünç aldığı değeri değiştireceğini çok açık hale getirir.

Değiştirilebilir referansların büyük bir kısıtlaması vardır: Bir değere değiştirilebilir bir referansınız varsa, o değere başka hiçbir referansınız olamaz. `s`'e iki değiştirilebilir referans oluşturmaya çalışan aşağıdaki kod başarısız olacaktır:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-10-multiple-mut-not-allowed/src/main.rs:here}}
```

</Listing>

İşte hata:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-10-multiple-mut-not-allowed/output.txt}}
```

Bu hata, kodu geçersiz kıldığını söyler çünkü `s`'i aynı anda birden fazla kez değiştirilebilir olarak ödünç alamayız. İlk değiştirilebilir ödünç alma `r1` içindedir ve `println!` içinde kullanılana kadar sürmelidir; ancak bu değiştirilebilir referansın oluşturulması ile kullanımı arasında, `r1` ile aynı veriyi ödünç alan `r2` içinde başka bir değiştirilebilir referans oluşturmaya çalıştık.

Aynı veriye aynı anda birden fazla değiştirilebilir referansı engelleyen bu kısıtlama, değişikliğe izin verir ama oldukça kontrollü bir biçimde. Bu, yeni Rustacean'ların zorlandığı bir şeydir çünkü çoğu dil istediğiniz zaman değiştirmenize izin verir. Bu kısıtlamaya sahip olmanın faydası, Rust'ın derleme zamanında veri yarışlarını (data races) önleyebilmesidir. Bir _veri yarışı_ bir yarış durumuna benzer ve şu üç davranış gerçekleştiğinde ortaya çıkar:

- İki veya daha fazla pointer aynı anda aynı veriye erişir.
- Pointer'lardan en az biri veriye yazmak için kullanılmaktadır.
- Veriye erişimi senkronize etmek için kullanılan bir mekanizma yoktur.

Veri yarışları tanımsız davranışa (undefined behavior) neden olur ve çalışma zamanında izlerini sürerken teşhis edilmesi ve düzeltilmesi zor olabilir; Rust, veri yarışı içeren kodu derlemeyi reddederek bu sorunu önler!

Her zaman olduğu gibi, yeni bir kapsam oluşturmak için süslü parantezleri kullanabiliriz; bu, _eşzamanlı_ olmamak kaydıyla birden fazla değiştirilebilir referansa izin verir:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-11-muts-in-separate-scopes/src/main.rs:here}}
```

Rust, değiştirilebilir ve değiştirilemez referansları birleştirmek için de benzer bir kural uygular. Aşağıdaki kod bir hatayla sonuçlanır:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-12-immutable-and-mutable-not-allowed/src/main.rs:here}}
```

İşte hata:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-12-immutable-and-mutable-not-allowed/output.txt}}
```

Vay canına! Aynı değere bir değiştirilemez referansımız varken _aynı zamanda_ bir değiştirilebilir referansımız da olamaz.

Değiştirilemez bir referansın kullanıcıları, değerin ayaklarının altından ansızın değişmesini beklemezler! Ancak birden fazla değiştirilemez referansa izin verilir çünkü yalnızca veriyi okuyan birinin başka birinin veri okumasını etkileme yeteneği yoktur.

Bir referansın kapsamının, tanıtıldığı yerden başladığını ve o referansın en son kullanıldığı yere kadar sürdüğünü unutmayın. Örneğin, aşağıdaki kod derlenecektir çünkü değiştirilemez referansların son kullanımı, değiştirilebilir referans tanıtılmadan önce `println!` içindedir:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-13-reference-scope-ends/src/main.rs:here}}
```

Değiştirilemez `r1` ve `r2` referanslarının kapsamları, en son kullanıldıkları `println!`'den sonra sona erer; bu da değiştirilebilir `r3` referansı oluşturulmadan öncedir. Bu kapsamlar çakışmaz, dolayısıyla bu koda izin verilir: Derleyici, referansın kapsamın sonundan önceki bir noktada artık kullanılmadığını söyleyebilir.

Ödünç alma hataları zaman zaman sinir bozucu olsa da, Rust derleyicisinin potansiyel bir hatayı erken (çalışma zamanında değil, derleme zamanında) işaret ettiğini ve sorunun tam olarak nerede olduğunu gösterdiğini unutmayın. Böylece verinizin neden düşündüğünüz gibi olmadığını izlemek zorunda kalmazsınız.

### Sarkan Referanslar {#dangling-references}

Pointer barındıran dillerde, bir miktar belleği serbest bırakırken o belleğe işaret eden bir pointer'ı korumak suretiyle yanlışlıkla bir _sarkan pointer_ oluşturmak kolaydır; bu pointer, bellekteki bir konuma işaret eder ve o konum başka birine verilmiş olabilir. Rust'ta ise bunun aksine, derleyici referansların asla sarkan referans olmayacağını garanti eder: Bir veriye referansınız varsa, derleyici o verinin, kendisine olan referanstan önce kapsam dışına çıkmamasını sağlar.

Rust'ın sarkan referansları derleme zamanı hatasıyla nasıl önlediğini görmek için bir sarkan referans oluşturmayı deneyelim:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-14-dangling-reference/src/main.rs}}
```

</Listing>

İşte hata:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-14-dangling-reference/output.txt}}
```

Bu hata mesajı, henüz ele almadığımız bir özelliğe değiniyor: lifetime'lar. Lifetime'ları 10. Bölüm'de ayrıntılı olarak ele alacağız. Ancak lifetime'larla ilgili kısımları göz ardı ederseniz, mesaj bu kodun neden sorunlu olduğunun anahtarını içerir:

```text
this function's return type contains a borrowed value, but there is no value
for it to be borrowed from
```

`dangle` kodumuzun her aşamasında tam olarak neler olup bittiğine daha yakından bakalım:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-15-dangling-reference-annotated/src/main.rs:here}}
```

</Listing>

`s`, `dangle` içinde oluşturulduğu için, `dangle` kodu sona erdiğinde `s` bellekten serbest bırakılacaktır. Ancak biz ona bir referans döndürmeye çalıştık. Bu, söz konusu referansın geçersiz bir `String`'e işaret ediyor olacağı anlamına gelir. Bu hiç iyi değil! Rust bunu yapmamıza izin vermez.

Buradaki çözüm, `String`'i doğrudan döndürmektir:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-16-no-dangle/src/main.rs:here}}
```

Bu, herhangi bir sorun olmadan çalışır. Sahiplik dışarı taşınır ve hiçbir şey bellekten serbest bırakılmaz.

### Reference Kuralları {#the-rules-of-references}

Reference'lar hakkında konuştuklarımızı özetleyelim:

- Herhangi bir anda, _ya_ bir mutable reference _ya da_ herhangi bir
  sayıda immutable reference'a sahip olabilirsiniz.
- Reference'lar her zaman geçerli olmalıdır.

Şimdi farklı bir reference türüne bakacağız: slice'lar.
