<!-- Old headings. Do not remove or links may break. -->

<a id="extensible-concurrency-with-the-sync-and-send-traits"></a>
<a id="extensible-concurrency-with-the-send-and-sync-traits"></a>

## `Send` ve `Sync` ile Genişletilebilir Eşzamanlılık {#extensible-concurrency-with-send-and-sync}

İlginç bir şekilde, bu bölümde şimdiye kadar ele aldığımız neredeyse her eşzamanlılık özelliği dilin değil, standart kütüphanenin bir parçasıydı. Eşzamanlılığı ele alma seçenekleriniz dille veya standart kütüphaneyle sınırlı değildir; kendi eşzamanlılık özelliklerinizi yazabilir ya da başkalarının yazdıklarını kullanabilirsiniz.

Ancak, standart kütüphanede değil de doğrudan dilin içine gömülü olan temel eşzamanlılık kavramları arasında `std::marker` trait'leri `Send` ve `Sync` bulunur.

<!-- Old headings. Do not remove or links may break. -->

<a id="allowing-transference-of-ownership-between-threads-with-send"></a>

### Thread'ler Arasında Sahipliğin Aktarılması {#transferring-ownership-between-threads}

`Send` marker trait'i, `Send`'i implement eden türdeki değerlerin sahipliğinin thread'ler arasında aktarılabileceğini belirtir. Neredeyse her Rust türü `Send`'i implement eder, ancak `Rc<T>` de dahil olmak üzere bazı istisnalar vardır: Bu tür `Send`'i implement edemez, çünkü bir `Rc<T>` değerini klonlayıp klonun sahipliğini başka bir thread'e aktarmaya çalışırsanız, her iki thread de referans sayacını aynı anda güncelleyebilir. Bu nedenle `Rc<T>`, thread-safe performans cezasını ödemek istemediğiniz tek thread'li durumlarda kullanılmak üzere implement edilmiştir.

Dolayısıyla Rust'ın tür sistemi ve trait bound'ları, bir `Rc<T>` değerini yanlışlıkla thread'ler arasında güvensiz biçimde asla gönderemeyeceğinizi garanti eder. Listing 16-14'te bunu yapmaya çalıştığımızda `` the trait `Send` is not implemented for `Rc<Mutex<i32>>` `` hatasını aldık. `Send`'i implement eden `Arc<T>` türüne geçtiğimizde kod derlendi.

Tamamen `Send` türlerinden oluşan her tür de otomatik olarak `Send` olarak işaretlenir. 20. Bölüm'de ele alacağımız ham pointer'lar dışında neredeyse tüm ilkel türler `Send`'dir.

<!-- Old headings. Do not remove or links may break. -->

<a id="allowing-access-from-multiple-threads-with-sync"></a>

### Birden Fazla Thread'den Erişme {#accessing-from-multiple-threads}

`Sync` marker trait'i, `Sync` implement eden türün birden fazla thread'den referans alınmasının güvenli olduğunu belirtir. Başka bir deyişle, herhangi bir `T` türü, `&T` (`T`'ye değiştirilemez bir reference) `Send` implement ediyorsa `Sync` implement eder; bu da reference'ın başka bir thread'e güvenle gönderilebileceği anlamına gelir. `Send`'e benzer şekilde, primitive türlerin tamamı `Sync` implement eder ve tamamen `Sync` implement eden türlerden oluşan türler de `Sync` implement eder.

Smart pointer `Rc<T>` de `Send`'i implement etmeme nedenleriyle aynı nedenlerle `Sync`'i implement etmez. `RefCell<T>` türü (15. Bölüm'de bahsetmiştik) ve ilgili `Cell<T>` türleri ailesi `Sync`'i implement etmez. `RefCell<T>`'nin çalışma zamanında gerçekleştirdiği ödünç alma denetimi implementasyonu thread-safe değildir. Smart pointer `Mutex<T>` ise `Sync` implement eder ve [“`Mutex<T>`'ye Paylaşımlı Erişim”][shared-access]<!-- ignore --> bölümünde gördüğünüz gibi birden fazla thread ile erişimi paylaşmak için kullanılabilir.

### `Send` ve `Sync`'i Elle Implement Etmek Güvensizdir {#implementing-send-and-sync-manually-is-unsafe}

Tamamen `Send` ve `Sync` trait'lerini implement eden diğer türlerden oluşan türler de otomatik olarak `Send` ve `Sync` implement ettiğinden, bu trait'leri elle implement etmemiz gerekmez. Marker trait'ler olarak, implement edilecek herhangi bir metotları bile yoktur. Yalnızca eşzamanlılıkla ilgili invariant'ları zorunlu kılmak için yararlıdırlar.

Bu trait'leri elle implement etmek, unsafe Rust kodu yazmayı içerir. 20. Bölüm'de unsafe Rust kodu kullanmaktan bahsedeceğiz; şimdilik önemli olan bilgi, `Send` ve `Sync` parçalarından oluşmayan yeni eşzamanlı türler oluşturmanın, güvenlik garantilerini korumak için dikkatli bir düşünme gerektirdiğidir. [“The Rustonomicon”][nomicon] bu garantiler ve bunların nasıl korunacağı hakkında daha fazla bilgi içerir.

## Özet {#summary}

Bu kitapta eşzamanlılıkla ilgili son karşılaşmanız bu değil: Bir sonraki bölüm async programlamaya odaklanıyor ve 21. Bölümdeki proje, burada ele alınan küçük örneklerden daha gerçekçi bir durumda bu bölümdeki kavramları kullanacak.

Daha önce de belirtildiği gibi, Rust'ın eşzamanlılığı ele alma biçiminin çok azı dilin bir parçası olduğundan, birçok eşzamanlılık çözümü crate olarak uygulanır. Bunlar standart kütüphaneden daha hızlı gelişir; bu yüzden çok iş parçacıklı durumlarda kullanmak üzere güncel, en son teknoloji crate'leri çevrimiçi olarak aramayı unutmayın.

Rust standart kütüphanesi, mesaj aktarımı için channel'lar ve eşzamanlı bağlamlarda güvenle kullanılabilecek `Mutex<T>` ile `Arc<T>` gibi smart pointer türleri sağlar. Tür sistemi ve borrow checker, bu çözümleri kullanan kodun veri yarışlarına veya geçersiz reference'lara yol açmayacağını garanti eder. Kodunuzu bir kez derlenir hale getirdiğinizde, diğer dillerde yaygın olan izlenmesi zor hatalar olmadan birden fazla iş parçacığında sorunsuzca çalışacağından emin olabilirsiniz. Eşzamanlı programlama artık korkulacak bir kavram değil: İlerleyin ve programlarınızı korkusuzca eşzamanlı hale getirin!

[shared-access]: ch16-03-shared-state.html#shared-access-to-mutext
[nomicon]: ../nomicon/index.html
