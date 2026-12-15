<!-- Old headings. Do not remove or links may break. -->

<a id="concurrency-with-async"></a>

## Async ile Eşzamanlılığı Uygulamak {#applying-concurrency-with-async}

Bu bölümde, 16. Bölüm'de thread'lerle ele aldığımız eşzamanlılık zorluklarından bazılarına async'i uygulayacağız. Orada temel fikirlerin birçoğundan zaten bahsettiğimiz için bu bölümde thread'ler ile future'lar arasındaki farklara odaklanacağız.

Birçok durumda async kullanarak eşzamanlılıkla çalışmaya yönelik API'ler, thread'lerle çalışmaya yönelik olanlara çok benzerdir. Diğer durumlarda ise oldukça farklı olurlar. API'ler thread'ler ve async arasında _benzer görünse_ bile, çoğu zaman farklı davranışlara sahiptirler ve neredeyse her zaman farklı performans özellikleri gösterirler.

<!-- Old headings. Do not remove or links may break. -->

<a id="counting"></a>

### `spawn_task` ile Yeni Bir Görev Oluşturma {#creating-a-new-task-with-spawn_task}

16. Bölüm'deki [“`spawn` ile Yeni Bir Thread Oluşturma”][thread-spawn]<!-- ignore --> bölümünde ele aldığımız ilk işlem, iki ayrı thread üzerinde yukarı saymaktı. Aynısını async kullanarak yapalım. `trpl` crate'i, `thread::spawn` API'sine çok benzer görünen bir `spawn_task` fonksiyonu ve `thread::sleep` API'sinin async sürümü olan bir `sleep` fonksiyonu sunar. Bu ikisini birlikte kullanarak sayma örneğini uygulayabiliriz; Listing 17-6'da gösterildiği gibi.

<Listing number="17-6" caption="Ana görev başka bir şey yazdırırken tek bir şey yazdırmak için yeni bir görev oluşturma" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-06/src/main.rs:all}}
```

</Listing>

Başlangıç noktamız olarak `main` fonksiyonumuzu `trpl::block_on` ile kuruyoruz, böylece en üst düzey fonksiyonumuz async olabiliyor.

> Not: Bu noktadan itibaren bölüm boyunca her örnek, `main` içinde `trpl::block_on` ile aynı sarmalama kodunu içerecek; bu yüzden `main` için yaptığımız gibi çoğu zaman bunu atlayacağız. Kodunuza eklemeyi unutmayın!

Ardından o blok içinde, her biri bir `trpl::sleep` çağrısı içeren iki döngü yazıyoruz; bu çağrı, bir sonraki mesajı göndermeden önce yarım saniye (500 milisaniye) bekler. Bir döngüyü bir `trpl::spawn_task` gövdesine, diğerini de üst düzey `for` döngüsüne koyuyoruz. Ayrıca `sleep` çağrılarından sonra bir `await` ekliyoruz.

Bu kod, thread tabanlı uygulamaya benzer şekilde davranır; buna, çalıştırdığınızda kendi terminalinizde mesajların farklı bir sırada görünebilmesi de dahildir:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
hi number 1 from the second task!
hi number 1 from the first task!
hi number 2 from the first task!
hi number 2 from the second task!
hi number 3 from the first task!
hi number 3 from the second task!
hi number 4 from the first task!
hi number 4 from the second task!
hi number 5 from the first task!
```

Bu sürüm, ana async bloğun gövdesindeki `for` döngüsü biter bitmez durur, çünkü `spawn_task` tarafından oluşturulan görev, `main` fonksiyonu sona erdiğinde kapatılır. Görevin tamamlanmasına kadar çalışmasını istiyorsanız, ilk görevin tamamlanmasını beklemek için bir join handle kullanmanız gerekir. Thread'lerde, thread çalışmasını bitirene kadar "bloklamak" için `join` metodunu kullanmıştık. Listing 17-7'de aynı şeyi yapmak için `await` kullanabiliriz, çünkü görev tanıtıcısının kendisi bir future'dır. Onun `Output` türü bir `Result`'tir, bu yüzden await ettikten sonra onu da unwrap ediyoruz.

<Listing number="17-7" caption="Bir görevi tamamlanana kadar çalıştırmak için `await` ile bir join handle kullanma" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-07/src/main.rs:handle}}
```

</Listing>

Bu güncellenmiş sürüm, _her iki_ döngü de bitene kadar çalışır:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
hi number 1 from the second task!
hi number 1 from the first task!
hi number 2 from the first task!
hi number 2 from the second task!
hi number 3 from the first task!
hi number 3 from the second task!
hi number 4 from the first task!
hi number 4 from the second task!
hi number 5 from the first task!
hi number 6 from the first task!
hi number 7 from the first task!
hi number 8 from the first task!
hi number 9 from the first task!
```

Şimdiye kadar async ve thread'lerin bize benzer sonuçlar verdiği görünüyor; yalnızca sözdizimi farklı: join handle üzerinde `join` çağırmak yerine `await` kullanmak ve `sleep` çağrılarını await etmek.

Daha büyük fark, bunu yapmak için başka bir işletim sistemi thread'i oluşturmamıza gerek olmamasıdır. Aslında burada bir görev bile oluşturmamıza gerek yok. async bloklar anonim future'lara derlendiğinden, her döngüyü bir async blok içine koyabilir ve runtime'ın `trpl::join` fonksiyonunu kullanarak ikisini de tamamlanana kadar çalıştırmasını sağlayabiliriz.

16. Bölüm'deki [“Tüm Thread'lerin Bitmesini Bekleme”][join-handles]<!-- ignore --> bölümünde, `std::thread::spawn` çağırdığınızda döndürülen `JoinHandle` türü üzerinde `join` metodunun nasıl kullanılacağını göstermiştik. `trpl::join` fonksiyonu benzerdir, ancak future'lar içindir. Ona iki future verdiğinizde, _ikisi de_ tamamlandığında ilettiğiniz her future'ın çıktısını içeren bir tuple'ı çıktı olarak veren tek bir yeni future üretir. Dolayısıyla Listing 17-8'de, hem `fut1` hem de `fut2`'in bitmesini beklemek için `trpl::join` kullanıyoruz. `fut1` ve `fut2`'i await etmiyoruz; bunun yerine `trpl::join` tarafından üretilen yeni future'ı await ediyoruz. Çıktıyı yok sayıyoruz, çünkü bu yalnızca iki unit değeri içeren bir tuple'dır.

<Listing number="17-8" caption="İki anonim future'ı await etmek için `trpl::join` kullanma" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-08/src/main.rs:join}}
```

</Listing>

Bunu çalıştırdığımızda, her iki future'ın da tamamlanana kadar çalıştığını görürüz:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
hi number 1 from the first task!
hi number 1 from the second task!
hi number 2 from the first task!
hi number 2 from the second task!
hi number 3 from the first task!
hi number 3 from the second task!
hi number 4 from the first task!
hi number 4 from the second task!
hi number 5 from the first task!
hi number 6 from the first task!
hi number 7 from the first task!
hi number 8 from the first task!
hi number 9 from the first task!
```

Artık her seferinde tam olarak aynı sırayı göreceksiniz; bu, thread'lerle ve Listing 17-7'de `trpl::spawn_task` ile gördüğümüzden çok farklıdır. Bunun nedeni, `trpl::join` fonksiyonunun _adil_ olmasıdır; yani her bir future'ı eşit sıklıkta, aralarında dönüşümlü olarak kontrol eder ve diğeri hazırsa birinin öne geçmesine asla izin vermez. Thread'lerde hangi thread'in kontrol edileceğine ve ne kadar çalışmasına izin verileceğine işletim sistemi karar verir. Async Rust'ta ise hangi task'ın kontrol edileceğine runtime karar verir. (Pratikte ayrıntılar karmaşıklaşır, çünkü bir async runtime eşzamanlılığı yönetme biçiminin bir parçası olarak arka planda işletim sistemi thread'lerini kullanabilir; bu nedenle adilliği garanti etmek bir runtime için daha fazla iş olabilir—ama yine de mümkündür!) Runtime'lar belirli bir işlem için adilliği garanti etmek zorunda değildir ve genellikle adillik isteyip istemediğinizi seçmenize izin veren farklı API'ler sunarlar.

Future'ları await etmeye ilişkin şu varyasyonlardan bazılarını deneyin ve ne yaptıklarını görün:

- Döngülerden birinin ya da her ikisinin etrafındaki async bloğunu kaldırın.
- Her async bloğu tanımladıktan hemen sonra await edin.
- Yalnızca ilk döngüyü bir async blok içine alın ve ortaya çıkan future'ı ikinci döngünün gövdesinden sonra await edin.

Ekstra bir zorluk için, kodu çalıştırmadan _önce_ her durumda çıktının ne olacağını bulup bulamayacağınıza bakın!

<!-- Old headings. Do not remove or links may break. -->

<a id="message-passing"></a>
<a id="counting-up-on-two-tasks-using-message-passing"></a>

### Mesaj Geçirme Kullanarak İki Task Arasında Veri Gönderme {#sending-data-between-two-tasks-using-message-passing}

Future'lar arasında veri paylaşmak da size tanıdık gelecektir: yeniden mesaj geçirmeyi kullanacağız, ancak bu kez türlerin ve fonksiyonların async sürümleriyle. Thread-based ve futures-based eşzamanlılık arasındaki bazı temel farkları göstermek için Bölüm 16'daki [“Mesaj Geçirme ile Thread'ler Arasında Veri Aktarma”][message-passing-threads]<!-- ignore --> bölümünde izlediğimizden biraz farklı bir yol izleyeceğiz. Listing 17-9'da, ayrı bir thread spawn ettiğimiz gibi ayrı bir task spawn _etmeden_, yalnızca tek bir async blokla başlayacağız.

<Listing number="17-9" caption="Bir async channel oluşturma ve iki yarıyı `tx` ve `rx` değişkenlerine atama" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-09/src/main.rs:channel}}
```

</Listing>

Burada, Bölüm 16'da thread'lerle kullandığımız çoklu üretici, tekli tüketici channel API'sinin async sürümü olan `trpl::channel`'ü kullanıyoruz. API'nin async sürümü thread-based sürümden yalnızca biraz farklıdır: değiştirilemez bir receiver `rx` yerine değiştirilebilir bir receiver kullanır ve `recv` metodu değeri doğrudan üretmek yerine await etmemiz gereken bir future üretir. Artık sender'dan receiver'a mesaj gönderebiliriz. Ayrı bir thread, hatta ayrı bir task spawn etmemiz gerekmediğine dikkat edin; yalnızca `rx.recv` çağrısını await etmemiz yeterlidir.

`std::mpsc::channel` içindeki senkron `Receiver::recv` metodu bir mesaj alana kadar bloklar. `trpl::Receiver::recv` metodu ise async olduğu için bloklamaz. Bloklamak yerine, bir mesaj alınana ya da channel'ın send tarafı kapanana kadar kontrolü runtime'a geri verir. Buna karşılık, `send` çağrısını await etmiyoruz çünkü bloklamaz. Bloklamasına da gerek yoktur, çünkü gönderdiğimiz channel unbounded'dır (sınırsızdır).

> Not: Bu async kodun tamamı bir `trpl::block_on` çağrısı içindeki async blokta çalıştığından, içindeki her şey bloklamaktan kaçınabilir. Ancak bunun _dışındaki_ kod, `block_on` fonksiyonunun dönmesi üzerine bloklanacaktır. `trpl::block_on` fonksiyonunun tüm amacı budur: bir dizi async kodun tam olarak neresinde bloklanacağınızı ve dolayısıyla senkron ve async kod arasında nerede geçiş yapacağınızı _seçmenize_ olanak tanır.

Bu örnekle ilgili iki şeye dikkat edin. Birincisi, mesaj hemen gelir. İkincisi, burada bir future kullanmamıza rağmen henüz eşzamanlılık yoktur. Listing'deki her şey, future'lar işin içinde değilmiş gibi sırayla gerçekleşir.

İlk kısmı ele almak için, Listing 17-10'da gösterildiği gibi bir dizi mesaj gönderelim ve aralarında sleep yapalım.

<!-- We cannot test this one because it never stops! -->

<Listing number="17-10" caption="Async channel üzerinden birden fazla mesaj gönderme ve alma ve her mesaj arasında bir `await` ile sleep yapma" file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch17-async-await/listing-17-10/src/main.rs:many-messages}}
```

</Listing>

Mesajları göndermenin yanı sıra onları almamız da gerekir. Bu durumda, kaç mesajın geleceğini bildiğimiz için bunu `rx.recv().await`'i dört kez çağırarak elle yapabilirdik. Ancak gerçek dünyada genellikle _bilinmeyen_ sayıda mesajı bekliyor oluruz; bu nedenle daha fazla mesaj kalmadığını belirleyene kadar beklemeye devam etmemiz gerekir.

Listing 16-10'da, senkron bir channel'dan alınan tüm öğeleri işlemek için bir `for` loop kullanmıştık. Ancak Rust, _asenkron olarak üretilen_ bir öğe dizisiyle bir `for` loop kullanmanın bir yoluna henüz sahip değildir; bu nedenle daha önce görmediğimiz bir loop kullanmamız gerekir: `while let` koşullu loop'u. Bu, Bölüm 6'daki [“`if
let` ve `let...else` ile Özlü Kontrol Akışı”][if-let]<!-- ignore --> bölümünde gördüğümüz `if let` yapısının loop sürümüdür. Loop, belirttiği pattern değerle eşleşmeye devam ettiği sürece çalışmayı sürdürecektir.

`rx.recv` çağrısı, await ettiğimiz bir future üretir. Runtime, future'ı hazır olana kadar duraklatır. Bir mesaj geldiğinde, future gelen her mesaj için `Some(message)` değerine çözümlenir. Channel kapandığında ise, _herhangi bir_ mesaj gelip gelmediğine bakılmaksızın, future bunun yerine `None` değerine çözümlenir; bu, daha fazla değer olmadığını ve dolayısıyla polling'i—yani await etmeyi—bırakmamız gerektiğini belirtir.

`while let` loop'u tüm bunları bir araya getirir. `rx.recv().await` çağrısının sonucu `Some(message)` ise mesaja erişiriz ve tıpkı `if let` ile yapabildiğimiz gibi bunu loop gövdesinde kullanabiliriz. Sonuç `None` ise loop sona erer. Loop her tamamlandığında await noktasına yeniden gelir, böylece runtime başka bir mesaj gelene kadar onu yeniden duraklatır.

Kod artık tüm mesajları başarıyla gönderiyor ve alıyor. Ne yazık ki hâlâ birkaç sorun var. Birincisi, mesajlar yarım saniyelik aralıklarla gelmiyor. Programı başlattıktan 2 saniye (2.000 milisaniye) sonra hepsi birden geliyor. İkincisi, bu program hiç çıkmıyor! Bunun yerine sonsuza kadar yeni mesajları bekliyor. Programı <kbd>ctrl</kbd>-<kbd>C</kbd> kullanarak kapatmanız gerekecek.

#### Tek Bir Async Blok İçindeki Kod Doğrusal Olarak Yürütülür {#code-within-one-async-block-executes-linearly}

Öncelikle mesajların neden her biri arasında gecikme olmadan, tam gecikmenin ardından hep birden geldiğini inceleyerek başlayalım. Belirli bir async blok içinde `await` anahtar kelimelerinin kodda göründüğü sıra, aynı zamanda program çalıştığında yürütüldükleri sıradır.

Listing 17-10'da yalnızca tek bir async blok vardır, bu nedenle içindeki her şey doğrusal olarak çalışır. Hâlâ eşzamanlılık yoktur. Tüm `tx.send` çağrıları gerçekleşir; aralara tüm `trpl::sleep` çağrıları ve bunlarla ilişkili await noktaları serpiştirilir. Ancak bundan sonradır ki `while let` döngüsü, `recv` çağrıları üzerindeki `await` noktalarından herhangi birine ulaşabilir.

İstediğimiz davranışı, yani uyku gecikmesinin her mesaj arasında gerçekleşmesini elde etmek için, Listing 17-11'de gösterildiği gibi `tx` ve `rx` işlemlerini kendi async bloklarına koymamız gerekir. Ardından runtime, tıpkı Listing 17-8'de olduğu gibi, `trpl::join` kullanarak bunların her birini ayrı ayrı yürütebilir. Bir kez daha, tek tek future'ları değil, `trpl::join` çağrısının sonucunu await ediyoruz. Tek tek future'ları sırayla await etseydik, yine sıralı bir akışa geri dönerdik—tam da yapmamaya çalıştığımız şey buydu.

<!-- We cannot test this one because it never stops! -->

<Listing number="17-11" caption="`send` ve `recv` işlemlerini kendi `async` bloklarına ayırmak ve bu bloklara ait future'ları await etmek" file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch17-async-await/listing-17-11/src/main.rs:futures}}
```

</Listing>

Listing 17-11'deki güncellenmiş kodla mesajlar, 2 saniyenin ardından hep birden değil, 500 milisaniyelik aralıklarla yazdırılır.

#### Sahipliği Bir Async Block'a Taşıma {#moving-ownership-into-an-async-block}

Ancak program hâlâ hiç sonlanmıyor; bunun nedeni `while let` döngüsünün `trpl::join` ile etkileşim biçimidir:

- `trpl::join` tarafından döndürülen future, yalnızca kendisine aktarılan _her iki_ future da tamamlandığında tamamlanır.
- `tx_fut` future'ı, `vals` içindeki son mesajı gönderdikten sonra uyku süresini bitirdiğinde tamamlanır.
- `rx_fut` future'ı, `while let` döngüsü sona erene kadar tamamlanmaz.
- `while let` döngüsü, `rx.recv` await edilmesi `None` üretinceye kadar sona ermez.
- `rx.recv` await edilmesi, `None` değerini yalnızca kanalın diğer ucu kapandığında döndürür.
- Kanal yalnızca `rx.close` çağırırsak ya da gönderen tarafı olan `tx` drop edildiğinde kapanır.
- `rx.close` hiçbir yerde çağrılmaz ve `tx`, `trpl::block_on`'e aktarılan en dıştaki async block sona erene kadar drop edilmez.
- Bu block sona eremez; çünkü `trpl::join`'ün tamamlanmasını beklemekten dolayı bloke olmuştur ve bu da bizi listenin başına geri götürür.

Şu anda mesajları gönderdiğimiz async block, `tx` değerini yalnızca _ödünç alır_, çünkü mesaj göndermek sahiplik gerektirmez; ancak `tx` değerini o async block'a _taşıyabilseydik_, o block sona erdiğinde drop edilirdi. 13. bölümdeki ["Referansları Yakalama ya da Sahipliği Taşıma"][capture-or-move]<!-- ignore --> bölümünde closure'larla `move` anahtar kelimesini nasıl kullanacağınızı öğrenmiştiniz ve 16. bölümdeki ["`move` Closure'larını Thread'lerle Kullanma"][move-threads]<!-- ignore --> bölümünde tartışıldığı gibi, thread'lerle çalışırken veriyi closure'lara taşımamız çoğu zaman gerekir. Aynı temel dinamikler async block'lar için de geçerlidir; dolayısıyla `move` anahtar kelimesi closure'larda çalıştığı gibi async block'larla da çalışır.

Listing 17-12'de, mesaj göndermek için kullanılan bloğu `async` yerine `async move` kullanacak şekilde değiştiriyoruz.

<Listing number="17-12" caption="Listing 17-11'deki kodun, tamamlandığında doğru şekilde kapanan bir düzeltmesi" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-12/src/main.rs:with-move}}
```

</Listing>

Kodun _bu_ sürümünü çalıştırdığımızda, son mesaj gönderilip alındıktan sonra düzgünce kapanır. Şimdi, birden fazla future'dan veri göndermek için nelerin değişmesi gerekeceğini görelim.

#### Birden Fazla Future'ı `join!` Macro'su ile Birleştirme {#joining-a-number-of-futures-with-the-join-macro}

Bu async kanal aynı zamanda çoklu üretici kanaldır; dolayısıyla Listing 17-13'te gösterildiği gibi birden fazla future'dan mesaj göndermek istiyorsak `tx` üzerinde `clone` çağırabiliriz.

<Listing number="17-13" caption="async bloklarla birden fazla üretici kullanma" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-13/src/main.rs:here}}
```

</Listing>

Önce `tx` değerini klonlarız; böylece ilk async bloğun dışında `tx1` oluşur. Tıpkı daha önce `tx` ile yaptığımız gibi `tx1` değerini o bloğa taşırız. Ardından, sonradan, orijinal `tx` değerini _yeni_ bir async bloğa taşırız ve orada biraz daha yavaş bir gecikmeyle daha fazla mesaj göndeririz. Bu yeni async bloğu, mesaj alma async bloğundan sonraya koyduk, ancak pekâlâ öncesine de koyabilirdik. Önemli olan, future'ların oluşturulma sırası değil, await edilme sırasıdır.

Mesaj gönderen her iki async bloğun da `async move` bloklar olması gerekir; böylece hem `tx` hem de `tx1` bu bloklar bittiğinde drop edilir. Aksi halde, başladığımız aynı sonsuz döngüye geri döneriz.

Son olarak, ek future'ı ele almak için `trpl::join` yerine `trpl::join!` kullanırız: `join!` macro'su, derleme zamanında future sayısını bildiğimiz durumlarda istediğimiz sayıda future'ı await eder. Bilinmeyen sayıda future'dan oluşan bir koleksiyonu await etmeyi bu bölümde daha sonra ele alacağız.

Şimdi her iki gönderen future'dan gelen tüm mesajları görürüz; gönderen future'lar gönderimden sonra biraz farklı gecikmeler kullandığından, mesajlar da bu farklı aralıklarda alınır:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
received 'hi'
received 'more'
received 'from'
received 'the'
received 'messages'
received 'future'
received 'for'
received 'you'
```

Future'lar arasında veri göndermek için mesaj geçişini nasıl kullanacağımızı, bir async blok içindeki kodun sırayla nasıl çalıştığını, sahipliği bir async bloğa nasıl taşıyacağımızı ve birden fazla future'ı nasıl join edeceğimizi inceledik. Şimdi, runtime'a başka bir göreve geçebileceğini nasıl ve neden söyleyeceğimizi ele alalım.

[thread-spawn]: ch16-01-threads.html#creating-a-new-thread-with-spawn
[join-handles]: ch16-01-threads.html#waiting-for-all-threads-to-finish
[message-passing-threads]: ch16-02-message-passing.html
[if-let]: ch06-03-if-let.html
[capture-or-move]: ch13-01-closures.html#capturing-references-or-moving-ownership
[move-threads]: ch16-01-threads.html#using-move-closures-with-threads
