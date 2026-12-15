## Komut Satırı Argümanlarını Kabul Etme {#accepting-command-line-arguments}

Her zamanki gibi `cargo new` ile yeni bir proje oluşturalım. Projeye, sisteminizde hâlihazırda bulunabilecek `grep` aracından ayırmak için `minigrep` adını verelim:

```console
$ cargo new minigrep
     Created binary (application) `minigrep` project
$ cd minigrep
```

İlk görev, `minigrep`'in iki komut satırı argümanını kabul etmesini sağlamak: dosya yolu ve aranacak bir string. Yani programımızı `cargo run` ile, sonraki argümanların `cargo` için değil de bizim programımız için olduğunu belirten iki tire ile, aranacak bir string ve içinde arama yapılacak bir dosya yolu vererek şu şekilde çalıştırabilmek istiyoruz:

```console
$ cargo run -- searchstring example-filename.txt
```

Şu anda `cargo new` tarafından oluşturulan program, ona verdiğimiz argümanları işleyemez. [crates.io](https://crates.io/) üzerindeki bazı mevcut kütüphaneler, komut satırı argümanlarını kabul eden bir program yazmanıza yardımcı olabilir; ancak bu kavramı yeni öğrendiğiniz için gelin bu yeteneği kendimiz hayata geçirelim.

### Argüman Değerlerini Okumak {#reading-the-argument-values}

`minigrep`'in kendisine ilettiğimiz komut satırı argümanlarının değerlerini okumasını sağlamak için Rust'ın standart kütüphanesinde sağlanan `std::env::args` fonksiyonuna ihtiyacımız olacak. Bu fonksiyon, `minigrep`'e iletilen komut satırı argümanlarından oluşan bir iterator döndürür. Iterator'ları [13. Bölüm][ch13]<!-- ignore
--> başlığı altında tam olarak ele alacağız. Şimdilik iterator'lar hakkında yalnızca iki ayrıntıyı bilmeniz yeterli: Iterator'lar bir dizi değer üretir ve bir iterator üzerinde `collect` metodunu çağırarak onu, iterator'ın ürettiği tüm öğeleri içeren bir vector gibi bir koleksiyona dönüştürebiliriz.

Listing 12-1'deki kod, `minigrep` programınızın kendisine iletilen herhangi bir komut satırı argümanını okumasına ve ardından değerleri bir vector içinde toplamasına olanak tanır.

<Listing number="12-1" file-name="src/main.rs" caption="Komut satırı argümanlarını bir vector içinde toplama ve yazdırma">

```rust
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-01/src/main.rs}}
```

</Listing>

İlk olarak, `args` fonksiyonunu kullanabilmek için `use` ifadesiyle `std::env` modülünü kapsama alıyoruz. `std::env::args` fonksiyonunun iki seviye modül içinde iç içe yer aldığına dikkat edin. [7. Bölüm][ch7-idiomatic-use]<!-- ignore -->'de ele aldığımız gibi, istenen fonksiyon birden fazla modül içinde iç içe olduğunda, fonksiyon yerine ebeveyn modülü kapsama almayı seçtik. Böyle yaparak `std::env` içindeki diğer fonksiyonları kolayca kullanabiliriz. Ayrıca bu, `use std::env::args` ekleyip ardından fonksiyonu yalnızca `args` ile çağırmaktan daha az belirsizdir; çünkü `args`, geçerli modülde tanımlanmış bir fonksiyonla kolayca karıştırılabilir.

> ### `args` Fonksiyonu ve Geçersiz Unicode {#the-args-function-and-invalid-unicode}
>
> `std::env::args` fonksiyonunun, herhangi bir argüman geçersiz Unicode içeriyorsa panic'e neden olacağını unutmayın. Programınızın geçersiz Unicode içeren argümanları kabul etmesi gerekiyorsa bunun yerine `std::env::args_os` kullanın. Bu fonksiyon, `String` değerleri yerine `OsString` değerleri üreten bir iterator döndürür. Burada basitlik için `std::env::args` kullanmayı seçtik; çünkü `OsString` değerleri platforma göre farklılık gösterir ve `String` değerlerinden daha karmaşıktır.

`main`'in ilk satırında `env::args` fonksiyonunu çağırıyoruz ve iterator'ı, iterator'ın ürettiği tüm değerleri içeren bir vector'e dönüştürmek için hemen `collect` kullanıyoruz. `collect` fonksiyonunu birçok türde koleksiyon oluşturmak için kullanabiliriz; bu nedenle, string'lerden oluşan bir vector istediğimizi belirtmek için `args` değişkeninin türünü açıkça belirtiyoruz. Rust'ta türleri açıkça belirtmeniz çok nadiren gerekse de `collect`, istediğiniz koleksiyon türünü Rust çıkaramadığı için sıklıkla türünü belirtmeniz gereken bir fonksiyondur.

Son olarak, vector'ü debug macro'sunu kullanarak yazdırıyoruz. Önce hiç argüman olmadan, ardından iki argümanla kodu çalıştırmayı deneyelim:

```console
{{#include ../listings/ch12-an-io-project/listing-12-01/output.txt}}
```

```console
{{#include ../listings/ch12-an-io-project/output-only-01-with-args/output.txt}}
```

Vector'deki ilk değerin, binary'mizin adı olan `"target/debug/minigrep"` olduğuna dikkat edin. Bu, C'deki argüman listesinin davranışıyla eşleşir ve programların çalıştırılma sırasında hangi adla çağrıldıklarını kullanmasına olanak tanır. Program adına erişebilmek, onu mesajlarda yazdırmak istediğinizde veya programı çağırmak için hangi komut satırı takma adının kullanıldığına göre programın davranışını değiştirmek istediğinizde çoğu zaman kullanışlıdır. Ancak bu bölümün amaçları doğrultusunda bunu yok sayacağız ve yalnızca ihtiyacımız olan iki argümanı kaydedeceğiz.

### Argüman Değerlerini Değişkenlerde Saklamak {#saving-the-argument-values-in-variables}

Program şu anda komut satırı argümanları olarak belirtilen değerlere erişebiliyor. Şimdi bu iki argümanın değerlerini değişkenlerde saklamamız gerekiyor; böylece bu değerleri programın geri kalanı boyunca kullanabiliriz. Bunu Listing 12-2'de yapıyoruz.

<Listing number="12-2" file-name="src/main.rs" caption="Sorgu argümanını ve dosya yolu argümanını tutacak değişkenler oluşturma">

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-02/src/main.rs}}
```

</Listing>

Vektörü yazdırdığımızda gördüğümüz gibi, programın adı vektördeki ilk değeri yani `args[0]`'ı kaplar; bu yüzden argümanlara 1. indeksten başlıyoruz. `minigrep`'in aldığı ilk argüman aradığımız string'dir; bu yüzden ilk argümana bir reference'ı `query` değişkenine koyuyoruz. İkinci argüman dosya yolu olacak; bu yüzden ikinci argümana bir reference'ı da `file_path` değişkenine koyuyoruz.

Kodun amaçladığımız gibi çalıştığını kanıtlamak için bu değişkenlerin değerlerini geçici olarak yazdırıyoruz. Bu programı `test` ve `sample.txt` argümanlarıyla tekrar çalıştıralım:

```console
{{#include ../listings/ch12-an-io-project/listing-12-02/output.txt}}
```

Harika, program çalışıyor! İhtiyacımız olan argüman değerleri doğru değişkenlere kaydediliyor. Daha sonra, kullanıcının hiç argüman sağlamaması gibi olası hatalı durumlarla başa çıkmak için biraz error handling ekleyeceğiz; şimdilik bu durumu görmezden gelip bunun yerine dosya okuma yetenekleri eklemeye çalışacağız.

[ch13]: ch13-00-functional-features.html
[ch7-idiomatic-use]: ch07-04-bringing-paths-into-scope-with-the-use-keyword.html#creating-idiomatic-use-paths
