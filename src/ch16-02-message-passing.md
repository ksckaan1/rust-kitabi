<!-- Old headings. Do not remove or links may break. -->

<a id="using-message-passing-to-transfer-data-between-threads"></a>

## Mesaj Geçirme ile Thread'ler Arasında Veri Aktarımı {#transfer-data-between-threads-with-message-passing}

Güvenli eşzamanlılığı sağlamanın giderek popülerleşen bir yaklaşımı, thread'lerin veya aktörlerin birbirlerine veri içeren mesajlar göndererek iletişim kurduğu mesaj geçirmedir. İşte bu fikir, [Go dili belgelerinde](https://golang.org/doc/effective_go.html#concurrency) yer alan bir sloganda şöyle ifade edilir: “Belleği paylaşarak iletişim kurmayın; bunun yerine iletişim kurarak belleği paylaşın.”

Mesaj göndererek eşzamanlılığı gerçekleştirmek için Rust'ın standart kütüphanesi kanalların bir uygulamasını sağlar. Bir _kanal_, verilerin bir thread'den diğerine gönderildiği genel bir programlama kavramıdır.

Programlamada bir kanalı, dere veya nehir gibi yönlü bir su kanalı gibi düşünebilirsiniz. Bir nehre lastik ördek gibi bir şey bırakırsanız, su yolunun sonuna doğru akış aşağı ilerleyecektir.

Bir kanalın iki yarısı vardır: bir verici ve bir alıcı. Verici yarısı, lastik ördeği nehre bıraktığınız akış yukarı konumdur; alıcı yarısı ise lastik ördeğin akış aşağıda son bulduğu yerdir. Kodunuzun bir kısmı göndermek istediğiniz verilerle verici üzerindeki metotları çağırır, başka bir kısmı ise gelen mesajlar için alıcı ucu kontrol eder. Verici veya alıcı yarısından biri drop edilirse kanalın _kapalı_ olduğu söylenir.

Burada, değerler üretip bunları bir kanaldan gönderen bir thread ile değerleri alıp yazdıran başka bir thread içeren bir programa doğru ilerleyeceğiz. Özelliği göstermek için kanal kullanarak thread'ler arasında basit değerler göndereceğiz. Tekniğe alıştığınızda, kanalları birbirleriyle iletişim kurması gereken herhangi bir thread için kullanabilirsiniz; örneğin bir sohbet sistemi veya birçok thread'in bir hesaplamanın parçalarını gerçekleştirip sonuçları birleştiren tek bir thread'e gönderdiği bir sistem.

İlk olarak, Listing 16-6'da bir kanal oluşturacağız ancak onunla henüz bir şey yapmayacağız. Bunun henüz derlenmeyeceğini unutmayın, çünkü Rust kanal üzerinden ne tür değerler göndermek istediğimizi söyleyemez.

<Listing number="16-6" file-name="src/main.rs" caption="Bir kanal oluşturma ve iki yarıyı `tx` ve `rx` değişkenlerine atama">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-06/src/main.rs}}
```

</Listing>

`mpsc::channel` fonksiyonunu kullanarak yeni bir kanal oluşturuyoruz; `mpsc`, _multiple producer, single consumer_ (çoklu üretici, tek tüketici) anlamına gelir. Kısaca, Rust'ın standart kütüphanesinin kanalları uygulama biçimi, bir kanalın değer üreten birden çok _gönderen_ ucuna ancak bu değerleri tüketen yalnızca bir _alıcı_ ucuna sahip olabileceği anlamına gelir. Birden çok derenin tek bir büyük nehirde birleştiğini düşünün: Bu derelerden herhangi birinden gönderilen her şey sonunda tek bir nehirde toplanacaktır. Şimdilik tek bir üreticiyle başlayacağız, ancak bu örneği çalıştırdığımızda birden çok üretici ekleyeceğiz.

`mpsc::channel` fonksiyonu bir tuple döndürür; ilk öğesi gönderen uçtur—verici—ve ikinci öğesi alan uçtur—alıcı. `tx` ve `rx` kısaltmaları birçok alanda geleneksel olarak sırasıyla _transmitter_ (verici) ve _receiver_ (alıcı) için kullanılır; bu nedenle her bir ucu belirtmek için değişkenlerimizi bu şekilde adlandırıyoruz. Tuple'ları parçalara ayıran bir pattern içeren bir `let` ifadesi kullanıyoruz; `let` ifadelerinde pattern kullanımını ve destructuring'i 19. Bölüm'de ele alacağız. Şimdilik, bir `let` ifadesini bu şekilde kullanmanın `mpsc::channel` tarafından döndürülen tuple'ın parçalarını çıkarmak için pratik bir yaklaşım olduğunu bilin.

Gönderen ucu oluşturulan bir thread'e taşıyalım ve Listing 16-7'de gösterildiği gibi, oluşturulan thread'in ana thread ile iletişim kurması için bir string göndermesini sağlayalım. Bu, lastik ördeği nehrin akış yukarısına bırakmaya veya bir thread'den diğerine sohbet mesajı göndermeye benzer.

<Listing number="16-7" file-name="src/main.rs" caption='Bir thread oluşturup `tx` değişkenini ona taşıma ve `"hi"` gönderme'>

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-07/src/main.rs}}
```

</Listing>

Yine, yeni bir thread oluşturmak için `thread::spawn` kullanıyoruz ve ardından oluşturulan thread'in `tx` sahipliğine sahip olması için `move` kullanarak `tx` değişkenini closure içine taşıyoruz. Oluşturulan thread'in kanal üzerinden mesaj gönderebilmesi için vericinin sahibi olması gerekir.

Vericinin, göndermek istediğimiz değeri alan bir `send` metodu vardır. `send` metodu bir `Result<T, E>` türü döndürür; dolayısıyla alıcı zaten drop edilmişse ve değerin gönderileceği bir yer yoksa, gönderme işlemi bir hata döndürecektir. Bu örnekte, hata durumunda panic oluşturmak için `unwrap` çağırıyoruz. Ancak gerçek bir uygulamada bunu düzgün şekilde ele alırdık: Doğru hata işleme stratejilerini gözden geçirmek için 9. Bölüm'e dönün.

Listing 16-8'de, değeri ana thread içinde alıcıdan alacağız. Bu, lastik ördeği nehrin sonunda sudan almaya veya bir sohbet mesajını almaya benzer.

<Listing number="16-8" file-name="src/main.rs" caption='Ana thread içinde `"hi"` değerini alma ve yazdırma'>

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-08/src/main.rs}}
```

</Listing>

Alıcının iki kullanışlı metodu vardır: `recv` ve `try_recv`. `recv` kullanıyoruz; _receive_ (alma) kelimesinin kısaltmasıdır ve kanaldan bir değer gönderilene kadar ana thread'in yürütülmesini engelleyip bekler. Bir değer gönderildiğinde, `recv` onu bir `Result<T, E>` içinde döndürür. Verici kapandığında, `recv` artık başka değer gelmeyeceğini belirtmek için bir hata döndürür.

`try_recv` metodu bloke etmez; bunun yerine hemen bir `Result<T, E>` döndürür: bir mesaj varsa mesajı tutan bir `Ok` değeri, bu sefer hiç mesaj yoksa bir `Err` değeri. Bu thread'in mesajları beklerken yapacak başka işleri varsa `try_recv` kullanmak faydalıdır: Belirli aralıklarla `try_recv` çağıran, bir mesaj varsa onu işleyen ve aksi halde tekrar kontrol edene kadar bir süre başka işler yapan bir döngü yazabiliriz.

Bu örnekte basitlik için `recv` kullandık; ana thread'in mesajları beklemekten başka yapacak işi yok, bu nedenle ana thread'i bloke etmek uygundur.

Listing 16-8'deki kodu çalıştırdığımızda, ana thread'den yazdırılan değeri göreceğiz:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
Got: hi
```

Harika!

<!-- Old headings. Do not remove or links may break. -->

<a id="channels-and-ownership-transference"></a>

### Kanallar Aracılığıyla Sahipliği Aktarma {#transferring-ownership-through-channels}

Sahiplik kuralları mesaj göndermede hayati bir rol oynar; çünkü güvenli, eşzamanlı kod yazmanıza yardımcı olurlar. Eşzamanlı programlamada hataları önlemek, Rust programlarınız boyunca sahiplik üzerine düşünmenin avantajıdır. Kanalların ve sahipliğin sorunları önlemek için nasıl birlikte çalıştığını göstermek adına bir deney yapalım: `val` değerini kanaldan gönderdikten _sonra_ oluşturulan thread içinde kullanmayı deneyeceğiz. Bu kodun neden izin verilmediğini görmek için Listing 16-9'daki kodu derlemeyi deneyin.

<Listing number="16-9" file-name="src/main.rs" caption="`val` değerini kanaldan gönderdikten sonra onu kullanmayı deneme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-09/src/main.rs}}
```

</Listing>

Burada, `tx.send` aracılığıyla kanaldan gönderdikten sonra `val` değerini yazdırmayı deniyoruz. Buna izin verilmesi kötü bir fikir olurdu: Değer başka bir thread'e gönderildikten sonra, o thread değeri biz yeniden kullanmaya çalışmadan önce onu değiştirebilir ya da drop edebilir. Muhtemelen diğer thread'in değişiklikleri tutarsız veya mevcut olmayan veriler nedeniyle hatalara ya da beklenmeyen sonuçlara yol açabilir. Ancak Listing 16-9'daki kodu derlemeye çalışırsak Rust bize bir hata verir:

```console
{{#include ../listings/ch16-fearless-concurrency/listing-16-09/output.txt}}
```

Eşzamanlılık hatamız bir derleme zamanı hatasına neden oldu. `send` fonksiyonu parametresinin sahipliğini alır ve değer taşındığında receiver onun sahipliğini alır. Bu, değeri gönderdikten sonra yanlışlıkla tekrar kullanmamızı engeller; sahiplik sistemi her şeyin yolunda olduğunu denetler.

<!-- Old headings. Do not remove or links may break. -->

<a id="sending-multiple-values-and-seeing-the-receiver-waiting"></a>

### Birden Fazla Değer Gönderme {#sending-multiple-values}

Listing 16-8'deki kod derlendi ve çalıştı, ancak iki ayrı thread'in channel üzerinden birbirleriyle konuştuğunu bize net bir şekilde göstermedi.

Listing 16-10'da, Listing 16-8'deki kodun eşzamanlı olarak çalıştığını kanıtlayacak bazı değişiklikler yaptık: Oluşturulan thread artık birden fazla mesaj gönderecek ve her mesaj arasında bir saniye duracak.

<Listing number="16-10" file-name="src/main.rs" caption="Birden fazla mesaj gönderme ve her biri arasında duraklama">

```rust,noplayground
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-10/src/main.rs}}
```

</Listing>

Bu sefer, oluşturulan thread'de main thread'e göndermek istediğimiz string'lerden oluşan bir vector var. Bunların üzerinde iterate ediyor, her birini ayrı ayrı gönderiyor ve her biri arasında `thread::sleep` fonksiyonunu bir saniyelik bir `Duration` değeriyle çağırarak duraklıyoruz.

Main thread'de artık `recv` fonksiyonunu açıkça çağırmıyoruz: Bunun yerine `rx`'i bir iterator olarak ele alıyoruz. Alınan her değer için onu yazdırıyoruz. Channel kapandığında iterasyon sona erecek.

Listing 16-10'daki kodu çalıştırdığınızda, her satır arasında bir saniyelik duraklamayla aşağıdaki çıktıyı görmelisiniz:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
Got: hi
Got: from
Got: the
Got: thread
```

Main thread'deki `for` döngüsünde duraklatan veya geciktiren herhangi bir kodumuz olmadığından, main thread'in oluşturulan thread'den değerler almayı beklediğini söyleyebiliriz.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-multiple-producers-by-cloning-the-transmitter"></a>

### Birden Fazla Producer Oluşturma {#creating-multiple-producers}

Daha önce `mpsc`'nin _multiple producer, single consumer_ kısaltması olduğundan bahsetmiştik. Şimdi `mpsc`'yi kullanıma sokalım ve Listing 16-10'daki kodu genişleterek hepsi aynı receiver'a değer gönderen birden fazla thread oluşturalım. Bunu, Listing 16-11'de gösterildiği gibi transmitter'ı klonlayarak yapabiliriz.

<Listing number="16-11" file-name="src/main.rs" caption="Birden fazla producer'dan birden fazla mesaj gönderme">

```rust,noplayground
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-11/src/main.rs:here}}
```

</Listing>

Bu sefer, ilk oluşturulan thread'i yaratmadan önce transmitter üzerinde `clone` çağırıyoruz. Bu bize ilk oluşturulan thread'e geçirebileceğimiz yeni bir transmitter verir. Orijinal transmitter'ı ikinci bir oluşturulan thread'e geçiriyoruz. Bu bize, her biri tek receiver'a farklı mesajlar gönderen iki thread verir.

Kodu çalıştırdığınızda çıktınız şuna benzer olmalıdır:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
Got: hi
Got: more
Got: from
Got: messages
Got: for
Got: the
Got: thread
Got: you
```

Sisteminize bağlı olarak değerleri farklı bir sırada görebilirsiniz. Eşzamanlılığı hem ilginç hem de zor kılan şey budur. Farklı thread'lerde `thread::sleep`'e çeşitli değerler vererek deney yaparsanız, her çalıştırma daha belirlenimsiz olur ve her seferinde farklı çıktı üretir.

Kanalların nasıl çalıştığına baktığımıza göre, şimdi eşzamanlılığın farklı bir yöntemine bakalım.
