# Otomatik Testler Yazma {#writing-automated-tests}

Edsger W. Dijkstra, 1972 tarihli “The Humble Programmer” adlı denemesinde
“program testi, hataların varlığını göstermenin çok etkili bir yolu olabilir,
ancak hataların yokluğunu göstermek için umutsuzca yetersizdir” demiştir. Bu,
mümkün olduğunca çok şeyi test etmeye çalışmamamız gerektiği anlamına gelmez!

Programlarımızdaki _doğruluk_, kodumuzun amaçladığımız şeyi ne ölçüde
yaptığıdır. Rust, programların doğruluğu konusunda yüksek düzeyde hassasiyetle
tasarlanmıştır, ancak doğruluk karmaşıktır ve kanıtlanması kolay değildir.
Rust’ın tür sistemi bu yükün büyük bir kısmını omuzlar, ancak tür sistemi her
şeyi yakalayamaz. Bu nedenle Rust, otomatik yazılım testleri yazma desteği
içerir.

Diyelim ki kendisine aktarılan herhangi bir sayıya 2 ekleyen bir `add_two`
fonksiyonu yazıyoruz. Bu fonksiyonun imzası parametre olarak bir tamsayı kabul
eder ve sonuç olarak bir tamsayı döndürür. Bu fonksiyonu uygulayıp derlediğimizde
Rust, örneğin bu fonksiyona bir `String` değeri ya da geçersiz bir reference
iletmediğimizden emin olmak için şimdiye kadar öğrendiğiniz tüm tür denetimini
ve ödünç alma denetimini yapar. Ancak Rust, bu fonksiyonun tam olarak
amaçladığımız şeyi yapacağını, yani parametreyi artı 2 döndüreceğini (örneğin
parametre artı 10 ya da parametre eksi 50 değil) _denetleyemez_! İşte testler tam
burada devreye girer.

Örneğin `add_two` fonksiyonuna `3` aktardığımızda dönen değerin `5` olduğunu
doğrulayan testler yazabiliriz. Kodumuzda değişiklik yaptığımız her seferinde bu
testleri çalıştırarak mevcut doğru davranışın değişmediğinden emin olabiliriz.

Test yazmak karmaşık bir beceridir: İyi testlerin nasıl yazılacağına dair her
ayrıntıyı tek bir bölümde ele alamayacak olsak da bu bölümde Rust’ın test
olanaklarının mekaniklerini ele alacağız. Testlerinizi yazarken size sunulan
annotation’lardan ve macro’lardan, testlerinizi çalıştırmak için sağlanan
varsayılan davranıştan ve seçeneklerden, ayrıca testleri unit test’ler ve
entegrasyon testleri olarak nasıl organize edeceğinizden söz edeceğiz.
