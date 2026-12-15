## Paylaşılan Durumlu Eşzamanlılık {#shared-state-concurrency}

Mesaj geçirme, eşzamanlılığı ele almak için iyi bir yoldur, ancak tek yol bu değildir.
Başka bir yöntem de birden fazla iş parçacığının aynı paylaşılan veriye erişmesidir.
Go dili belgelerindeki slogandan bu bölümü yeniden düşünün: "Belleği paylaşarak
iletişim kurmayın."

Belleği paylaşarak iletişim kurmak nasıl görünürdü? Ayrıca, mesaj geçirme
meraklıları neden bellek paylaşımını kullanmamaya karşı uyarır?

Bir bakıma, herhangi bir programlama dilindeki kanallar tek sahipliğe benzer;
çünkü bir değeri bir kanal üzerinden aktardığınızda, artık o değeri kullanmamalısınız.
Paylaşılan bellekli eşzamanlılık çoklu sahiplik gibidir: Birden fazla iş parçacığı
aynı bellek konumuna aynı anda erişebilir. Bölüm 15'te smart pointer'ların çoklu
sahipliği nasıl mümkün kıldığını gördüğünüz gibi, çoklu sahiplik karmaşıklık
ekleyebilir; çünkü bu farklı sahiplerin yönetilmesi gerekir. Rust'ın tür sistemi
ve sahiplik kuralları, bu yönetimin doğru yapılmasına büyük ölçüde yardımcı olur.
Örnek olarak, paylaşılan bellek için daha yaygın eşzamanlılık ilkellerinden biri
olan mutex'lere bakalım.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-mutexes-to-allow-access-to-data-from-one-thread-at-a-time"></a>

### Mutex'lerle Erişimi Kontrol Etme {#controlling-access-with-mutexes}

_Mutex_, _karşılıklı dışlama_ (mutual exclusion) ifadesinin kısaltmasıdır; yani bir mutex, herhangi bir anda yalnızca tek bir thread'in bazı verilere erişmesine izin verir. Bir mutex içindeki verilere erişmek için bir thread, önce mutex'in lock'unu edinmek üzere istekte bulunarak erişim istediğini bildirmelidir. _Lock_, mutex'in bir parçası olan ve o anda verilere kimin özel erişimi olduğunu takip eden bir veri yapısıdır. Bu nedenle mutex, kilit sistemi aracılığıyla elinde tuttuğu verileri _koruyan_ (guarding) yapı olarak tanımlanır.

Mutex'ler, iki kuralı hatırlamanız gerektiğinden kullanımı zor olmakla ün salmıştır:

1. Verileri kullanmadan önce lock'u edinmeyi denemelisiniz.
2. Mutex'in koruduğu verilerle işiniz bittiğinde, diğer thread'lerin lock'u edinebilmesi için verilerin kilidini açmalısınız.

Bir mutex için gerçek dünyadan bir benzetme düşünün: bir konferansta tek bir mikrofonla yapılan bir panel tartışması. Bir panelist konuşmadan önce mikrofonu kullanmak istediğini sormak ya da bildirmek zorundadır. Mikrofonu aldığında istediği kadar konuşabilir ve ardından mikrofonu konuşmak isteyen bir sonraki paneliste devreder. Bir panelist işi bittiğinde mikrofonu devretmeyi unutursa, başka hiç kimse konuşamaz. Paylaşılan mikrofonun yönetimi ters giderse, panel planlandığı gibi işlemez!

Mutex'lerin yönetimini doğru yapmak son derece zor olabilir; bu yüzden pek çok insan channel'lara bu kadar heveslidir. Ancak Rust'ın tür sistemi ve sahiplik kuralları sayesinde kilitleme ve kilit açma işlemlerini yanlış yapmanız mümkün değildir.

#### `Mutex<T>` API'si {#the-api-of-mutext}

Bir mutex'in nasıl kullanılacağına örnek olarak, Listing 16-12'de gösterildiği gibi tek iş parçacıklı bir bağlamda bir mutex kullanarak başlayalım.

<Listing number="16-12" file-name="src/main.rs" caption="Basitlik amacıyla tek iş parçacıklı bir bağlamda `Mutex<T>` API'sini inceleme">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-12/src/main.rs}}
```

</Listing>

Birçok türde olduğu gibi, `Mutex<T>`'ü ilişkili fonksiyon `new` kullanarak oluştururuz. Mutex'in içindeki veriye erişmek için kilidi almak üzere `lock` metodunu kullanırız. Bu çağrı, kilit sırası bize gelene kadar mevcut iş parçacığını bloke eder, böylece hiçbir iş yapamaz.

Kilidi tutan başka bir iş parçacığı panik yaparsa `lock` çağrısı başarısız olur. Bu durumda hiç kimse kilidi bir daha alamazdı, bu yüzden böyle bir durumla karşılaştığımızda `unwrap` ve bu iş parçacığının panik yapmasını tercih ettik.

Kilidi aldıktan sonra, bu durumda `num` adı verilen dönüş değerini içerideki veriye bir mutable reference olarak ele alabiliriz. Tür sistemi, `m` içindeki değeri kullanmadan önce bir kilit edinmemizi garanti eder. `m` türü `Mutex<i32>`'dir, `i32` değildir; bu yüzden `i32` değerini kullanabilmek için `lock` çağırmak _zorundayız_. Bunu unutamayız; aksi takdirde tür sistemi içteki `i32` erişmemize izin vermez.

`lock` çağrısı, `unwrap` çağrısıyla ele aldığımız `LockResult` içine sarılı, `MutexGuard` adlı bir tür döndürür. `MutexGuard` türü, içteki verimize işaret etmek için `Deref` uygular; ayrıca bu türün bir `Drop` implementation'ı vardır ve bu, bir `MutexGuard` kapsam dışına çıktığında (ki bu, iç kapsamın sonunda gerçekleşir) kilidi otomatik olarak serbest bırakır. Sonuç olarak, kilit serbest bırakma otomatik gerçekleştiği için kilidi serbest bırakmayı unutup mutex'in diğer iş parçacıkları tarafından kullanılmasını engelleme riski yaşamayız.

Kilidi drop ettikten sonra mutex değerini yazdırabilir ve içteki `i32` değerini `6` olarak değiştirebildiğimizi görebiliriz.

<!-- Old headings. Do not remove or links may break. -->

<a id="sharing-a-mutext-between-multiple-threads"></a>

#### `Mutex<T>` Paylaşımlı Erişim {#shared-access-to-mutext}

Şimdi `Mutex<T>` kullanarak bir değeri birden çok thread arasında paylaşmayı deneyelim. 10 thread başlatıp her birinin bir sayaç değerini 1 artırmasını sağlayacağız; böylece sayaç 0'dan 10'a çıkacak. Listing 16-13'teki örnek bir derleyici hatası verecek ve bu hatayı `Mutex<T>` kullanımı hakkında daha fazla bilgi edinmek ve Rust'ın onu doğru kullanmamıza nasıl yardımcı olduğunu öğrenmek için kullanacağız.

<Listing number="16-13" file-name="src/main.rs" caption="Her biri `Mutex<T>` tarafından korunan bir sayacı artıran on thread">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-13/src/main.rs}}
```

</Listing>

Listing 16-12'de yaptığımız gibi, bir `Mutex<T>` içinde bir `i32` tutacak bir `counter` değişkeni oluşturuyoruz. Ardından bir sayı aralığı üzerinde iterasyon yaparak 10 thread oluşturuyoruz. `thread::spawn` kullanıyoruz ve tüm thread'lere aynı closure'ı veriyoruz: sayacı thread'e taşıyan, `lock` metodunu çağırarak `Mutex<T>` üzerinde bir lock edinen ve sonra mutex içindeki değere 1 ekleyen bir closure. Bir thread closure'ını çalıştırmayı bitirdiğinde, `num` kapsam dışına çıkacak ve lock'u serbest bırakacak; böylece başka bir thread onu edinebilecek.

Ana thread'de tüm join handle'larını topluyoruz. Ardından, Listing 16-2'de yaptığımız gibi, tüm thread'lerin bittiğinden emin olmak için her handle üzerinde `join` çağırıyoruz. O noktada ana thread lock'u edinecek ve bu programın sonucunu yazdıracak.

Bu örneğin derlenmeyeceğine işaret etmiştik. Şimdi nedenini bulalım!

```console
{{#include ../listings/ch16-fearless-concurrency/listing-16-13/output.txt}}
```

Hata mesajı, `counter` değerinin döngünün bir önceki iterasyonunda taşındığını belirtiyor. Rust bize lock `counter`'ın sahipliğini birden çok thread'e taşıyamayacağımızı söylüyor. Bu derleyici hatasını, Bölüm 15'te tartıştığımız çoklu sahiplik yöntemiyle düzeltelim.

#### Birden Fazla Thread ile Çoklu Sahiplik {#multiple-ownership-with-multiple-threads}

15. Bölüm'de, referans sayımlı bir değer oluşturmak için `Rc<T>` smart pointer'ını kullanarak bir değeri birden fazla sahibe vermiştik. Şimdi burada da aynısını yapalım ve neler olduğunu görelim. Listing 16-14'te `Mutex<T>` değerini `Rc<T>` içine saracağız ve sahipliği thread'e taşımadan önce `Rc<T>` metodunu çağıracağız.

<Listing number="16-14" file-name="src/main.rs" caption="Birden fazla thread'in `Mutex<T>` değerine sahip olmasına izin vermek için `Rc<T>` kullanmayı deneme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-14/src/main.rs}}
```

</Listing>

Bir kez daha derliyoruz ve... farklı hatalarla karşılaşıyoruz! Derleyici bize
çok şey öğretiyor:

```console
{{#include ../listings/ch16-fearless-concurrency/listing-16-14/output.txt}}
```

Vay canına, bu hata mesajı epey uzun! Odaklanmamız gereken önemli kısım şu:
`` `Rc<Mutex<i32>>` cannot be sent between threads safely ``. Derleyici ayrıca nedenini de söylüyor: `` the trait `Send` is not implemented for
`Rc<Mutex<i32>>` ``. Bir sonraki bölümde
`Send` hakkında konuşacağız: Thread'lerle kullandığımız türlerin eşzamanlı
durumlarda kullanılmak üzere tasarlandığından emin olan trait'lerden biri.

Ne yazık ki, `Rc<T>` türünü thread'ler arasında paylaşmak güvenli değildir. `Rc<T>`
referans sayımını yönettiğinde, her `clone` çağrısı için sayıyı artırır ve her
clone drop edildiğinde sayıyı azaltır. Ancak sayıdaki değişikliklerin başka bir
thread tarafından kesintiye uğratılamayacağından emin olmak için herhangi bir
eşzamanlılık ilkel öğesi kullanmaz. Bu, yanlış sayımlara yol açabilir—bu da
sırasıyla bellek sızıntılarına veya işimiz bitmeden bir değerin drop edilmesine
yol açabilecek ince hatalara neden olabilir. İhtiyacımız olan, tam olarak
`Rc<T>` gibi olan ancak referans sayımındaki değişiklikleri thread-safe bir
şekilde yapan bir türdür.

#### `Arc<T>` ile Atomik Referans Sayımı {#atomic-reference-counting-with-arct}

Neyse ki `Arc<T>`, `Rc<T>` gibi bir tür _olup_ eşzamanlı durumlarda kullanımı güvenlidir. Buradaki _a_, _atomic_ anlamına gelir; yani bu, _atomik olarak referans sayımı yapılan_ bir türdür. Atomik türler, burada ayrıntılı olarak ele almayacağımız ek bir eşzamanlılık temelidir: Daha fazla ayrıntı için standart kütüphane belgelerindeki [`std::sync::atomic`][atomic]<!-- ignore --> bölümüne bakın. Bu noktada yalnızca atomiklerin ilkel türler gibi çalıştığını ancak thread'ler arasında güvenle paylaşılabildiğini bilmeniz yeterlidir.

O zaman neden tüm ilkel türlerin atomik olmadığını ve standart kütüphane türlerinin neden varsayılan olarak `Arc<T>` kullanacak şekilde uygulanmadığını merak edebilirsiniz. Bunun nedeni, thread güvenliğinin beraberinde yalnızca gerçekten ihtiyaç duyduğunuzda ödemek isteyeceğiniz bir performans maliyeti getirmesidir. Yalnızca tek bir thread içindeki değerler üzerinde işlemler yapıyorsanız, kodunuz atomiklerin sağladığı garantileri uygulamak zorunda kalmadığında daha hızlı çalışabilir.

Örneğimize dönelim: `Arc<T>` ve `Rc<T>` aynı API'ye sahiptir; bu nedenle `use` satırını, `new` çağrısını ve `clone` çağrısını değiştirerek programımızı düzeltiriz. Listing 16-15'teki kod sonunda derlenip çalışacaktır.

<Listing number="16-15" file-name="src/main.rs" caption="Birden fazla thread arasında sahipliği paylaşabilmek için `Mutex<T>` öğesini sarmalamak üzere bir `Arc<T>` kullanma">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-15/src/main.rs}}
```

</Listing>

Bu kod aşağıdakini yazdıracaktır:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
Result: 10
```

Başardık! 0'dan 10'a kadar saydık; bu pek etkileyici görünmeyebilir ama bize `Mutex<T>` ve thread güvenliği hakkında çok şey öğretti. Bu programın yapısını yalnızca bir sayacı artırmaktan daha karmaşık işlemler yapmak için de kullanabilirsiniz. Bu stratejiyi kullanarak bir hesaplamayı bağımsız parçalara bölebilir, bu parçaları thread'lere dağıtabilir ve ardından her thread'in son sonucu kendi parçasıyla güncellemesi için bir `Mutex<T>` kullanabilirsiniz.

Basit sayısal işlemler yapıyorsanız, standart kütüphanenin [`std::sync::atomic` modülü][atomic]<!-- ignore --> tarafından sağlanan `Mutex<T>` türlerinden daha basit türler olduğunu unutmayın. Bu türler ilkel türlere güvenli, eşzamanlı ve atomik erişim sağlar. Bu örnekte `Mutex<T>` öğesinin nasıl çalıştığına odaklanabilmek için ilkel bir türle birlikte `Mutex<T>` kullanmayı seçtik.

<!-- Old headings. Do not remove or links may break. -->

<a id="similarities-between-refcelltrct-and-mutextarct"></a>

### `RefCell<T>`/`Rc<T>` ile `Mutex<T>`/`Arc<T>` Karşılaştırması {#comparing-refcelltrct-and-mutextarct}

`counter` değerinin immutable olduğunu ancak içindeki değere mutable bir reference alabildiğimizi fark etmiş olabilirsiniz; bu, `Cell` ailesinin yaptığı gibi `Mutex<T>` değerinin de interior mutability sağladığı anlamına gelir. Bölüm 15'te bir `Rc<T>` içindeki içerikleri değiştirebilmek için `RefCell<T>` kullandığımız şekilde, bir `Arc<T>` içindeki içerikleri değiştirmek için de `Mutex<T>` kullanırız.

Dikkat edilmesi gereken bir başka ayrıntı da `Mutex<T>` kullandığınızda Rust'ın sizi her türlü mantıksal hatadan koruyamayacağıdır. Bölüm 15'ten hatırlayacağınız gibi, `Rc<T>` kullanmak reference cycle'lar oluşturma riskini beraberinde getiriyordu; burada iki `Rc<T>` değeri birbirine referans verir ve bellek sızıntılarına yol açar. Benzer şekilde, `Mutex<T>` da _deadlock_ oluşturma riskini beraberinde getirir. Bunlar, bir işlemin iki kaynağı kilitlemesi gerektiğinde ve iki thread'den her biri kilitlerden birini edindiğinde ortaya çıkar; bu da onların sonsuza dek birbirlerini beklemesine neden olur. Deadlock'lar ilginizi çekiyorsa, deadlock içeren bir Rust programı oluşturmayı deneyin; ardından herhangi bir dilde mutex'ler için deadlock azaltma stratejilerini araştırın ve bunları Rust'ta uygulamaya çalışın. `Mutex<T>` ve `MutexGuard` için standart kütüphane API belgeleri faydalı bilgiler sunar.

Bu bölümü, `Send` ve `Sync` trait'lerinden ve bunları özel türlerle nasıl kullanabileceğimizden bahsederek tamamlayacağız.

[atomic]: ../std/sync/atomic/index.html
