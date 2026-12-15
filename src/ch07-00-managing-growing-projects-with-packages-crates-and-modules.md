<!-- Old headings. Do not remove or links may break. -->

<a id="managing-growing-projects-with-packages-crates-and-modules"></a>

# Paketler, Crate'ler ve Modüller {#packages-crates-and-modules}

Büyük programlar yazdıkça kodunuzu düzenlemek giderek daha önemli hale gelecektir.
İlgili işlevleri gruplayarak ve farklı özelliklere sahip kodu ayırarak, belirli bir
özelliği uygulayan kodun nerede bulunduğunu ve bir özelliğin nasıl çalıştığını
değiştirmek için nereye gideceğinizi netleştirirsiniz.

Şimdiye kadar yazdığımız programlar tek bir dosyada tek bir modülde yer alıyordu.
Bir proje büyüdükçe kodu birden fazla modüle ve ardından birden fazla dosyaya
bölerek düzenlemelisiniz. Bir paket birden fazla binary crate ve isteğe bağlı
olarak bir library crate içerebilir. Bir paket büyüdükçe parçaları, harici
bağımlılıklar haline gelen ayrı crate'lere çıkarabilirsiniz. Bu bölüm tüm bu
teknikleri kapsar. Birlikte evrimleşen bir dizi birbiriyle ilişkili paketten
oluşan çok büyük projeler için Cargo, 14. Bölüm'de [“Cargo Workspace'leri”][workspaces]<!-- ignore -->
başlığı altında ele alacağımız workspaces özelliğini sağlar.

Ayrıca, kodunuzu daha üst düzeyde yeniden kullanmanıza olanak tanıyan uygulama
ayrıntılarını kapsüllemeyi de tartışacağız: Bir işlemi uyguladığınızda, diğer
kodlar uygulamanın nasıl çalıştığını bilmek zorunda kalmadan genel arayüzü
üzerinden kodunuzu çağırabilir. Kodunuzu yazma biçiminiz, hangi bölümlerin diğer
kodların kullanımına açık olduğunu ve hangi bölümlerin değiştirme hakkını saklı
tuttuğunuz özel uygulama ayrıntıları olduğunu tanımlar. Bu da aklınızda tutmanız
gereken ayrıntı miktarını sınırlamanın bir başka yoludur.

İlgili bir kavram da kapsamdır (scope): Kodun yazıldığı iç içe bağlam,
“kapsam içinde” olarak tanımlanan bir dizi ada sahiptir. Kod okurken, yazarken ve
derlerken programcıların ve derleyicilerin, belirli bir konumdaki belirli bir
adın bir değişkene, işleve, struct'a, enum'a, modüle, sabite veya başka bir öğeye
işaret edip etmediğini ve bu öğenin ne anlama geldiğini bilmesi gerekir.
Kapsamlar oluşturabilir ve hangi adların kapsam içinde ya da dışında olduğunu
değiştirebilirsiniz. Aynı kapsamda aynı ada sahip iki öğe bulunduramazsınız; ad
çakışmalarını çözmek için araçlar mevcuttur.

Rust, kodunuzun organizasyonunu yönetmenize olanak tanıyan bir dizi özelliğe
sahiptir: hangi ayrıntıların açığa çıkarıldığı, hangi ayrıntıların özel olduğu ve
programlarınızdaki her kapsamda hangi adların bulunduğu dahil. Toplu olarak bazen
_modül sistemi_ olarak adlandırılan bu özellikler şunları içerir:

* **Paketler**: Crate'leri derlemenize, test etmenize ve paylaşmanıza olanak tanıyan bir Cargo özelliği
* **Crate'ler**: Bir library veya çalıştırılabilir üreten modül ağacı
* **Modüller ve use**: Yolların organizasyonunu, kapsamını ve gizliliğini kontrol etmenize olanak tanır
* **Yollar**: Bir struct, işlev veya modül gibi bir öğeyi adlandırma biçimi

Bu bölümde tüm bu özellikleri ele alacak, nasıl etkileşime girdiklerini
tartışacak ve kapsamı yönetmek için bunları nasıl kullanacağınızı
açıklayacağız. Bölümün sonunda modül sistemi hakkında sağlam bir anlayışa sahip
olmalı ve kapsamlarla bir profesyonel gibi çalışabilmelisiniz!

[workspaces]: ch14-03-cargo-workspaces.html
