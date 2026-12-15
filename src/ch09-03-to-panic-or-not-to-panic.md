## `panic!` mı, Yoksa `panic!` mü? {#to-panic-or-not-to-panic}

Peki, ne zaman `panic!` çağırmanız ve ne zaman `Result` döndürmeniz gerektiğine nasıl karar verirsiniz? Kod panic yaptığında kurtulmanın bir yolu yoktur. Kurtarma yolu olsun ya da olmasın her hata durumu için `panic!` çağırabilirsiniz, ancak o zaman durumun kurtarılamaz olduğuna çağıran kod adına siz karar vermiş olursunuz. Bir `Result` değeri döndürmeyi seçtiğinizde, çağıran koda seçenekler sunarsınız. Çağıran kod, kendi durumuna uygun bir biçimde kurtarmayı denemeyi seçebilir ya da bu durumda bir `Err` değerinin kurtarılamaz olduğuna karar verip `panic!` çağırabilir ve sizin kurtarılabilir hatanızı kurtarılamaz bir hataya dönüştürebilir. Bu nedenle, başarısız olabilecek bir fonksiyon tanımlarken `Result` döndürmek iyi bir varsayılan seçimdir.

Örnekler, prototip kod ve testler gibi durumlarda, bir `Result` döndürmek yerine panic yapan kod yazmak daha uygundur. Nedenini inceleyelim, ardından derleyicinin başarısızlığın imkânsız olduğunu anlayamadığı ama sizin bir insan olarak anlayabildiğiniz durumları ele alalım. Bölüm, kütüphane kodunda ne zaman panic yapılacağına karar vermeye ilişkin bazı genel yönergelerle sona erecek.

### Örnekler, Prototip Kod ve Testler {#examples-prototype-code-and-tests}

Bir kavramı göstermek için örnek yazarken sağlam hata işleme kodu da eklemek örneği daha az anlaşılır hale getirebilir. Örneklerde, panic yapabilecek `unwrap` gibi bir metoda yapılan çağrının, uygulamanızın hataları nasıl işlemesini istediğinize dair bir yer tutucu olduğu kabul edilir; bu da kodunuzun geri kalanının ne yaptığına bağlı olarak değişebilir.

Benzer şekilde, `unwrap` ve `expect` metotları, prototip oluştururken ve hataları nasıl işleyeceğinize henüz karar vermeye hazır değilken çok kullanışlıdır. Programınızı daha sağlam hale getirmeye hazır olduğunuzda kodunuzda net işaretler bırakırlar.

Bir testte bir metot çağrısı başarısız olursa, o metot test edilen işlevsellik olmasa bile tüm testin başarısız olmasını istersiniz. `panic!` bir testin başarısız olarak işaretlenme biçimi olduğundan, `unwrap` veya `expect` çağırmak tam olarak olması gereken şeydir.

<!-- Old headings. Do not remove or links may break. -->

<a id="cases-in-which-you-have-more-information-than-the-compiler"></a>

### Derleyiciden Daha Fazla Bilgiye Sahip Olduğunuzda {#when-you-have-more-information-than-the-compiler}

`Result` değerinin bir `Ok` değerine sahip olacağını garanti eden başka bir mantığınız olduğunda, ancak bu mantık derleyicinin anlayamadığı bir şeyse, `expect` fonksiyonunu çağırmak da uygun olur. Yine de ele almanız gereken bir `Result` değeriniz olacaktır: Çağırdığınız işlem, sizin özel durumunuzda mantıksal olarak imkânsız olsa bile, genel olarak hâlâ başarısız olma olasılığına sahiptir. Kodu elle inceleyerek hiçbir zaman bir `Err` varyantına sahip olmayacağınızdan emin olabiliyorsanız, `expect` fonksiyonunu çağırmanız ve argüman metninde neden hiçbir zaman bir `Err` varyantına sahip olmayacağınızı düşündüğünüzü belgelemeniz tamamen kabul edilebilirdir. İşte bir örnek:

```rust
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-08-unwrap-that-cant-fail/src/main.rs:here}}
```

Sabit kodlanmış bir string'i ayrıştırarak bir `IpAddr` örneği oluşturuyoruz. `127.0.0.1` değerinin geçerli bir IP adresi olduğunu görebiliyoruz, dolayısıyla burada `expect` kullanmak kabul edilebilirdir. Ancak sabit kodlanmış ve geçerli bir string'e sahip olmak, `parse` metodunun dönüş türünü değiştirmez: Hâlâ bir `Result` değeri elde ederiz ve derleyici, bu string'in her zaman geçerli bir IP adresi olduğunu göremeyecek kadar akıllı olmadığından, `Result` değerini sanki `Err` varyantı bir olasılıkmış gibi ele almamızı bizden yine isteyecektir. IP adresi string'i program içine sabit kodlanmak yerine bir kullanıcıdan gelseydi ve dolayısıyla başarısızlık olasılığı _olsaydı_, `Result` varyantını çok daha sağlam bir şekilde ele almak isterdik. Bu IP adresinin sabit kodlanmış olduğu varsayımından söz etmek, gelecekte IP adresini bunun yerine başka bir kaynaktan almamız gerekirse `expect` fonksiyonunu daha iyi hata işleme koduna dönüştürmemiz için bize bir hatırlatma olacaktır.

### Hata Yönetimi İçin Yönergeler {#guidelines-for-error-handling}

Kodunuzun kötü bir duruma düşme ihtimali varsa kodunuzun panic yapması tavsiye edilir. Bu bağlamda _kötü durum_, geçersiz değerler, çelişkili değerler veya eksik değerler kodunuza aktarıldığında olduğu gibi, bir varsayımın, garantinin, sözleşmenin ya da invariant'ın bozulması durumudur—ayrıca aşağıdakilerden bir veya daha fazlası da söz konusudur:

- Kötü durum, kullanıcının veriyi yanlış formatta girmesi gibi ara sıra yaşanması muhtemel bir şeyin aksine, beklenmedik bir şeydir.
- Bu noktadan sonraki kodunuz, sorunu her adımda kontrol etmek yerine, bu kötü durumda olmama durumuna güvenmek zorundadır.
- Bu bilgiyi kullandığınız türlerde kodlamanın iyi bir yolu yoktur. Ne demek istediğimizi 18. Bölüm'deki [“Durumları ve Davranışları Türler Olarak Kodlama”][encoding]<!-- ignore --> bölümünde bir örnek üzerinden ele alacağız.

Birisi kodunuzu çağırır ve anlam ifade etmeyen değerler aktarırsa, mümkünse bir hata döndürmek en iyisidir; böylece kütüphanenin kullanıcısı bu durumda ne yapmak istediğine kendisi karar verebilir. Ancak devam etmenin güvensiz ya da zararlı olabileceği durumlarda, en iyi seçim `panic!` çağırmak ve kütüphanenizi kullanan kişiyi kodlarındaki hataya karşı uyararak bu hatayı geliştirme sırasında düzeltmelerini sağlamak olabilir. Benzer şekilde, kontrolünüz dışında olan ve düzeltmenin hiçbir yolu bulunmayan geçersiz bir durum döndüren harici bir kodu çağırıyorsanız `panic!` çağırmak da çoğu zaman uygundur.

Ancak başarısızlık beklenen bir durumsa, bir `panic!` çağrısı yapmak yerine bir `Result` döndürmek daha uygundur. Örnekler arasında bir parser'a hatalı biçimlendirilmiş veri verilmesi ya da bir HTTP isteğinin hız sınırına takıldığınızı gösteren bir durum kodu döndürmesi sayılabilir. Bu durumlarda bir `Result` döndürmek, başarısızlığın beklenen bir olasılık olduğunu ve çağıran kodun bunu nasıl ele alacağına karar vermesi gerektiğini gösterir.

Kodunuz, geçersiz değerlerle çağrıldığında kullanıcıyı riske atabilecek bir işlem gerçekleştiriyorsa, kodunuz önce değerlerin geçerli olduğunu doğrulamalı ve değerler geçerli değilse panic yapmalıdır. Bu çoğunlukla güvenlik nedeniyledir: Geçersiz veriler üzerinde işlem yapmaya çalışmak kodunuzu güvenlik açıklarına maruz bırakabilir. Standart kütüphanenin, sınırların dışında bir bellek erişimi denediğinizde `panic!` çağırmasının temel nedeni de budur: Geçerli veri yapısına ait olmayan belleğe erişmeye çalışmak yaygın bir güvenlik sorunudur. Fonksiyonların sıklıkla _sözleşmeleri_ vardır: Davranışları yalnızca girdiler belirli gereksinimleri karşıladığında garanti edilir. Sözleşme ihlal edildiğinde panic yapmak mantıklıdır, çünkü bir sözleşme ihlali her zaman çağıran tarafında bir hataya işaret eder ve bu, çağıran kodun açıkça ele almasını isteyeceğiniz türden bir hata değildir. Aslında çağıran kodun kurtulmasının makul bir yolu yoktur; çağıran _programcıların_ kodu düzeltmesi gerekir. Bir fonksiyonun sözleşmeleri, özellikle de ihlal panic'e yol açacaksa, o fonksiyonun API dokümantasyonunda açıklanmalıdır.

Ancak tüm fonksiyonlarınızda çok sayıda hata kontrolü bulundurmak hem uzun hem de can sıkıcı olurdu. Neyse ki birçok kontrolü sizin yerinize yapmaları için Rust'ın tür sistemini (ve dolayısıyla derleyicinin yaptığı tür denetimini) kullanabilirsiniz. Fonksiyonunuzun bir parametresi belirli bir türe sahipse, derleyicinin geçerli bir değeriniz olduğunu zaten garantilediğini bilerek kodunuzun mantığına devam edebilirsiniz. Örneğin, bir `Option` yerine bir türünüz varsa, programınız _hiçbir şey_ yerine _bir şey_ bekliyordur. O zaman kodunuz `Some` ve `None` varyantları için iki durumu ele almak zorunda kalmaz: Kesin olarak bir değere sahip olduğu tek bir durumu olur. Fonksiyonunuza hiçbir şey aktarmaya çalışan kod derlenmeyecektir bile, dolayısıyla fonksiyonunuzun çalışma zamanında bu durumu kontrol etmesi gerekmez. Bir başka örnek de parametrenin asla negatif olmamasını garanti eden `u32` gibi işaretsiz bir tamsayı türü kullanmaktır.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-custom-types-for-validation"></a>

### Doğrulama için Özel Türler {#custom-types-for-validation}

Rust'ın tür sistemini kullanarak geçerli bir değere sahip olduğumuzdan emin olma fikrini bir adım öteye taşıyalım ve doğrulama için özel bir tür oluşturmaya bakalım. Bölüm 2'deki tahmin oyununu hatırlayın; kodumuz kullanıcıdan 1 ile 100 arasında bir sayı tahmin etmesini istiyordu. Gizli sayımızla karşılaştırmadan önce kullanıcının tahmininin bu sayılar arasında olduğunu hiç doğrulamamıştık; yalnızca tahminin pozitif olduğunu doğrulamıştık. Bu durumda sonuçlar çok vahim değildi: "Çok yüksek" ya da "Çok düşük" çıktımız yine de doğru olurdu. Ancak kullanıcıyı geçerli tahminlere yönlendirmek ve kullanıcı aralık dışında bir sayı tahmin ettiğinde, örneğin harf yazdığında, farklı davranmak yararlı bir geliştirme olurdu.

Bunu yapmanın bir yolu, olası negatif sayılara izin vermek için tahmini yalnızca bir `u32` yerine `i32` olarak ayrıştırmak ve ardından sayının aralıkta olduğuna dair bir kontrol eklemek olurdu, şu şekilde:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-09-guess-out-of-range/src/main.rs:here}}
```

</Listing>

`if` ifadesi değerimizin aralık dışında olup olmadığını kontrol eder, kullanıcıya sorunu bildirir ve döngünün bir sonraki yinelemesini başlatıp yeni bir tahmin istemek için `continue` çağrısını yapar. `if` ifadesinden sonra, `guess` değerinin 1 ile 100 arasında olduğunu bilerek `guess` ile gizli sayı arasındaki karşılaştırmalara devam edebiliriz.

Ancak bu ideal bir çözüm değildir: Programın yalnızca 1 ile 100 arasındaki değerler üzerinde çalışması kesinlikle kritik olsaydı ve bu gereksinime sahip birçok işlevi olsaydı, her işlevde bunun gibi bir kontrol bulundurmak zahmetli olurdu (ve performansı etkileyebilirdi).

Bunun yerine, ayrı bir modülde yeni bir tür oluşturabilir ve doğrulamaları her yerde tekrarlamak yerine, türün bir örneğini oluşturan bir işlevin içine koyabiliriz. Bu sayede işlevlerin imzalarında yeni türü kullanması ve aldıkları değerleri güvenle kullanması güvenli olur. Listing 9-13, yalnızca `new` işlevi 1 ile 100 arasında bir değer aldığında `Guess` örneği oluşturacak bir `Guess` türünü tanımlamanın bir yolunu gösteriyor.

<Listing number="9-13" caption="Yalnızca 1 ile 100 arasındaki değerlerle devam edecek bir `Guess` türü" file-name="src/guessing_game.rs">

```rust
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-13/src/guessing_game.rs}}
```

</Listing>

Bu kodun *src/guessing_game.rs* içinde, burada göstermediğimiz bir modül bildirimi olan `mod guessing_game;` ifadesinin *src/lib.rs* dosyasına eklenmesine bağlı olduğunu unutmayın. Bu yeni modülün dosyası içinde, bir `i32` barındıran `value` adlı bir alana sahip `Guess` adlı bir struct tanımlıyoruz. Sayı burada saklanacaktır.

Ardından, `Guess` üzerinde `Guess` değerlerinin örneklerini oluşturan `new` adlı bir ilişkili işlevi implemente ediyoruz. `new` işlevi, `i32` türünde `value` adlı tek bir parametre alacak ve bir `Guess` döndürecek şekilde tanımlanmıştır. `new` işlevinin gövdesindeki kod, `value` değerinin 1 ile 100 arasında olduğundan emin olmak için onu test eder. `value` bu testi geçmezse, çağrı yapan kodu yazan programcıya düzeltmesi gereken bir hatası olduğunu bildirecek bir `panic!` çağrısı yaparız; çünkü bu aralığın dışında bir `value` ile `Guess` oluşturmak, `Guess::new` işlevinin dayandığı sözleşmeyi ihlal eder. `Guess::new` işlevinin panic yapabileceği koşullar, genel kullanıma açık API dokümantasyonunda tartışılmalıdır; Bölüm 14'te oluşturacağınız API dokümantasyonunda bir `panic!` olasılığını belirten dokümantasyon kurallarını ele alacağız. `value` testi geçerse, `value` alanı `value` parametresine ayarlanmış yeni bir `Guess` oluşturur ve `Guess` değerini döndürürüz.

Sonra, `self` değerini ödünç alan, başka bir parametresi olmayan ve bir `i32` döndüren `value` adlı bir yöntemi implemente ediyoruz. Bu tür bir yöntem bazen _getter_ olarak adlandırılır, çünkü amacı alanlarından bazı verileri alıp döndürmektir. Bu public yöntem gereklidir çünkü `Guess` struct'ının `value` alanı private'tır. `value` alanının private olması önemlidir; böylece `Guess` struct'ını kullanan kod `value` değerini doğrudan ayarlayamaz: `guessing_game` modülünün dışındaki kod, `Guess` örneği oluşturmak için _mutlaka_ `Guess::new` işlevini kullanmalıdır; bu da bir `Guess` değerinin `Guess::new` işlevindeki koşullar tarafından denetlenmemiş bir `value` değerine sahip olmasının hiçbir yolunun bulunmamasını sağlar.

Bir parametre alan ya da yalnızca 1 ile 100 arasındaki sayıları döndüren bir işlev, imzasında bir `i32` yerine bir `Guess` aldığını veya döndürdüğünü belirtebilir ve gövdesinde herhangi bir ek kontrol yapmasına gerek kalmaz.

## Özet {#summary}

Rust'ın hata işleme özellikleri, daha sağlam kod yazmanıza yardımcı olmak üzere tasarlanmıştır.
`panic!` macro'su, programınızın başa çıkamayacağı bir durumda olduğunu bildirir ve
geçersiz ya da hatalı değerlerle ilerlemeye çalışmak yerine sürece durmasını söylemenize olanak tanır. `Result` enum'u, Rust'ın tür sistemini kullanarak
işlemlerin, kodunuzun kurtarabileceği bir biçimde başarısız olabileceğini belirtir.
`Result` kullanarak, kodunuzu çağıran koda da olası başarı veya başarısızlık durumlarını
ele alması gerektiğini söyleyebilirsiniz. `panic!` ve `Result` ifadelerini uygun
durumlarda kullanmak, kaçınılmaz sorunlar karşısında kodunuzu daha güvenilir hale getirecektir.

Standart kütüphanenin `Option` ve `Result` enum'larıyla generics'leri nasıl kullandığına dair
faydalı yolları gördüğünüze göre, artık generics'lerin nasıl çalıştığından ve bunları
kodunuzda nasıl kullanabileceğinizden bahsedeceğiz.

[encoding]: ch18-03-oo-design-patterns.html#encoding-states-and-behavior-as-types
