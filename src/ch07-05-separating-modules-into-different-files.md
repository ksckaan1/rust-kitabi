## Modülleri Farklı Dosyalara Ayırma {#separating-modules-into-different-files}

Şimdiye kadar bu bölümdeki tüm örnekler birden fazla modülü tek bir dosyada tanımladı. Modüller büyüdüğünde, kodu gezinmeyi kolaylaştırmak için tanımlarını ayrı bir dosyaya taşımak isteyebilirsiniz.

Örneğin, birden fazla restoran modülü içeren Listing 7-17'deki koddan başlayalım. Tüm modülleri crate kök dosyasında tanımlamak yerine modülleri dosyalara çıkaracağız. Bu durumda crate kök dosyası _src/lib.rs_'dir, ancak bu prosedür crate kök dosyası _src/main.rs_ olan binary crate'ler için de çalışır.

İlk olarak, `front_of_house` modülünü kendi dosyasına çıkaracağız. `front_of_house` modülünün süslü parantezleri içindeki kodu kaldırıp yalnızca `mod front_of_house;` bildirimini bırakacağız, böylece _src/lib.rs_ Listing 7-21'de gösterilen kodu içerecektir. Bunun, Listing 7-22'deki _src/front_of_house.rs_ dosyasını oluşturana kadar derlenmeyeceğini unutmayın.

<Listing number="7-21" file-name="src/lib.rs" caption="Gövdesi *src/front_of_house.rs* içinde olacak `front_of_house` modülünü bildirme">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-21-and-22/src/lib.rs}}
```

</Listing>

Ardından, süslü parantezlerin içinde olan kodu Listing 7-22'de gösterildiği gibi _src/front_of_house.rs_ adlı yeni bir dosyaya yerleştirin. Derleyici, bu dosyaya bakması gerektiğini bilir çünkü crate kökünde `front_of_house` adıyla bir modül bildirimiyle karşılaşmıştır.

<Listing number="7-22" file-name="src/front_of_house.rs" caption="`front_of_house` modülü içindeki tanımlar, *src/front_of_house.rs* içinde">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-21-and-22/src/front_of_house.rs}}
```

</Listing>

Bir dosyayı `mod` bildirimi kullanarak modül ağacınızda yalnızca _bir kez_ yüklemeniz gerektiğini unutmayın. Derleyici dosyanın projenin bir parçası olduğunu (ve `mod` ifadesini nereye koyduğunuza bağlı olarak kodun modül ağacında nerede bulunduğunu) öğrendikten sonra, projenizdeki diğer dosyalar yüklenen dosyanın koduna, [“Modül Ağacındaki Bir Öğeye Başvurmak İçin Yollar”][paths]<!-- ignore --> bölümünde ele alındığı gibi, bildirildiği yere giden bir yolla başvurmalıdır. Başka bir deyişle, `mod` diğer programlama dillerinde görmüş olabileceğiniz bir “include” işlemi _değildir_.

Sonra, `hosting` modülünü kendi dosyasına çıkaracağız. Süreç biraz farklıdır çünkü `hosting`, kök modülün değil `front_of_house` modülünün alt modülüdür. `hosting` için olan dosyayı, modül ağacındaki atalarının adını taşıyacak yeni bir dizine, bu durumda _src/front_of_house_ dizinine yerleştireceğiz.

`hosting` modülünü taşımaya başlamak için _src/front_of_house.rs_ dosyasını yalnızca `hosting` modülünün bildirimini içerecek şekilde değiştiriyoruz:

<Listing file-name="src/front_of_house.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/no-listing-02-extracting-hosting/src/front_of_house.rs}}
```

</Listing>

Ardından, `hosting` modülünde yapılan tanımları içerecek bir _src/front_of_house_ dizini ve bir _hosting.rs_ dosyası oluşturuyoruz:

<Listing file-name="src/front_of_house/hosting.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/no-listing-02-extracting-hosting/src/front_of_house/hosting.rs}}
```

</Listing>

Bunun yerine _hosting.rs_ dosyasını _src_ dizinine koysaydık, derleyici _hosting.rs_ kodunun `front_of_house` modülünün alt öğesi olarak değil, crate kökünde bildirilen bir `hosting` modülü içinde olmasını beklerdi. Derleyicinin hangi modüllerin kodunun hangi dosyalarda aranacağına dair kuralları, dizinlerin ve dosyaların modül ağacıyla daha yakından eşleşmesini sağlar.

> ### Alternatif Dosya Yolları {#alternate-file-paths}
>
> Şimdiye kadar Rust derleyicisinin kullandığı en deyimsel dosya yollarını ele aldık, ancak Rust daha eski bir dosya yolu stilini de destekler. Crate kökünde bildirilen `front_of_house` adlı bir modül için derleyici modülün kodunu şurada arar:
>
> - _src/front_of_house.rs_ (ele aldığımız)
> - _src/front_of_house/mod.rs_ (daha eski stil, hâlâ desteklenen yol)
>
> `front_of_house` modülünün alt modülü olan `hosting` adlı bir modül için derleyici modülün kodunu şurada arar:
>
> - _src/front_of_house/hosting.rs_ (ele aldığımız)
> - _src/front_of_house/hosting/mod.rs_ (daha eski stil, hâlâ desteklenen yol)
>
> Aynı modül için her iki stili de kullanırsanız bir derleyici hatası alırsınız. Aynı projedeki farklı modüller için iki stilin karıştırılmasına izin verilir, ancak bu, projenizde gezinirken insanlar için kafa karıştırıcı olabilir.
>
> _mod.rs_ adlı dosyaları kullanan stilin ana dezavantajı, projenizin çok sayıda _mod.rs_ adlı dosyayla sonuçlanabilmesi ve bunları aynı anda düzenleyicinizde açtığınızda bu durumun kafa karıştırıcı olabilmesidir.

Her modülün kodunu ayrı bir dosyaya taşıdık ve modül ağacı aynı kaldı. Tanımlar farklı dosyalarda bulunsa bile `eat_at_restaurant` içindeki fonksiyon çağrıları herhangi bir değişiklik olmadan çalışacaktır. Bu teknik, modüller boyut olarak büyüdükçe onları yeni dosyalara taşımanıza olanak tanır.

_src/lib.rs_ içindeki `pub use crate::front_of_house::hosting` ifadesinin de değişmediğini ve `use` ifadesinin crate'in bir parçası olarak hangi dosyaların derleneceği üzerinde herhangi bir etkisi olmadığını unutmayın. `mod` anahtar kelimesi modülleri bildirir ve Rust, o modüle giden kodu, modülle aynı ada sahip bir dosyada arar.

## Özet {#summary}

Rust, bir package'i birden çok crate'e ve bir crate'i modüllere bölmenize olanak tanır; böylece bir modülde tanımlanan öğelere başka bir modülden başvurabilirsiniz. Bunu mutlak veya göreli yollar belirterek yapabilirsiniz. Bu yollar bir `use` deyimiyle kapsama getirilebilir; böylece o kapsamdaki öğenin birden çok kullanımı için daha kısa bir yol kullanabilirsiniz. Modül kodu varsayılan olarak özeldir, ancak `pub` anahtar kelimesini ekleyerek tanımları genel yapabilirsiniz.

Bir sonraki bölümde, düzenli bir şekilde organize edilmiş kodunuzda kullanabileceğiniz standart kütüphanedeki bazı koleksiyon veri yapılarına bakacağız.

[paths]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
