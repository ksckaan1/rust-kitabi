## Ek E: Edition'lar {#appendix-e-editions}

Bölüm 1'de, `cargo new` komutunun _Cargo.toml_ dosyanıza bir edition hakkında küçük bir metadata eklediğini görmüştünüz. Bu ek, bunun ne anlama geldiğinden bahsediyor!

Rust dili ve derleyicisi altı haftalık bir sürüm döngüsüne sahiptir; bu da kullanıcıların sürekli bir yeni özellik akışı aldığı anlamına gelir. Diğer programlama dilleri daha büyük değişiklikleri daha seyrek yayımlar; Rust ise daha küçük güncellemeleri daha sık yayımlar. Bir süre sonra tüm bu küçük değişiklikler birikir. Ancak sürümden sürüme geriye bakıp "Vay canına, Rust 1.10 ile Rust 1.31 arasında Rust çok değişmiş!" demek zor olabilir.

Yaklaşık her üç yılda bir Rust ekibi yeni bir Rust _edition_'ı üretir. Her edition, gelen özellikleri tamamen güncellenmiş dokümantasyon ve araçlarla birlikte net bir pakette toplar. Yeni edition'lar olağan altı haftalık sürüm sürecinin bir parçası olarak yayımlanır.

Edition'lar farklı kişiler için farklı amaçlara hizmet eder:

- Aktif Rust kullanıcıları için yeni bir edition, kademeli değişiklikleri anlaşılması kolay bir pakette bir araya getirir.
- Kullanıcı olmayanlar için yeni bir edition, bazı büyük ilerlemelerin gerçekleştiğinin bir işaretidir; bu da Rust'a bir kez daha bakmaya değer kılabilir.
- Rust'ı geliştirenler için yeni bir edition, bir bütün olarak proje için bir toplanma noktası sağlar.

Bu yazının yazıldığı sırada dört Rust edition'ı mevcuttur: Rust 2015, Rust 2018, Rust 2021 ve Rust 2024. Bu kitap Rust 2024 edition deyimleri kullanılarak yazılmıştır.

_Cargo.toml_ dosyasındaki `edition` anahtarı, derleyicinin kodunuz için hangi edition'ı kullanması gerektiğini belirtir. Anahtar mevcut değilse Rust, geriye dönük uyumluluk nedenleriyle edition değeri olarak `2015` kullanır.

Her proje, varsayılan 2015 edition'ı dışında bir edition'ı tercih edebilir. Edition'lar uyumsuz değişiklikler içerebilir; örneğin koddaki tanımlayıcılarla çakışan yeni bir anahtar kelimenin eklenmesi gibi. Ancak bu değişiklikleri tercih etmediğiniz sürece, kullandığınız Rust derleyici sürümünü yükseltseniz bile kodunuz derlenmeye devam eder.

Tüm Rust derleyici sürümleri, o derleyicinin yayımından önce var olan her edition'ı destekler ve desteklenen herhangi bir edition'a ait crate'leri birbirine bağlayabilir. Edition değişiklikleri yalnızca derleyicinin kodu başlangıçta ayrıştırma biçimini etkiler. Dolayısıyla, Rust 2015 kullanıyorsanız ve bağımlılıklarınızdan biri Rust 2018 kullanıyorsa projeniz derlenir ve o bağımlılığı kullanabilir. Tersi durum, yani projenizin Rust 2018 kullanması ve bir bağımlılığın Rust 2015 kullanması da aynı şekilde çalışır.

Açık olmak gerekirse: Özelliklerin çoğu tüm edition'larda mevcut olacaktır. Herhangi bir Rust edition'ını kullanan geliştiriciler, yeni kararlı sürümler yayımlandıkça iyileştirmeleri görmeye devam edecektir. Ancak bazı durumlarda, özellikle yeni anahtar kelimeler eklendiğinde, bazı yeni özellikler yalnızca sonraki edition'larda mevcut olabilir. Bu tür özelliklerden yararlanmak istiyorsanız edition'ınızı değiştirmeniz gerekecektir.

Daha fazla ayrıntı için [_The Rust Edition Guide_][edition-guide] kitabına bakın. Bu, edition'lar arasındaki farkları sıralayan ve kodunuzu `cargo fix` aracılığıyla yeni bir edition'a otomatik olarak nasıl yükselteceğinizi açıklayan eksiksiz bir kitaptır.

[edition-guide]: https://doc.rust-lang.org/stable/edition-guide
