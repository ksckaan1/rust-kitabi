## Unsafe Rust {#unsafe-rust}

Şimdiye kadar tartıştığımız tüm kodlarda Rust'ın bellek güvenliği garantileri derleme zamanında uygulanıyordu. Ancak Rust, içinde bu bellek güvenliği garantilerini uygulamayan ikinci bir dil barındırır: Buna _unsafe Rust_ denir ve normal Rust gibi çalışır, ancak bize ekstra süper güçler verir.

Unsafe Rust'ın var olmasının nedeni, statik analizin doğası gereği tutucu olmasıdır. Derleyici kodun garantileri koruyup korumadığını belirlemeye çalışırken, bazı geçerli programları reddetmesi, bazı geçersiz programları kabul etmesinden daha iyidir. Kod _bir ihtimalle_ sorunsuz olsa bile, Rust derleyicisi bunun için yeterli bilgiye sahip değilse kodu reddedecektir. Bu durumlarda, derleyiciye "Bana güven, ne yaptığımı biliyorum" demek için unsafe kod kullanabilirsiniz. Ancak dikkat edin: unsafe Rust'ı kendi riskinizle kullanırsınız. Unsafe kodu yanlış kullanırsanız, null pointer dereferencing gibi bellek güvensizliğinden kaynaklanan sorunlar ortaya çıkabilir.

Rust'ın bir unsafe alter ego'sunun olmasının bir başka nedeni de, altındaki bilgisayar donanımının doğası gereği unsafe olmasıdır. Rust unsafe işlemler yapmanıza izin vermeseydi, bazı görevleri yerine getiremezdiniz. Rust'ın, işletim sistemiyle doğrudan etkileşimde bulunmak, hatta kendi işletim sisteminizi yazmak gibi düşük seviyeli sistem programlaması yapmanıza izin vermesi gerekir. Düşük seviyeli sistem programlamayla çalışmak, dilin hedeflerinden biridir. Gelin unsafe Rust ile neler yapabileceğimizi ve bunu nasıl yapacağımızı keşfedelim.

<!-- Old headings. Do not remove or links may break. -->

<a id="unsafe-superpowers"></a>

### Güvenli Olmayan Süper Güçleri Kullanmak {#performing-unsafe-superpowers}

Unsafe Rust'a geçmek için `unsafe` anahtar kelimesini kullanın ve ardından unsafe kod içeren yeni bir blok başlatın. Unsafe Rust'ta, safe Rust'ta yapamadığınız — bizim _unsafe superpowers_ (güvenli olmayan süper güçler) dediğimiz — beş eylemi gerçekleştirebilirsiniz. Bu süper güçler şunları yapma yeteneğini içerir:

1. Bir raw pointer'ın dereference'ını almak.
1. Unsafe bir fonksiyonu veya metodu çağırmak.
1. Mutable bir static değişkene erişmek veya onu değiştirmek.
1. Unsafe bir trait'i implement etmek.
1. `union`'lerin alanlarına erişmek.

`unsafe` anahtar kelimesinin borrow checker'ı kapatmadığını veya Rust'ın diğer güvenlik kontrollerinden herhangi birini devre dışı bırakmadığını anlamak önemlidir: Unsafe kod içinde bir reference kullanırsanız, yine de kontrol edilir. `unsafe` anahtar kelimesi size yalnızca, ardından derleyici tarafından bellek güvenliği açısından kontrol edilmeyen bu beş özelliğe erişim sağlar. Bir unsafe blok içinde yine de bir dereceye kadar güvenlik elde edersiniz.

Ayrıca, `unsafe`, blok içindeki kodun mutlaka tehlikeli olduğu veya kesinlikle bellek güvenliği sorunları yaşayacağı anlamına gelmez: Amaç, programcı olarak sizin bir `unsafe` bloğu içindeki kodun belleğe geçerli bir şekilde erişeceğini garanti etmenizdir.

İnsanlar hata yapabilir ve hatalar olacaktır; ancak bu beş unsafe işlemin `unsafe` ile işaretlenmiş blokların içinde olmasını zorunlu kılarak, bellek güvenliğiyle ilgili her türlü hatanın bir `unsafe` blok içinde olması gerektiğini bilirsiniz. `unsafe` bloklarını küçük tutun; daha sonra bellek hatalarını incelerken minnettar olacaksınız.

Unsafe kodu olabildiğince izole etmek için, bu tür kodu safe bir soyutlama içine kapatmak ve safe bir API sağlamak en iyisidir; bunu bölümün ilerleyen kısımlarında unsafe fonksiyonları ve metotları incelediğimizde tartışacağız. Standart kütüphanenin bazı bölümleri, denetlenmiş unsafe kod üzerine kurulu safe soyutlamalar olarak implement edilmiştir. Unsafe kodu safe bir soyutlama içine sarmak, `unsafe` kullanımlarının, siz veya kullanıcılarınızın `unsafe` koduyla implement edilen işlevselliği kullanmak isteyebileceği tüm yerlere sızmasını önler; çünkü safe bir soyutlama kullanmak güvenlidir.

Şimdi beş unsafe süper gücün her birine sırayla bakalım. Ayrıca unsafe koda safe bir arayüz sağlayan bazı soyutlamalara da bakacağız.

### Bir Raw Pointer'ın Dereference Edilmesi {#dereferencing-a-raw-pointer}

4. Bölüm'de, [“Sarkan Referanslar”][dangling-references]<!-- ignore
--> bölümünde, derleyicinin reference'ların her zaman geçerli olmasını sağladığından bahsetmiştik. Unsafe Rust'ta, reference'lara benzer _raw pointer_ adlı iki yeni tür vardır. Reference'larda olduğu gibi, raw pointer'lar da immutable veya mutable olabilir ve sırasıyla `*const T` ve `*mut T` olarak yazılır. Yıldız işareti dereference operatörü değildir; tür adının bir parçasıdır. Raw pointer bağlamında _immutable_, pointer'ın dereference edildikten sonra doğrudan atanamayacağı anlamına gelir.

Reference'lardan ve smart pointer'lardan farklı olarak raw pointer'lar:

- Aynı konuma hem immutable hem de mutable pointer'lara ya da birden fazla mutable pointer'a sahip olarak ödünç alma kurallarını yok saymasına izin verilir
- Geçerli bir belleği işaret ettiği garanti edilmez
- Null olmasına izin verilir
- Herhangi bir otomatik temizleme uygulamaz

Rust'ın bu garantileri zorlamasından vazgeçerek, garanti edilen güvenlikten feragat edip karşılığında daha yüksek performans ya da Rust'ın garantilerinin geçerli olmadığı başka bir dil veya donanımla arayüz oluşturma yeteneği elde edebilirsiniz.

Listing 20-1, bir immutable ve bir mutable raw pointer'ın nasıl oluşturulacağını gösterir.

<Listing number="20-1" caption="Raw borrow operatörleriyle raw pointer'lar oluşturma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-01/src/main.rs:here}}
```

</Listing>

Bu kodda `unsafe` anahtar kelimesini dahil etmediğimize dikkat edin. Raw pointer'ları safe code içinde oluşturabiliriz; yalnızca birazdan göreceğiniz gibi, bir unsafe block dışında raw pointer'ları dereference edemeyiz.

Raw pointer'ları raw borrow operatörlerini kullanarak oluşturduk: `&raw const num` bir `*const i32` immutable raw pointer oluşturur, `&raw mut num` ise bir `*mut
i32` mutable raw pointer oluşturur. Bunları doğrudan bir yerel değişkenden oluşturduğumuz için, bu belirli raw pointer'ların geçerli olduğunu biliyoruz; ancak her raw pointer için bu varsayımı yapamayız.

Bunu göstermek için, sırada raw borrow operatörünü kullanmak yerine bir değeri cast etmek üzere `as` anahtar kelimesini kullanarak geçerliliğinden o kadar emin olamayacağımız bir raw pointer oluşturacağız. Listing 20-2, bellekteki rastgele bir konuma raw pointer oluşturmanın nasıl yapılacağını gösterir. Rastgele belleği kullanmaya çalışmak tanımsız davranıştır: O adreste veri olabilir ya da olmayabilir, derleyici bellek erişimi olmayacak şekilde kodu optimize edebilir veya program bir segmentation fault ile sonlanabilir. Genellikle böyle kod yazmak için iyi bir neden yoktur; özellikle yerine raw borrow operatörünü kullanabildiğiniz durumlarda, ama yine de mümkündür.

<Listing number="20-2" caption="Rastgele bir bellek adresine raw pointer oluşturma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-02/src/main.rs:here}}
```

</Listing>

Raw pointer'ları safe code içinde oluşturabildiğimizi, ancak raw pointer'ları dereference edip işaret ettiği veriyi okuyamayacağımızı hatırlayın. Listing 20-3'te, bir `unsafe` block gerektiren bir raw pointer üzerinde `*` dereference operatörünü kullanıyoruz.

<Listing number="20-3" caption="`unsafe` block içinde raw pointer'ların dereference edilmesi">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-03/src/main.rs:here}}
```

</Listing>

Bir pointer oluşturmak zararsızdır; yalnızca işaret ettiği değere erişmeye çalıştığımızda geçersiz bir değerle uğraşmak durumunda kalabiliriz.

Ayrıca Listing 20-1 ve 20-3'te, `num` değerinin saklandığı aynı bellek konumunu işaret eden `*const i32` ve `*mut
i32` raw pointer'larını oluşturduğumuza dikkat edin. Bunun yerine `num` için bir immutable ve bir mutable reference oluşturmaya çalışsaydık, kod derlenmezdi; çünkü Rust'ın sahiplik kuralları herhangi bir immutable reference varken aynı anda bir mutable reference'a izin vermez. Raw pointer'larla, aynı konuma bir mutable pointer ve bir immutable pointer oluşturup mutable pointer üzerinden veriyi değiştirebiliriz; bu da potansiyel olarak bir data race yaratabilir. Dikkatli olun!

Tüm bu tehlikelere rağmen neden raw pointer kullanmak isteyesiniz ki? Başlıca kullanım durumlarından biri, sonraki bölümde göreceğiniz gibi, C koduyla arayüz oluştururken ortaya çıkar. Bir başka durum da borrow checker'ın anlamadığı safe soyutlamalar oluştururken ortaya çıkar. Unsafe fonksiyonları tanıtacak, ardından unsafe kod kullanan safe bir soyutlama örneğine bakacağız.

### Unsafe Bir Fonksiyon veya Metodu Çağırma {#calling-an-unsafe-function-or-method}

Bir unsafe blokta gerçekleştirebileceğiniz ikinci işlem türü, unsafe fonksiyonları çağırmaktır. Unsafe fonksiyonlar ve metotlar tıpkı normal fonksiyonlar ve metotlar gibi görünür; ancak tanımın geri kalanından önce ek bir `unsafe` bulunur. Bu bağlamda `unsafe` anahtar kelimesi, fonksiyonu çağırdığımızda yerine getirmemiz gereken gereksinimleri olduğunu belirtir; çünkü Rust bu gereksinimleri karşıladığımızı garanti edemez. Bir unsafe fonksiyonu `unsafe` blok içinde çağırarak, bu fonksiyonun belgelerini okuduğumuzu ve fonksiyonun sözleşmelerini yerine getirme sorumluluğunu üstlendiğimizi ifade etmiş oluruz.

İşte gövdesinde hiçbir şey yapmayan `dangerous` adlı bir unsafe fonksiyon:

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-01-unsafe-fn/src/main.rs:here}}
```

`dangerous` fonksiyonunu ayrı bir `unsafe` blok içinde çağırmamız gerekir. `dangerous` fonksiyonunu `unsafe` blok olmadan çağırmayı denersek bir hata alırız:

```console
{{#include ../listings/ch20-advanced-features/output-only-01-missing-unsafe/output.txt}}
```

`unsafe` bloğu ile Rust’a fonksiyonun belgelerini okuduğumuzu, onu doğru şekilde nasıl kullanacağımızı anladığımızı ve fonksiyonun sözleşmesini yerine getirdiğimizi doğruladığımızı beyan etmiş oluruz.

`unsafe` bir fonksiyonun gövdesinde unsafe işlemler gerçekleştirmek için, tıpkı normal bir fonksiyonda olduğu gibi, yine de bir `unsafe` blok kullanmanız gerekir ve bunu unutursanız derleyici sizi uyarır. Bu, unsafe işlemler fonksiyon gövdesinin tamamında gerekli olmayabileceğinden, `unsafe` blokları mümkün olduğunca küçük tutmamıza yardımcı olur.

#### Unsafe Kod Üzerinde Güvenli Bir Soyutlama Oluşturma {#creating-a-safe-abstraction-over-unsafe-code}

Bir fonksiyon unsafe kod içeriyor diye, tüm fonksiyonu unsafe olarak işaretlememiz gerekmez. Aslında unsafe kodu güvenli bir fonksiyon içine sarmak yaygın bir soyutlamadır. Örnek olarak, standart kütüphaneden biraz unsafe kod gerektiren `split_at_mut` fonksiyonunu inceleyelim. Bunu nasıl uygulayabileceğimizi keşfedeceğiz. Bu güvenli metot değiştirilebilir slice'lar üzerinde tanımlanmıştır: Bir slice alır ve slice'ı argüman olarak verilen indekste bölerek onu ikiye ayırır. Liste 20-4, `split_at_mut` öğesinin nasıl kullanılacağını gösterir.

<Listing number="20-4" caption="Güvenli `split_at_mut` fonksiyonunun kullanımı">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-04/src/main.rs:here}}
```

</Listing>

Bu fonksiyonu yalnızca safe Rust kullanarak uygulayamayız. Bir deneme, derlenmeyecek olan Liste 20-5'teki gibi görünebilir. Basitlik adına, `split_at_mut` öğesini metot yerine bir fonksiyon olarak ve generic bir tür `T` yerine yalnızca `i32` değerlerinin slice'ları için uygulayacağız.

<Listing number="20-5" caption="`split_at_mut` öğesinin yalnızca safe Rust kullanılarak uygulanma denemesi">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-05/src/main.rs:here}}
```

</Listing>

Bu fonksiyon önce slice'ın toplam uzunluğunu alır. Ardından, parametre olarak verilen indeksin uzunluktan küçük veya ona eşit olup olmadığını kontrol ederek bu indeksin slice içinde olduğunu doğrular. Bu doğrulama, slice'ı bölmek için uzunluktan büyük bir indeks geçirirsek, fonksiyonun o indeksi kullanmaya çalışmadan önce panic vereceği anlamına gelir.

Sonra bir tuple içinde iki değiştirilebilir slice döndürürüz: biri orijinal slice'ın başından `mid` indeksine kadar, diğeri `mid` öğesinden slice'ın sonuna kadar.

Liste 20-5'teki kodu derlemeye çalıştığımızda bir hata alırız:

```console
{{#include ../listings/ch20-advanced-features/listing-20-05/output.txt}}
```

Rust'ın ödünç alma denetleyicisi slice'ın farklı bölümlerini ödünç aldığımızı anlayamaz; yalnızca aynı slice'tan iki kez ödünç aldığımızı bilir. Bir slice'ın farklı bölümlerini ödünç almak temelde sorun değildir çünkü iki slice çakışmaz, ancak Rust bunu bilecek kadar akıllı değildir. Kodun sorunsuz olduğunu bildiğimiz ama Rust'ın bilmediği durumlarda unsafe koda başvurma zamanı gelmiştir.

Liste 20-6, `split_at_mut` uygulamasını çalışır hale getirmek için bir `unsafe` bloğunun, bir raw pointer'ın ve bazı unsafe fonksiyon çağrılarının nasıl kullanılacağını gösterir.

<Listing number="20-6" caption="`split_at_mut` fonksiyonunun uygulamasında unsafe kod kullanma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-06/src/main.rs:here}}
```

</Listing>

Bölüm 4'teki [“Slice Türü”][the-slice-type]<!-- ignore --> bölümünden, bir slice'ın bir veriye pointer ile slice'ın uzunluğundan oluştuğunu hatırlayın. Bir slice'ın uzunluğunu almak için `len` metodunu, slice'ın raw pointer'ına erişmek için de `as_mut_ptr` metodunu kullanırız. Bu durumda, `i32` değerlerine yönelik değiştirilebilir bir slice'a sahip olduğumuz için `as_mut_ptr`, `*mut i32` türünde bir raw pointer döndürür; biz de bunu `ptr` değişkeninde sakladık.

`mid` indeksinin slice içinde olduğuna dair doğrulamayı koruyoruz. Sonra unsafe koda geliyoruz: `slice::from_raw_parts_mut` fonksiyonu bir raw pointer ve bir uzunluk alır ve bir slice oluşturur. Bu fonksiyonu, `ptr` öğesinden başlayan ve `mid` öğe uzunluğunda olan bir slice oluşturmak için kullanırız. Ardından, `mid` öğesinden başlayan bir raw pointer almak için `mid` argümanıyla `ptr` üzerinde `add` metodunu çağırırız ve bu pointer ile `mid` sonrasındaki kalan öğe sayısını uzunluk olarak kullanarak bir slice oluştururuz.

`slice::from_raw_parts_mut` fonksiyonu unsafe'tir çünkü bir raw pointer alır ve bu pointer'ın geçerli olduğuna güvenmek zorundadır. Raw pointer'lar üzerindeki `add` metodu da unsafe'tir çünkü offset konumunun da geçerli bir pointer olduğuna güvenmek zorundadır. Bu nedenle, `slice::from_raw_parts_mut` ve `add` çağrılarımızı yapabilmek için çağrılarımızın etrafına bir `unsafe` bloğu koymamız gerekti. Koda bakarak ve `mid` öğesinin `len` değerinden küçük veya ona eşit olması gerektiğine dair doğrulamayı ekleyerek, `unsafe` bloğu içinde kullanılan tüm raw pointer'ların slice içindeki verilere işaret eden geçerli pointer'lar olacağını söyleyebiliriz. Bu, `unsafe` öğesinin kabul edilebilir ve uygun bir kullanımıdır.

Ortaya çıkan `split_at_mut` fonksiyonunu `unsafe` olarak işaretlememize gerek olmadığını ve bu fonksiyonu safe Rust'tan çağırabileceğimizi unutmayın. Bu fonksiyonun erişebildiği verilerden yalnızca geçerli pointer'lar oluşturduğu için, `unsafe` kodunu güvenli bir şekilde kullanan bir fonksiyon uygulamasıyla unsafe koda güvenli bir soyutlama oluşturduk.

Buna karşılık, Liste 20-7'de `slice::from_raw_parts_mut` kullanımı, slice kullanıldığında büyük olasılıkla çöker. Bu kod rastgele bir bellek konumu alır ve 10.000 öğe uzunluğunda bir slice oluşturur.

<Listing number="20-7" caption="Rastgele bir bellek konumundan slice oluşturma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-07/src/main.rs:here}}
```

</Listing>

Bu rastgele konumdaki belleğe sahip değiliz ve bu kodun oluşturduğu slice'ın geçerli `i32` değerleri içerdiğine dair hiçbir garanti yoktur. `values` öğesini geçerli bir slice'mış gibi kullanmaya çalışmak tanımsız davranışla sonuçlanır.

#### Harici Kodu Çağırmak için `extern` Fonksiyonlarını Kullanmak {#using-extern-functions-to-call-external-code}

Bazen Rust kodunuzun başka bir dilde yazılmış kodla etkileşime girmesi gerekebilir. Bunun için Rust, bir programlama dilinin fonksiyonlar tanımlamasına ve farklı (yabancı) bir programlama dilinin bu fonksiyonları çağırmasına olanak tanıyan bir yol olan _Foreign Function Interface (FFI)_ oluşturulmasını ve kullanılmasını kolaylaştıran `extern` anahtar kelimesine sahiptir.

Listing 20-8, C standart kütüphanesindeki `abs` fonksiyonuyla bir entegrasyonun nasıl kurulacağını gösterir. `extern` blokları içinde bildirilen fonksiyonları Rust kodundan çağırmak genellikle güvenli değildir, bu nedenle `extern` blokları da `unsafe` olarak işaretlenmelidir. Bunun nedeni, diğer dillerin Rust'ın kurallarını ve garantilerini uygulamaması ve Rust'ın bunları denetleyememesidir; dolayısıyla güvenliği sağlamak programcının sorumluluğuna düşer.

<Listing number="20-8" file-name="src/main.rs" caption="Başka bir dilde tanımlanmış bir `extern` fonksiyonunu bildirme ve çağırma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-08/src/main.rs}}
```

</Listing>

`unsafe extern "C"` bloğu içinde, çağırmak istediğimiz başka bir dilden harici fonksiyonların adlarını ve imzalarını listeleriz. `"C"` kısmı, harici fonksiyonun hangi _uygulama ikili arayüzünü (application binary interface, ABI)_ kullandığını tanımlar: ABI, fonksiyonun assembly düzeyinde nasıl çağrılacağını tanımlar. `"C"` ABI en yaygın olanıdır ve C programlama dilinin ABI'sini izler. Rust'ın desteklediği tüm ABI'ler hakkında bilgi [Rust Referansı][ABI]'nda mevcuttur.

Bir `unsafe extern` bloğu içinde bildirilen her öğe örtük olarak güvenli değildir. Ancak bazı FFI fonksiyonları çağrılması *güvenli* olan fonksiyonlardır. Örneğin, C'nin standart kütüphanesindeki `abs` fonksiyonunun bellek güvenliğiyle ilgili herhangi bir değerlendirmesi yoktur ve herhangi bir `i32` ile çağrılabileceğini biliyoruz. Bu gibi durumlarda, söz konusu fonksiyonun bir `unsafe extern` bloğunda yer almasına rağmen çağrılmasının güvenli olduğunu belirtmek için `safe` anahtar kelimesini kullanabiliriz. Bu değişikliği yaptığımızda, Listing 20-9'da gösterildiği gibi onu çağırmak artık bir `unsafe` bloğu gerektirmez.

<Listing number="20-9" file-name="src/main.rs" caption="Bir `unsafe extern` bloğu içindeki bir fonksiyonu açıkça `safe` olarak işaretleme ve onu güvenli biçimde çağırma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-09/src/main.rs}}
```

</Listing>

Bir fonksiyonu `safe` olarak işaretlemek onu doğası gereği güvenli kılmaz! Aksine bu, Rust'a onun güvenli olduğuna dair verdiğiniz bir söz gibidir. Bu sözün tutulduğundan emin olmak hâlâ sizin sorumluluğunuzdadır!

#### Diğer Dillerden Rust Fonksiyonlarını Çağırma {#calling-rust-functions-from-other-languages}

Diğer dillerin Rust fonksiyonlarını çağırmasına izin veren bir arayüz oluşturmak için `extern` da kullanabiliriz. Baştan sona bir `extern` bloğu oluşturmak yerine, ilgili fonksiyonun `fn` anahtar kelimesinin hemen öncesine `extern` anahtar kelimesini ekler ve kullanılacak ABI'yi belirtiriz. Ayrıca Rust derleyicisine bu fonksiyonun adını bozmamasını söylemek için bir `#[unsafe(no_mangle)]` eklememiz gerekir. _Name mangling_, bir derleyicinin bir fonksiyona verdiğimiz adı, derleme sürecinin diğer bölümlerinin kullanması için daha fazla bilgi içeren ancak insan tarafından okunabilirliği daha düşük olan farklı bir adla değiştirmesidir. Her programlama dili derleyicisi adları biraz farklı şekilde bozar; bu nedenle bir Rust fonksiyonunun diğer diller tarafından adlandırılabilmesi için Rust derleyicisinin ad bozmasını devre dışı bırakmalıyız. Bu güvensizdir (unsafe), çünkü yerleşik ad bozma olmadan kütüphaneler arasında ad çakışmaları olabilir; dolayısıyla seçtiğimiz adın bozma olmadan dışa aktarılmasının güvenli olduğundan emin olmak bizim sorumluluğumuzdur.

Aşağıdaki örnekte `call_from_c` fonksiyonunu, paylaşılan bir kütüphaneye derlendikten ve C'den bağlandıktan sonra C kodundan erişilebilir hale getiriyoruz:

```
#[unsafe(no_mangle)]
pub extern "C" fn call_from_c() {
    println!("Just called a Rust function from C!");
}
```

`extern` öğesinin bu kullanımı, `extern` bloğunda değil yalnızca attribute içinde `unsafe` gerektirir.

### Değiştirilebilir bir static değişkene erişme veya onu değiştirme {#accessing-or-modifying-a-mutable-static-variable}

Bu kitapta henüz global değişkenlerden bahsetmedik. Rust bu değişkenleri destekler, ancak bunlar Rust'ın sahiplik kurallarıyla sorunlu olabilir. İki thread aynı değiştirilebilir global değişkene erişirse bu bir data race'e yol açabilir.

Rust'ta global değişkenlere _static_ değişkenler denir. Listing 20-10, değeri bir string slice olan bir static değişkenin örnek bir bildirimini ve kullanımını gösterir.

<Listing number="20-10" file-name="src/main.rs" caption="Değiştirilemez bir static değişkeni tanımlama ve kullanma">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-10/src/main.rs}}
```

</Listing>

Static değişkenler, Bölüm 3'teki [“Sabitlerin Bildirilmesi”][constants]<!-- ignore --> bölümünde ele aldığımız sabitlere benzer. Static değişkenlerin adları geleneksel olarak `SCREAMING_SNAKE_CASE` biçimindedir. Static değişkenler yalnızca `'static` lifetime'ına sahip reference'ları saklayabilir; bu da Rust compiler'ının lifetime'ı çıkarabileceği ve bunu açıkça belirtmemizin gerekmediği anlamına gelir. Değiştirilemez bir static değişkene erişmek safe'tir.

Sabitler ile değiştirilemez static değişkenler arasındaki ince bir fark, bir static değişkendeki değerlerin bellekte sabit bir adrese sahip olmasıdır. Değeri kullanmak her zaman aynı veriye erişir. Sabitler ise kullanıldıkları her seferinde verilerini çoğaltabilir. Bir diğer fark da static değişkenlerin değiştirilebilir olabilmesidir. Değiştirilebilir static değişkenlere erişmek ve onları değiştirmek _unsafe_'tır. Listing 20-11, `COUNTER` adlı değiştirilebilir bir static değişkenin nasıl bildirileceğini, erişileceğini ve değiştirileceğini gösterir.

<Listing number="20-11" file-name="src/main.rs" caption="Değiştirilebilir bir static değişkenden okumak veya ona yazmak unsafe'tır.">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-11/src/main.rs}}
```

</Listing>

Normal değişkenlerde olduğu gibi, değiştirilebilirliği `mut` anahtar kelimesiyle belirtiriz. `COUNTER` üzerinden okuyan veya ona yazan her kod bir `unsafe` bloğu içinde olmalıdır. Listing 20-11'deki kod derlenir ve tek thread'li olduğu için beklediğimiz gibi `COUNTER: 3` yazdırır. `COUNTER` değişkenine birden fazla thread'in erişmesi büyük olasılıkla data race'lere yol açar, dolayısıyla bu tanımsız davranıştır (undefined behavior). Bu nedenle, tüm fonksiyonu `unsafe` olarak işaretlememiz ve güvenlik sınırlamasını belgelememiz gerekir; böylece fonksiyonu çağıran herkes neyi güvenli şekilde yapmasına izin verildiğini ve neyin verilmediğini bilir.

Ne zaman bir unsafe fonksiyon yazsak, `SAFETY` ile başlayan ve çağıranın fonksiyonu güvenli şekilde çağırmak için ne yapması gerektiğini açıklayan bir yorum yazmak idiomatiktir. Benzer şekilde, ne zaman unsafe bir işlem gerçekleştirsek, güvenlik kurallarının nasıl korunduğunu açıklamak için `SAFETY` ile başlayan bir yorum yazmak idiomatiktir.

Ayrıca compiler, bir compiler lint'i aracılığıyla değiştirilebilir bir static değişkene reference oluşturmaya yönelik her girişimi varsayılan olarak reddeder. Ya bir `#[allow(static_mut_refs)]` annotation'ı ekleyerek bu lint'in korumalarından açıkça vazgeçmelisiniz ya da değiştirilebilir static değişkene ham borrow operatörlerinden biriyle oluşturulmuş bir raw pointer üzerinden erişmelisiniz. Bu, bu kod listing'inde `println!` içinde kullanıldığında olduğu gibi, reference'ın görünmez şekilde oluşturulduğu durumları da kapsar. Static değiştirilebilir değişkenlere reference'ların raw pointer'lar aracılığıyla oluşturulmasını zorunlu kılmak, bunları kullanmaya yönelik güvenlik gereksinimlerini daha belirgin hale getirmeye yardımcı olur.

Global olarak erişilebilir değiştirilebilir verilerle, hiç data race olmadığından emin olmak zordur; Rust'ın değiştirilebilir static değişkenleri unsafe saymasının nedeni budur. Mümkün olan yerlerde, compiler'ın farklı thread'lerden veri erişiminin güvenli şekilde yapıldığını denetlemesi için Bölüm 16'da ele aldığımız eşzamanlılık tekniklerini ve thread-safe smart pointer'ları kullanmak tercih edilir.

### Unsafe Bir Trait'i Uygulamak {#implementing-an-unsafe-trait}

Bir unsafe trait uygulamak için `unsafe` kullanabiliriz. Bir trait, yöntemlerinden en az birinin derleyicinin doğrulayamadığı bir invariant'ı olduğunda unsafe olur. Bir trait'in `unsafe` olduğunu, `unsafe` anahtar kelimesini `trait` öncesine ekleyerek ve trait uygulamasını da `unsafe` olarak işaretleyerek bildiririz; Liste 20-12'de gösterildiği gibi.

<Listing number="20-12" caption="Bir unsafe trait tanımlama ve uygulama">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-12/src/main.rs:here}}
```

</Listing>

`unsafe impl` kullanarak, derleyicinin doğrulayamadığı invariant'ları koruyacağımıza söz vermiş oluruz.

Örnek olarak, `Send` ve `Sync` marker trait'lerini hatırlayın; bunları 16. Bölüm'deki [“`Send` ve `Sync` ile Genişletilebilir Eşzamanlılık”][send-and-sync]<!-- ignore --> bölümünde ele almıştık: Derleyici, türlerimiz tamamen `Send` ve `Sync` uygulayan diğer türlerden oluşuyorsa bu trait'leri otomatik olarak uygular. Raw pointer'lar gibi `Send` veya `Sync` uygulamayan bir tür içeren bir tür uygularsak ve bu türü `Send` veya `Sync` olarak işaretlemek istersek, `unsafe` kullanmalıyız. Rust, türümüzün thread'ler arasında güvenle gönderilebileceğine veya birden çok thread'den erişilebileceğine dair garantileri koruduğunu doğrulayamaz; bu nedenle bu kontrolleri elle yapmamız ve `unsafe` ile bunu belirtmemiz gerekir.

### Bir Union'ın Alanlarına Erişme {#accessing-fields-of-a-union}

Yalnızca `unsafe` ile çalışan son işlem, bir union'ın alanlarına erişmektir. Bir *union*, bir `struct`'a benzer, ancak belirli bir örnekte aynı anda yalnızca bildirilen alanlardan biri kullanılır. Union'lar öncelikle C kodundaki union'larla arayüz oluşturmak için kullanılır. Union alanlarına erişmek unsafe'tır çünkü Rust, union örneğinde o anda saklanan verinin türünü garanti edemez. Union'lar hakkında daha fazlasını [the Rust Reference][unions]'ta öğrenebilirsiniz.

### Miri'yi Kullanarak Unsafe Kodu Kontrol Etme {#using-miri-to-check-unsafe-code}

Unsafe kod yazarken, yazdıklarınızın gerçekten güvenli ve doğru olduğunu kontrol etmek isteyebilirsiniz. Bunu yapmanın en iyi yollarından biri, tanımsız davranışı saptamaya yönelik resmi bir Rust aracı olan Miri'yi kullanmaktır. Borrow checker derleme zamanında çalışan _statik_ bir araçken, Miri çalışma zamanında çalışan _dinamik_ bir araçtır. Programınızı veya test paketini çalıştırarak ve Rust'ın nasıl çalışması gerektiğine dair anladığı kuralları ihlal ettiğiniz durumları tespit ederek kodunuzu kontrol eder.

Miri'yi kullanmak Rust'ın nightly bir derlemesini gerektirir (bunu [Ek G: Rust Nasıl Yapılır ve “Nightly Rust”][nightly]<!-- ignore --> bölümünde daha fazla ele alıyoruz). Hem nightly bir Rust sürümü hem de Miri aracını `rustup
+nightly component add miri` yazarak kurabilirsiniz. Bu, projenizin kullandığı Rust sürümünü değiştirmez; yalnızca aracı sisteminize ekler, böylece istediğiniz zaman kullanabilirsiniz. Bir projede Miri'yi `cargo +nightly miri run` veya `cargo +nightly miri test` yazarak çalıştırabilirsiniz.

Bunun ne kadar faydalı olabileceğine bir örnek için Listing 20-7'ye karşı çalıştırdığımızda ne olduğuna bakalım.

```console
{{#include ../listings/ch20-advanced-features/listing-20-07/output.txt}}
```

Miri, bir tamsayıyı pointer'a dönüştürdüğümüzü ve bunun bir sorun olabileceğini doğru şekilde uyarır, ancak pointer'ın nereden geldiğini bilmediği için bir sorunun var olup olmadığını belirleyemez. Ardından Miri, Listing 20-7'nin tanımsız davranış sergilediği yerde bir hata döndürür çünkü bir dangling pointer'ımız vardır. Miri sayesinde artık tanımsız davranış riski olduğunu biliyoruz ve kodu nasıl güvenli hale getirebileceğimizi düşünebiliriz. Bazı durumlarda Miri, hataların nasıl düzeltileceğine dair önerilerde bile bulunabilir.

Miri, unsafe kod yazarken hata yapabileceğiniz her şeyi yakalamaz. Miri dinamik bir analiz aracıdır, bu nedenle yalnızca gerçekten çalıştırılan koddaki sorunları yakalar. Bu, yazdığınız unsafe koda dair güveninizi artırmak için onu iyi test teknikleriyle birlikte kullanmanız gerekeceği anlamına gelir. Miri ayrıca kodunuzun sağlam olmamasına (unsound) yol açabilecek her olası durumu da kapsamaz.

Başka bir deyişle: Miri bir sorunu _yakalarsa_, bir hata olduğunu bilirsiniz; ancak Miri'nin bir hatayı _yakalamaması_, bir sorun olmadığı anlamına gelmez. Yine de pek çok şeyi yakalayabilir. Bu bölümdeki diğer unsafe kod örneklerinde çalıştırmayı deneyin ve ne dediğine bakın!

Miri hakkında daha fazlasını [GitHub deposunda][miri] öğrenebilirsiniz.

<!-- Old headings. Do not remove or links may break. -->

<a id="when-to-use-unsafe-code"></a>

### Unsafe Kodun Doğru Kullanımı {#using-unsafe-code-correctly}

Az önce tartışılan beş süper güçten birini kullanmak için `unsafe` kullanmak yanlış değildir, hatta hoş bile karşılanabilir; ancak `unsafe` kodunu doğru hale getirmek daha zordur çünkü derleyici bellek güvenliğini korumaya yardımcı olamaz. `unsafe` kodunu kullanmak için bir nedeniniz olduğunda bunu yapabilirsiniz ve açık `unsafe` ek açıklamasına sahip olmak, sorunlar ortaya çıktığında kaynağını izlemeyi kolaylaştırır. Unsafe kod yazdığınızda, yazdığınız kodun Rust'ın kurallarına uyduğundan daha emin olmanıza yardımcı olması için Miri'yi kullanabilirsiniz.

Unsafe Rust ile etkili bir şekilde çalışma konusunda çok daha derinlemesine bir inceleme için Rust'ın `unsafe` için resmi rehberi olan [The Rustonomicon][nomicon] kitabını okuyun.

[dangling-references]: ch04-02-references-and-borrowing.html#dangling-references
[ABI]: ../reference/items/external-blocks.html#abi
[constants]: ch03-01-variables-and-mutability.html#declaring-constants
[send-and-sync]: ch16-04-extensible-concurrency-sync-and-send.html
[the-slice-type]: ch04-03-slices.html#the-slice-type
[unions]: ../reference/items/unions.html
[miri]: https://github.com/rust-lang/miri
[editions]: appendix-05-editions.html
[nightly]: appendix-07-nightly-rust.html
[nomicon]: https://doc.rust-lang.org/nomicon/
