# Pattern'ler ve Eşleştirme {#patterns-and-matching}

Pattern'ler, Rust'ta hem karmaşık hem de basit türlerin yapısıyla eşleştirme
yapmak için kullanılan özel bir sözdizimidir. Pattern'leri `match`
ifadeleri ve diğer yapılarla birlikte kullanmak, bir programın kontrol akışı
üzerinde size daha fazla denetim sağlar. Bir pattern, aşağıdakilerin bir
kombinasyonundan oluşur:

- Literal'ler
- Yapısı çözülmüş diziler, enum'lar, struct'lar veya tuple'lar
- Değişkenler
- Wildcard'lar
- Yer tutucular

Örnek pattern'ler arasında `x`, `(a, 3)` ve `Some(Color::Red)` bulunur.
Pattern'lerin geçerli olduğu bağlamlarda bu bileşenler verinin şeklini tarif
eder. Programımız daha sonra, belirli bir kod parçasını çalıştırmaya devam
etmek için doğru veri şekline sahip olup olmadığını belirlemek amacıyla
değerleri pattern'lerle eşleştirir.

Bir pattern'i kullanmak için onu bir değerle karşılaştırırız. Pattern değerle
eşleşirse değerin parçalarını kodumuzda kullanırız. 6. Bölüm'deki, madeni para
sıralama makinesi örneği gibi pattern'leri kullanan `match` ifadelerini
hatırlayın. Değer pattern'in şekline uyuyorsa adlandırılmış parçaları
kullanabiliriz. Uymuyorsa pattern'le ilişkili kod çalışmaz.

Bu bölüm, pattern'lerle ilgili her şeye dair bir referanstır. Pattern'lerin
kullanılabileceği geçerli yerleri, reddedilebilir ve reddedilemez pattern'ler
arasındaki farkı ve karşılaşabileceğiniz farklı pattern sözdizimi türlerini ele
alacağız. Bölümün sonunda, birçok kavramı net bir şekilde ifade etmek için
pattern'leri nasıl kullanacağınızı öğrenmiş olacaksınız.
