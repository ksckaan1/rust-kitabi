<!-- Old headings. Do not remove or links may break. -->

<a id="yielding"></a>

### Runtime'a Kontrolü Devretmek {#yielding-control-to-the-runtime}

[“İlk Async Programımız”][async-program]<!-- ignore --> bölümünden hatırlayacağınız gibi, her await noktasında Rust, runtime'a await edilen future hazır değilse görevi duraklatma ve başka bir göreve geçme fırsatı verir. Bunun tersi de doğrudur: Rust async blokları _yalnızca_ bir await noktasında duraklatır ve kontrolü runtime'a geri verir. Await noktaları arasındaki her şey senkrondur.

Bu, bir async blok içinde await noktası olmadan bir sürü iş yaparsanız, o future'ın diğer future'ların ilerleme kaydetmesini bloklayacağı anlamına gelir. Bunun bazen bir future'ın diğer future'ları _aç bırakması_ olarak adlandırıldığını duyabilirsiniz. Bazı durumlarda bu büyük bir sorun olmayabilir. Ancak bir tür maliyetli kurulum veya uzun süre çalışan bir iş yapıyorsanız ya da belirli bir görevi süresiz olarak yapmaya devam edecek bir future'ınız varsa, kontrolü runtime'a ne zaman ve nerede geri vereceğinizi düşünmeniz gerekir.

Aç bırakma sorununu göstermek için uzun süre çalışan bir işlemi simüle edelim, ardından nasıl çözeceğimizi inceleyelim. Liste 17-14 bir `slow` fonksiyonu sunar.

<Listing number="17-14" caption="Yavaş işlemleri simüle etmek için `thread::sleep` kullanma" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-14/src/main.rs:slow}}
```

</Listing>

Bu kod, `slow` çağrısının geçerli thread'i belirli sayıda milisaniye boyunca bloklaması için `trpl::sleep` yerine `std::thread::sleep` kullanır. `slow`'u hem uzun süre çalışan hem de bloklayan gerçek dünya işlemlerinin yerine kullanabiliriz.

Liste 17-15'te, bir çift future içinde bu tür CPU-bound işi yapmayı taklit etmek için `slow` kullanıyoruz.

<Listing number="17-15" caption="Yavaş işlemleri simüle etmek için `slow` fonksiyonunu çağırma" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-15/src/main.rs:slow-futures}}
```

</Listing>

Her future, kontrolü runtime'a yalnızca bir sürü yavaş işlemi gerçekleştirdikten _sonra_ geri verir. Bu kodu çalıştırırsanız şu çıktıyı görürsünüz:

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-15/
cargo run
copy just the output
-->

```text
'a' started.
'a' ran for 30ms
'a' ran for 10ms
'a' ran for 20ms
'b' started.
'b' ran for 75ms
'b' ran for 10ms
'b' ran for 15ms
'b' ran for 350ms
'a' finished.
```

İki URL getiren future'ları yarıştırdığımız `trpl::select` kullanımlı Liste 17-5'te olduğu gibi, `select` yine de `a` tamamlanır tamamlanmaz biter. Ancak iki future'daki `slow` çağrıları arasında iç içe geçme yoktur. `a` future'ı, `trpl::sleep` çağrısı await edilene kadar tüm işini yapar; ardından `b` future'ı kendi `trpl::sleep` çağrısı await edilene kadar tüm işini yapar ve sonunda `a` future'ı tamamlanır. Her iki future'ın da yavaş görevleri arasında ilerleme kaydetmesine izin vermek için, kontrolü runtime'a geri verebileceğimiz await noktalarına ihtiyacımız var. Bu da await edebileceğimiz bir şeye ihtiyacımız olduğu anlamına gelir!

Bu tür bir kontrol devrinin Liste 17-15'te zaten gerçekleştiğini görebiliriz: `a` future'ının sonundaki `trpl::sleep`'i kaldırsaydık, `b` future'ı _hiç_ çalışmadan tamamlanırdı. Liste 17-16'da gösterildiği gibi, işlemlerin ilerleme kaydetmeyi bırakmasına izin vermek için başlangıç noktası olarak `trpl::sleep` fonksiyonunu kullanmayı deneyelim.

<Listing number="17-16" caption="İşlemlerin ilerleme kaydetmeyi bırakmasına izin vermek için `trpl::sleep` kullanma" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-16/src/main.rs:here}}
```

</Listing>

`slow` çağrılarının her biri arasına await noktaları olan `trpl::sleep` çağrıları ekledik. Artık iki future'ın işi iç içe geçiyor:

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-16
cargo run
copy just the output
-->

```text
'a' started.
'a' ran for 30ms
'b' started.
'b' ran for 75ms
'a' ran for 10ms
'b' ran for 10ms
'a' ran for 20ms
'b' ran for 15ms
'a' finished.
```

`a` future'ı, `trpl::sleep`'i çağırmadan önce `slow`'u çağırdığı için kontrolü `b`'ye devretmeden önce bir süre daha çalışır; ancak bundan sonra future'lar, her biri bir await noktasına ulaştığında sırayla birbirlerine kontrol verir. Bu durumda bunu `slow`'a yapılan her çağrıdan sonra yaptık, ancak işi bize en mantıklı gelen şekilde bölebiliriz.

Ancak burada gerçekten _sleep_ yapmak istemiyoruz: mümkün olduğunca hızlı ilerlemek istiyoruz. Yalnızca kontrolü runtime'a geri vermemiz gerekiyor. Bunu doğrudan `trpl::yield_now` fonksiyonunu kullanarak yapabiliriz. Liste 17-17'de tüm bu `trpl::sleep` çağrılarını `trpl::yield_now` ile değiştiriyoruz.

<Listing number="17-17" caption="İşlemlerin ilerleme kaydetmeyi bırakmasına izin vermek için `yield_now` kullanma" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-17/src/main.rs:yields}}
```

</Listing>

Bu kod hem gerçek amacı daha açık hale getirir hem de `sleep` kullanmaktan önemli ölçüde daha hızlı olabilir; çünkü `sleep` tarafından kullanılan zamanlayıcı gibi zamanlayıcıların ne kadar ince taneli olabilecekleri konusunda sıklıkla sınırlar vardır. Örneğin, kullandığımız `sleep` sürümü, ona bir nanosaniyelik bir `Duration` iletssek bile her zaman en az bir milisaniye uyur. Yine de modern bilgisayarlar _hızlıdır_: bir milisaniyede çok şey yapabilirler!

Bu, async'in hesaplama yoğun görevler için bile yararlı olabileceği anlamına gelir; çünkü programınızın başka neler yaptığına bağlı olarak, programın farklı bölümleri arasındaki ilişkileri yapılandırmak için kullanışlı bir araç sunar (ancak async state machine'in ek yükü maliyetiyle). Bu, her future'ın kontrolü await noktaları aracılığıyla ne zaman devredeceğini belirleme gücüne sahip olduğu bir _işbirlikçi çoklu görev_ (cooperative multitasking) biçimidir. Dolayısıyla her future, aynı zamanda çok uzun süre bloklamaktan kaçınma sorumluluğunu da taşır. Bazı Rust tabanlı gömülü işletim sistemlerinde bu, çoklu görevin _tek_ türüdür!

Gerçek dünyadaki kodda, elbette genellikle her satırda await noktalarıyla işlev çağrılarını dönüşümlü olarak çalıştırmazsınız. Kontrolü bu şekilde devretmek görece ucuz olsa da bedava değildir. Çoğu durumda, hesaplama yoğun bir görevi parçalara ayırmaya çalışmak onu önemli ölçüde yavaşlatabilir; bu nedenle bazen _genel_ performans için bir işlemin kısa süreliğine bloklamasına izin vermek daha iyidir. Kodunuzun gerçek performans darboğazlarının neler olduğunu görmek için her zaman ölçüm yapın. Ancak, eşzamanlı gerçekleşmesini beklediğiniz çok sayıda işin seri olarak gerçekleştiğini _görüyorsanız_, altta yatan dinamiği akılda tutmak önemlidir!

### Kendi Async Soyutlamalarımızı Oluşturma {#building-our-own-async-abstractions}

Future'ları bir araya getirerek yeni desenler de oluşturabiliriz. Örneğin, zaten sahip olduğumuz async yapı taşlarını kullanarak bir `timeout` fonksiyonu oluşturabiliriz. İşimiz bittiğinde, sonuç daha da fazla async soyutlama oluşturmak için kullanabileceğimiz başka bir yapı taşı olacaktır.

Listing 17-18, bu `timeout`'un yavaş bir future ile nasıl çalışmasını beklediğimizi gösterir.

<Listing number="17-18" caption="Hayal ettiğimiz `timeout`'u yavaş bir işlemi zaman sınırıyla çalıştırmak için kullanma" file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-18/src/main.rs:here}}
```

</Listing>

Hadi bunu uygulayalım! Başlamak için `timeout` API'sini düşünelim:

- Kendisi de async bir fonksiyon olmalı, böylece onu await edebilelim.
- İlk parametresi çalıştırılacak bir future olmalı. Herhangi bir future ile çalışabilmesi için onu generic yapabiliriz.
- İkinci parametresi beklenecek maksimum süre olacak. Bir `Duration` kullanırsak, bunu `trpl::sleep`'e aktarmak kolay olur.
- Bir `Result` döndürmelidir. Future başarıyla tamamlanırsa, `Result`, future'ın ürettiği değerle `Ok` olur. Önce zaman aşımı gerçekleşirse, `Result`, zaman aşımının beklediği süreyle `Err` olur.

Listing 17-19 bu bildirimi gösterir.

<!-- This is not tested because it intentionally does not compile. -->

<Listing number="17-19" caption="`timeout` imzasını tanımlama" file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-19/src/main.rs:declaration}}
```

</Listing>

Bu, türlerle ilgili hedeflerimizi karşılar. Şimdi ihtiyaç duyduğumuz _davranışı_ düşünelim: geçirilen future'ı süreyle yarıştırmak istiyoruz. Süreden bir zamanlayıcı future'ı oluşturmak için `trpl::sleep` kullanabilir ve bu zamanlayıcıyı çağıranın geçirdiği future ile çalıştırmak için `trpl::select` kullanabiliriz.

Listing 17-20'de `timeout`'u, `trpl::select`'i await etmenin sonucu üzerinde match yaparak uyguluyoruz.

<Listing number="17-20" caption="`select` ve `sleep` ile `timeout`'u tanımlama" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-20/src/main.rs:implementation}}
```

</Listing>

`trpl::select`'in uygulaması adil değildir: argümanları her zaman kendisine aktarıldıkları sırayla poll eder (diğer `select` uygulamaları hangi argümanı önce poll edeceğini rastgele seçer). Bu nedenle, `future_to_try`'ı önce `select`'e geçiririz; böylece `max_time` çok kısa bir süre olsa bile tamamlanma şansı bulur. `future_to_try` önce biterse, `select`, `future_to_try`'ın çıktısıyla `Left` döndürür. `timer` önce biterse, `select`, timer'ın `()` çıktısıyla `Right` döndürür.

`future_to_try` başarılı olur ve `Left(output)` alırsak, `Ok(output)` döndürürüz. Bunun yerine uyku zamanlayıcısı sona erer ve `Right(())` alırsak, `()`'i `_` ile yoksayar ve bunun yerine `Err(max_time)` döndürürüz.

Bununla birlikte, diğer iki async yardımcısından oluşturulmuş çalışan bir `timeout`'umuz var. Kodumuzu çalıştırırsak, zaman aşımından sonra hata modunu yazdıracaktır:

```text
Failed after 2 seconds
```

Future'lar diğer future'larla bir araya getirilebildiğinden, daha küçük async yapı taşları kullanarak gerçekten güçlü araçlar oluşturabilirsiniz. Örneğin, bu aynı yaklaşımı zaman aşımlarını yeniden denemelerle birleştirmek için kullanabilir, bunları da ağ çağrıları gibi işlemlerle (Listing 17-5'tekiler gibi) kullanabilirsiniz.

Pratikte, genellikle doğrudan `async` ve `await` ile, ikincil olarak da en dıştaki future'ların nasıl çalıştırılacağını kontrol etmek için `select` gibi fonksiyonlar ve `join!` macro'su gibi macro'larla çalışırsınız.

Artık birden fazla future ile aynı anda çalışmanın birkaç yolunu gördük. Sırada, _streams_ ile zaman içinde bir dizi halinde birden fazla future ile nasıl çalışabileceğimize bakacağız.

[async-program]: ch17-01-futures-and-syntax.html#our-first-async-program
