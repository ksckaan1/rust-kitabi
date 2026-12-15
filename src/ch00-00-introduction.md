# Giriş {#introduction}

> Not: Kitabın bu edition'ı, [No Starch Press][nsp] tarafından basılı ve e-kitap biçiminde sunulan [The Rust Programming Language][nsprust] ile aynıdır.

[nsprust]: https://nostarch.com/rust-programming-language-3rd-edition
[nsp]: https://nostarch.com/

Rust hakkında giriş niteliğinde bir kitap olan _The Rust Programming Language_'a hoş geldiniz. Rust programlama dili, daha hızlı ve daha güvenilir yazılımlar yazmanıza yardımcı olur. Üst düzey ergonomi ile alt düzey kontrol, programlama dili tasarımında sıklıkla birbiriyle çatışır; Rust bu çatışmaya meydan okur. Güçlü teknik kapasiteyi harika bir geliştirici deneyimiyle dengeleyerek Rust, bu tür bir kontrolle geleneksel olarak ilişkilendirilen tüm zorluklara katlanmadan düşük düzeyli ayrıntıları (bellek kullanımı gibi) kontrol etme seçeneği sunar.

## Rust Kimin İçin {#who-rust-is-for}

Rust, çeşitli nedenlerle birçok insan için idealdir. En önemli gruplardan birkaçına bakalım.

### Ekipler Halinde Geliştiriciler {#teams-of-developers}

Rust, sistem programlama bilgi düzeyleri farklı olan büyük geliştirici ekipleri
arasında işbirliği yapmak için verimli bir araç olduğunu kanıtlıyor. Düşük
seviyeli kod, çoğu diğer dilde ancak kapsamlı testler ve deneyimli
geliştiriciler tarafından yapılan dikkatli kod incelemeleriyle yakalanabilen,
çeşitli ince hatalara açıktır. Rust'ta derleyici, eşzamanlılık hataları dahil
olmak üzere bu zor yakalanan hataları içeren kodu derlemeyi reddederek bir
kapı bekçisi rolü oynar. Ekip, derleyiciyle birlikte çalışarak zamanını hataların
peşinden koşmak yerine programın mantığına odaklanmaya ayırabilir.

Rust ayrıca sistem programlama dünyasına çağdaş geliştirici araçları da getirir:

- Dahili bağımlılık yöneticisi ve derleme aracı olan Cargo, bağımlılık
  eklemeyi, derlemeyi ve yönetmeyi Rust ekosistemi genelinde zahmetsiz ve
  tutarlı hale getirir.
- `rustfmt` biçimlendirme aracı, geliştiriciler arasında tutarlı bir kodlama
  stili sağlar.
- Rust Language Server, kod tamamlama ve satır içi hata mesajları için tümleşik
  geliştirme ortamı (IDE) entegrasyonunu destekler.

Rust ekosistemindeki bu ve diğer araçları kullanarak geliştiriciler, sistem
düzeyinde kod yazarken verimli olabilirler.

### Öğrenciler {#students}

Rust, öğrenciler ve sistem kavramları hakkında bilgi edinmek isteyenler içindir. Pek çok kişi Rust kullanarak işletim sistemi geliştirme gibi konuları öğrenmiştir. Topluluk son derece misafirperverdir ve öğrencilerin sorularını yanıtlamaktan mutluluk duyar. Bu kitap gibi çabalar sayesinde Rust ekipleri, sistem kavramlarını daha fazla kişi için, özellikle de programlamaya yeni başlayanlar için daha erişilebilir hale getirmek istemektedir.

### Şirketler {#companies}

Büyüklü küçüklü yüzlerce şirket, Rust'ı üretim ortamında komut satırı araçları, web servisleri, DevOps araçları, gömülü cihazlar, ses ve video analizi ve transkodlama, kripto para birimleri, biyoinformatik, arama motorları, Nesnelerin İnterneti uygulamaları, makine öğrenmesi ve hatta Firefox web tarayıcısının önemli bölümleri dahil olmak üzere çeşitli görevler için kullanmaktadır.

### Açık Kaynak Geliştiricileri {#open-source-developers}

Rust, Rust programlama dilini, topluluğu, geliştirici araçlarını ve kütüphaneleri geliştirmek isteyen kişiler içindir. Rust diline katkıda bulunmanızı çok isteriz.

### Hızı ve Kararlılığı Önemseyenler {#people-who-value-speed-and-stability}

Rust, bir dilde hız ve kararlılık arayanlar içindir. Hız derken hem Rust kodunun ne kadar hızlı çalışabildiğini hem de Rust'ın program yazmanıza ne kadar hızlı izin verdiğini kastediyoruz. Rust derleyicisinin kontrolleri, özellik eklemeleri ve refactoring süreçleri boyunca kararlılığı güvence altına alır. Bu, bu tür kontrollere sahip olmayan dillerdeki geliştiricilerin sıklıkla değiştirmekten çekindiği kırılgan eski kodun tam tersidir. Rust, sıfır maliyetli soyutlamalar—elle yazılmış kod kadar hızlı şekilde düşük seviyeli koda derlenen üst seviye özellikler—için çabalayarak güvenli kodun aynı zamanda hızlı kod olmasını da sağlamaya çalışır.

Rust dili, pek çok başka kullanıcıyı da desteklemeyi umuyor; burada adı geçenler yalnızca en büyük paydaşlardan bazılarıdır. Genel olarak Rust'ın en büyük hedefi, güvenlik _ve_ üretkenliği, hız _ve_ ergonomiyi bir arada sunarak programcıların onlarca yıldır kabul ettiği ödünleri ortadan kaldırmaktır. Rust'ı bir deneyin ve tercihlerinin sizin için işe yarayıp yaramadığına bakın.

## Bu Kitap Kimin İçin {#who-this-book-is-for}

Bu kitap, başka bir programlama dilinde kod yazmış olduğunuzu varsayar, ancak bunun hangi dil olduğuna dair hiçbir varsayımda bulunmaz. Materyali çok çeşitli programlama geçmişlerinden gelen kişiler için geniş ölçüde erişilebilir hale getirmeye çalıştık. Programlamanın _ne_ olduğu ya da nasıl düşünüleceği hakkında çok fazla zaman harcamıyoruz. Programlamaya tamamen yeniyseniz, programlamaya özel bir giriş sunan bir kitap okumanız sizin için daha faydalı olacaktır.

## Bu Kitap Nasıl Kullanılır {#how-to-use-this-book}

Genel olarak bu kitap, onu baştan sona sırayla okuduğunuzu varsayar. Sonraki bölümler önceki bölümlerdeki kavramların üzerine inşa edilir ve önceki bölümler belirli bir konunun ayrıntılarına inmeyebilir, ancak o konuya sonraki bir bölümde yeniden değinir.

Bu kitapta iki tür bölüm bulacaksınız: kavram bölümleri ve proje bölümleri. Kavram bölümlerinde Rust'ın bir yönünü öğreneceksiniz. Proje bölümlerinde ise o ana kadar öğrendiklerinizi uygulayarak birlikte küçük programlar oluşturacağız. Bölüm 2, Bölüm 12 ve Bölüm 21 proje bölümleridir; geri kalanı kavram bölümleridir.

**Bölüm 1**, Rust'ın nasıl kurulacağını, bir "Hello, world!" programının nasıl yazılacağını ve Rust'ın paket yöneticisi ve derleme aracı olan Cargo'nun nasıl kullanılacağını açıklar. **Bölüm 2**, Rust ile program yazmaya uygulamalı bir giriştir ve size bir sayı tahmin etme oyunu yaptırır. Burada kavramları üst düzeyde ele alıyoruz; sonraki bölümler ek ayrıntı sağlayacaktır. Hemen pratiğe geçmek istiyorsanız bunun yeri Bölüm 2'dir. Her ayrıntıyı bir sonrakine geçmeden önce öğrenmeyi tercih eden özellikle titiz bir öğrenciyseniz, Bölüm 2'yi atlayıp doğrudan diğer programlama dillerininkine benzer Rust özelliklerini ele alan **Bölüm 3**'e geçmek isteyebilirsiniz; ardından öğrendiğiniz ayrıntıları uygulayacağınız bir proje üzerinde çalışmak istediğinizde Bölüm 2'ye geri dönebilirsiniz.

**Bölüm 4**'te Rust'ın sahiplik sistemini öğreneceksiniz. **Bölüm 5** struct'ları ve metotları ele alır. **Bölüm 6** enum'ları, `match` ifadelerini ve `if let` ile `let...else` kontrol akışı yapılarını ele alır. Özel türler oluşturmak için struct'ları ve enum'ları kullanacaksınız.

**Bölüm 7**'de Rust'ın modül sistemini ve kodunuzu düzenlemeye yönelik gizlilik kuralları ile genel uygulama programlama arayüzünü (API) öğreneceksiniz. **Bölüm 8**, standart kütüphanenin sağladığı bazı yaygın koleksiyon veri yapılarını ele alır: vector'ler, string'ler ve hash map'ler. **Bölüm 9**, Rust'ın hata işleme felsefesini ve tekniklerini inceler.

**Bölüm 10**, birden fazla türe uygulanan kod tanımlamanıza olanak tanıyan generics, trait'ler ve lifetime'ları derinlemesine inceler. **Bölüm 11** tamamen test etmeye ayrılmıştır; Rust'ın güvenlik garantilerine rağmen, programınızın mantığının doğru olduğundan emin olmak için test etmek gereklidir. **Bölüm 12**'de, dosyalar içinde metin arayan `grep` komut satırı aracının işlevlerinin bir alt kümesine yönelik kendi uygulamamızı oluşturacağız. Bunun için önceki bölümlerde ele aldığımız kavramların çoğunu kullanacağız.

**Bölüm 13**, fonksiyonel programlama dillerinden gelen Rust özellikleri olan closure'ları ve iterator'ları inceler. **Bölüm 14**'te Cargo'yu daha derinlemesine inceleyip kütüphanelerinizi başkalarıyla paylaşmak için en iyi uygulamalardan söz edeceğiz. **Bölüm 15**, standart kütüphanenin sağladığı smart pointer'ları ve bunların işlevselliğini mümkün kılan trait'leri ele alır.

**Bölüm 16**'da eşzamanlı programlamanın farklı modellerini adım adım inceleyip Rust'ın birden fazla thread ile korkusuzca program yazmanıza nasıl yardımcı olduğundan söz edeceğiz. **Bölüm 17**'de bunun üzerine inşa ederek Rust'ın async ve await sözdizimini, ayrıca task'ları, future'ları ve stream'leri ve bunların mümkün kıldığı hafif eşzamanlılık modelini inceliyoruz.

**Bölüm 18**, Rust deyimlerinin aşina olabileceğiniz nesne yönelimli programlama ilkeleriyle nasıl karşılaştırıldığına bakar. **Bölüm 19**, Rust programlarının genelinde fikirleri ifade etmenin güçlü yolları olan pattern'ler ve pattern matching konusunda bir başvuru kaynağıdır. **Bölüm 20**, unsafe Rust, macro'lar ve lifetime'lar, trait'ler, türler, fonksiyonlar ve closure'lar hakkında daha fazlası dahil olmak üzere ilgi çekici ileri düzey konulardan oluşan bir karışım içerir.

**Bölüm 21**'de düşük seviyeli, çok thread'li bir web sunucusu uygulayacağımız bir projeyi tamamlayacağız!

Son olarak, bazı ekler dil hakkında daha çok başvuru kaynağı biçiminde yararlı bilgiler içerir. **Ek A** Rust'ın anahtar kelimelerini, **Ek B** Rust'ın operatörlerini ve sembollerini, **Ek C** standart kütüphanenin sağladığı türetilebilir trait'leri, **Ek D** bazı yararlı geliştirme araçlarını ele alır ve **Ek E** Rust edition'larını açıklar. **Ek F**'de kitabın çevirilerini bulabilirsiniz; **Ek G**'de ise Rust'ın nasıl yapıldığını ve nightly Rust'ın ne olduğunu ele alacağız.

Bu kitabı okumanın yanlış bir yolu yoktur: İleri atlamak istiyorsanız, çekinmeyin! Kafanız karışırsa önceki bölümlere geri dönmeniz gerekebilir. Ama size ne uyuyorsa onu yapın.

<span id="ferris"></span>

Rust öğrenme sürecinin önemli bir parçası, derleyicinin gösterdiği hata mesajlarını okumayı öğrenmektir: Bunlar sizi çalışan koda yönlendirecektir. Bu nedenle, derlenmeyen birçok örneği her durumda derleyicinin size göstereceği hata mesajıyla birlikte sunacağız. Rastgele bir örneği girip çalıştırırsanız derlenmeyebileceğini bilin! Çalıştırmaya çalıştığınız örneğin hata vermek üzere olup olmadığını görmek için çevresindeki metni okuduğunuzdan emin olun. Çoğu durumda, derlenmeyen herhangi bir kodun doğru sürümüne sizi yönlendireceğiz. Ferris ayrıca çalışmamak üzere olan kodu ayırt etmenize yardımcı olacaktır:

| Ferris                                                                                                           | Anlamı                                           |
| ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| <img src="img/ferris/does_not_compile.svg" class="ferris-explain" alt="Soru işaretli Ferris"/>                   | Bu kod derlenmez!                                |
| <img src="img/ferris/panics.svg" class="ferris-explain" alt="Ellerini havaya kaldıran Ferris"/>                  | Bu kod panic'liyor!                              |
| <img src="img/ferris/not_desired_behavior.svg" class="ferris-explain" alt="Bir pençesini kaldırıp omuz silken Ferris"/> | Bu kod istenen davranışı üretmez.                |

Çoğu durumda, derlenmeyen herhangi bir kodun doğru sürümüne sizi yönlendireceğiz.

## Kaynak Kodu {#source-code}

Bu kitabın oluşturulduğu kaynak dosyalar
[GitHub][book] üzerinde bulunabilir.

[book]: https://github.com/rust-lang/book/tree/main/src
