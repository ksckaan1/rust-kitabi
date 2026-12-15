## Modül Ağacındaki Bir Öğeye Başvurmak için Path'ler {#paths-for-referring-to-an-item-in-the-module-tree}

Rust'a bir öğeyi modül ağacında nerede bulacağını göstermek için, bir dosya sisteminde gezinirken path kullandığımız gibi bir path kullanırız. Bir fonksiyonu çağırmak için onun path'ini bilmemiz gerekir.

Bir path iki biçimde olabilir:

- _absolute path_, bir crate root'tan başlayan tam path'tir; harici bir crate'ten gelen kod için absolute path crate adıyla başlar, geçerli crate'ten gelen kod için ise `crate` literal'iyle başlar.
- _relative path_, geçerli modülden başlar ve `self`, `super` ya da geçerli modüldeki bir tanımlayıcıyı kullanır.

Hem absolute hem de relative path'lerin ardından çift iki nokta üst üste (`::`) ile ayrılmış bir veya daha fazla tanımlayıcı gelir.

Listing 7-1'e dönersek, diyelim ki `add_to_waitlist` fonksiyonunu çağırmak istiyoruz. Bu, şunu sormakla aynıdır: `add_to_waitlist` fonksiyonunun path'i nedir? Listing 7-3, Listing 7-1'in bazı modüller ve fonksiyonlar çıkarılmış halini içerir.

Crate root'ta tanımlanan yeni bir `eat_at_restaurant` fonksiyonundan `add_to_waitlist` fonksiyonunu çağırmanın iki yolunu göstereceğiz. Bu path'ler doğrudur, ancak bu örneğin olduğu gibi derlenmesini engelleyecek başka bir sorun daha vardır. Nedenini birazdan açıklayacağız.

`eat_at_restaurant` fonksiyonu kütüphane crate'imizin public API'sinin bir parçasıdır, bu nedenle onu `pub` anahtar kelimesiyle işaretleriz. [“`pub` Anahtar Kelimesiyle Path'leri Açığa Çıkarma”][pub]<!-- ignore --> bölümünde `pub` hakkında daha ayrıntılı bilgi vereceğiz.

<Listing number="7-3" file-name="src/lib.rs" caption="Absolute ve relative path'leri kullanarak `add_to_waitlist` fonksiyonunu çağırma">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-03/src/lib.rs}}
```

</Listing>

`eat_at_restaurant` içinde `add_to_waitlist` fonksiyonunu ilk çağırdığımızda bir absolute path kullanırız. `add_to_waitlist` fonksiyonu `eat_at_restaurant` ile aynı crate'te tanımlıdır; bu da absolute path'e başlamak için `crate` anahtar kelimesini kullanabileceğimiz anlamına gelir. Ardından `add_to_waitlist`e ulaşana kadar birbirini izleyen modüllerin her birini ekleriz. Aynı yapıya sahip bir dosya sistemi düşünebilirsiniz: `add_to_waitlist` programını çalıştırmak için `/front_of_house/hosting/add_to_waitlist` path'ini belirtirdik; crate root'tan başlamak için `crate` adını kullanmak, shell'inizde dosya sistemi root'undan başlamak için `/` kullanmak gibidir.

`eat_at_restaurant` içinde `add_to_waitlist`i ikinci kez çağırdığımızda relative path kullanırız. Path, `eat_at_restaurant` ile modül ağacının aynı düzeyinde tanımlanan modülün adı olan `front_of_house` ile başlar. Burada dosya sistemindeki karşılığı `front_of_house/hosting/add_to_waitlist` path'ini kullanmak olurdu. Bir modül adıyla başlamak, path'in relative olduğu anlamına gelir.

Relative mı absolute path mi kullanacağınızı seçmek, projenize bağlı olarak vereceğiniz bir karardır ve öğe tanımı kodunu, öğeyi kullanan koddan ayrı mı yoksa onunla birlikte mi taşımanızın daha olası olduğuna bağlıdır. Örneğin, `front_of_house` modülünü ve `eat_at_restaurant` fonksiyonunu `customer_experience` adlı bir modüle taşısaydık, `add_to_waitlist`e giden absolute path'i güncellememiz gerekirdi, ancak relative path hâlâ geçerli olurdu. Bununla birlikte, `eat_at_restaurant` fonksiyonunu ayrı olarak `dining` adlı bir modüle taşısaydık, `add_to_waitlist` çağrısına giden absolute path aynı kalırdı, ancak relative path'in güncellenmesi gerekirdi. Genel tercihimiz absolute path'leri belirtmektir, çünkü kod tanımlarını ve öğe çağrılarını birbirinden bağımsız olarak taşımak istememiz daha olasıdır.

Listing 7-3'ü derlemeyi deneyelim ve neden henüz derlenmediğini görelim! Aldığımız hatalar Listing 7-4'te gösterilmektedir.

<Listing number="7-4" caption="Listing 7-3'teki kodu derlerken alınan derleyici hataları">

```console
{{#include ../listings/ch07-managing-growing-projects/listing-07-03/output.txt}}
```

</Listing>

Hata mesajları `hosting` modülünün private olduğunu söyler. Başka bir deyişle, `hosting` modülü ve `add_to_waitlist` fonksiyonu için doğru path'lere sahibiz, ancak Rust private bölümlere erişimi olmadığı için bunları kullanmamıza izin vermez. Rust'ta tüm öğeler (fonksiyonlar, metotlar, struct'lar, enum'lar, modüller ve sabitler) varsayılan olarak üst modüllere karşı private'tır. Bir fonksiyon veya struct gibi bir öğeyi private yapmak isterseniz, onu bir modülün içine koyarsınız.

Üst modüldeki öğeler alt modüllerin içindeki private öğeleri kullanamaz, ancak alt modüllerin içindeki öğeler üst soylarındaki modüllerin öğelerini kullanabilir. Bunun nedeni, alt modüllerin uygulama ayrıntılarını sarması ve gizlemesi, ancak alt modüllerin tanımlandıkları bağlamı görebilmesidir. Metaforumuza devam edersek, gizlilik kurallarını bir restoranın arka ofisi gibi düşünün: Orada olup bitenler restoran müşterilerine göre private'tır, ancak ofis yöneticileri işlettikleri restoranda her şeyi görebilir ve yapabilir.

Rust, iç uygulama ayrıntılarını gizlemenin varsayılan olması için modül sisteminin bu şekilde çalışmasını seçmiştir. Bu sayede iç kodun hangi bölümlerini dış kodu bozmadan değiştirebileceğinizi bilirsiniz. Ancak Rust, bir öğeyi public yapmak için `pub` anahtar kelimesini kullanarak alt modüllerin kodunun iç bölümlerini dıştaki üst modüllere açığa çıkarma seçeneği de sunar.

### Yolları `pub` Anahtar Kelimesiyle Dışa Açma {#exposing-paths-with-the-pub-keyword}

`hosting` modülünün private olduğunu söyleyen Listing 7-4’teki hataya geri dönelim. Üst modüldeki `eat_at_restaurant` fonksiyonunun alt modüldeki `add_to_waitlist` fonksiyonuna erişebilmesini istiyoruz; bu nedenle Listing 7-5’te gösterildiği gibi `hosting` modülünü `pub` anahtar kelimesiyle işaretliyoruz.

<Listing number="7-5" file-name="src/lib.rs" caption="`eat_at_restaurant` içinden kullanabilmek için `hosting` modülünü `pub` olarak bildirme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-05/src/lib.rs:here}}
```

</Listing>

Ne yazık ki Listing 7-5’teki kod hâlâ derleyici hatalarıyla sonuçlanır; bu durum Listing 7-6’da gösterilmiştir.

<Listing number="7-6" caption="Listing 7-5’teki kodu derlerken alınan derleyici hataları">

```console
{{#include ../listings/ch07-managing-growing-projects/listing-07-05/output.txt}}
```

</Listing>

Ne oldu? `mod hosting` ifadesinin önüne `pub` anahtar kelimesini eklemek modülü public yapar. Bu değişiklikle, `front_of_house` modülüne erişebiliyorsak `hosting` modülüne de erişebiliriz. Ancak `hosting` modülünün _içerikleri_ hâlâ private’tır; modülü public yapmak içeriğini public yapmaz. Bir modüldeki `pub` anahtar kelimesi, yalnızca onun üst modüllerindeki kodun modüle başvurabilmesini sağlar; modülün iç koduna erişim vermez. Modüller kapsayıcılar olduğundan, yalnızca modülü public yapmakla pek bir şey yapamayız; daha ileri gitmeli ve modül içindeki bir veya daha fazla öğeyi de public yapmayı seçmeliyiz.

Listing 7-6’daki hatalar, `add_to_waitlist` fonksiyonunun private olduğunu söyler. Gizlilik kuralları modüllerin yanı sıra struct’lar, enum’lar, fonksiyonlar ve metotlar için de geçerlidir.

Şimdi Listing 7-7’de olduğu gibi `add_to_waitlist` fonksiyonunun tanımının önüne de `pub` anahtar kelimesini ekleyerek onu public yapalım.

<Listing number="7-7" file-name="src/lib.rs" caption="`mod hosting` ve `fn add_to_waitlist` öğelerine `pub` anahtar kelimesini eklemek, fonksiyonu `eat_at_restaurant` içinden çağırmamızı sağlar.">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-07/src/lib.rs:here}}
```

</Listing>

Artık kod derlenecek! `pub` anahtar kelimesini eklemenin, gizlilik kuralları açısından `eat_at_restaurant` içinde bu yolları kullanmamıza neden izin verdiğini görmek için mutlak ve göreli yollara bakalım.

Mutlak yolda, crate’ımızın modül ağacının kökü olan `crate` ile başlarız. `front_of_house` modülü crate kökünde tanımlanmıştır. `front_of_house` public olmasa da, `eat_at_restaurant` fonksiyonu `front_of_house` ile aynı modülde tanımlandığı için (yani `eat_at_restaurant` ve `front_of_house` kardeştir), `eat_at_restaurant` içinden `front_of_house` ifadesine başvurabiliriz. Sırada `pub` ile işaretlenmiş `hosting` modülü var. `hosting` modülünün üst modülüne erişebildiğimiz için `hosting` modülüne de erişebiliriz. Son olarak `add_to_waitlist` fonksiyonu `pub` ile işaretlenmiştir ve üst modülüne erişebildiğimiz için bu fonksiyon çağrısı çalışır!

Göreli yolda mantık, ilk adım dışında mutlak yolla aynıdır: Yol, crate kökünden başlamak yerine `front_of_house` modülünden başlar. `front_of_house` modülü, `eat_at_restaurant` ile aynı modülde tanımlandığı için `eat_at_restaurant` fonksiyonunun tanımlandığı modülden başlayan göreli yol çalışır. Ardından `hosting` ve `add_to_waitlist` öğeleri `pub` ile işaretlendiğinden yolun geri kalanı çalışır ve bu fonksiyon çağrısı geçerlidir!

Library crate’ınızı diğer projelerin kodunuzu kullanabilmesi için paylaşmayı planlıyorsanız, public API’niz crate’ınızın kullanıcılarıyla aranızdaki, kodunuzla nasıl etkileşime geçebileceklerini belirleyen sözleşmenizdir. Public API’nizdeki değişiklikleri yönetirken, insanların crate’ınıza bağımlı olmasını kolaylaştırmak için dikkate alınması gereken birçok husus vardır. Bu hususlar bu kitabın kapsamı dışındadır; bu konuyla ilgileniyorsanız [Rust API Yönergeleri][api-guidelines] belgesine bakın.

> #### Hem Binary Hem de Library İçeren Paketler için En İyi Uygulamalar {#best-practices-for-packages-with-a-binary-and-a-library}
>
> Bir paketin hem _src/main.rs_ binary crate kökünü hem de _src/lib.rs_ library crate kökünü içerebileceğini ve iki crate’ın da varsayılan olarak paket adına sahip olacağını belirtmiştik. Genellikle hem bir library hem de bir binary crate içeren bu yapıdaki paketlerde, binary crate içinde yalnızca library crate’ında tanımlanan kodu çağıran bir çalıştırılabilir dosya başlatmaya yetecek kadar kod bulunur. Bu sayede diğer projeler, library crate’ının kodu paylaşılabildiği için paketin sağladığı işlevselliğin büyük kısmından yararlanabilir.
>
> Modül ağacı _src/lib.rs_ içinde tanımlanmalıdır. Ardından public öğeler, yollar paket adıyla başlatılarak binary crate içinde kullanılabilir. Binary crate, library crate’ının bir kullanıcısı haline gelir; tıpkı tamamen harici bir crate’ın library crate’ını kullanması gibi: Yalnızca public API’yi kullanabilir. Bu, iyi bir API tasarlamanıza yardımcı olur; yalnızca yazar değil, aynı zamanda bir istemcisinizdir de!
>
> [12. Bölüm][ch12]<!-- ignore --> içinde, hem bir binary crate hem de bir library crate içerecek bir komut satırı programıyla bu düzenleme uygulamasını göstereceğiz.

### `super` ile Göreli Yollar Başlatmak {#starting-relative-paths-with-super}

Geçerli modül veya crate kökü yerine üst modülde başlayan göreli yolları, yolun başında `super` kullanarak oluşturabiliriz. Bu, bir dosya sistemi yolunu üst dizine gitmek anlamına gelen `..` sözdizimiyle başlatmaya benzer. `super` kullanmak, üst modülde olduğunu bildiğimiz bir öğeye başvurmamızı sağlar; bu da modül üst modülle yakından ilişkili olduğunda ancak üst modül bir gün modül ağacında başka bir yere taşınabileceğinde modül ağacını yeniden düzenlemeyi kolaylaştırabilir.

Bir şefin hatalı bir siparişi düzeltip kişisel olarak müşteriye götürdüğü durumu modelleyen Listing 7-8'deki kodu ele alalım. `back_of_house` modülünde tanımlanan `fix_incorrect_order` fonksiyonu, `deliver_order` yolunu `super` ile başlatarak üst modülde tanımlanan `deliver_order` fonksiyonunu çağırır.

<Listing number="7-8" file-name="src/lib.rs" caption="`super` ile başlayan bir göreli yol kullanarak bir fonksiyonu çağırma">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-08/src/lib.rs}}
```

</Listing>

`fix_incorrect_order` fonksiyonu `back_of_house` modülündedir, dolayısıyla `super` kullanarak `back_of_house`'un üst modülüne, bu durumda kök olan `crate`'e gidebiliriz. Oradan `deliver_order`'u arar ve buluruz. Başarılı! `back_of_house` modülü ile `deliver_order` fonksiyonunun birbiriyle aynı ilişki içinde kalmasının ve crate'in modül ağacını yeniden düzenlemeye karar verirsek birlikte taşınmasının muhtemel olduğunu düşünüyoruz. Bu nedenle, bu kod ileride farklı bir modüle taşınırsa güncellenecek yer sayısını azaltmak için `super` kullandık.

### Struct ve Enum'ları Public Yapmak {#making-structs-and-enums-public}

`pub` anahtar kelimesini struct ve enum'ları public olarak işaretlemek için de kullanabiliriz; ancak `pub`'ın struct ve enum'larla kullanımına dair birkaç ek ayrıntı vardır. Bir struct tanımının önüne `pub` koyarsak struct'ı public yaparız, fakat struct'ın alanları yine de private kalır. Her bir alanı duruma göre public yapabilir ya da yapmayabiliriz. Listing 7-9'da, public bir `toast` alanına ama private bir `seasonal_fruit` alanına sahip public bir `back_of_house::Breakfast` struct'ı tanımladık. Bu, bir restoranda müşterinin yemeğin yanında gelecek ekmek türünü seçebildiği, ancak şefin mevsim ve stok durumuna göre yemeğe hangi meyvenin eşlik edeceğine karar verdiği durumu modelliyor. Mevcut meyveler hızla değiştiğinden müşteriler meyveyi seçemez, hatta hangi meyveyi alacaklarını göremezler.

<Listing number="7-9" file-name="src/lib.rs" caption="Bazı alanları public, bazı alanları private olan bir struct">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-09/src/lib.rs}}
```

</Listing>

`back_of_house::Breakfast` struct'ındaki `toast` alanı public olduğundan, `eat_at_restaurant` içinde nokta gösterimiyle `toast` alanına yazabilir ve okuyabiliriz. `seasonal_fruit` private olduğu için `eat_at_restaurant` içinde `seasonal_fruit` alanını kullanamayacağımıza dikkat edin. `seasonal_fruit` alanının değerini değiştiren satırın yorumunu kaldırıp hangi hatayı aldığınızı görmeyi deneyin!

Ayrıca, `back_of_house::Breakfast` private bir alana sahip olduğundan, struct'ın `Breakfast` örneği oluşturan public bir associated function sağlaması gerekir (buna burada `summer` adını verdik). `Breakfast` böyle bir fonksiyona sahip olmasaydı, private `seasonal_fruit` alanının değerini `eat_at_restaurant` içinde ayarlayamayacağımız için `eat_at_restaurant` içinde bir `Breakfast` örneği oluşturamazdık.

Buna karşılık, bir enum'ı public yaparsak tüm varyantları da public olur. Listing 7-10'da gösterildiği gibi yalnızca `enum` anahtar kelimesinin önüne `pub` koymamız yeterlidir.

<Listing number="7-10" file-name="src/lib.rs" caption="Bir enum'ı public olarak işaretlemek tüm varyantlarını public yapar.">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-10/src/lib.rs}}
```

</Listing>

`Appetizer` enum'ını public yaptığımız için `eat_at_restaurant` içinde `Soup` ve `Salad` varyantlarını kullanabiliriz.

Enum'lar, varyantları public olmadıkça pek kullanışlı değildir; her durumda tüm enum varyantlarını `pub` ile işaretlemek zorunda kalmak can sıkıcı olurdu, bu yüzden enum varyantları için varsayılan public olmaktır. Struct'lar ise alanları public olmadan da çoğu zaman kullanışlıdır, bu nedenle struct alanları, `pub` ile işaretlenmedikçe her şeyin varsayılan olarak private olması genel kuralını izler.

`pub` ile ilgili henüz değinmediğimiz bir durum daha var ve bu da son modül sistemi özelliğimiz: `use` anahtar kelimesi. Önce `use`'u tek başına ele alacağız, ardından `pub` ile `use`'u nasıl birleştireceğimizi göstereceğiz.

[pub]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html#exposing-paths-with-the-pub-keyword
[api-guidelines]: https://rust-lang.github.io/api-guidelines/
[ch12]: ch12-00-an-io-project.html
