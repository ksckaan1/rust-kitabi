## Bir Crate'i Crates.io'da Yayımlama {#publishing-a-crate-to-cratesio}

Projemizin bağımlılıkları olarak [crates.io](https://crates.io/)<!-- ignore --> üzerindeki paketleri kullandık, ancak kendi paketlerinizi yayımlayarak kodunuzu başkalarıyla da paylaşabilirsiniz. [crates.io](https://crates.io/)<!-- ignore --> üzerindeki crate kayıt defteri paketlerinizin kaynak kodunu dağıtır, bu nedenle ağırlıklı olarak açık kaynak kod barındırır.

Rust ve Cargo, yayımladığınız paketin insanlar tarafından daha kolay bulunup kullanılmasını sağlayan özelliklere sahiptir. Şimdi bu özelliklerden bazılarından bahsedeceğiz ve ardından bir paketin nasıl yayımlanacağını açıklayacağız.

### Faydalı Dokümantasyon Yorumları Oluşturma {#making-useful-documentation-comments}

Paketlerinizi doğru bir şekilde belgelemek, diğer kullanıcıların bunları nasıl ve ne zaman kullanacaklarını bilmelerine yardımcı olur; bu nedenle dokümantasyon yazmaya zaman ayırmaya değer. Bölüm 3'te, Rust koduna iki eğik çizgi, `//`, kullanarak nasıl yorum yapılacağını tartışmıştık. Rust ayrıca, uygun bir adla _dokümantasyon yorumu_ olarak bilinen ve HTML dokümantasyonu üretecek özel bir yorum türüne sahiptir. HTML, crate'inizin _nasıl uygulandığından_ ziyade onu _nasıl kullanacağınızı_ bilmekle ilgilenen programcılara yönelik genel API öğeleri için dokümantasyon yorumlarının içeriğini görüntüler.

Dokümantasyon yorumları iki yerine üç eğik çizgi, `///`, kullanır ve metni biçimlendirmek için Markdown notasyonunu destekler. Dokümantasyon yorumlarını, belgeledikleri öğenin hemen öncesine yerleştirin. Listing 14-1, `my_crate` adlı bir crate'teki `add_one` fonksiyonu için dokümantasyon yorumlarını gösterir.

<Listing number="14-1" file-name="src/lib.rs" caption="Bir fonksiyon için dokümantasyon yorumu">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-01/src/lib.rs}}
```

</Listing>

Burada, `add_one` fonksiyonunun ne yaptığının bir açıklamasını veriyoruz, `Examples` başlığıyla bir bölüm başlatıyoruz ve ardından `add_one` fonksiyonunun nasıl kullanılacağını gösteren kod sunuyoruz. `cargo doc` çalıştırarak bu dokümantasyon yorumundan HTML dokümantasyonu üretebiliriz. Bu komut, Rust ile birlikte dağıtılan `rustdoc` aracını çalıştırır ve üretilen HTML dokümantasyonunu _target/doc_ dizinine koyar.

Kolaylık sağlamak için, `cargo doc --open` çalıştırmak mevcut crate'inizin dokümantasyonunun (ve crate'inizin tüm bağımlılıklarının dokümantasyonunun) HTML'ini oluşturacak ve sonucu bir web tarayıcısında açacaktır. `add_one` fonksiyonuna gidin ve Şekil 14-1'de gösterildiği gibi dokümantasyon yorumlarındaki metnin nasıl işlendiğini göreceksiniz.

<img alt="`my_crate` içindeki `add_one` fonksiyonu için işlenmiş HTML dokümantasyonu" src="img/trpl14-01.png" class="center" />

<span class="caption">Şekil 14-1: `add_one` fonksiyonu için HTML dokümantasyonu</span>

#### Yaygın Olarak Kullanılan Bölümler {#commonly-used-sections}

Listeleme 14-1'de HTML'de "Examples" başlıklı bir bölüm oluşturmak için `# Examples` Markdown başlığını kullandık. Crate yazarlarının belgelerinde yaygın olarak kullandığı diğer bazı bölümler şunlardır:

- **Panics**: Belgelenen fonksiyonun panic'e yol açabileceği senaryolardır. Programlarının panic olmasını istemeyen fonksiyon çağıranlar, bu durumlarda fonksiyonu çağırmadıklarından emin olmalıdır.
- **Errors**: Fonksiyon bir `Result` döndürüyorsa, ortaya çıkabilecek hata türlerini ve bu hataların döndürülmesine hangi koşulların yol açabileceğini açıklamak, çağıranların farklı hata türlerini farklı şekillerde işleyecek kod yazabilmeleri açısından faydalı olabilir.
- **Safety**: Fonksiyonu çağırmak `unsafe` ise (güvensizlik konusunu 20. Bölüm'de ele alıyoruz), fonksiyonun neden unsafe olduğunu açıklayan ve fonksiyonun çağıranların korumasını beklediği invariant'ları kapsayan bir bölüm olmalıdır.

Çoğu belge yorumunun tüm bu bölümlere ihtiyacı yoktur, ancak bu, kullanıcıların kodunuz hakkında bilmek isteyeceği yönleri size hatırlatacak iyi bir kontrol listesidir.

#### Test Olarak Dokümantasyon Yorumları {#documentation-comments-as-tests}

Dokümantasyon yorumlarınıza örnek kod blokları eklemek, kütüphanenizin nasıl kullanılacağını göstermeye yardımcı olabilir ve ek bir bonus daha sunar: `cargo test` komutunu çalıştırmak, dokümantasyonunuzdaki kod örneklerini test olarak çalıştırır! Örnekler içeren dokümantasyondan daha iyi bir şey yoktur. Ancak dokümantasyon yazıldığından beri kod değiştiği için çalışmayan örneklerden daha kötü bir şey de yoktur. Listing 14-1'deki `add_one` fonksiyonunun dokümantasyonuyla birlikte `cargo test` komutunu çalıştırırsak, test sonuçlarında şuna benzeyen bir bölüm görürüz:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/listing-14-01/
cargo test
copy just the doc-tests section below
-->

```text
   Doc-tests my_crate

running 1 test
test src/lib.rs - add_one (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
```

Şimdi, fonksiyonu ya da örneği, örnekteki `assert_eq!` panic verecek şekilde değiştirip `cargo test` komutunu yeniden çalıştırırsak, dokümantasyon testlerinin örnek ile kodun birbiriyle uyumsuz hale geldiğini yakaladığını görürüz!

<!-- Old headings. Do not remove or links may break. -->

<a id="commenting-contained-items"></a>

#### Yer Alan Öğe Yorumları {#contained-item-comments}

`//!` doc comment tarzı, belgelendirmeyi yorumlardan *sonra* gelen öğelere değil, yorumları *içeren* öğeye ekler. Bu doc comment'leri tipik olarak crate root dosyasının içinde (_src/lib.rs_ geleneksel olarak) ya da bir modülün içinde, crate'i veya modülün tamamını belgelemek için kullanırız.

Örneğin, `add_one` fonksiyonunu içeren `my_crate` crate'inin amacını açıklayan bir belgelendirme eklemek için _src/lib.rs_ dosyasının başına `//!` ile başlayan belgelendirme yorumları ekleriz; Listing 14-2'de gösterildiği gibi.

<Listing number="14-2" file-name="src/lib.rs" caption="`my_crate` crate'inin tamamına yönelik belgelendirme">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-02/src/lib.rs:here}}
```

</Listing>

`//!` ile başlayan son satırdan sonra hiç kod olmadığına dikkat edin. Yorumlara `///` yerine `//!` ile başladığımız için, bu yorumdan sonra gelen bir öğeyi değil, bu yorumu içeren öğeyi belgeliyoruz. Bu durumda o öğe, crate root olan _src/lib.rs_ dosyasıdır. Bu yorumlar crate'in tamamını açıklar.

`cargo doc --open` komutunu çalıştırdığımızda bu yorumlar, `my_crate` belgelendirmesinin ön sayfasında, crate'teki public öğelerin listesinin üzerinde görüntülenir; Figure 14-2'de gösterildiği gibi.

Öğelerin içindeki belgelendirme yorumları özellikle crate'leri ve modülleri açıklamak için kullanışlıdır. Kapsayıcının genel amacını açıklamak ve kullanıcılarınızın crate'in yapılanmasını anlamasına yardımcı olmak için bunları kullanın.

<img alt="Crate'in tamamı için bir yorum içeren işlenmiş HTML belgelendirmesi" src="img/trpl14-02.png" class="center" />

<span class="caption">Figure 14-2: `my_crate` için işlenmiş belgelendirme; crate'in tamamını açıklayan yorum dahil</span>

<!-- Old headings. Do not remove or links may break. -->

<a id="exporting-a-convenient-public-api-with-pub-use"></a>

### Kullanışlı Bir Public API Dışa Aktarma {#exporting-a-convenient-public-api}

Bir crate yayımlarken public API'nizin yapısı önemli bir değerlendirme konusudur. Crate'inizi kullanan kişiler yapıya sizden daha az aşinadır ve crate'iniz büyük bir modül hiyerarşisine sahipse kullanmak istedikleri parçaları bulmakta zorlanabilirler.

Bölüm 7'de `pub` anahtar kelimesini kullanarak öğeleri nasıl public yapacağınızı ve `use` anahtar kelimesiyle öğeleri bir kapsama nasıl getireceğinizi ele almıştık. Ancak bir crate geliştirirken size mantıklı gelen yapı, kullanıcılarınız için pek kullanışlı olmayabilir. Struct'larınızı birden çok seviye içeren bir hiyerarşide düzenlemek isteyebilirsiniz; ancak bu durumda hiyerarşinin derinliklerinde tanımladığınız bir türü kullanmak isteyen kişiler o türün var olduğunu bulmakta zorlanabilir. Ayrıca `use my_crate::UsefulType;` yerine `use my_crate::some_module::another_module::UsefulType;` yazmak zorunda kalmaktan rahatsız olabilirler.

İyi haber şu ki, yapı başkalarının onu başka bir kütüphaneden kullanması için _kullanışlı değilse_, iç düzeninizi yeniden düzenlemek zorunda değilsiniz: Bunun yerine, `pub use` kullanarak öğeleri yeniden dışa aktarabilir ve private yapınızdan farklı bir public yapı oluşturabilirsiniz. *Yeniden dışa aktarma*, bir konumdaki public bir öğeyi alır ve onu, sanki bunun yerine diğer konumda tanımlanmış gibi başka bir konumda public hale getirir.

Örneğin, sanatsal kavramları modellemek için `art` adında bir kütüphane yaptığımızı varsayalım. Bu kütüphanenin içinde iki modül bulunur: `PrimaryColor` ve `SecondaryColor` adlı iki enum içeren bir `kinds` modülü ve `mix` adlı bir fonksiyon içeren bir `utils` modülü; Listing 14-3'te gösterildiği gibi.

<Listing number="14-3" file-name="src/lib.rs" caption="Öğeleri `kinds` ve `utils` modüllerine göre düzenlenmiş bir `art` kütüphanesi">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-03/src/lib.rs:here}}
```

</Listing>

Şekil 14-3, bu crate için `cargo doc` tarafından oluşturulan dokümantasyonun ana sayfasının nasıl görüneceğini gösterir.

<img alt="`kinds` ve `utils` modüllerini listeleyen `art` crate'i için oluşturulmuş dokümantasyon" src="img/trpl14-03.png" class="center" />

<span class="caption">Şekil 14-3: `kinds` ve `utils` modüllerini listeleyen `art` dokümantasyonunun ana sayfası</span>

`PrimaryColor` ve `SecondaryColor` türlerinin ana sayfada listelenmediğini ve `mix` fonksiyonunun da listelenmediğini unutmayın. Onları görmek için `kinds` ve `utils` üzerine tıklamamız gerekir.

Bu kütüphaneye bağımlı olan başka bir crate'in, `art` içindeki öğeleri kapsama getiren ve şu anda tanımlı olan modül yapısını belirten `use` ifadelerine ihtiyacı olur. Listing 14-4, `art` crate'indeki `PrimaryColor` ve `mix` öğelerini kullanan bir crate örneği gösterir.

<Listing number="14-4" file-name="src/main.rs" caption="`art` crate'inin öğelerini, iç yapısı dışa aktarılmış biçimde kullanan bir crate">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-04/src/main.rs}}
```

</Listing>

`art` crate'ini kullanan Listing 14-4'teki kodun yazarı, `PrimaryColor`'ın `kinds` modülünde ve `mix`'in `utils` modülünde olduğunu bulmak zorunda kaldı. `art` crate'inin modül yapısı, onu kullananlardan çok `art` crate'i üzerinde çalışan geliştiriciler için daha anlamlıdır. İç yapı, `art` crate'inin nasıl kullanılacağını anlamaya çalışan biri için yararlı hiçbir bilgi içermez; aksine kafa karışıklığına yol açar, çünkü onu kullanan geliştiriciler nereye bakacaklarını bulmak ve `use` ifadelerinde modül adlarını belirtmek zorunda kalır.

İç düzeni public API'den çıkarmak için Listing 14-3'teki `art` crate kodunu değiştirip, Listing 14-5'te gösterildiği gibi öğeleri üst düzeyde yeniden dışa aktarmak üzere `pub use` ifadeleri ekleyebiliriz.

<Listing number="14-5" file-name="src/lib.rs" caption="Öğeleri yeniden dışa aktarmak için `pub use` ifadeleri ekleme">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-05/src/lib.rs:here}}
```

</Listing>

`cargo doc`'un bu crate için oluşturduğu API dokümantasyonu artık Şekil 14-4'te gösterildiği gibi ana sayfada yeniden dışa aktarımları listeleyecek ve bağlantılandıracak; bu da `PrimaryColor` ve `SecondaryColor` türleri ile `mix` fonksiyonunu bulmayı kolaylaştıracaktır.

<img alt="Yeniden dışa aktarımların ana sayfada yer aldığı `art` crate'i için oluşturulmuş dokümantasyon" src="img/trpl14-04.png" class="center" />

<span class="caption">Şekil 14-4: Yeniden dışa aktarımları listeleyen `art` dokümantasyonunun ana sayfası</span>

`art` crate'inin kullanıcıları, Listing 14-4'te gösterildiği gibi Listing 14-3'teki iç yapıyı hâlâ görebilir ve kullanabilir ya da Listing 14-6'da gösterildiği gibi Listing 14-5'teki daha kullanışlı yapıyı kullanabilir.

<Listing number="14-6" file-name="src/main.rs" caption="`art` crate'inden yeniden dışa aktarılan öğeleri kullanan bir program">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-06/src/main.rs:here}}
```

</Listing>

Çok sayıda iç içe modülün bulunduğu durumlarda, türleri `pub use` ile üst düzeyde yeniden dışa aktarmak, crate'i kullanan kişilerin deneyiminde önemli bir fark yaratabilir. `pub use` için bir başka yaygın kullanım, bir bağımlılığın tanımlarını mevcut crate içinde yeniden dışa aktararak o crate'in tanımlarını sizin crate'inizin public API'sinin parçası haline getirmektir.

Kullanışlı bir public API yapısı oluşturmak bilimden çok sanattır ve kullanıcılarınız için en iyi çalışan API'yi bulmak üzere denemeler yaparak ilerleyebilirsiniz. `pub use` seçimi, crate'inizi dahili olarak nasıl yapılandıracağınız konusunda size esneklik tanır ve bu iç yapıyı kullanıcılarınıza sunduğunuz yapıdan bağımsız hale getirir. Yüklediğiniz crate'lerin kodlarının bir kısmına göz atarak iç yapılarının public API'lerinden farklı olup olmadığını görebilirsiniz.

### Bir Crates.io Hesabı Oluşturma {#setting-up-a-cratesio-account}

Herhangi bir crate yayımlamadan önce, [crates.io](https://crates.io/)<!-- ignore --> üzerinde bir hesap oluşturmanız ve bir API token'ı almanız gerekir. Bunu yapmak için [crates.io](https://crates.io/)<!-- ignore --> ana sayfasını ziyaret edin ve bir GitHub hesabı üzerinden oturum açın. (GitHub hesabı şu anda bir gerekliliktir, ancak site gelecekte hesap oluşturmanın başka yollarını destekleyebilir.) Oturum açtıktan sonra [https://crates.io/me/](https://crates.io/me/)<!-- ignore --> adresindeki hesap ayarlarınızı ziyaret edin ve API anahtarınızı alın. Ardından, `cargo login` komutunu çalıştırın ve istendiğinde API anahtarınızı şöyle yapıştırın:

```console
$ cargo login
abcdefghijklmnopqrstuvwxyz012345
```

Bu komut Cargo'ya API token'ınızı bildirir ve yerel olarak _~/.cargo/credentials.toml_ dosyasında saklar. Bu token'ın bir sır olduğunu unutmayın: Kimseyle paylaşmayın. Herhangi bir nedenle bir başkasıyla paylaşırsanız, onu iptal etmeli ve [crates.io](https://crates.io/)<!-- ignore
--> üzerinde yeni bir token oluşturmalısınız.

### Yeni Bir Crate'e Metadata Ekleme {#adding-metadata-to-a-new-crate}

Yayınlamak istediğiniz bir crate'iniz olduğunu düşünelim. Yayınlamadan önce, crate'in _Cargo.toml_ dosyasındaki `[package]` bölümüne bazı metadata eklemeniz gerekir.

Crate'inizin benzersiz bir isme ihtiyacı olacak. Bir crate üzerinde yerel olarak çalışırken, crate'e dilediğiniz ismi verebilirsiniz. Ancak [crates.io](https://crates.io/)<!-- ignore --> üzerindeki crate isimleri ilk gelenin kazandığı esasına göre tahsis edilir. Bir crate ismi alındıktan sonra, başka kimse o isimle bir crate yayınlayamaz. Bir crate yayınlamayı denemeden önce, kullanmak istediğiniz ismi arayın. İsim zaten kullanılmışsa, başka bir isim bulmanız ve yayınlama için yeni ismi kullanmak üzere _Cargo.toml_ dosyasının `[package]` bölümü altındaki `name` alanını düzenlemeniz gerekecektir, örneğin:

<span class="filename">Dosya adı: Cargo.toml</span>

```toml
[package]
name = "guessing_game"
```

Benzersiz bir isim seçmiş olsanız bile, bu noktada crate'i yayınlamak için `cargo publish` komutunu çalıştırdığınızda bir uyarı ve ardından bir hata alırsınız:

<!-- manual-regeneration
Create a new package with an unregistered name, making no further modifications
  to the generated package, so it is missing the description and license fields.
cargo publish
copy just the relevant lines below
-->

```console
$ cargo publish
    Updating crates.io index
warning: manifest has no description, license, license-file, documentation, homepage or repository.
See https://doc.rust-lang.org/cargo/reference/manifest.html#package-metadata for more info.
--snip--
error: failed to publish to registry at https://crates.io

Caused by:
  the remote server responded with an error (status 400 Bad Request): missing or empty metadata fields: description, license. Please see https://doc.rust-lang.org/cargo/reference/manifest.html for more information on configuring these fields
```

Bu, bir hatayla sonuçlanır çünkü bazı önemli bilgiler eksiktir: İnsanların crate'inizin ne yaptığını ve hangi koşullar altında kullanabileceklerini bilmeleri için bir açıklama ve lisans gereklidir. _Cargo.toml_ içinde bir veya iki cümlelik bir açıklama ekleyin; çünkü bu, arama sonuçlarında crate'inizle birlikte görünecektir. `license` alanı için bir _lisans tanımlayıcı değeri_ vermeniz gerekir. [Linux Foundation’s Software Package Data Exchange (SPDX)][spdx], bu değer için kullanabileceğiniz tanımlayıcıları listeler. Örneğin, crate'inizi MIT Lisansı kullanarak lisansladığınızı belirtmek için `MIT` tanımlayıcısını ekleyin:

<span class="filename">Dosya adı: Cargo.toml</span>

```toml
[package]
name = "guessing_game"
license = "MIT"
```

SPDX'te yer almayan bir lisans kullanmak isterseniz, o lisansın metnini bir dosyaya koymanız, dosyayı projenize dahil etmeniz ve ardından `license` anahtarını kullanmak yerine o dosyanın adını belirtmek için `license-file` kullanmanız gerekir.

Projeniz için hangi lisansın uygun olduğuna dair rehberlik bu kitabın kapsamı dışındadır. Rust topluluğundaki birçok kişi, projelerini Rust ile aynı şekilde `MIT OR Apache-2.0` çift lisansıyla lisanslar. Bu uygulama, projeniz için birden fazla lisansa sahip olmak üzere `OR` ile ayrılmış birden fazla lisans tanımlayıcısı da belirtebileceğinizi gösterir.

Benzersiz bir isim, sürüm, açıklamanız ve bir lisans eklenmiş haliyle, yayınlamaya hazır bir projenin _Cargo.toml_ dosyası şöyle görünebilir:

<span class="filename">Dosya adı: Cargo.toml</span>

```toml
[package]
name = "guessing_game"
version = "0.1.0"
edition = "2024"
description = "A fun game where you guess what number the computer has chosen."
license = "MIT OR Apache-2.0"

[dependencies]
```

[Cargo’nun dokümantasyonu](https://doc.rust-lang.org/cargo/), başkalarının crate'inizi daha kolay keşfedebilmesi ve kullanabilmesi için belirtebileceğiniz diğer metadata bilgilerini açıklar.

### Crates.io'ya Yayımlama {#publishing-to-cratesio}

Artık bir hesap oluşturduğunuza, API token'ınızı kaydettiğinize, crate'iniz için bir ad seçtiğinize ve gerekli metadata'yı belirttiğinize göre yayımlamaya hazırsınız! Bir crate yayımlamak, belirli bir sürümü başkalarının kullanabilmesi için [crates.io](https://crates.io/)<!-- ignore --> adresine yükler.

Dikkatli olun, çünkü bir yayımlama _kalıcıdır_. Sürüm asla üzerine yazılamaz ve kod, belirli durumlar dışında silinemez. Crates.io'nun temel amaçlarından biri, [crates.io](https://crates.io/)<!-- ignore --> üzerindeki crate'lere bağımlı olan tüm projelerin derlemelerinin çalışmaya devam etmesi için kalıcı bir kod arşivi görevi görmektir. Sürüm silmelerine izin vermek, bu amacı gerçekleştirmeyi imkânsız hale getirirdi. Ancak yayımlayabileceğiniz crate sürümü sayısında bir sınır yoktur.

`cargo publish` komutunu yeniden çalıştırın. Artık başarılı olmalıdır:

<!-- manual-regeneration
go to some valid crate, publish a new version
cargo publish
copy just the relevant lines below
-->

```console
$ cargo publish
    Updating crates.io index
   Packaging guessing_game v0.1.0 (file:///projects/guessing_game)
    Packaged 6 files, 1.2KiB (895.0B compressed)
   Verifying guessing_game v0.1.0 (file:///projects/guessing_game)
   Compiling guessing_game v0.1.0
(file:///projects/guessing_game/target/package/guessing_game-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.19s
   Uploading guessing_game v0.1.0 (file:///projects/guessing_game)
    Uploaded guessing_game v0.1.0 to registry `crates-io`
note: waiting for `guessing_game v0.1.0` to be available at registry
`crates-io`.
You may press ctrl-c to skip waiting; the crate should be available shortly.
   Published guessing_game v0.1.0 at registry `crates-io`
```

Tebrikler! Artık kodunuzu Rust topluluğuyla paylaştınız ve herkes crate'inizi projelerinin bir bağımlılığı olarak kolayca ekleyebilir.

### Mevcut Bir Crate'in Yeni Bir Sürümünü Yayımlama {#publishing-a-new-version-of-an-existing-crate}

Crate'inizde değişiklikler yaptığınızda ve yeni bir sürüm yayımlamaya hazır olduğunuzda, _Cargo.toml_ dosyanızda belirtilen `version` değerini değiştirir ve yeniden yayımlarsınız. Yaptığınız değişikliklerin türüne bağlı olarak uygun bir sonraki sürüm numarasına karar vermek için [Semantic Versioning kurallarını][semver] kullanın. Ardından yeni sürümü yüklemek için `cargo publish` komutunu çalıştırın.

<!-- Old headings. Do not remove or links may break. -->

<a id="removing-versions-from-cratesio-with-cargo-yank"></a>
<a id="deprecating-versions-from-cratesio-with-cargo-yank"></a>

### Crates.io'daki Sürümleri Kullanımdan Kaldırma {#deprecating-versions-from-cratesio}

Bir crate'in önceki sürümlerini kaldıramasanız da, gelecekteki projelerin bu sürümleri yeni bir bağımlılık olarak eklemesini engelleyebilirsiniz. Bu, bir crate sürümü şu ya da bu nedenle bozuk olduğunda kullanışlıdır. Bu gibi durumlarda Cargo, bir crate sürümünü yank etmeyi destekler.

Bir sürümü _yank etmek_, yeni projelerin o sürüme bağımlı olmasını engellerken ona bağımlı olan mevcut tüm projelerin çalışmaya devam etmesini sağlar. Esasen bir yank, _Cargo.lock_ dosyası olan tüm projelerin bozulmayacağı ve gelecekte oluşturulacak _Cargo.lock_ dosyalarının yank edilen sürümü kullanmayacağı anlamına gelir.

Bir crate sürümünü yank etmek için daha önce yayımladığınız crate'in dizininde `cargo yank` komutunu çalıştırın ve hangi sürümü yank etmek istediğinizi belirtin. Örneğin, `guessing_game` adlı bir crate'in 1.0.1 sürümünü yayımladıysak ve bunu yank etmek istiyorsak, `guessing_game` proje dizininde aşağıdakini çalıştırırız:

<!-- manual-regeneration:
cargo yank carol-test --version 2.1.0
cargo yank carol-test --version 2.1.0 --undo
-->

```console
$ cargo yank --vers 1.0.1
    Updating crates.io index
        Yank guessing_game@1.0.1
```

Komuta `--undo` ekleyerek bir yank'ı geri alabilir ve projelerin yeniden bir sürüme bağımlı olmaya başlamasına izin verebilirsiniz:

```console
$ cargo yank --vers 1.0.1 --undo
    Updating crates.io index
      Unyank guessing_game@1.0.1
```

Bir yank _hiçbir_ kodu silmez. Örneğin, yanlışlıkla yüklenmiş gizli bilgileri silemez. Böyle bir durum olursa, o gizli bilgileri derhal sıfırlamalısınız.

[spdx]: https://spdx.org/licenses/
[semver]: https://semver.org/
