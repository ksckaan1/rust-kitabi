## Testlerin Nasıl Çalıştırılacağını Kontrol Etme {#controlling-how-tests-are-run}

`cargo run` kodunuzu derleyip ardından ortaya çıkan binary'yi çalıştırdığı gibi, `cargo test` de kodunuzu test modunda derler ve ortaya çıkan test binary'sini çalıştırır. `cargo test` tarafından üretilen binary'nin varsayılan davranışı, tüm testleri paralel olarak çalıştırmak ve test çalışmaları sırasında üretilen çıktıyı yakalamaktır; böylece çıktının görüntülenmesi engellenir ve test sonuçlarıyla ilgili çıktıyı okumak kolaylaşır. Ancak bu varsayılan davranışı değiştirmek için komut satırı seçenekleri belirtebilirsiniz.

Bazı komut satırı seçenekleri `cargo test` komutuna, bazıları ise ortaya çıkan test binary'sine gider. Bu iki tür argümanı ayırmak için önce `cargo test` komutuna giden argümanları, ardından `--` ayırıcısını ve sonra da test binary'sine giden argümanları listelersiniz. `cargo test --help` çalıştırmak, `cargo test` ile kullanabileceğiniz seçenekleri gösterir; `cargo test -- --help` çalıştırmak ise ayırıcıdan sonra kullanabileceğiniz seçenekleri gösterir. Bu seçenekler [_The `rustc` Book_ kitabının “Tests” bölümünde][tests] de belgelenmiştir.

[tests]: https://doc.rust-lang.org/rustc/tests/index.html

### Testleri Paralel veya Sıralı Çalıştırma {#running-tests-in-parallel-or-consecutively}

Birden fazla test çalıştırdığınızda, varsayılan olarak thread kullanılarak paralel çalışırlar; bu da daha hızlı tamamlanmaları ve geri bildirimi daha erken almanız anlamına gelir. Testler aynı anda çalıştığından, testlerinizin birbirine veya geçerli çalışma dizini ya da ortam değişkenleri gibi paylaşılan bir ortam da dahil olmak üzere herhangi bir paylaşılan duruma bağımlı olmadığından emin olmalısınız.

Örneğin, testlerinizin her birinin diskte _test-output.txt_ adlı bir dosya oluşturan ve bu dosyaya bazı veriler yazan kod çalıştırdığını varsayalım. Ardından her test bu dosyadaki verileri okur ve dosyanın, her testte farklı olan belirli bir değer içerdiğini doğrular. Testler aynı anda çalıştığından, bir test diğer bir test dosyayı yazarken ve okurken geçen süre içinde dosyanın üzerine yazabilir. Bunun sonucunda ikinci test, kod yanlış olduğu için değil, testler paralel çalışırken birbirine müdahale ettiği için başarısız olur. Bir çözüm, her testin farklı bir dosyaya yazdığından emin olmaktır; başka bir çözüm ise testleri tek tek çalıştırmaktır.

Testleri paralel çalıştırmak istemiyorsanız veya kullanılan thread sayısı üzerinde daha ince ayarlı bir denetime sahip olmak istiyorsanız, test binary'sine `--test-threads` flag'ini ve kullanmak istediğiniz thread sayısını gönderebilirsiniz. Şu örneğe bakın:

```console
$ cargo test -- --test-threads=1
```

Test thread sayısını `1` olarak ayarladık; bu, programa herhangi bir paralellik kullanmamasını söyler. Testleri tek bir thread kullanarak çalıştırmak, paralel çalıştırmaktan daha uzun sürecektir; ancak testler durumu paylaşıyorsa birbirine müdahale etmezler.

### Fonksiyon Çıktısını Gösterme {#showing-function-output}

Varsayılan olarak, bir test geçerse Rust’ın test kütüphanesi standart çıktıya yazdırılan her şeyi yakalar. Örneğin, bir testte `println!` çağırırsak ve test geçerse, terminalde `println!` çıktısını görmeyiz; yalnızca testin geçtiğini belirten satırı görürüz. Test başarısız olursa, standart çıktıya yazdırılan her şeyi hata mesajının geri kalanıyla birlikte görürüz.

Örnek olarak, Listing 11-10’da parametresinin değerini yazdıran ve 10 döndüren saçma bir fonksiyon ile geçen bir test ve başarısız olan bir test yer alır.

<Listing number="11-10" file-name="src/lib.rs" caption="`println!` çağıran bir fonksiyon için testler">

```rust,panics,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-10/src/lib.rs}}
```

</Listing>

Bu testleri `cargo test` ile çalıştırdığımızda aşağıdaki çıktıyı görürüz:

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-10/output.txt}}
```

Bu çıktının hiçbir yerinde, geçen test çalıştığında yazdırılan `I got the value 4` ifadesini görmediğimize dikkat edin. O çıktı yakalanmıştır. Başarısız olan testin çıktısı olan `I got the value 8` ise test özeti çıktısının testin başarısızlık nedenini de gösteren bölümünde görünür.

Geçen testler için de yazdırılan değerleri görmek istiyorsak, Rust’a başarılı testlerin çıktısını da `--show-output` ile göstermesini söyleyebiliriz:

```console
$ cargo test -- --show-output
```

Listing 11-10’daki testleri `--show-output` bayrağıyla yeniden çalıştırdığımızda aşağıdaki çıktıyı görürüz:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-01-show-output/output.txt}}
```

### Testlerin Bir Alt Kümesini Ada Göre Çalıştırma {#running-a-subset-of-tests-by-name}

Tam bir test paketini çalıştırmak bazen uzun sürebilir. Kodun belirli bir
alanı üzerinde çalışıyorsanız, yalnızca o kodla ilgili testleri çalıştırmak
isteyebilirsiniz. Hangi testleri çalıştıracağınızı, `cargo test` komutuna
çalıştırmak istediğiniz testin veya testlerin adını argüman olarak geçirerek
seçebilirsiniz.

Bir test alt kümesinin nasıl çalıştırılacağını göstermek için önce Listing
11-11'de gösterildiği gibi `add_two` fonksiyonumuz için üç test oluşturacağız
ve hangilerini çalıştıracağımızı seçeceğiz.

<Listing number="11-11" file-name="src/lib.rs" caption="Üç farklı ada sahip üç test">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-11/src/lib.rs}}
```

</Listing>

Daha önce gördüğümüz gibi, herhangi bir argüman geçirmeden testleri
çalıştırırsak tüm testler paralel olarak çalışacaktır:

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-11/output.txt}}
```

#### Tekil Testleri Çalıştırma {#running-single-tests}

Yalnızca o testi çalıştırmak için herhangi bir test fonksiyonunun adını `cargo test` komutuna geçirebiliriz:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-02-single-test/output.txt}}
```

Yalnızca `one_hundred` adlı test çalıştı; diğer iki test bu adla eşleşmedi. Test çıktısı, sonunda `2 filtered out` göstererek çalışmayan başka testlerimizin de olduğunu bize bildirir.

Bu şekilde birden fazla testin adını belirtemeyiz; `cargo test` komutuna verilen yalnızca ilk değer kullanılır. Ancak birden fazla testi çalıştırmanın bir yolu vardır.

#### Birden Fazla Testi Çalıştırmak İçin Filtreleme {#filtering-to-run-multiple-tests}

Bir test adının bir kısmını belirtebiliriz ve adı bu değerle eşleşen her test çalıştırılır. Örneğin, testlerimizden ikisinin adı `add` içerdiğinden, `cargo test add` komutunu çalıştırarak bu ikisini çalıştırabiliriz:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-03-multiple-tests/output.txt}}
```

Bu komut, adında `add` bulunan tüm testleri çalıştırdı ve `one_hundred` adlı testi filtreledi. Ayrıca bir testin bulunduğu modülün testin adının bir parçası haline geldiğini unutmayın; böylece modülün adına göre filtreleme yaparak bir modüldeki tüm testleri çalıştırabiliriz.

<!-- Old headings. Do not remove or links may break. -->

<a id="ignoring-some-tests-unless-specifically-requested"></a>

### Özellikle İstenmedikçe Testleri Yoksayma {#ignoring-tests-unless-specifically-requested}

Bazen birkaç belirli testin çalıştırılması çok zaman alıcı olabilir; bu nedenle `cargo test` komutunun çoğu çalıştırmasında bu testleri hariç tutmak isteyebilirsiniz. Çalıştırmak istediğiniz tüm testleri argüman olarak listelemek yerine, zaman alıcı testleri `ignore` attribute'u ile işaretleyerek hariç tutabilirsiniz. Aşağıda bunun nasıl yapıldığı gösterilmektedir:

<span class="filename">Dosya adı: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-11-ignore-a-test/src/lib.rs:here}}
```

`#[test]` ifadesinden sonra, hariç tutmak istediğimiz test için `#[ignore]` satırını ekleriz. Artık testlerimizi çalıştırdığımızda `it_works` çalışır, ancak `expensive_test` çalışmaz:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-11-ignore-a-test/output.txt}}
```

`expensive_test` fonksiyonu `ignored` olarak listelenir. Yalnızca yoksayılan testleri çalıştırmak istersek `cargo test -- --ignored` komutunu kullanabiliriz:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-04-running-ignored/output.txt}}
```

Hangi testlerin çalışacağını kontrol ederek `cargo test` sonuçlarınızın hızlı şekilde dönmesini sağlayabilirsiniz. `ignored` testlerin sonuçlarını kontrol etmenin mantıklı olduğu bir noktaya geldiğinizde ve sonuçları bekleyecek zamanınız olduğunda, bunun yerine `cargo test -- --ignored` komutunu çalıştırabilirsiniz. Yoksayılmış olsun ya da olmasın tüm testleri çalıştırmak isterseniz `cargo test -- --include-ignored` komutunu çalıştırabilirsiniz.
