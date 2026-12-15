# Korkusuz Eşzamanlılık {#fearless-concurrency}

Eşzamanlı programlamayı güvenli ve verimli bir şekilde ele almak Rust'ın
önemli hedeflerinden bir diğeridir. Bir programın farklı kısımlarının bağımsız
olarak yürütüldüğü _eşzamanlı programlama_ ve bir programın farklı
kısımlarının aynı anda yürütüldüğü _paralel programlama_, daha fazla bilgisayar
birden çok işlemcisinden yararlandıkça giderek daha önemli hale gelmektedir.
Tarihsel olarak, bu bağlamlarda programlama yapmak zor ve hataya açık olmuştur.
Rust bunu değiştirmeyi umuyor.

Başlangıçta Rust ekibi, bellek güvenliğini sağlamanın ve eşzamanlılık
sorunlarını önlemenin, farklı yöntemlerle çözülmesi gereken iki ayrı zorluk
olduğunu düşünüyordu. Zamanla ekip, sahiplik ve tür sistemlerinin bellek
güvenliğini _ve_ eşzamanlılık sorunlarını yönetmeye yardımcı olacak güçlü bir
araç kümesi olduğunu keşfetti! Sahiplik ve tür denetiminden yararlanarak,
birçok eşzamanlılık hatası Rust'ta çalışma zamanı hataları yerine derleme
zamanı hatalarıdır. Bu nedenle, bir çalışma zamanı eşzamanlılık hatasının
oluştuğu tam koşulları yeniden üretmeye çalışarak çok zaman harcamanızı
sağlamak yerine, hatalı kod derlenmeyi reddeder ve sorunu açıklayan bir hata
sunar. Sonuç olarak, kodunuzu potansiyel olarak production'a gönderildikten
sonra değil, üzerinde çalışırken düzeltebilirsiniz. Rust'ın bu yönüne _korkusuz
eşzamanlılık_ adını taktık. Korkusuz eşzamanlılık, ince hatalardan arınmış kod
yazmanıza ve yeni hatalar eklemeden refactor yapmanıza olanak tanır.

> Not: Basitlik adına, birçok sorunu daha kesin bir şekilde _eşzamanlı
> ve/veya paralel_ demek yerine _eşzamanlı_ olarak adlandıracağız. Bu bölüm
> boyunca _eşzamanlı_ kullandığımız her yerde lütfen zihninizde _eşzamanlı
> ve/veya paralel_ yazın. Ayrımın daha çok önem taşıdığı bir sonraki bölümde,
> daha kesin olacağız.

Birçok dil, eşzamanlı sorunları ele almak için sundukları çözümler konusunda
dogmatiktir. Örneğin Erlang, mesaj geçirme eşzamanlılığı için zarif işlevselliğe
sahiptir ancak thread'ler arasında durum paylaşmanın yalnızca belirsiz yolları
vardır. Olası çözümlerin yalnızca bir alt kümesini desteklemek, yüksek seviyeli
diller için makul bir stratejidir; çünkü yüksek seviyeli bir dil, soyutlamalar
kazanmak amacıyla bir miktar denetimi elden bırakmanın getireceği faydaları
vaat eder. Bununla birlikte, düşük seviyeli dillerden, herhangi bir durumda en
iyi performansı sunan çözümü sağlamaları ve donanım üzerinde daha az
soyutlamaya sahip olmaları beklenir. Bu nedenle Rust, sorunları durumunuza ve
gereksinimlerinize uygun olan herhangi bir şekilde modellemek için çeşitli
araçlar sunar.

Bu bölümde ele alacağımız konular şunlardır:

- Aynı anda birden çok kod parçasını çalıştırmak için thread'ler nasıl oluşturulur
- Kanalların thread'ler arasında mesaj gönderdiği _mesaj geçirme_ eşzamanlılığı
- Birden çok thread'in bir veri parçasına erişebildiği _paylaşılan durum_
  eşzamanlılığı
- Rust'ın eşzamanlılık garantilerini, standart kütüphanenin sağladığı türlerin
  yanı sıra kullanıcı tanımlı türlere de genişleten `Sync` ve `Send` trait'leri
