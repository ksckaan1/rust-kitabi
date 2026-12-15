# Final Proje: Çok İş Parçacıklı Bir Web Sunucusu Oluşturma {#final-project-building-a-multithreaded-web-server}

Uzun bir yolculuk oldu, ancak kitabın sonuna ulaştık. Bu bölümde, son bölümlerde ele aldığımız bazı kavramları göstermek ve önceki derslerden bazılarını gözden geçirmek için birlikte bir proje daha oluşturacağız.

Final projemiz için, bir web tarayıcısında Şekil 21-1 gibi görünen ve “Hello!” diyen bir web sunucusu yapacağız.

İşte web sunucusunu oluşturma planımız:

1. TCP ve HTTP hakkında biraz bilgi edinin.
2. Bir socket üzerinde TCP bağlantılarını dinleyin.
3. Az sayıda HTTP isteğini ayrıştırın.
4. Düzgün bir HTTP yanıtı oluşturun.
5. Sunucumuzun verimini bir thread pool ile iyileştirin.

<img alt="127.0.0.1:8080 adresini ziyaret eden ve “Hello! Hi from Rust” metin içeriğine sahip bir web sayfası görüntüleyen web tarayıcısının ekran görüntüsü" src="img/trpl21-01.png" class="center" style="width: 50%;" />

<span class="caption">Şekil 21-1: Final ortak projemiz</span>

Başlamadan önce iki ayrıntıdan bahsetmeliyiz. İlk olarak, kullanacağımız yöntem Rust ile bir web sunucusu oluşturmanın en iyi yolu olmayacak. Topluluk üyeleri, [crates.io](https://crates.io/) adresinde bulunan ve bizim oluşturacağımızdan daha eksiksiz web sunucusu ve thread pool uygulamaları sağlayan, üretime hazır bir dizi crate yayımladı. Ancak bu bölümdeki amacımız kolay yolu seçmek değil, öğrenmenize yardımcı olmaktır. Rust bir sistem programlama dili olduğundan, üzerinde çalışmak istediğimiz soyutlama düzeyini seçebilir ve diğer dillerde mümkün veya pratik olanın altına inebiliriz.

İkinci olarak, burada async ve await kullanmayacağız. Bir async runtime oluşturmayı eklemeden bile, bir thread pool oluşturmak kendi başına yeterince büyük bir zorluktur! Ancak async ve await'in bu bölümde göreceğimiz bazı sorunlara nasıl uygulanabileceğini not edeceğiz. Sonuçta, Bölüm 17'de belirttiğimiz gibi, birçok async runtime işlerini yönetmek için thread pool kullanır.

Bu nedenle, gelecekte kullanabileceğiniz crate'lerin arkasındaki genel fikirleri ve teknikleri öğrenebilmeniz için temel HTTP sunucusunu ve thread pool'u elle yazacağız.
