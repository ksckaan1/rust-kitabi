## Düzgün Kapatma ve Temizleme {#graceful-shutdown-and-cleanup}

Listing 21-20'deki kod, amaçladığımız gibi bir thread pool kullanarak isteklere asenkron olarak yanıt veriyor. Doğrudan kullanmadığımız `workers`, `id` ve `thread` alanları hakkında bazı uyarılar alıyoruz; bu uyarılar bize hiçbir şeyi temizlemediğimizi hatırlatıyor. Ana thread'i durdurmak için daha az zarif olan <kbd>ctrl</kbd>-<kbd>C</kbd> yöntemini kullandığımızda, diğer tüm thread'ler de bir isteğe yanıt verme işinin ortasında olsalar bile anında durdurulur.

Şimdi sıradaki adımda, pool'daki her thread üzerinde `join` çağırmak için `Drop` trait'ini implement edeceğiz; böylece kapatmadan önce üzerinde çalıştıkları istekleri tamamlayabilecekler. Ardından, thread'lere yeni istekleri kabul etmeyi bırakmaları ve kapanmaları gerektiğini söylemenin bir yolunu implement edeceğiz. Bu kodu iş başında görmek için sunucumuzu, thread pool'unu düzgün bir şekilde kapatmadan önce yalnızca iki isteği kabul edecek şekilde değiştireceğiz.

İlerlerken dikkat edilmesi gereken bir şey: Bunların hiçbiri closure'ları çalıştırmayı ele alan kod parçalarını etkilemez; dolayısıyla burada anlatılan her şey, bir async runtime için thread pool kullanıyor olsaydık da aynı olurdu.

### `ThreadPool` Üzerinde `Drop` Trait'ini Uygulamak {#implementing-the-drop-trait-on-threadpool}

Önce thread pool'umuz üzerinde `Drop` uygulamasıyla başlayalım. Pool drop edildiğinde, işlerini bitirdiklerinden emin olmak için tüm thread'lerimiz join olmalıdır. Listing 21-22, bir `Drop` uygulamasına yönelik ilk denemeyi gösterir; bu kod henüz tam olarak çalışmayacaktır.

<Listing number="21-22" file-name="src/lib.rs" caption="Thread pool kapsam dışına çıktığında her thread'i join etme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch21-web-server/listing-21-22/src/lib.rs:here}}
```

</Listing>

İlk olarak, thread pool'daki `workers` öğelerinin her biri üzerinde döngü kurarız. Bunun için `&mut` kullanırız çünkü `self` değiştirilebilir bir reference'tır ve ayrıca `worker` üzerinde değişiklik yapabilmemiz gerekir. Her `worker` için, bu belirli `Worker` örneğinin kapanmakta olduğunu belirten bir mesaj yazdırırız ve ardından o `Worker` örneğinin thread'i üzerinde `join` çağırırız. `join` çağrısı başarısız olursa, Rust'ın panic'e girmesini ve düzgün olmayan bir shutdown'a geçmesini sağlamak için `unwrap` kullanırız.

Bu kodu derlediğimizde aldığımız hata şöyledir:

```console
{{#include ../listings/ch21-web-server/listing-21-22/output.txt}}
```

Hata bize `join` çağıramayacağımızı söyler çünkü her `worker` için yalnızca değiştirilebilir bir ödünç almamız vardır ve `join` argümanının sahipliğini alır. Bu sorunu çözmek için thread'i, `thread` alanına sahip olan `Worker` örneğinden taşımamız gerekir; böylece `join` thread'i tüketebilir. Bunu yapmanın bir yolu, Listing 18-15'te izlediğimiz yaklaşımın aynısını kullanmaktır. `Worker` bir `Option<thread::JoinHandle<()>>` tutsaydı, `Option` üzerinde `take` metodunu çağırarak değeri `Some` varyantından taşıyabilir ve yerine bir `None` varyantı bırakabilirdik. Başka bir deyişle, çalışan bir `Worker`'ın `thread` alanında bir `Some` varyantı olurdu ve bir `Worker`'ı temizlemek istediğimizde, `Worker`'ın çalıştıracak bir thread'i olmaması için `Some` yerine `None` koyardık.

Ancak bunun ortaya çıkacağı _tek_ zaman `Worker`'ı drop ederken olurdu. Bunun karşılığında, `worker.thread` alanına eriştiğimiz her yerde bir `Option<thread::JoinHandle<()>>` ile uğraşmamız gerekirdi. İdiyomatik Rust `Option`'ı oldukça sık kullanır, ancak her zaman mevcut olacağını bildiğiniz bir şeyi böyle bir geçici çözüm olarak bir `Option` içine sardığınızı fark ettiğinizde, kodunuzu daha temiz ve hataya daha az açık hale getirmek için alternatif yaklaşımlar aramak iyi bir fikirdir.

Bu durumda daha iyi bir alternatif vardır: `Vec::drain` metodu. Vektörden hangi öğelerin kaldırılacağını belirtmek için bir range parametresi kabul eder ve bu öğelerin bir iterator'ını döndürür. `..` range sözdizimini geçmek, vektördeki *her* değeri kaldıracaktır.

Dolayısıyla, `ThreadPool` `drop` uygulamasını şu şekilde güncellememiz gerekir:

<Listing file-name="src/lib.rs">

```rust
{{#rustdoc_include ../listings/ch21-web-server/no-listing-04-update-drop-definition/src/lib.rs:here}}
```

</Listing>

Bu, derleyici hatasını çözer ve kodumuzda başka herhangi bir değişiklik gerektirmez. Drop, panic sırasında da çağrılabildiğinden, unwrap da panic'e girebilir ve double panic'e neden olabilir; bu da programı hemen çökertir ve devam eden herhangi bir temizliği sonlandırır. Bu bir örnek program için sorun değildir, ancak üretim kodu için önerilmez.

### Thread'lere İş Dinlemeyi Durdurmaları İçin Sinyal Gönderme {#signaling-to-the-threads-to-stop-listening-for-jobs}

Yaptığımız tüm değişikliklerle kodumuz herhangi bir uyarı olmadan derleniyor. Ancak kötü haber şu ki bu kod henüz istediğimiz şekilde çalışmıyor. Kilit nokta, `Worker` örneklerinin thread'leri tarafından çalıştırılan closure'lardaki mantıktır: Şu anda `join` çağırıyoruz, ancak bu thread'leri kapatmayacak, çünkü sonsuza dek iş arayarak `loop` yapıyorlar. Mevcut `drop` uygulamamızla `ThreadPool`'umuzu drop etmeye çalışırsak, ana thread ilk thread'in bitmesini bekleyerek sonsuza dek bloklanacak.

Bu sorunu düzeltmek için önce `ThreadPool` `drop` uygulamasında, ardından `Worker` loop'unda bir değişiklik yapmamız gerekecek.

İlk olarak, thread'lerin bitmesini beklemeden önce `sender`'ı açıkça drop etmek için `ThreadPool` `drop` uygulamasını değiştireceğiz. Liste 21-23, `sender`'ı açıkça drop etmek için `ThreadPool` üzerinde yapılan değişiklikleri gösterir. Thread'in aksine, burada `sender`'ı `Option::take` ile `ThreadPool` dışına taşıyabilmek için bir `Option` kullanmamız _gerekiyor_.

<Listing number="21-23" file-name="src/lib.rs" caption="`Worker` thread'lerine join yapmadan önce `sender`'ı açıkça drop etmek">

```rust,noplayground,not_desired_behavior
{{#rustdoc_include ../listings/ch21-web-server/listing-21-23/src/lib.rs:here}}
```

</Listing>

`sender`'ı drop etmek kanalı kapatır; bu, artık mesaj gönderilmeyeceğini belirtir. Bu gerçekleştiğinde, `Worker` örneklerinin sonsuz döngüde yaptığı tüm `recv` çağrıları bir hata döndürecektir. Liste 21-24'te, bu durumda döngüden zarifçe çıkmak için `Worker` loop'unu değiştiriyoruz; bu da `ThreadPool` `drop` uygulaması üzerlerinde `join` çağırdığında thread'lerin bitmesi anlamına gelir.

<Listing number="21-24" file-name="src/lib.rs" caption="`recv` bir hata döndürdüğünde döngüden açıkça çıkma">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-24/src/lib.rs:here}}
```

</Listing>

Bu kodu iş başında görmek için, Liste 21-25'te gösterildiği gibi, sunucuyu zarifçe kapatmadan önce yalnızca iki isteği kabul etmesi için `main`'i değiştirelim.

<Listing number="21-25" file-name="src/main.rs" caption="Döngüden çıkarak iki isteğe hizmet verdikten sonra sunucuyu kapatma">

```rust,ignore
{{#rustdoc_include ../listings/ch21-web-server/listing-21-25/src/main.rs:here}}
```

</Listing>

Gerçek dünyadaki bir web sunucusunun yalnızca iki isteğe hizmet verdikten sonra kapanmasını istemezsiniz. Bu kod yalnızca zarif kapatma ve temizliğin çalışır durumda olduğunu gösterir.

`take` metodu `Iterator` trait'inde tanımlıdır ve iterasyonu en fazla ilk iki öğeyle sınırlar. `ThreadPool` `main`'in sonunda kapsam dışına çıkacak ve `drop` uygulaması çalışacaktır.

Sunucuyu `cargo run` ile başlatın ve üç istek yapın. Üçüncü istek hata vermelidir ve terminalinizde buna benzer bir çıktı görmelisiniz:

<!-- manual-regeneration
cd listings/ch21-web-server/listing-21-25
cargo run
curl http://127.0.0.1:7878
curl http://127.0.0.1:7878
curl http://127.0.0.1:7878
third request will error because server will have shut down
copy output below
Can't automate because the output depends on making requests
-->

```console
$ cargo run
   Compiling hello v0.1.0 (file:///projects/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.41s
     Running `target/debug/hello`
Worker 0 got a job; executing.
Shutting down.
Shutting down worker 0
Worker 3 got a job; executing.
Worker 1 disconnected; shutting down.
Worker 2 disconnected; shutting down.
Worker 3 disconnected; shutting down.
Worker 0 disconnected; shutting down.
Shutting down worker 1
Shutting down worker 2
Shutting down worker 3
```

`Worker` ID'lerinin ve yazdırılan mesajların farklı bir sıralamasını görebilirsiniz. Mesajlardan bu kodun nasıl çalıştığını görebiliriz: `Worker` örnekleri 0 ve 3 ilk iki isteği aldı. Sunucu ikinci bağlantıdan sonra bağlantı kabul etmeyi durdurdu ve `ThreadPool` üzerindeki `Drop` uygulaması, `Worker 3` işine daha başlamadan önce çalışmaya başladı. `sender`'ı drop etmek tüm `Worker` örneklerinin bağlantısını keser ve onlara kapanmalarını söyler. `Worker` örnekleri bağlantı kesildiğinde birer mesaj yazdırır ve ardından thread pool her bir `Worker` thread'inin bitmesini beklemek için `join` çağırır.

Bu belirli çalıştırmanın ilginç bir yönüne dikkat edin: `ThreadPool` `sender`'ı drop etti ve herhangi bir `Worker` hata almadan önce biz `Worker 0`'a join yapmaya çalıştık. `Worker 0` henüz `recv`'den hata almamıştı, bu yüzden ana thread bloklandı ve `Worker 0`'ın bitmesini bekledi. Bu sırada `Worker 3` bir iş aldı ve ardından tüm thread'ler bir hata aldı. `Worker 0` bittiğinde, ana thread kalan `Worker` örneklerinin bitmesini bekledi. O noktada hepsi döngülerinden çıkmış ve durmuştu.

Tebrikler! Artık projemizi tamamladık; asenkron olarak yanıt vermek için bir thread pool kullanan temel bir web sunucumuz var. Sunucunun zarif bir şekilde kapatılmasını gerçekleştirebiliyoruz; bu da havuzdaki tüm thread'leri temizler.

İşte referans için tam kod:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch21-web-server/no-listing-07-final-code/src/main.rs}}
```

</Listing>

<Listing file-name="src/lib.rs">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/no-listing-07-final-code/src/lib.rs}}
```

</Listing>

Burada daha fazlasını yapabiliriz! Bu projeyi geliştirmeye devam etmek isterseniz, işte bazı fikirler:

- `ThreadPool` ve genel metotlarına daha fazla dokümantasyon ekleyin.
- Kütüphanenin işlevselliği için testler ekleyin.
- `unwrap` çağrılarını daha sağlam hata işlemeyle değiştirin.
- `ThreadPool`'u web isteklerine hizmet etmek dışında bir görev için kullanın.
- [crates.io](https://crates.io/) üzerinde bir thread pool crate'i bulun ve bu crate'i kullanarak benzer bir web sunucusu uygulayın. Ardından, API'sini ve sağlamlığını bizim uyguladığımız thread pool ile karşılaştırın.

## Özet {#summary}

Aferin! Kitabın sonuna ulaştınız! Bu Rust turunda bize katıldığınız için size teşekkür etmek istiyoruz. Artık kendi Rust projelerinizi uygulamaya ve başkalarının projelerine yardım etmeye hazırsınız. Rust yolculuğunuzda karşılaştığınız her türlü zorlukta size yardım etmeyi çok isteyecek, sıcakkanlı bir Rustacean topluluğu olduğunu unutmayın.
