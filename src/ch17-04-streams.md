<!-- Old headings. Do not remove or links may break. -->

<a id="streams"></a>

## Stream'ler: Sıralı Future'lar {#streams-futures-in-sequence}

Bu bölümün başlarında, [“Mesaj Geçirme”][17-02-messages]<!-- ignore --> kısmında async channel'ımız için receiver'ı nasıl kullandığımızı hatırlayın. async `recv` method'u zaman içinde bir öğe dizisi üretir. Bu, _stream_ olarak bilinen çok daha genel bir örüntünün bir örneğidir. Birçok kavram doğal olarak stream'lerle temsil edilir: bir kuyrukta kullanılabilir hale gelen öğeler, tam veri kümesi bilgisayarın belleği için çok büyük olduğunda filesystem'den artımlı olarak çekilen veri parçaları ya da zamanla ağ üzerinden gelen veriler. Stream'ler future olduğundan, onları başka herhangi bir future türüyle kullanabilir ve ilginç şekillerde birleştirebiliriz. Örneğin, çok fazla ağ çağrısı tetiklemekten kaçınmak için olayları gruplayabilir, uzun süren işlem dizilerine zaman aşımları koyabilir veya gereksiz iş yapmaktan kaçınmak için kullanıcı arayüzü olaylarını sınırlandırabiliriz.

13. Bölüm'de, [“Iterator Trait'i ve `next` Method'u”][iterator-trait]<!--
ignore --> kısmında Iterator trait'ine baktığımızda bir öğe dizisi görmüştük; ancak iterator'lar ile async channel receiver'ı arasında iki fark vardır. İlk fark zamandır: iterator'lar senkrondur, channel receiver'ı ise asenkron dur. İkinci fark API'dir. Doğrudan `Iterator` ile çalışırken onun senkron `next` method'unu çağırırız. Özellikle `trpl::Receiver` stream'inde ise bunun yerine asenkron `recv` method'unu çağırdık. Bunun dışında bu API'ler çok benzer hissettirir ve bu benzerlik bir tesadüf değildir. Bir stream, asenkron bir yineleme biçimi gibidir. Oysa `trpl::Receiver` özellikle mesaj almayı beklerken, genel amaçlı stream API'si çok daha geniştir: bir sonraki öğeyi `Iterator`'in yaptığı gibi sağlar, ancak asenkron olarak.

Rust'ta iterator'lar ile stream'ler arasındaki benzerlik, aslında herhangi bir iterator'dan bir stream oluşturabileceğimiz anlamına gelir. Bir iterator'da olduğu gibi, bir stream ile de `next` method'unu çağırıp ardından çıktıyı await ederek çalışabiliriz; Listing 17-21'de olduğu gibi, ki bu henüz derlenmeyecektir.

<Listing number="17-21" caption="Bir iterator'dan stream oluşturma ve değerlerini yazdırma" file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-21/src/main.rs:stream}}
```

</Listing>

Bir sayı dizisiyle başlıyoruz; bunu bir iterator'a dönüştürüyor ve ardından tüm değerleri iki katına çıkarmak için `map` çağırıyoruz. Sonra `trpl::stream_from_iter` fonksiyonunu kullanarak iterator'ı bir stream'e dönüştürüyoruz. Ardından, stream'deki öğeler geldikçe `while let` loop'u ile bu öğeler üzerinde döngü kuruyoruz.

Ne yazık ki kodu çalıştırmayı denediğimizde derlenmez; bunun yerine `next` adında bir method'un mevcut olmadığını bildirir:

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-21
cargo build
copy only the error output
-->

```text
error[E0599]: no method named `next` found for struct `tokio_stream::iter::Iter` in the current scope
  --> src/main.rs:10:40
   |
10 |         while let Some(value) = stream.next().await {
   |                                        ^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: the following traits which provide `next` are implemented but not in scope; perhaps you want to import one of them
   |
1  + use crate::trpl::StreamExt;
   |
1  + use futures_util::stream::stream::StreamExt;
   |
1  + use std::iter::Iterator;
   |
1  + use std::str::pattern::Searcher;
   |
help: there is a method `try_next` with a similar name
   |
10 |         while let Some(value) = stream.try_next().await {
   |                                        ~~~~~~~~
```

Bu çıktının da açıkladığı gibi, derleyici hatasının nedeni `next` method'unu kullanabilmek için doğru trait'in kapsamda olması gerekmesidir. Şimdiye kadarki tartışmamız göz önüne alındığında, bu trait'in `Stream` olmasını makul biçimde bekleyebilirsiniz; ancak aslında `StreamExt`'dir. _extension_ kelimesinin kısaltması olan `Ext`, Rust topluluğunda bir trait'i bir diğeriyle genişletmek için yaygın bir örüntüdür.

`Stream` trait'i, `Iterator` ve `Future` trait'lerini etkin biçimde birleştiren düşük seviyeli bir arayüz tanımlar. `StreamExt`, `Stream` üzerine, `next` method'u da dahil olmak üzere `Iterator` trait'inin sağladıklarına benzer diğer yardımcı method'ları da içeren daha üst seviyeli bir API kümesi sunar. `Stream` ve `StreamExt` henüz Rust'ın standart kütüphanesinin bir parçası değildir, ancak ekosistemdeki çoğu crate benzer tanımlar kullanır.

Derleyici hatasının düzeltmesi, Listing 17-22'de olduğu gibi `trpl::StreamExt` için bir `use` ifadesi eklemektir.

<Listing number="17-22" caption="Bir iterator'ı stream'in temeli olarak başarıyla kullanma" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-22/src/main.rs:all}}
```

</Listing>

Tüm bu parçalar bir araya getirildiğinde, bu kod istediğimiz gibi çalışır! Dahası, artık `StreamExt` kapsamda olduğuna göre, tıpkı iterator'larda olduğu gibi onun tüm yardımcı method'larını kullanabiliriz.

[17-02-messages]: ch17-02-concurrency-with-async.html#message-passing
[iterator-trait]: ch13-02-iterators.html#the-iterator-trait-and-the-next-method
