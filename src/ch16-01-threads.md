## Kodları Eşzamanlı Çalıştırmak için Thread'leri Kullanmak {#using-threads-to-run-code-simultaneously}

Günümüzdeki işletim sistemlerinin çoğunda, çalıştırılan bir programın kodu bir _process_ içinde çalışır ve işletim sistemi aynı anda birden fazla process'i yönetir. Bir program içinde, aynı anda çalışan bağımsız parçalar da bulunabilir. Bu bağımsız parçaları çalıştıran özelliklere _thread_ denir. Örneğin, bir web sunucusu birden fazla isteğe aynı anda yanıt verebilmek için birden fazla thread'e sahip olabilir.

Programınızdaki hesaplamayı, aynı anda birden fazla görevi çalıştırmak üzere birden fazla thread'e bölmek performansı iyileştirebilir, ancak aynı zamanda karmaşıklık da ekler. Thread'ler aynı anda çalışabildiğinden, kodunuzun farklı thread'lerdeki parçalarının hangi sırayla çalışacağına dair içkin bir garanti yoktur. Bu durum aşağıdakiler gibi sorunlara yol açabilir:

- Thread'lerin verilere veya kaynaklara tutarsız bir sırada eriştiği race condition'lar
- İki thread'in birbirini beklediği ve her iki thread'in de devam etmesini engelleyen deadlock'lar
- Yalnızca belirli durumlarda ortaya çıkan ve güvenilir biçimde yeniden üretilip düzeltilmesi zor olan hatalar

Rust, thread kullanmanın olumsuz etkilerini hafifletmeye çalışır; ancak çok thread'li bir bağlamda programlama yapmak yine de dikkatli düşünmeyi gerektirir ve tek bir thread'de çalışan programlardakinden farklı bir kod yapısı gerektirir.

Programlama dilleri thread'leri birkaç farklı şekilde uygular ve birçok işletim sistemi, programlama dilinin yeni thread'ler oluşturmak için çağırabileceği bir API sağlar. Rust standart kütüphanesi, bir programın her bir dil thread'i için bir işletim sistemi thread'i kullandığı _1:1_ thread uygulama modelini kullanır. 1:1 modeline göre farklı ödünleşimler yapan diğer thread modellerini uygulayan crate'ler vardır. (Sonraki bölümde göreceğimiz Rust'ın async sistemi de eşzamanlılık için başka bir yaklaşım sunar.)

### `spawn` ile Yeni Bir Thread Oluşturma {#creating-a-new-thread-with-spawn}

Yeni bir thread oluşturmak için `thread::spawn` fonksiyonunu çağırır ve ona, yeni thread'de çalıştırmak istediğimiz kodu içeren bir closure (closure'lardan 13. Bölüm'de bahsetmiştik) aktarırız. Listing 16-1'deki örnek, bir ana thread'den biraz metin ve yeni bir thread'den başka bir metin yazdırır.

<Listing number="16-1" file-name="src/main.rs" caption="Ana thread başka bir şey yazdırırken bir şey yazdıracak yeni bir thread oluşturma">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-01/src/main.rs}}
```

</Listing>

Bir Rust programının ana thread'i tamamlandığında, çalışmayı bitirmiş olsun ya da olmasın, oluşturulan tüm thread'lerin kapatıldığını unutmayın. Bu programın çıktısı her seferinde biraz farklı olabilir, ancak aşağıdakine benzer görünecektir:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
hi number 1 from the main thread!
hi number 1 from the spawned thread!
hi number 2 from the main thread!
hi number 2 from the spawned thread!
hi number 3 from the main thread!
hi number 3 from the spawned thread!
hi number 4 from the main thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
```

`thread::sleep` çağrıları, bir thread'i kısa bir süre için yürütmesini durdurmaya zorlar ve başka bir thread'in çalışmasına izin verir. Thread'ler muhtemelen sırayla çalışacaktır, ancak bu garanti edilmez: Bu, işletim sisteminizin thread'leri nasıl zamanladığına bağlıdır. Bu çalıştırmada, oluşturulan thread'in print ifadesi kodda önce görünmesine rağmen, ana thread önce yazdırdı. Ve oluşturulan thread'e `i` `9` olana kadar yazdırmasını söylemiş olmamıza rağmen, ana thread kapanmadan önce yalnızca `5`'e kadar gelebildi.

Bu kodu çalıştırdığınızda yalnızca ana thread'den çıktı görüyorsanız veya herhangi bir örtüşme görmüyorsanız, işletim sisteminin thread'ler arasında geçiş yapması için daha fazla fırsat yaratmak üzere aralıklardaki sayıları artırmayı deneyin.

<!-- Old headings. Do not remove or links may break. -->

<a id="waiting-for-all-threads-to-finish-using-join-handles"></a>

### Tüm Thread'lerin Bitmesini Beklemek {#waiting-for-all-threads-to-finish}

Listing 16-1'deki kod, çoğu zaman ana thread sona erdiği için başlatılan thread'i erken durdurmakla kalmaz; thread'lerin hangi sırayla çalışacağına dair bir garanti olmadığından, başlatılan thread'in hiç çalışmayacağını da garanti edemeyiz!

Başlatılan thread'in çalışmaması ya da erken sona ermesi sorununu, `thread::spawn`'ın dönüş değerini bir değişkende saklayarak çözebiliriz. `thread::spawn`'ın dönüş türü `JoinHandle<T>`'dir. Bir `JoinHandle<T>`, üzerinde `join` metodunu çağırdığımızda kendi thread'inin bitmesini bekleyecek olan sahipli bir değerdir. Listing 16-2, Listing 16-1'de oluşturduğumuz thread'in `JoinHandle<T>`'ini nasıl kullanacağımızı ve başlatılan thread'in `main` çıkmadan önce bitmesini sağlamak için `join`'u nasıl çağıracağımızı gösterir.

<Listing number="16-2" file-name="src/main.rs" caption="Thread'in sonuna kadar çalıştırılmasını garanti etmek için `thread::spawn`'dan bir `JoinHandle<T>` kaydetmek">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-02/src/main.rs}}
```

</Listing>

Handle üzerinde `join` çağırmak, o anda çalışan thread'i, handle'ın temsil ettiği thread sonlanana kadar bloklar. Bir thread'i _bloklamak_, o thread'in iş yapmasının veya çıkmasının engellenmesi anlamına gelir. `join` çağrısını ana thread'in `for` döngüsünden sonra koyduğumuz için, Listing 16-2'yi çalıştırmak aşağıdakine benzer bir çıktı üretmelidir:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
hi number 1 from the main thread!
hi number 2 from the main thread!
hi number 1 from the spawned thread!
hi number 3 from the main thread!
hi number 2 from the spawned thread!
hi number 4 from the main thread!
hi number 3 from the spawned thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
hi number 6 from the spawned thread!
hi number 7 from the spawned thread!
hi number 8 from the spawned thread!
hi number 9 from the spawned thread!
```

İki thread dönüşümlü olarak devam eder, ancak ana thread `handle.join()` çağrısı nedeniyle bekler ve başlatılan thread bitene kadar sona ermez.

Ama bunun yerine `handle.join()`'u `main` içindeki `for` döngüsünden önce taşıdığımızda ne olacağını görelim:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/no-listing-01-join-too-early/src/main.rs}}
```

</Listing>

Ana thread başlatılan thread'in bitmesini bekleyecek ve sonra kendi `for` döngüsünü çalıştıracak, dolayısıyla çıktı artık iç içe geçmeyecek, burada gösterildiği gibi:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
hi number 1 from the spawned thread!
hi number 2 from the spawned thread!
hi number 3 from the spawned thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
hi number 6 from the spawned thread!
hi number 7 from the spawned thread!
hi number 8 from the spawned thread!
hi number 9 from the spawned thread!
hi number 1 from the main thread!
hi number 2 from the main thread!
hi number 3 from the main thread!
hi number 4 from the main thread!
```

`join`'un nerede çağrıldığı gibi küçük ayrıntılar, thread'lerinizin aynı anda çalışıp çalışmayacağını etkileyebilir.

### `move` Closure'larını Thread'lerle Kullanma {#using-move-closures-with-threads}

`thread::spawn`'e aktardığımız closure'larla birlikte `move` anahtar kelimesini sıklıkla kullanırız; çünkü bu durumda closure, ortamdan kullandığı değerlerin sahipliğini alır ve böylece bu değerlerin sahipliği bir thread'den diğerine aktarılmış olur. Bölüm 13'te [“Referansları Yakalama ya da Sahipliği Taşıma”][capture]<!-- ignore
--> başlığı altında `move` konusunu closure'lar bağlamında ele almıştık. Şimdi ise daha çok `move` ile `thread::spawn` arasındaki etkileşime odaklanacağız.

Listing 16-1'de `thread::spawn`'e aktardığımız closure'ın hiçbir argüman almadığına dikkat edin: Oluşturulan thread'in kodunda ana thread'den gelen hiçbir veriyi kullanmıyoruz. Ana thread'deki verileri oluşturulan thread'de kullanmak için oluşturulan thread'in closure'ı ihtiyaç duyduğu değerleri yakalamalıdır. Listing 16-3, ana thread'de bir vektör oluşturup bunu oluşturulan thread'de kullanma girişimini gösterir. Ancak bu henüz çalışmayacaktır; birazdan göreceksiniz.

<Listing number="16-3" file-name="src/main.rs" caption="Ana thread tarafından oluşturulan bir vektörü başka bir thread'de kullanma girişimi">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-03/src/main.rs}}
```

</Listing>

Closure `v`'yi kullandığından `v`'yi yakalayacak ve closure'ın ortamının bir parçası haline getirecektir. `thread::spawn` bu closure'ı yeni bir thread'de çalıştırdığından, o yeni thread içinde `v`'ye erişebilmemiz gerekir. Ancak bu örneği derlediğimizde şu hatayı alırız:

```console
{{#include ../listings/ch16-fearless-concurrency/listing-16-03/output.txt}}
```

Rust, `v`'nin nasıl yakalanacağını _çıkarımlar_ ve `println!` yalnızca `v`'ye bir reference'a ihtiyaç duyduğundan closure `v`'yi ödünç almaya çalışır. Ancak bir sorun vardır: Rust, oluşturulan thread'in ne kadar süre çalışacağını bilemez, bu yüzden `v`'ye olan reference'ın her zaman geçerli olup olmayacağını da bilemez.

Listing 16-4, `v`'ye olan reference'ın geçersiz olma olasılığının daha yüksek olduğu bir senaryo sunar.

<Listing number="16-4" file-name="src/main.rs" caption="`v`'yi drop eden bir ana thread'den `v`'ye reference yakalamaya çalışan closure'a sahip bir thread">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-04/src/main.rs}}
```

</Listing>

Rust bu kodu çalıştırmamıza izin verseydi, oluşturulan thread'in hiç çalışmadan hemen arka plana atılma olasılığı bulunurdu. Oluşturulan thread içinde `v`'ye bir reference barındırır, ancak ana thread Bölüm 15'te ele aldığımız `drop` fonksiyonunu kullanarak `v`'yi hemen drop eder. Ardından, oluşturulan thread çalışmaya başladığında `v` artık geçerli değildir, dolayısıyla ona olan reference da geçersizdir. Eyvah!

Listing 16-3'teki derleyici hatasını düzeltmek için hata mesajının önerisini kullanabiliriz:

<!-- manual-regeneration
after automatic regeneration, look at listings/ch16-fearless-concurrency/listing-16-03/output.txt and copy the relevant part
-->

```text
help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
  |
6 |     let handle = thread::spawn(move || {
  |                                ++++
```

Closure'ın önüne `move` anahtar kelimesini ekleyerek, Rust'ın değerleri ödünç alması gerektiğini çıkarımlamasına izin vermek yerine closure'ı kullandığı değerlerin sahipliğini almaya zorlarız. Listing 16-3'te yapılan ve Listing 16-5'te gösterilen değişiklik, amaçladığımız gibi derlenecek ve çalışacaktır.

<Listing number="16-5" file-name="src/main.rs" caption="Closure'ı kullandığı değerlerin sahipliğini almaya zorlamak için `move` anahtar kelimesini kullanma">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-05/src/main.rs}}
```

</Listing>

Listing 16-4'te ana thread'in `drop` çağırdığı kodu düzeltmek için `move` closure kullanarak aynı şeyi deneme dürtüsüne kapılabiliriz. Ancak bu düzeltme işe yaramayacaktır; çünkü Listing 16-4'ün yapmaya çalıştığı şey başka bir nedenden dolayı yasaktır. Closure'a `move` eklersek `v`'yi closure'ın ortamına taşımış oluruz ve artık ana thread'de onun için `drop` çağıramayız. Bunun yerine şu derleyici hatasını alırız:

```console
{{#include ../listings/ch16-fearless-concurrency/output-only-01-move-drop/output.txt}}
```

Rust'ın sahiplik kuralları bizi yine kurtardı! Listing 16-3'teki koddan hata almamızın nedeni, Rust'ın temkinli davranıp `v`'yi thread için yalnızca ödünç vermesiydi; bu da ana thread'in teorik olarak oluşturulan thread'in reference'ını geçersiz kılabileceği anlamına geliyordu. Rust'a `v`'nin sahipliğini oluşturulan thread'e taşımasını söyleyerek, ana thread'in artık `v`'yi kullanmayacağını Rust'a garanti etmiş oluruz. Listing 16-4'ü de aynı şekilde değiştirirsek bu kez ana thread'de `v`'yi kullanmaya çalıştığımızda sahiplik kurallarını ihlal etmiş oluruz. `move` anahtar kelimesi, Rust'ın temkinli varsayılan ödünç alma davranışını geçersiz kılar; sahiplik kurallarını ihlal etmemize izin vermez.

Artık thread'lerin ne olduğunu ve thread API'sinin sunduğu metotları ele aldığımıza göre, thread'leri kullanabileceğimiz bazı durumlara bakalım.

[capture]: ch13-01-closures.html#capturing-references-or-moving-ownership
