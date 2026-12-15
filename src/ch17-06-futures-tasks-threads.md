## Her Şeyi Bir Araya Getirmek: Future'lar, Task'ler ve Thread'ler {#putting-it-all-together-futures-tasks-and-threads}

[Bölüm 16][ch16]<!-- ignore --> bölümünde gördüğümüz gibi, thread'ler eşzamanlılığa yönelik bir yaklaşım sunar. Bu bölümde başka bir yaklaşım daha gördük: future'lar ve stream'lerle async kullanmak. Bir yöntemi diğerine ne zaman tercih edeceğinizi merak ediyorsanız, yanıt şudur: duruma bağlı! Ve çoğu durumda seçim thread'ler _ya da_ async değil, daha ziyade thread'ler _ve_ async'tir.

Pek çok işletim sistemi onlarca yıldır thread tabanlı eşzamanlılık modelleri sunuyor ve bu nedenle pek çok programlama dili de bunları destekliyor. Ancak bu modellerin ödünleri yok değil. Pek çok işletim sisteminde her thread için hatırı sayılır miktarda bellek kullanılır. Ayrıca thread'ler yalnızca işletim sisteminiz ve donanımınız bunları desteklediğinde bir seçenektir. Yaygın masaüstü ve mobil bilgisayarların aksine, bazı gömülü sistemlerde hiç işletim sistemi yoktur, dolayısıyla thread'leri de yoktur.

Async modeli farklı—ve nihayetinde tamamlayıcı—bir ödünler kümesi sunar. Async modelinde eşzamanlı işlemler kendi thread'lerine ihtiyaç duymaz. Bunun yerine task'ler üzerinde çalışabilirler; tıpkı stream'ler bölümünde bir senkron fonksiyondan iş başlatmak için `trpl::spawn_task` kullanmamız gibi. Bir task bir thread'e benzer, ancak işletim sistemi tarafından yönetilmek yerine kütüphane düzeyindeki kod tarafından yönetilir: runtime.

Thread başlatma ve task başlatma API'lerinin bu kadar benzer olmasının bir nedeni var. Thread'ler, senkron işlem kümeleri için bir sınır görevi görür; eşzamanlılık thread'ler _arasında_ mümkündür. Task'ler ise _asenkron_ işlem kümeleri için bir sınır görevi görür; eşzamanlılık hem task'ler _arasında_ hem de task'lerin _içinde_ mümkündür, çünkü bir task gövdesindeki future'lar arasında geçiş yapabilir. Son olarak future'lar, Rust'ın en ince taneli eşzamanlılık birimidir ve her future diğer future'lardan oluşan bir ağacı temsil edebilir. Runtime—daha spesifik olarak executor'ı—task'leri yönetir, task'ler de future'ları yönetir. Bu açıdan task'ler, işletim sistemi yerine bir runtime tarafından yönetilmenin getirdiği ek yeteneklere sahip, hafif, runtime tarafından yönetilen thread'lere benzer.

Bu, async task'lerin her zaman thread'lerden daha iyi olduğu anlamına gelmez (ya da tam tersi). Thread'lerle eşzamanlılık, bazı yönlerden `async` ile eşzamanlılıktan daha basit bir programlama modelidir. Bu bir güç ya da zayıflık olabilir. Thread'ler bir bakıma “başlat ve unut”tur; bir future'a yerel bir karşılıkları yoktur, bu yüzden işletim sisteminin kendisi dışında kesintiye uğramadan basitçe tamamlanana kadar çalışırlar.

Ve görünüşe göre thread'ler ve task'ler çoğu zaman birlikte çok iyi çalışır, çünkü task'ler (en azından bazı runtime'larda) thread'ler arasında taşınabilir. Aslında, kaputun altında, kullandığımız runtime—`spawn_blocking` ve `spawn_task` fonksiyonları dahil—varsayılan olarak çok thread'li! Pek çok runtime, thread'lerin o anda nasıl kullanıldığına bağlı olarak task'leri thread'ler arasında şeffaf biçimde taşımak ve sistemin genel performansını artırmak için _work stealing_ adı verilen bir yaklaşım kullanır. Bu yaklaşım aslında thread'ler _ve_ task'ler, dolayısıyla da future'lar gerektirir.

Hangi durumda hangi yöntemi kullanacağınızı düşünürken şu pratik kuralları göz önünde bulundurun:

- İş _çok paralelleştirilebilirse_ (yani CPU-bound ise), örneğin her parçası ayrı ayrı işlenebilen bir yığın veriyi işlemek gibi, thread'ler daha iyi bir seçimdir.
- İş _çok eşzamanlıysa_ (yani I/O-bound ise), örneğin farklı aralıklarla veya farklı hızlarla gelebilecek bir yığın farklı kaynaktan gelen mesajları işlemek gibi, async daha iyi bir seçimdir.

Hem paralellik hem de eşzamanlılık gerekiyorsa thread'ler ile async arasında seçim yapmak zorunda değilsiniz. Bunları serbestçe birlikte kullanabilir, her birinin en iyi olduğu rolü oynamasına izin verebilirsiniz. Örneğin Listing 17-25, gerçek dünyadaki Rust kodunda bu tür bir karışımın oldukça yaygın bir örneğini gösterir.

<Listing number="17-25" caption="Bir thread içinde blocking kodla mesaj gönderip mesajları bir async blok içinde await etme" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-25/src/main.rs:all}}
```

</Listing>

Önce bir async kanal oluşturur, ardından `move` anahtar kelimesini kullanarak kanalın gönderici tarafının sahipliğini alan bir thread başlatırız. Thread içinde 1'den 10'a kadar sayıları gönderir ve her birinin arasında bir saniye uyuruz. Son olarak, bölüm boyunca yaptığımız gibi `trpl::block_on`'a geçirilen bir async blokla oluşturulmuş bir future'ı çalıştırırız. O future içinde, gördüğümüz diğer mesaj geçirme örneklerinde olduğu gibi, bu mesajları await ederiz.

Bölüme başladığımız senaryoya dönecek olursak, bir dizi video kodlama görevini özel bir thread kullanarak çalıştırdığımızı (çünkü video kodlama compute-bound'dır) ancak bu işlemlerin tamamlandığını UI'a bir async kanal aracılığıyla bildirdiğimizi hayal edin. Gerçek dünyadaki kullanım durumlarında bu tür kombinasyonların sayısız örneği vardır.

## Özet {#summary}

Bu kitapta eşzamanlılıkla ilgili gördükleriniz bunlarla sınırlı kalmayacak. [21. Bölüm][ch21]<!-- ignore --> içindeki proje, burada ele alınan daha basit örneklerden daha gerçekçi bir durumda bu kavramları uygulayacak ve sorun çözmeyi threading ile task ve future kullanımı arasında daha doğrudan bir şekilde karşılaştıracaktır.

Bu yaklaşımlardan hangisini seçerseniz seçin, Rust size güvenli, hızlı ve eşzamanlı kod yazmak için ihtiyaç duyduğunuz araçları sunar—ister yüksek verimli bir web sunucusu ister gömülü bir işletim sistemi için olsun.

Sırada, Rust programlarınız büyüdükçe sorunları modellenmesi ve çözümlerin yapılandırılması için idiomatik yolları konuşacağız. Ayrıca Rust'ın idiomlarının, nesne yönelimli programlamadan aşina olabileceğiniz idiomlarla nasıl ilişkili olduğunu da ele alacağız.

[ch16]: ch16-00-concurrency.html
[combining-futures]: ch17-03-more-futures.html#building-our-own-async-abstractions
[streams]: ch17-04-streams.html#composing-streams
[ch21]: ch21-00-final-project-a-web-server.html
