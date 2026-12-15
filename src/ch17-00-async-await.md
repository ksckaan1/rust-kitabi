# Asenkron Programlamanın Temelleri: Async, Await, Future'lar ve Stream'ler {#fundamentals-of-asynchronous-programming-async-await-futures-and-streams}

Bilgisayardan yapmasını istediğimiz birçok işlem tamamlanana kadar epey zaman alabilir. Bu uzun süreli süreçlerin tamamlanmasını beklerken başka bir şeyler yapabilmek güzel olurdu. Modern bilgisayarlar, aynı anda birden fazla işlem üzerinde çalışmak için iki teknik sunar: paralellik ve eşzamanlılık. Ancak programlarımızın mantığı çoğunlukla doğrusal bir biçimde yazılır. Bir programın gerçekleştirmesi gereken işlemleri ve bir fonksiyonun duraklayıp yerine programın başka bir bölümünün çalışabileceği noktaları, her kod parçasının hangi sırayla ve nasıl çalışacağını baştan tam olarak belirtmeye gerek kalmadan ifade edebilmek isteriz. *Asenkron programlama*, kodumuzu olası duraklama noktaları ve eninde sonunda elde edilecek sonuçlar cinsinden ifade etmemize olanak tanıyan ve koordinasyon ayrıntılarını bizim için halleden bir soyutlamadır.

Bu bölüm, 16. Bölüm'de thread'lerin paralellik ve eşzamanlılık için kullanımını temel alarak kod yazmaya alternatif bir yaklaşım sunar: Rust'ın future'ları, stream'leri, işlemlerin nasıl asenkron olabileceğini ifade etmemizi sağlayan `async` ve `await` sözdizimi ve asenkron runtime'ları uygulayan üçüncü taraf crate'ler; yani asenkron işlemlerin yürütülmesini yöneten ve koordine eden kod.

Bir örnek düşünelim. Bir aile kutlamasının videosunu dışa aktardığınızı söyleyin; bu işlem dakikalardan saatlere kadar sürebilir. Video dışa aktarımı elinden geldiğince çok CPU ve GPU gücü kullanacaktır. Yalnızca tek bir CPU çekirdeğiniz olsaydı ve işletim sisteminiz bu dışa aktarımı tamamlanana kadar duraklatmasaydı — yani dışa aktarımı *eşzamanlı olarak* yürütseydi — bu görev çalışırken bilgisayarınızda başka hiçbir şey yapamazdınız. Bu epey sinir bozucu bir deneyim olurdu. Neyse ki bilgisayarınızın işletim sistemi, dışa aktarımı sık sık görünmez biçimde kesintiye uğratabilir ve gerçekten de uğratır; böylece aynı anda başka işleri de halledebilirsiniz.

Şimdi başkasının paylaştığı bir videoyu indirdiğinizi varsayalım; bu da epey zaman alabilir ancak o kadar çok CPU zamanı harcamaz. Bu durumda CPU, ağdan verinin gelmesini beklemek zorundadır. Veri gelmeye başlar başlamaz okumaya başlayabilirsiniz, ancak tamamının ortaya çıkması biraz zaman alabilir. Verinin tamamı mevcut olduğunda bile video epey büyükse hepsini yüklemek en az bir iki saniye sürebilir. Bu kulağa pek fazla gelmeyebilir, ama saniyede milyarlarca işlem yapabilen modern bir işlemci için bu çok uzun bir süredir. Yine de işletim sisteminiz, ağ çağrısının tamamlanmasını beklerken CPU'nun başka işler yapabilmesi için programınızı görünmez biçimde kesintiye uğratacaktır.

Video dışa aktarımı, bir *CPU-bound* ya da *compute-bound* işleme örnektir. Bu, bilgisayarın CPU veya GPU içindeki potansiyel veri işleme hızıyla ve bu hızın ne kadarını işleme ayırabileceğiyle sınırlıdır. Video indirme ise bir *I/O-bound* işleme örnektir; çünkü bilgisayarın *girdi ve çıktı* hızıyla sınırlıdır; ancak verinin ağ üzerinden gönderilebildiği kadar hızlı gidebilir.

Bu iki örnekte de işletim sisteminin görünmez kesintileri bir tür eşzamanlılık sağlar. Ancak bu eşzamanlılık yalnızca tüm program düzeyinde gerçekleşir: işletim sistemi bir programı kesintiye uğratarak diğer programların işlerini yapmasına izin verir. Çoğu durumda, programlarımızı işletim sisteminin anladığından çok daha ince taneli bir düzeyde anladığımız için, işletim sisteminin göremediği eşzamanlılık fırsatlarını fark edebiliriz.

Örneğin, dosya indirmelerini yöneten bir araç geliştiriyorsak, programımızı bir indirmeyi başlatmanın kullanıcı arayüzünü kilitlemeyeceği şekilde yazabilmeliyiz ve kullanıcılar aynı anda birden çok indirme başlatabilmelidir. Ancak ağla etkileşim için pek çok işletim sistemi API'si *blocking*'dir; yani işledikleri veri tamamen hazır olana kadar programın ilerlemesini engellerler.

> Not: Düşünürseniz *çoğu* fonksiyon çağrısı zaten böyle çalışır. Ancak *blocking* terimi genellikle dosyalar, ağ ya da bilgisayardaki diğer kaynaklarla etkileşen fonksiyon çağrıları için ayrılır; çünkü bunlar, tek bir programın işlemin *non*-blocking olmasından fayda sağlayacağı durumlardır.

Ana thread'imizi engellemekten, her dosyayı indirmek için ayrı bir thread başlatarak kaçınabiliriz. Ancak bu thread'lerin kullandığı sistem kaynaklarının ek yükü zamanla bir sorun haline gelecektir. Çağrının baştan engellememesi ve bunun yerine programımızın tamamlamasını istediğimiz bir dizi görevi tanımlayıp runtime'ın bunları çalıştırmak için en iyi sırayı ve yöntemi seçmesine izin verebilmemiz tercih edilirdi.

İşte Rust'ın *async* (yani *asynchronous* / *asenkron* sözcüğünün kısaltması) soyutlaması tam olarak bize bunu verir. Bu bölümde asenkron hakkında her şeyi öğreneceksiniz; şu konuları ele alacağız:

- Rust'ın `async` ve `await` sözdiziminin nasıl kullanılacağı ve asenkron fonksiyonların bir runtime ile nasıl yürütüleceği
- Asenkron modelini, 16. Bölüm'de ele aldığımız aynı zorluklardan bazılarını çözmek için nasıl kullanacağınız
- Çoklu thread kullanımı ile async'in, birçok durumda birleştirebileceğiniz tamamlayıcı çözümleri nasıl sağladığı

Ancak async'in pratikte nasıl çalıştığını görmeden önce, paralellik ile eşzamanlılık arasındaki farkları tartışmak için kısa bir ara vermemiz gerekiyor.

## Paralellik ve Eşzamanlılık {#parallelism-and-concurrency}

Şimdiye kadar paralellik ve eşzamanlılığı çoğunlukla birbirinin yerine kullanılabilir kavramlar olarak ele aldık. Şimdi ise aralarındaki farkı daha kesin bir şekilde ayırmamız gerekiyor; çünkü çalışmaya başladıkça bu farklar kendini gösterecek.

Bir yazılım projesindeki işi bir ekibin farklı şekillerde nasıl bölüşebileceğini düşünün. Tek bir üyeye birden fazla görev atayabilir, her üyeye bir görev verebilir ya da bu iki yaklaşımın bir karışımını kullanabilirsiniz.

Bir kişi, görevlerden herhangi biri tamamlanmadan önce birkaç farklı görev üzerinde çalışıyorsa bu _eşzamanlılıktır_. Eşzamanlılığı uygulamanın bir yolu, bilgisayarınızda iki farklı projenin açık olmasına benzer: bir projeden sıkıldığınızda ya da tıkandığınızda diğerine geçersiniz. Tek bir kişi olduğunuz için iki görevde de tam olarak aynı anda ilerleyemezsiniz; ancak aralarında geçiş yaparak bir seferde birinde ilerleyebilir, yani çoklu görev yapabilirsiniz (bkz. Şekil 17-1).

<figure>

<img src="img/trpl17-01.svg" class="center" alt="Görev A ve Görev B olarak etiketlenmiş, içlerinde alt görevleri temsil eden elmaslar bulunan üst üste kutulardan oluşan bir diyagram. Oklar A1'den B1'e, B1'den A2'ye, A2'den B2'ye, B2'den A3'e, A3'ten A4'e ve A4'ten B3'e gidiyor. Alt görevler arasındaki oklar Görev A ile Görev B arasındaki kutuları kesiyor." />

<figcaption>Şekil 17-1: Görev A ile Görev B arasında geçiş yapılan eşzamanlı bir iş akışı</figcaption>

</figure>

Ekip, bir görev grubunu her üyeye bir görev verip bu görev üzerinde tek başına çalışmasını sağlayarak böldüğünde bu _paralelliktir_. Ekipteki herkes tam olarak aynı anda ilerleyebilir (bkz. Şekil 17-2).

<figure>

<img src="img/trpl17-02.svg" class="center" alt="Görev A ve Görev B olarak etiketlenmiş, içlerinde alt görevleri temsil eden elmaslar bulunan üst üste kutulardan oluşan bir diyagram. Oklar A1'den A2'ye, A2'den A3'e, A3'ten A4'e, B1'den B2'ye ve B2'den B3'e gidiyor. Görev A ve Görev B kutuları arasında geçen ok yok." />

<figcaption>Şekil 17-2: Görev A ve Görev B üzerinde işlerin bağımsız olarak yürüdüğü paralel bir iş akışı</figcaption>

</figure>

Bu iş akışlarının her ikisinde de farklı görevler arasında koordinasyon sağlamanız gerekebilir. Belki bir kişiye atanan görevin diğer herkesin işinden tamamen bağımsız olduğunu düşünmüştünüz; ancak bu görev, ekipteki başka birinin kendi görevini önce bitirmesini gerektiriyor olabilir. İşin bir kısmı paralel yapılabilirken bir kısmı aslında _seriydi_: yalnızca bir dizi halinde, bir görevden sonra diğeri gelecek şekilde yürütülebilirdi; tıpkı Şekil 17-3'te olduğu gibi.

<figure>

<img src="img/trpl17-03.svg" class="center" alt="Görev A ve Görev B olarak etiketlenmiş, içlerinde alt görevleri temsil eden elmaslar bulunan üst üste kutulardan oluşan bir diyagram. Görev A'da oklar A1'den A2'ye, A2'den bir “duraklatma” simgesi gibi görünen iki kalın dikey çizgiye ve bu simgeden A3'e gidiyor. Görev B'de oklar B1'den B2'ye, B2'den B3'e, B3'ten A3'e ve B3'ten B4'e gidiyor." />

<figcaption>Şekil 17-3: Görev A3, Görev B3'ün sonuçlarını beklemek zorunda kalana kadar Görev A ve Görev B üzerindeki işlerin bağımsız yürüdüğü kısmen paralel bir iş akışı.</figcaption>

</figure>

Benzer şekilde, kendi görevlerinizden birinin yine kendi görevlerinizden bir diğerine bağlı olduğunu fark edebilirsiniz. Artık eşzamanlı çalışmanız da seri hale gelmiştir.

Paralellik ve eşzamanlılık birbiriyle kesişebilir de. Bir iş arkadaşınızın, siz görevlerinizden birini tamamlayana kadar tıkandığını öğrenirseniz, muhtemelen iş arkadaşınızın “önünü açmak” için tüm çabanızı o göreve odaklarsınız. Artık siz ve iş arkadaşınız paralel çalışamazsınız; ayrıca kendi görevleriniz üzerinde eşzamanlı olarak da çalışamazsınız.

Aynı temel dinamikler yazılım ve donanım için de geçerlidir. Tek CPU çekirdeğine sahip bir makinede CPU aynı anda yalnızca bir işlem yapabilir; ancak yine de eşzamanlı çalışabilir. Thread, process ve async gibi araçları kullanarak bilgisayar bir etkinliği duraklatıp diğerlerine geçebilir ve sonunda yeniden ilk etkinliğe dönebilir. Birden fazla CPU çekirdeğine sahip bir makinede ise paralel olarak da çalışabilir. Bir çekirdek bir görevi yürütürken başka bir çekirdek tamamen ilgisiz bir görevi yürütebilir ve bu işlemler gerçekten aynı anda gerçekleşir.

Rust'ta async kod çalıştırmak genellikle eşzamanlı olarak gerçekleşir. Kullandığımız donanıma, işletim sistemine ve async runtime'a bağlı olarak bu eşzamanlılık arka planda paralellikten de yararlanabilir (async runtime'lar hakkında birazdan daha fazla bilgi vereceğiz).

Şimdi Rust'ta async programlamanın gerçekte nasıl çalıştığına daha yakından bakalım.
