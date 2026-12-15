# Yaygın Koleksiyonlar {#common-collections}

Rust’ın standart kütüphanesi, _koleksiyonlar_ olarak adlandırılan bir dizi çok kullanışlı veri
yapısı içerir. Diğer veri türlerinin çoğu tek bir belirli değeri temsil ederken
koleksiyonlar birden fazla değer içerebilir. Yerleşik array ve tuple
türlerinden farklı olarak, bu koleksiyonların işaret ettiği veriler heap üzerinde depolanır;
bu da veri miktarının derleme zamanında bilinmesi gerekmediği ve program çalışırken
büyüyüp küçülebileceği anlamına gelir. Her koleksiyon türünün
farklı yetenekleri ve maliyetleri vardır; mevcut durumunuza uygun olanı
seçmek, zamanla geliştireceğiniz bir beceridir. Bu bölümde,
Rust programlarında çok sık kullanılan üç koleksiyonu ele alacağız:

- Bir _vector_, değişken sayıda değeri yan yana depolamanıza olanak tanır.
- Bir _string_, karakterlerden oluşan bir koleksiyondur. `String` türünden
  daha önce bahsetmiştik, ancak bu bölümde onu derinlemesine ele alacağız.
- Bir _hash map_, bir değeri belirli bir anahtarla ilişkilendirmenize olanak tanır.
  Daha genel olan _map_ adlı veri yapısının özel bir uygulamasıdır.

Standart kütüphanenin sağladığı diğer koleksiyon türleri hakkında bilgi edinmek için
[dokümantasyona][collections] bakın.

Vector'ları, string'leri ve hash map'leri nasıl oluşturacağınızı ve güncelleyeceğinizi,
ayrıca her birini özel kılan şeyin ne olduğunu ele alacağız.

[collections]: ../std/collections/index.html
