## Paketler ve Crate'ler {#packages-and-crates}

Modül sisteminin ele alacağımız ilk bölümleri paketler ve crate'lerdir.

Bir _crate_, Rust derleyicisinin tek seferde ele aldığı en küçük kod miktarıdır. `cargo` yerine `rustc` çalıştırıp tek bir kaynak kodu dosyası iletseniz bile (1. Bölümdeki [“Rust Programının Temelleri”][basics]<!-- ignore
--> kısmında yaptığımız gibi), derleyici o dosyayı bir crate olarak kabul eder. Crate'ler modüller içerebilir ve modüller, ilerleyen bölümlerde göreceğimiz gibi, crate ile birlikte derlenen başka dosyalarda tanımlanabilir.

Bir crate iki biçimden biriyle gelebilir: binary crate veya library crate. _Binary crate_'ler, komut satırı programı ya da sunucu gibi, çalıştırılabilir bir executable'a derleyebileceğiniz programlardır. Her birinin, executable çalıştığında ne olacağını tanımlayan `main` adlı bir fonksiyonu olmalıdır. Şimdiye kadar oluşturduğumuz tüm crate'ler binary crate'lerdi.

_Library crate_'lerin bir `main` fonksiyonu yoktur ve bir executable'a derlenmezler. Bunun yerine, birden fazla projeyle paylaşılmak üzere tasarlanmış işlevsellik tanımlarlar. Örneğin, [2. Bölüm][rand]<!-- ignore -->de kullandığımız `rand` crate'i rastgele sayılar üreten işlevsellik sağlar. Rustacean'lar çoğu zaman “crate” derken library crate'i kasteder ve “crate” sözcüğünü genel programlama kavramı olan “library” ile birbirinin yerine kullanır.

_Crate root_, Rust derleyicisinin başladığı ve crate'inizin kök modülünü oluşturan kaynak dosyadır (modülleri [“Kapsamı ve Gizliliği Modüllerle Kontrol Etme”][modules]<!-- ignore --> bölümünde ayrıntılı olarak açıklayacağız).

Bir _paket_, bir dizi işlevsellik sunan bir veya daha fazla crate'in bir araya gelmesidir. Bir paket, bu crate'lerin nasıl derleneceğini açıklayan bir _Cargo.toml_ dosyası içerir. Cargo aslında kodunuzu derlemek için kullandığınız komut satırı aracının binary crate'ini içeren bir pakettir. Cargo paketi ayrıca, binary crate'in bağımlı olduğu bir library crate de içerir. Diğer projeler, Cargo komut satırı aracının kullandığı aynı mantıktan yararlanmak için Cargo library crate'ine bağımlı olabilir.

Bir paket, istediğiniz kadar çok binary crate içerebilir, ancak en fazla yalnızca bir library crate içerebilir. Bir paket, library ya da binary crate olsun, en az bir crate içermelidir.

Bir paket oluşturduğumuzda neler olduğuna adım adım bakalım. Önce `cargo new my-project` komutunu gireriz:

```console
$ cargo new my-project
     Created binary (application) `my-project` package
$ ls my-project
Cargo.toml
src
$ ls my-project/src
main.rs
```

`cargo new my-project` komutunu çalıştırdıktan sonra Cargo'nun ne oluşturduğunu görmek için `ls` kullanırız. _my-project_ dizininde bize bir paket veren bir _Cargo.toml_ dosyası vardır. Ayrıca _main.rs_ içeren bir _src_ dizini de vardır. _Cargo.toml_ dosyasını metin düzenleyicinizde açın ve _src/main.rs_ dosyasından hiç söz edilmediğine dikkat edin. Cargo, _src/main.rs_ dosyasının paketle aynı ada sahip bir binary crate'in crate root'u olduğu yönündeki bir kurala uyar. Benzer şekilde Cargo, paket dizini _src/lib.rs_ içeriyorsa paketin paketle aynı ada sahip bir library crate içerdiğini ve _src/lib.rs_ dosyasının onun crate root'u olduğunu bilir. Cargo, library'yi ya da binary'yi derlemek için crate root dosyalarını `rustc`'ye geçirir.

Burada, yalnızca _src/main.rs_ içeren bir paketimiz var; yani yalnızca `my-project` adlı bir binary crate içeriyor. Bir paket hem _src/main.rs_ hem de _src/lib.rs_ içeriyorsa iki crate'e sahiptir: her ikisi de paketle aynı ada sahip bir binary ve bir library. Bir paket, dosyaları _src/bin_ dizinine koyarak birden fazla binary crate'e sahip olabilir: Her dosya ayrı bir binary crate olur.

[basics]: ch01-02-hello-world.html#rust-program-basics
[modules]: ch07-02-defining-modules-to-control-scope-and-privacy.html
[rand]: ch02-00-guessing-game-tutorial.html#generating-a-random-number
