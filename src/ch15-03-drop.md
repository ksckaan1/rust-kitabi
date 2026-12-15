## `Drop` Trait'i ile Temizleme Sırasında Kod Çalıştırma {#running-code-on-cleanup-with-the-drop-trait}

Smart pointer deseni için önemli olan ikinci trait `Drop`'tur; bu trait, bir değer kapsam dışına çıkmak üzereyken ne olacağını özelleştirmenize olanak tanır. Herhangi bir tür üzerinde `Drop` trait'i için bir uygulama sağlayabilirsiniz ve bu kod, dosyalar veya ağ bağlantıları gibi kaynakları serbest bırakmak için kullanılabilir.

`Drop`'u smart pointer'lar bağlamında tanıtıyoruz, çünkü `Drop` trait'inin işlevselliği neredeyse her zaman bir smart pointer uygulanırken kullanılır. Örneğin, bir `Box<T>` drop edildiğinde, box'ın işaret ettiği heap üzerindeki alanı serbest bırakır.

Bazı dillerde, bazı türler için programcı, bu türlerin bir örneğini kullanmayı her bitirdiğinde belleği veya kaynakları serbest bırakmak için kod çağırmalıdır. Örnekler arasında dosya tanıtıcıları, socket'ler ve kilitler bulunur. Programcı unutursa sistem aşırı yüklenebilir ve çökebilir. Rust'ta, bir değer kapsam dışına çıktığında belirli bir kod parçasının çalıştırılmasını belirtebilirsiniz ve derleyici bu kodu otomatik olarak ekler. Sonuç olarak, belirli bir türün örneğiyle işiniz bittiğinde temizleme kodunu programın her yerine yerleştirmeye dikkat etmeniz gerekmez—yine de kaynak sızdırmazsınız!

Bir değer kapsam dışına çıktığında çalıştırılacak kodu `Drop` trait'ini uygulayarak belirtirsiniz. `Drop` trait'i, `self`'e mutable bir reference alan `drop` adlı bir metodu uygulamanızı gerektirir. Rust'ın `drop`'u ne zaman çağırdığını görmek için şimdilik `drop`'u `println!` çağrılarıyla uygulayalım.

Listing 15-14, tek özel işlevi örnek kapsam dışına çıktığında `Dropping CustomSmartPointer!` yazdırmak olan bir `CustomSmartPointer` struct'ını gösterir; bu da Rust'ın `drop` metodunu ne zaman çalıştırdığını göstermek içindir.

<Listing number="15-14" file-name="src/main.rs" caption="Temizleme kodumuzu yerleştireceğimiz `Drop` trait'ini uygulayan bir `CustomSmartPointer` struct'ı">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-14/src/main.rs}}
```

</Listing>

`Drop` trait'i prelude'a dahildir, bu nedenle onu kapsama getirmemiz gerekmez. `Drop` trait'ini `CustomSmartPointer` üzerinde uygularız ve `println!` çağıran `drop` metodu için bir uygulama sağlarız. `drop` metodunun gövdesi, türünüzün bir örneği kapsam dışına çıktığında çalıştırmak istediğiniz herhangi bir mantığı yerleştireceğiniz yerdir. Burada Rust'ın `drop`'u ne zaman çağıracağını görsel olarak göstermek için bir miktar metin yazdırıyoruz.

`main` içinde iki `CustomSmartPointer` örneği oluşturur ve ardından `CustomSmartPointers created` yazdırırız. `main`'in sonunda, `CustomSmartPointer` örneklerimiz kapsam dışına çıkar ve Rust `drop` metoduna koyduğumuz kodu çağırarak son mesajımızı yazdırır. `drop` metodunu açıkça çağırmamız gerekmediğine dikkat edin.

Bu programı çalıştırdığımızda aşağıdaki çıktıyı görürüz:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-14/output.txt}}
```

Örneklerimiz kapsam dışına çıktığında Rust bizim için `drop`'u otomatik olarak çağırdı ve belirttiğimiz kodu çalıştırdı. Değişkenler oluşturulma sıralarının tersine drop edilir; bu nedenle `d`, `c`'den önce drop edildi. Bu örneğin amacı, `drop` metodunun nasıl çalıştığına dair size görsel bir kılavuz sunmaktır; genellikle bir yazdırma mesajı yerine türünüzün çalıştırması gereken temizleme kodunu belirtirsiniz.

<!-- Old headings. Do not remove or links may break. -->

<a id="dropping-a-value-early-with-std-mem-drop"></a>

Ne yazık ki otomatik `drop` işlevselliğini devre dışı bırakmak kolay değildir. `drop`'u devre dışı bırakmak genellikle gerekli değildir; `Drop` trait'inin tüm amacı bunun otomatik olarak halledilmesidir. Ancak bazen bir değeri erken temizlemek isteyebilirsiniz. Bir örnek, kilitleri yöneten smart pointer'ları kullanırken ortaya çıkar: Aynı kapsamdaki diğer kodun kilidi edinebilmesi için kilidi serbest bırakan `drop` metodunu zorla çalıştırmak isteyebilirsiniz. Rust, `Drop` trait'inin `drop` metodunu elle çağırmanıza izin vermez; bunun yerine, bir değeri kapsamının sonundan önce drop etmeye zorlamak istiyorsanız standart kütüphane tarafından sağlanan `std::mem::drop` fonksiyonunu çağırmalısınız.

Listing 15-14'teki `main` fonksiyonunu değiştirerek `Drop` trait'inin `drop` metodunu elle çağırmaya çalışmak, Listing 15-15'te gösterildiği gibi çalışmayacaktır.

<Listing number="15-15" file-name="src/main.rs" caption="Erken temizlemek için `Drop` trait'indeki `drop` metodunu elle çağırmayı deneme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-15/src/main.rs:here}}
```

</Listing>

Bu kodu derlemeye çalıştığımızda şu hatayı alırız:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-15/output.txt}}
```

Bu hata mesajı, `drop`'u açıkça çağırmamıza izin verilmediğini belirtir. Hata mesajı, bir örneği temizleyen fonksiyon için genel programlama terimi olan _destructor_ terimini kullanır. Bir _destructor_, bir örneği oluşturan bir _constructor_ ile benzerdir. Rust'taki `drop` fonksiyonu belirli bir destructor'dır.

Rust, `drop`'u açıkça çağırmamıza izin vermez, çünkü Rust yine de `main`'in sonunda değer üzerinde `drop`'u otomatik olarak çağırır. Bu, Rust aynı değeri iki kez temizlemeye çalışacağından double free hatasına yol açar.

Bir değer kapsam dışına çıktığında `drop`'un otomatik olarak eklenmesini devre dışı bırakamayız ve `drop` metodunu açıkça çağıramayız. Dolayısıyla bir değeri erken temizlemeye zorlamamız gerekirse `std::mem::drop` fonksiyonunu kullanırız.

`std::mem::drop` fonksiyonu `Drop` trait'indeki `drop` metodundan farklıdır. Onu, drop etmeye zorlamak istediğimiz değeri argüman olarak geçirerek çağırırız. Fonksiyon prelude içindedir, bu nedenle Listing 15-15'teki `main`'i Listing 15-16'da gösterildiği gibi `drop` fonksiyonunu çağıracak şekilde değiştirebiliriz.

<Listing number="15-16" file-name="src/main.rs" caption="Kapsam dışına çıkmadan önce bir değeri açıkça drop etmek için `std::mem::drop` çağırma">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-16/src/main.rs:here}}
```

</Listing>

Bu kodu çalıştırmak aşağıdakini yazdıracaktır:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-16/output.txt}}
```

``Dropping CustomSmartPointer with data `some data`!`` metni, `CustomSmartPointer created` ve `CustomSmartPointer dropped before the end of main` metinleri arasında yazdırılır; bu, `c`'yi drop etmek üzere `drop` metodu kodunun o noktada çağrıldığını gösterir.

Bir `Drop` trait uygulamasında belirtilen kodu, temizlemeyi kullanışlı ve güvenli hale getirmek için birçok şekilde kullanabilirsiniz: Örneğin, bunu kendi bellek ayırıcınızı oluşturmak için kullanabilirsiniz! `Drop` trait'i ve Rust'ın sahiplik sistemiyle, temizlemeyi hatırlamanız gerekmez, çünkü Rust bunu otomatik olarak yapar.

Ayrıca, hâlâ kullanımda olan değerleri yanlışlıkla temizlemekten kaynaklanan sorunlar konusunda da endişelenmeniz gerekmez: Referansların her zaman geçerli olmasını sağlayan sahiplik sistemi, değer artık kullanılmadığında `drop` fonksiyonunun yalnızca bir kez çağrılmasını da garanti eder.

Artık `Box<T>` türünü ve smart pointer'ların bazı özelliklerini incelediğimize göre, standart kütüphanede tanımlanmış birkaç başka smart pointer'a bakalım.
