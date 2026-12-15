## `RefCell<T>` ve Interior Mutability Deseni {#refcellt-and-the-interior-mutability-pattern}

_Interior mutability_, Rust'ta veriye değiştirilemez referanslar olsa bile veriyi değiştirmenize olanak tanıyan bir tasarım desenidir; normalde bu eylem ödünç alma kuralları tarafından yasaklanır. Veriyi değiştirmek için desen, Rust'ın değiştirme ve ödünç almayı yöneten olağan kurallarını esnetmek üzere bir veri yapısının içinde `unsafe` kod kullanır. Unsafe kod, derleyiciye kuralları bizim için kontrol etmesine güvenmek yerine kuralları elle kontrol ettiğimizi belirtir; unsafe kodu 20. Bölüm'de daha ayrıntılı ele alacağız.

Interior mutability desenini kullanan türleri yalnızca, derleyici bunu garanti edemese bile ödünç alma kurallarına çalışma zamanında uyulacağını sağlayabildiğimizde kullanabiliriz. İlgili `unsafe` kod daha sonra güvenli bir API içine sarılır ve dış tür yine de değiştirilemez olur.

Bu kavramı, interior mutability desenini izleyen `RefCell<T>` türüne bakarak inceleyelim.

<!-- Old headings. Do not remove or links may break. -->

<a id="enforcing-borrowing-rules-at-runtime-with-refcellt"></a>

### Ödünç Alma Kurallarını Çalışma Zamanında Zorunlu Kılma {#enforcing-borrowing-rules-at-runtime}

`Rc<T>`den farklı olarak `RefCell<T>` türü, tuttuğu veri üzerinde tek sahipliği temsil eder. Peki `RefCell<T>` türünü `Box<T>` gibi bir türden ayıran nedir? Bölüm 4'te öğrendiğiniz ödünç alma kurallarını hatırlayın:

- Herhangi bir anda _ya_ tek bir mutable reference ya da herhangi sayıda immutable reference bulundurabilirsiniz (ancak ikisini birden değil).
- Reference'lar her zaman geçerli olmalıdır.

Reference'larla ve `Box<T>` ile ödünç alma kurallarının değişmezleri derleme zamanında zorunlu kılınır. `RefCell<T>` ile bu değişmezler _çalışma zamanında_ zorunlu kılınır. Reference'larda bu kuralları ihlal ederseniz bir derleyici hatası alırsınız. `RefCell<T>` ile bu kuralları ihlal ederseniz programınız panic verip sonlanır.

Ödünç alma kurallarını derleme zamanında denetlemenin avantajları, hataların geliştirme sürecinde daha erken yakalanması ve tüm analiz önceden tamamlandığı için çalışma zamanı performansına hiçbir etkisinin olmamasıdır. Bu nedenlerle, ödünç alma kurallarını derleme zamanında denetlemek vakaların çoğunda en iyi seçimdir; Rust'ın varsayılanı da bu yüzden budur.

Ödünç alma kurallarını bunun yerine çalışma zamanında denetlemenin avantajı ise, derleme zamanı denetimlerinin izin vermeyeceği bazı bellek açısından güvenli senaryolara izin verilmesidir. Rust derleyicisi gibi statik analiz doğası gereği muhafazakârdır. Kodun bazı özelliklerini kodu analiz ederek saptamak imkânsızdır: En ünlü örnek, bu kitabın kapsamı dışında olan ama araştırması keyifli bir konu olan Durma Problemi'dir (Halting Problem).

Bazı analizler imkânsız olduğundan, Rust derleyicisi kodun sahiplik kurallarına uyduğundan emin olamıyorsa doğru bir programı reddedebilir; bu yönüyle muhafazakârdır. Rust yanlış bir programı kabul etseydi, kullanıcılar Rust'ın verdiği garantilere güvenemezdi. Ancak Rust doğru bir programı reddederse, programcı zorluk yaşar ama felaket niteliğinde bir şey meydana gelmez. `RefCell<T>` türü, kodunuzun ödünç alma kurallarına uyduğundan emin olduğunuz ama derleyicinin bunu anlayamadığı ve garanti edemediği durumlarda kullanışlıdır.

`Rc<T>` gibi `RefCell<T>` de yalnızca tek iş parçacıklı senaryolarda kullanmak içindir ve onu çok iş parçacıklı bir bağlamda kullanmaya çalışırsanız derleme zamanı hatası alırsınız. `RefCell<T>`'nin işlevselliğini çok iş parçacıklı bir programda nasıl elde edeceğinizi Bölüm 16'da konuşacağız.

`Box<T>`, `Rc<T>` ya da `RefCell<T>` arasında seçim yapma nedenlerinin bir özeti şöyledir:

- `Rc<T>` aynı verinin birden çok sahibine izin verir; `Box<T>` ve `RefCell<T>` tek sahibe sahiptir.
- `Box<T>` derleme zamanında denetlenen immutable ya da mutable ödünçlere izin verir; `Rc<T>` yalnızca derleme zamanında denetlenen immutable ödünçlere izin verir; `RefCell<T>` ise çalışma zamanında denetlenen immutable ya da mutable ödünçlere izin verir.
- `RefCell<T>` çalışma zamanında denetlenen mutable ödünçlere izin verdiği için, `RefCell<T>` immutable olsa bile `RefCell<T>` içindeki değeri değiştirebilirsiniz.

Değiştirilemez bir değerin içindeki değeri değiştirmek interior mutability desenidir. Interior mutability'nin kullanışlı olduğu bir duruma bakalım ve bunun nasıl mümkün olduğunu inceleyelim.

<!-- Old headings. Do not remove or links may break. -->

<a id="interior-mutability-a-mutable-borrow-to-an-immutable-value"></a>

### İç Değiştirilebilirliği Kullanmak {#using-interior-mutability}

Ödünç alma kurallarının bir sonucu şudur: Değiştirilemez bir değeriniz olduğunda onu mutable olarak ödünç alamazsınız. Örneğin, bu kod derlenmeyecektir:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/no-listing-01-cant-borrow-immutable-as-mutable/src/main.rs}}
```

Bu kodu derlemeye çalışırsanız aşağıdaki hatayı alırsınız:

```console
{{#include ../listings/ch15-smart-pointers/no-listing-01-cant-borrow-immutable-as-mutable/output.txt}}
```

Ancak, bir değerin kendi metodlarında kendini değiştirebilmesinin ama diğer kodlara değiştirilemez görünmesinin faydalı olacağı durumlar vardır. Değerin metodları dışındaki kodlar değeri değiştiremezdi. `RefCell<T>` kullanmak, iç değiştirilebilirliğe sahip olma yeteneğini elde etmenin bir yoludur, ancak `RefCell<T>` ödünç alma kurallarını tamamen aşmaz: Derleyicideki borrow checker bu iç değiştirilebilirliğe izin verir ve ödünç alma kuralları bunun yerine çalışma zamanında denetlenir. Kuralları ihlal ederseniz, derleyici hatası yerine bir `panic!` alırsınız.

`RefCell<T>` kullanarak değiştirilemez bir değeri nasıl değiştirebileceğimizi ve bunun neden faydalı olduğunu gösteren pratik bir örnek üzerinden gidelim.

<!-- Old headings. Do not remove or links may break. -->

<a id="a-use-case-for-interior-mutability-mock-objects"></a>

#### Mock Nesnelerle Test Etme {#testing-with-mock-objects}

Bazen test sırasında bir programcı, belirli bir davranışı gözlemlemek ve bunun doğru şekilde uygulandığını doğrulamak için bir türü başka bir türün yerine kullanır. Bu yer tutucu tür _test double_ olarak adlandırılır. Bunu film yapımındaki bir dublör gibi düşünün: Bir kişi, özellikle zor bir sahnede bir aktörün yerine geçer. Test double'lar, testleri çalıştırırken diğer türlerin yerine geçer. _Mock nesneler_, bir test sırasında neler olduğunu kaydeden ve böylece doğru eylemlerin gerçekleştiğini doğrulayabilmenizi sağlayan belirli test double türleridir.

Rust, diğer dillerin nesnelere sahip olduğu anlamda nesnelere sahip değildir ve Rust’ın standart kütüphanesinde bazı diğer dillerde olduğu gibi yerleşik mock nesne işlevselliği yoktur. Ancak bir mock nesneyle aynı amaçlara hizmet edecek bir struct’ı kesinlikle oluşturabilirsiniz.

Test edeceğimiz senaryo şudur: Bir değeri bir maksimum değere göre izleyen ve mevcut değerin maksimum değere ne kadar yakın olduğuna bağlı olarak mesajlar gönderen bir kütüphane oluşturacağız. Bu kütüphane, örneğin bir kullanıcının yapmasına izin verilen API çağrısı sayısı kotasını takip etmek için kullanılabilir.

Kütüphanemiz yalnızca bir değerin maksimuma ne kadar yakın olduğunu ve hangi zamanlarda hangi mesajların gönderilmesi gerektiğini izleme işlevselliği sağlayacaktır. Kütüphanemizi kullanan uygulamaların mesajları gönderme mekanizmasını sağlaması beklenir: Uygulama mesajı kullanıcıya doğrudan gösterebilir, e-posta gönderebilir, kısa mesaj gönderebilir veya başka bir şey yapabilir. Kütüphanenin bu ayrıntıyı bilmesi gerekmez. Tek ihtiyacı, `Messenger` adını vereceğimiz bir trait’i uygulayan bir şeydir. Listing 15-20 kütüphane kodunu gösterir.

<Listing number="15-20" file-name="src/lib.rs" caption="Bir değerin bir maksimum değere ne kadar yakın olduğunu takip eden ve değer belirli seviyelerde olduğunda uyaran bir kütüphane">

```rust,noplayground
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-20/src/lib.rs}}
```

</Listing>

Bu kodun önemli bir parçası, `Messenger` trait’inin `self`e değiştirilemez bir reference ve mesajın metnini alan `send` adlı tek bir metoda sahip olmasıdır. Bu trait, mock nesnemizin uygulaması gereken arayüzdür; böylece mock, gerçek bir nesneyle aynı şekilde kullanılabilir. Diğer önemli parça ise `LimitTracker` üzerindeki `set_value` metodunun davranışını test etmek istememizdir. `value` parametresi için geçirdiğimiz değeri değiştirebiliriz, ancak `set_value` üzerinde doğrulama yapabileceğimiz bir şey döndürmez. Şunu söyleyebilmek isteriz: `Messenger` trait’ini uygulayan bir şey ve `max` için belirli bir değerle bir `LimitTracker` oluşturursak, `value` için farklı sayılar geçirdiğimizde messenger’a uygun mesajları göndermesi söylenir.

`send` çağrıldığında e-posta veya kısa mesaj göndermek yerine yalnızca göndermesi söylenen mesajları kaydeden bir mock nesneye ihtiyacımız var. Mock nesnenin yeni bir örneğini oluşturabilir, mock nesneyi kullanan bir `LimitTracker` oluşturabilir, `LimitTracker` üzerinde `set_value` metodunu çağırabilir ve ardından mock nesnenin beklediğimiz mesajlara sahip olduğunu kontrol edebiliriz. Listing 15-21 tam da bunu yapan bir mock nesne uygulama girişimini gösterir, ancak borrow checker buna izin vermez.

<Listing number="15-21" file-name="src/lib.rs" caption="Borrow checker’ın izin vermediği bir `MockMessenger` uygulama girişimi">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-21/src/lib.rs:here}}
```

</Listing>

Bu test kodu, göndermesi söylenen mesajları takip etmek için `String` değerlerinden oluşan bir `Vec` içeren `sent_messages` alanına sahip bir `MockMessenger` struct’ı tanımlar. Ayrıca, boş bir mesaj listesiyle başlayan yeni `MockMessenger` değerleri oluşturmayı kolaylaştırmak için `new` adlı bir associated function tanımlarız. Ardından, bir `MockMessenger`’ı `LimitTracker`’a verebilmek için `MockMessenger` için `Messenger` trait’ini uygularız. `send` metodunun tanımında, parametre olarak geçirilen mesajı alır ve `MockMessenger`’ın `sent_messages` listesinde saklarız.

Testte, `LimitTracker`’a `value` değerini `max` değerinin yüzde 75’inden fazla bir şeye ayarlaması söylendiğinde ne olduğunu test ediyoruz. İlk olarak, boş bir mesaj listesiyle başlayacak yeni bir `MockMessenger` oluştururuz. Ardından yeni bir `LimitTracker` oluşturur ve ona yeni `MockMessenger`’a bir reference ile `100` değerinde bir `max` veririz. `LimitTracker` üzerinde `set_value` metodunu `80` değeriyle çağırırız; bu, 100’ün yüzde 75’inden fazladır. Sonra, `MockMessenger`’ın takip ettiği mesaj listesinde artık bir mesaj bulunması gerektiğini doğrularız.

Ancak, burada gösterildiği gibi bu testte bir sorun vardır:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-21/output.txt}}
```

`send` metodu `self`e değiştirilemez bir reference aldığı için mesajları takip etmek üzere `MockMessenger`’ı değiştiremeyiz. Ayrıca hata metnindeki öneriyi izleyip hem `impl` metodunda hem de trait tanımında `&mut self` kullanamayız. Yalnızca test yapmak uğruna `Messenger` trait’ini değiştirmek istemiyoruz. Bunun yerine, test kodumuzu mevcut tasarımımızla doğru şekilde çalıştırmanın bir yolunu bulmamız gerekiyor.

Bu, interior mutability’nin yardımcı olabileceği bir durumdur! `sent_messages`ı bir `RefCell<T>` içinde saklayacağız ve ardından `send` metodu, gördüğümüz mesajları saklamak için `sent_messages`ı değiştirebilecektir. Listing 15-22 bunun nasıl göründüğünü gösterir.

<Listing number="15-22" file-name="src/lib.rs" caption="Dış değer değiştirilemez olarak kabul edilirken iç değeri değiştirmek için `RefCell<T>` kullanma">

```rust,noplayground
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-22/src/lib.rs:here}}
```

</Listing>

`sent_messages` alanı artık `Vec<String>` yerine `RefCell<Vec<String>>` türündedir. `new` fonksiyonunda boş vektörün etrafında yeni bir `RefCell<Vec<String>>` örneği oluştururuz.

`send` metodunun uygulamasında ilk parametre hâlâ `self`e yönelik değiştirilemez bir ödünç almadır ve bu, trait tanımıyla eşleşir. `self.sent_messages` içindeki `RefCell<Vec<String>>` üzerinde `borrow_mut` çağırırız; bu bize `RefCell<Vec<String>>` içindeki, yani vektördeki değere değiştirilebilir bir reference verir. Ardından, test sırasında gönderilen mesajları takip etmek için vektörün değiştirilebilir reference’ı üzerinde `push` çağırabiliriz.

Yapmamız gereken son değişiklik doğrulamadadır: İç vektörde kaç öğe olduğunu görmek için `RefCell<Vec<String>>` üzerinde `borrow` çağırır ve vektöre değiştirilemez bir reference alırız.

`RefCell<T>`’ı nasıl kullanacağınızı gördüğünüze göre, şimdi nasıl çalıştığını derinlemesine inceleyelim!

<!-- Old headings. Do not remove or links may break. -->

<a id="keeping-track-of-borrows-at-runtime-with-refcellt"></a>

#### Ödünç Almaları Çalışma Zamanında İzlemek {#tracking-borrows-at-runtime}

Değiştirilemez ve değiştirilebilir reference'lar oluştururken sırasıyla `&` ve `&mut` sözdizimini kullanırız. `RefCell<T>` ile birlikte, `RefCell<T>`'ye ait güvenli API'nin bir parçası olan `borrow` ve `borrow_mut` method'larını kullanırız. `borrow` method'u `Ref<T>` smart pointer türünü döndürür, `borrow_mut` ise `RefMut<T>` smart pointer türünü döndürür. Her iki tür de `Deref`'i implement eder, bu nedenle onları normal reference'lar gibi kullanabiliriz.

`RefCell<T>`, şu anda kaç tane `Ref<T>` ve `RefMut<T>` smart pointer'ının etkin olduğunu izler. `borrow`'ı her çağırdığımızda `RefCell<T>`, kaç tane değiştirilemez ödünç almanın etkin olduğuna dair sayacını artırır. Bir `Ref<T>` değeri kapsam dışına çıktığında, değiştirilemez ödünç alma sayısı 1 azalır. Derleme zamanındaki ödünç alma kuralları gibi, `RefCell<T>` de herhangi bir anda birden çok değiştirilemez ödünç almaya veya bir tane değiştirilebilir ödünç almaya izin verir.

Bu kuralları ihlal etmeye çalışırsak, reference'larda olduğu gibi bir derleyici hatası almak yerine `RefCell<T>`'nin implementasyonu çalışma zamanında panic'leyecektir. Listing 15-23, Listing 15-22'deki `send` implementasyonunun bir değiştirilmiş halini gösterir. `RefCell<T>`'nin bunu çalışma zamanında engellediğini göstermek için aynı kapsamda etkin iki değiştirilebilir ödünç alma oluşturmayı bilerek deniyoruz.

<Listing number="15-23" file-name="src/lib.rs" caption="`RefCell<T>`'nin panic'leyeceğini görmek için aynı kapsamda iki değiştirilebilir reference oluşturma">

```rust,ignore,panics
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-23/src/lib.rs:here}}
```

</Listing>

`borrow_mut`'tan döndürülen `RefMut<T>` smart pointer'ı için `one_borrow` adında bir değişken oluştururuz. Ardından aynı şekilde `two_borrow` değişkeninde başka bir değiştirilebilir ödünç alma oluştururuz. Bu, aynı kapsamda iki değiştirilebilir reference oluşturur; buna izin verilmez. Kütüphanemizin testlerini çalıştırdığımızda, Listing 15-23'teki kod herhangi bir hata olmadan derlenecek ancak test başarısız olacaktır:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-23/output.txt}}
```

Kodun `already borrowed: BorrowMutError` mesajıyla panic'lediğine dikkat edin. `RefCell<T>`, ödünç alma kurallarının çalışma zamanındaki ihlallerini bu şekilde ele alır.

Burada yaptığımız gibi, ödünç alma hatalarını derleme zamanı yerine çalışma zamanında yakalamayı tercih etmek, kodunuzdaki hataları geliştirme sürecinin daha ileri bir noktasında bulma olasılığınız olduğu anlamına gelir: bu, kodunuz production'a dağıtılana kadar bile olmayabilir. Ayrıca, ödünç almaları derleme zamanı yerine çalışma zamanında izlemenin bir sonucu olarak kodunuz küçük bir çalışma zamanı performans cezasına maruz kalacaktır. Ancak `RefCell<T>` kullanmak, yalnızca değiştirilemez değerlere izin verilen bir bağlamda kullanırken gördüğü mesajları izlemek üzere kendini değiştirebilen bir mock object yazmayı mümkün kılar. `RefCell<T>`'yi, sağladığı ödünlere rağmen normal reference'ların sunduğundan daha fazla işlevsellik elde etmek için kullanabilirsiniz.

<!-- Old headings. Do not remove or links may break. -->

<a id="having-multiple-owners-of-mutable-data-by-combining-rc-t-and-ref-cell-t"></a>
<a id="allowing-multiple-owners-of-mutable-data-with-rct-and-refcellt"></a>

### Değiştirilebilir Verinin Birden Fazla Sahibine İzin Verme {#allowing-multiple-owners-of-mutable-data}

`RefCell<T>` kullanmanın yaygın bir yolu, onu `Rc<T>` ile birlikte kullanmaktır. Hatırlayın ki `Rc<T>`, bazı verilerin birden fazla sahibi olmanıza izin verir, ancak bu verilere yalnızca değiştirilemez erişim sağlar. Bir `RefCell<T>` tutan bir `Rc<T>`'niz varsa, birden fazla sahibi olabilen _ve_ değiştirebileceğiniz bir değer elde edebilirsiniz!

Örneğin, Listing 15-18'deki cons list örneğini hatırlayın; burada `Rc<T>` kullanarak birden fazla listenin başka bir listenin sahipliğini paylaşmasına izin vermiştik. `Rc<T>` yalnızca değiştirilemez değerler tuttuğu için, listedeki değerleri bir kez oluşturduktan sonra değiştiremeyiz. Listelerdeki değerleri değiştirme yeteneği için `RefCell<T>`'yi ekleyelim. Listing 15-24, `Cons` tanımında bir `RefCell<T>` kullanarak tüm listelerde saklanan değeri değiştirebileceğimizi gösterir.

<Listing number="15-24" file-name="src/main.rs" caption="`Rc<RefCell<i32>>` kullanarak değiştirebileceğimiz bir `List` oluşturma">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-24/src/main.rs}}
```

</Listing>

`Rc<RefCell<i32>>` örneği olan bir değer oluşturuyoruz ve daha sonra doğrudan erişebilmek için bunu `value` adlı bir değişkende saklıyoruz. Ardından, `a` içinde `value` tutan bir `Cons` varyantına sahip bir `List` oluşturuyoruz. Sahiplik `value`'dan `a`'ya aktarılsın ya da `a`, `value`'dan ödünç alsın istemiyoruz; bunun yerine hem `a` hem de `value` içteki `5` değerinin sahibi olsun diye `value`'yu klonlamamız gerekir.

`a` listesini bir `Rc<T>` içine sarıyoruz; böylece `b` ve `c` listelerini oluşturduğumuzda ikisi de `a`'ya başvurabilir; Listing 15-18'de yaptığımız da buydu.

`a`, `b` ve `c` listelerini oluşturduktan sonra `value` içindeki değere 10 eklemek istiyoruz. Bunu `value` üzerinde `borrow_mut` çağırarak yapıyoruz; bu çağrı, 5. Bölüm'de [“`->` Operatörü Nerede?”][wheres-the---operator]<!-- ignore --> başlığı altında tartıştığımız otomatik dereferencing özelliğini kullanarak `Rc<T>`'yi içteki `RefCell<T>` değerine dereference eder. `borrow_mut` metodu bir `RefMut<T>` smart pointer döndürür; biz de onun üzerinde dereference operatörünü kullanır ve içteki değeri değiştiririz.

`a`, `b` ve `c`'yi yazdırdığımızda, hepsinin `5` yerine değiştirilmiş `15` değerine sahip olduğunu görebiliriz:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-24/output.txt}}
```

Bu teknik oldukça zekice! `RefCell<T>` kullanarak dışarıdan değiştirilemez görünen bir `List` değerine sahip oluruz. Ancak `RefCell<T>`'nin interior mutability'sine erişim sağlayan metotlarını kullanabiliriz; böylece gerektiğinde verilerimizi değiştirebiliriz. Ödünç alma kurallarının çalışma zamanı kontrolleri bizi data race'lerden korur ve zaman zaman veri yapılarımızdaki bu esneklik için biraz hızdan ödün vermeye değer. Unutmayın ki `RefCell<T>` çok iş parçacıklı kod için çalışmaz! `Mutex<T>`, `RefCell<T>`'nin thread-safe sürümüdür ve 16. Bölüm'de `Mutex<T>`'yi tartışacağız.

[wheres-the---operator]: ch05-03-method-syntax.html#wheres-the---operator
