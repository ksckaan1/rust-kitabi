<!-- Old headings. Do not remove or links may break. -->

<a id="defining-modules-to-control-scope-and-privacy"></a>

## Kapsamı ve Gizliliği Modüllerle Kontrol Etme {#control-scope-and-privacy-with-modules}

Bu bölümde modüllerden ve modül sisteminin diğer parçalarından bahsedeceğiz: öğelere ad vermenizi sağlayan _path_'ler; bir path'i kapsama getiren `use` anahtar kelimesi; ve öğeleri herkese açık hale getiren `pub` anahtar kelimesi. Ayrıca `as` anahtar kelimesini, harici paketleri ve glob operatörünü de ele alacağız.

### Modüller için Hızlı Başvuru {#modules-cheat-sheet}

Modüllerin ve path'lerin ayrıntılarına girmeden önce, burada modüllerin, path'lerin, `use` anahtar kelimesinin ve `pub` anahtar kelimesinin derleyicide nasıl çalıştığına ve çoğu geliştiricinin kodunu nasıl düzenlediğine dair hızlı bir başvuru sunuyoruz. Bu bölüm boyunca bu kuralların her birinin örneklerini inceleyeceğiz, ancak modüllerin nasıl çalıştığını hatırlamak için buraya dönüp bakmak oldukça faydalıdır.

- **Crate kökünden başlayın**: Bir crate derlenirken derleyici önce, derlenecek kod için crate kök dosyasına bakar (bir kütüphane crate'i için genellikle _src/lib.rs_ ve bir binary crate için _src/main.rs_).
- **Modül bildirme**: Crate kök dosyasında yeni modüller bildirebilirsiniz; diyelim ki `mod garden;` ile bir “garden” modülü bildirdiniz. Derleyici modülün kodunu şu yerlerde arar:
  - `mod garden` satırındaki noktalı virgülün yerini alan süslü parantezler içinde, satır içi olarak
  - _src/garden.rs_ dosyasında
  - _src/garden/mod.rs_ dosyasında
- **Alt modül bildirme**: Crate kökü dışındaki herhangi bir dosyada alt modüller bildirebilirsiniz. Örneğin, _src/garden.rs_ içinde `mod vegetables;` bildirebilirsiniz. Derleyici alt modülün kodunu üst modülün adını taşıyan dizinde şu yerlerde arar:
  - Noktalı virgül yerine süslü parantezler içinde, doğrudan `mod vegetables` satırının ardından, satır içi olarak
  - _src/garden/vegetables.rs_ dosyasında
  - _src/garden/vegetables/mod.rs_ dosyasında
- **Modüllerdeki koda giden path'ler**: Bir modül crate'inizin parçası haline geldiğinde, gizlilik kuralları izin verdiği sürece, kodun path'ini kullanarak aynı crate içindeki herhangi bir yerden o modüldeki koda başvurabilirsiniz. Örneğin, garden vegetables modülündeki bir `Asparagus` türü `crate::garden::vegetables::Asparagus` konumunda bulunur.
- **Private ve public**: Bir modül içindeki kod, varsayılan olarak üst modüllerine karşı private'tır. Bir modülü public yapmak için `mod` yerine `pub mod` ile bildirin. Public bir modülün içindeki öğeleri de public yapmak için bildirimlerinin önüne `pub` getirin.
- **`use` anahtar kelimesi**: Bir kapsam içinde `use` anahtar kelimesi, uzun path'lerin tekrarını azaltmak için öğelere kısayollar oluşturur. `crate::garden::vegetables::Asparagus` ifadesine başvurabilen herhangi bir kapsamda, `use crate::garden::vegetables::Asparagus;` ile bir kısayol oluşturabilir ve bundan sonra o türü kapsamda kullanmak için yalnızca `Asparagus` yazmanız yeterli olur.

Burada, bu kuralları örneklendiren `backyard` adında bir binary crate oluşturuyoruz. Aynı zamanda _backyard_ adını taşıyan crate dizini şu dosyaları ve dizinleri içerir:

```text
backyard
├── Cargo.lock
├── Cargo.toml
└── src
    ├── garden
    │   └── vegetables.rs
    ├── garden.rs
    └── main.rs
```

Bu durumda crate kök dosyası _src/main.rs_'dir ve şunları içerir:

<Listing file-name="src/main.rs">

```rust,noplayground,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/quick-reference-example/src/main.rs}}
```

</Listing>

`pub mod garden;` satırı, derleyiciye _src/garden.rs_ içinde bulduğu kodu dahil etmesini söyler; bu dosya şöyledir:

<Listing file-name="src/garden.rs">

```rust,noplayground,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/quick-reference-example/src/garden.rs}}
```

</Listing>

Burada `pub mod vegetables;` ise _src/garden/vegetables.rs_ içindeki kodun da dahil edilmesi anlamına gelir. Bu kod şöyledir:

```rust,noplayground,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/quick-reference-example/src/garden/vegetables.rs}}
```

Şimdi bu kuralların ayrıntılarına inelim ve bunları eylem halinde gösterelim!

### İlgili Kodu Modüller İçinde Gruplama {#grouping-related-code-in-modules}

_Modüller_, bir crate içindeki kodu okunabilirlik ve kolay yeniden kullanım için düzenlememize olanak tanır. Modüller ayrıca öğelerin _gizliliğini_ kontrol etmemize de izin verir, çünkü bir modül içindeki kod varsayılan olarak gizlidir. Gizli öğeler, dışarıdan kullanıma açık olmayan iç uygulama ayrıntılarıdır. Modülleri ve içlerindeki öğeleri public yapmayı seçebiliriz; bu, dış kodun bunları kullanmasına ve onlara bağımlı olmasına izin verecek şekilde onları açığa çıkarır.

Örnek olarak, bir restoranın işlevselliğini sağlayan bir library crate yazalım. Bir restoranın uygulamasından çok kodun organizasyonuna odaklanmak için fonksiyonların imzalarını tanımlayacak ancak gövdelerini boş bırakacağız.

Restoran sektöründe, bir restoranın bazı bölümleri front of house, bazıları ise back of house olarak adlandırılır. _Front of house_, müşterilerin bulunduğu yerdir; bu, hostların müşterileri oturttuğu, garsonların sipariş ve ödeme aldığı ve barmenlerin içecek hazırladığı alanları kapsar. _Back of house_ ise şeflerin ve aşçıların mutfakta çalıştığı, bulaşıkçıların temizlik yaptığı ve yöneticilerin idari işleri yürüttüğü yerdir.

Crate'imizi bu şekilde yapılandırmak için fonksiyonlarını iç içe modüller halinde düzenleyebiliriz. `cargo new restaurant --lib` komutunu çalıştırarak `restaurant` adında yeni bir library oluşturun. Ardından, bazı modülleri ve fonksiyon imzalarını tanımlamak için Listing 7-1'deki kodu _src/lib.rs_ dosyasına girin; bu kod front of house bölümüdür.

<Listing number="7-1" file-name="src/lib.rs" caption="Başka modüller içeren ve bu modüllerin de fonksiyonlar içerdiği bir `front_of_house` modülü">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-01/src/lib.rs}}
```

</Listing>

Bir modülü, `mod` anahtar kelimesi ve ardından modülün adıyla (bu durumda `front_of_house`) tanımlarız. Modülün gövdesi ardından süslü parantezler içine yerleştirilir. Modüllerin içine, bu durumda `hosting` ve `serving` modüllerinde olduğu gibi başka modüller yerleştirebiliriz. Modüller ayrıca struct'lar, enum'lar, sabitler ve trait'ler gibi diğer öğelerin tanımlarını ve Listing 7-1'de olduğu gibi fonksiyonları da barındırabilir.

Modülleri kullanarak ilgili tanımları bir araya gruplayabilir ve neden ilişkili olduklarını adlandırabiliriz. Bu kodu kullanan programcılar, tüm tanımları okumak zorunda kalmak yerine kodu gruplara göre gezebilir; bu da kendileriyle ilgili tanımları bulmayı kolaylaştırır. Bu koda yeni işlevsellik ekleyen programcılar ise programı düzenli tutmak için kodu nereye yerleştireceklerini bilirler.

Daha önce, _src/main.rs_ ve _src/lib.rs_ dosyalarının _crate root_ olarak adlandırıldığından söz etmiştik. Bu adın nedeni, bu iki dosyadan herhangi birinin içeriğinin, crate'in modül yapısının kökünde `crate` adlı bir modül oluşturmasıdır; bu yapı _module tree_ olarak bilinir.

Listing 7-2, Listing 7-1'deki yapının module tree'sini gösterir.

<Listing number="7-2" caption="Listing 7-1'deki kodun module tree'si">

```text
crate
 └── front_of_house
     ├── hosting
     │   ├── add_to_waitlist
     │   └── seat_at_table
     └── serving
         ├── take_order
         ├── serve_order
         └── take_payment
```

</Listing>

Bu ağaç, bazı modüllerin diğer modüllerin içine nasıl yuvalandığını gösterir; örneğin, `hosting` modülü `front_of_house` içine yuvalanır. Ağaç ayrıca bazı modüllerin _kardeş_ olduğunu, yani aynı modülde tanımlandığını gösterir; `hosting` ve `serving`, `front_of_house` içinde tanımlanmış kardeş modüllerdir. A modülü B modülünün içinde yer alıyorsa, A modülünün B modülünün _çocuğu_, B modülünün de A modülünün _ebeveyni_ olduğunu söyleriz. Tüm module tree'nin, `crate` adlı örtük modülün altında köklendiğine dikkat edin.

Module tree size bilgisayarınızdaki dosya sisteminin dizin ağacını hatırlatabilir; bu çok yerinde bir karşılaştırmadır! Tıpkı bir dosya sistemindeki dizinler gibi, kodu düzenlemek için modülleri kullanırsınız. Ve tıpkı bir dizindeki dosyalar gibi, modüllerimizi bulmanın bir yoluna ihtiyacımız vardır.
