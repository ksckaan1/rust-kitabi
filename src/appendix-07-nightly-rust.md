## Ek G - Rust Nasıl Geliştirilir ve “Nightly Rust” {#appendix-g---how-rust-is-made-and-nightly-rust}

Bu ek, Rust'ın nasıl geliştirildiğini ve bunun bir Rust geliştiricisi olarak sizi nasıl etkilediğini anlatır.

### Durgunluk Olmadan Kararlılık {#stability-without-stagnation}

Bir dil olarak Rust, kodunuzun kararlılığına _çok_ önem verir. Rust'ın üzerine inşa edebileceğiniz sağlam bir temel olmasını istiyoruz; her şey sürekli değişiyor olsaydı bu imkânsız olurdu. Aynı zamanda, yeni özelliklerle deney yapamazsak, önemli kusurları ancak bunlar yayımlandıktan sonra, artık bir şeyleri değiştiremeyeceğimiz bir noktada fark edebiliriz.

Bu soruna getirdiğimiz çözüme “durgunluk olmadan kararlılık” diyoruz ve yol gösterici ilkemiz şudur: kararlı Rust'ın yeni bir sürümüne yükseltmekten asla korkmamalısınız. Her yükseltme zahmetsiz olmalı, ama aynı zamanda size yeni özellikler, daha az hata ve daha hızlı derleme süreleri getirmelidir.

### Çuf Çuf! Sürüm Kanalları ve Trenlere Binmek {#choo-choo-release-channels-and-riding-the-trains}

Rust geliştirmesi bir _tren tarifesine_ göre işler. Yani tüm geliştirme, Rust deposunun ana dalında yapılır. Sürümler, Cisco IOS ve diğer yazılım projelerinde kullanılan bir yazılım sürüm treni modelini izler. Rust için üç _sürüm kanalı_ vardır:

- Nightly
- Beta
- Stable

Rust geliştiricilerinin çoğu ağırlıklı olarak kararlı kanalı kullanır, ancak deneysel yeni özellikleri denemek isteyenler nightly veya beta kullanabilir.

Geliştirme ve sürüm sürecinin nasıl işlediğine dair bir örnek verelim: Rust ekibinin Rust 1.5 sürümü üzerinde çalıştığını varsayalım. Bu sürüm Aralık 2015'te gerçekleşti, ancak bize gerçekçi sürüm numaraları sağlayacak. Rust'a yeni bir özellik ekleniyor: ana dala yeni bir commit iniyor. Her gece yeni bir nightly Rust sürümü üretilir. Her gün bir sürüm günüdür ve bu sürümler sürüm altyapımız tarafından otomatik olarak oluşturulur. Zaman ilerledikçe sürümlerimiz, gecede bir kez olmak üzere şöyle görünür:

```text
nightly: * - - * - - *
```

Her altı haftada bir, yeni bir sürüm hazırlama zamanı gelir! Rust deposunun `beta` dalı, nightly tarafından kullanılan ana daldan dallanır. Artık iki sürüm vardır:

```text
nightly: * - - * - - *
                     |
beta:                *
```

Rust kullanıcılarının çoğu beta sürümlerini etkin olarak kullanmaz, ancak olası regresyonları keşfetmesine yardımcı olmak için CI sistemlerinde beta'ya karşı test yapar. Bu arada her gece hâlâ bir nightly sürümü çıkar:

```text
nightly: * - - * - - * - - * - - *
                     |
beta:                *
```

Diyelim ki bir regresyon bulundu. Regresyon kararlı bir sürüme sızmadan önce beta sürümünü test etmek için biraz zamanımız olması iyi oldu! Düzeltme ana dala uygulanır; böylece nightly düzeltilir, ardından düzeltme `beta` dalına geriye taşınır ve yeni bir beta sürümü üretilir:

```text
nightly: * - - * - - * - - * - - * - - *
                     |
beta:                * - - - - - - - - *
```

İlk beta oluşturulduktan altı hafta sonra kararlı bir sürümün zamanı gelir! `stable` dalı `beta` dalından üretilir:

```text
nightly: * - - * - - * - - * - - * - - * - * - *
                     |
beta:                * - - - - - - - - *
                                       |
stable:                                *
```

Yaşasın! Rust 1.5 tamamlandı! Ancak bir şeyi unuttuk: altı hafta geçtiğine göre, Rust'ın _sonraki_ sürümü 1.6 için de yeni bir beta'ya ihtiyacımız var. Dolayısıyla `stable` `beta`'dan dallandıktan sonra, `beta`'nın sonraki sürümü yeniden `nightly`'den dallanır:

```text
nightly: * - - * - - * - - * - - * - - * - * - *
                     |                         |
beta:                * - - - - - - - - *       *
                                       |
stable:                                *
```

Buna “tren modeli” denir çünkü her altı haftada bir bir sürüm “istasyondan ayrılır”, ancak kararlı bir sürüm olarak varabilmek için yine de beta kanalından bir yolculuk yapması gerekir.

Rust her altı haftada bir, saat gibi düzenli olarak sürüm çıkarır. Bir Rust sürümünün tarihini biliyorsanız, bir sonrakinin tarihini de bilebilirsiniz: bu, altı hafta sonradır. Her altı haftada bir sürüm planlamanın güzel bir yanı, sonraki trenin yakında geliyor olmasıdır. Bir özellik belirli bir sürümü kaçırırsa endişelenmeye gerek yok: kısa bir süre sonra bir başkası geliyor! Bu, sürüm teslim tarihine yakın bir zamanda muhtemelen cilalanmamış özellikleri gizlice sokma baskısını azaltmaya yardımcı olur.

Bu süreç sayesinde, Rust'ın bir sonraki derlemesini her zaman inceleyebilir ve yükseltmenin kolay olduğunu kendiniz doğrulayabilirsiniz: bir beta sürümü beklendiği gibi çalışmazsa, ekibe bildirebilir ve bir sonraki kararlı sürüm gerçekleşmeden önce düzeltilmesini sağlayabilirsiniz! Beta sürümünde bozulma nispeten nadirdir, ancak `rustc` yine de bir yazılımdır ve hatalar vardır.

### Bakım süresi {#maintenance-time}

Rust projesi en son stable sürümü destekler. Yeni bir stable sürüm
yayımlandığında eski sürüm kullanım ömrünün sonuna (EOL) ulaşır. Bu, her
sürümün altı hafta boyunca desteklendiği anlamına gelir.

### Kararsız Özellikler {#unstable-features}

Bu sürüm modeliyle ilgili bir başka incelik daha vardır: kararsız özellikler.
Rust, belirli bir sürümde hangi özelliklerin etkin olduğunu belirlemek için
“feature flag” adı verilen bir teknik kullanır. Etkin geliştirme altındaki yeni
bir özellik main branch'e eklenir ve dolayısıyla nightly'de bulunur, ancak bir
_feature flag_ arkasında kalır. Bir kullanıcı olarak, üzerinde çalışılmakta olan
özelliği denemek isterseniz deneyebilirsiniz; ancak Rust'ın nightly sürümünü
kullanmanız ve katılmak için kaynak kodunuza uygun flag'i eklemeniz gerekir.

Rust'ın beta ya da stable sürümünü kullanıyorsanız herhangi bir feature flag
kullanamazsınız. Bu, yeni özellikleri sonsuza dek stable olarak ilan etmeden önce
pratikte kullanmamızı sağlayan kilit noktadır. En öncü özellikleri denemek
isteyenler bunu yapabilir; sağlam bir deneyim isteyenlerse stable sürümde
kalabilir ve kodlarının bozulmayacağından emin olabilir. Durgunluk olmadan
kararlılık.

Bu kitap yalnızca stable özellikler hakkında bilgi içerir; çünkü geliştirme
aşamasındaki özellikler hâlâ değişmektedir ve bu kitabın yazıldığı zaman ile
stable derlemelerde etkinleştirildikleri zaman arasında kesinlikle farklı
olacaklardır. Yalnızca nightly sürümünde kullanılabilen özelliklerin belgelerini
çevrimiçi olarak bulabilirsiniz.

### Rustup ve Rust Nightly'nin Rolü {#rustup-and-the-role-of-rust-nightly}

Rustup, Rust'ın farklı sürüm kanalları arasında global olarak ya da proje bazında kolayca geçiş yapmanızı sağlar. Varsayılan olarak stable Rust kurulu olur. Örneğin nightly kurmak için:

```console
$ rustup toolchain install nightly
```

Ayrıca `rustup` ile kurulu tüm _toolchain_'leri (Rust sürümleri ve ilgili bileşenleri) görebilirsiniz. İşte yazarlardan birinin Windows bilgisayarından bir örnek:

```powershell
> rustup toolchain list
stable-x86_64-pc-windows-msvc (default)
beta-x86_64-pc-windows-msvc
nightly-x86_64-pc-windows-msvc
```

Gördüğünüz gibi, varsayılan toolchain stable'dır. Çoğu Rust kullanıcısı zamanının büyük kısmında stable kullanır. Siz de çoğu zaman stable kullanmak isteyebilir, ancak en yeni bir özelliği önemsediğiniz için belirli bir projede nightly kullanmak isteyebilirsiniz. Bunun için o projenin dizininde `rustup override` komutunu kullanarak, o dizindeyken `rustup`'ın kullanması gereken toolchain olarak nightly'yi ayarlayabilirsiniz:

```console
$ cd ~/projects/needs-nightly
$ rustup override set nightly
```

Artık _~/projects/needs-nightly_ içinde her `rustc` ya da `cargo` çağrısı yaptığınızda, `rustup` varsayılanınız olan stable Rust yerine nightly Rust kullandığınızdan emin olacaktır. Bu, çok sayıda Rust projeniz olduğunda oldukça işinize yarar!

### RFC Süreci ve Ekipler {#the-rfc-process-and-teams}

Peki bu yeni özelliklerden nasıl haberdar olursunuz? Rust'ın geliştirme modeli bir _Request For Comments (RFC) sürecini_ izler. Rust'ta bir iyileştirme istiyorsanız, RFC adı verilen bir öneri yazabilirsiniz.

Rust'ı iyileştirmek için herkes RFC yazabilir ve öneriler, birçok konu alt ekibinden oluşan Rust ekibi tarafından incelenir ve tartışılır. [Rust'ın web sitesinde](https://www.rust-lang.org/governance) ekiplerin tam listesi bulunur; bu liste projenin her alanı için ekipleri içerir: dil tasarımı, derleyici uygulaması, altyapı, dokümantasyon ve daha fazlası. İlgili ekip öneriyi ve yorumları okur, kendi yorumlarını yazar ve sonunda özelliği kabul etme ya da reddetme konusunda fikir birliğine varılır.

Özellik kabul edilirse Rust deposunda bir issue açılır ve birileri bunu uygulayabilir. Uygulayan kişi, özelliği ilk öneren kişi olmayabilir pekala! Uygulama hazır olduğunda, [“Kararsız Özellikler”](#unstable-features)<!-- ignore --> bölümünde ele aldığımız gibi, bir özellik kapısının (feature gate) arkasında ana dala eklenir.

Bir süre sonra, nightly sürümlerini kullanan Rust geliştiricileri yeni özelliği deneyebildiğinde, ekip üyeleri özelliği, nightly üzerinde nasıl işlediğini tartışır ve kararlı Rust'a girip girmemesi gerektiğine karar verir. İlerleme yönünde karar verilirse özellik kapısı kaldırılır ve özellik artık kararlı sayılır! Böylece yeni bir kararlı Rust sürümüne trenlerle binerek girer.
