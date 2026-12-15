# Generic Türler, Trait'ler ve Lifetime'lar {#generic-types-traits-and-lifetimes}

Her programlama dilinde, kavramların yinelenmesini etkili biçimde ele almak için araçlar vardır. Rust'ta böyle bir araç _generics_'tir: somut türler veya diğer özellikler için soyut temsilciler. Generic'lerin davranışını ya da diğer generic'lerle nasıl ilişki kurduklarını, kodu derlerken ve çalıştırırken yerlerine ne geleceğini bilmeden ifade edebiliriz.

Fonksiyonlar, `i32` veya `String` gibi somut bir tür yerine, bir generic türün parametrelerini alabilir; tıpkı aynı kodu birden fazla somut değer üzerinde çalıştırmak için değerleri bilinmeyen parametreler almaları gibi. Aslında generic'leri 6. Bölüm'de `Option<T>` ile, 8. Bölüm'de `Vec<T>` ve `HashMap<K, V>` ile ve 9. Bölüm'de `Result<T, E>` ile zaten kullandık. Bu bölümde, generic'lerle kendi türlerinizi, fonksiyonlarınızı ve metotlarınızı nasıl tanımlayacağınızı keşfedeceksiniz!

Önce, kod yinelenmesini azaltmak için bir fonksiyonu nasıl ayıracağımızı gözden geçireceğiz. Ardından, yalnızca parametrelerinin türlerinde farklılık gösteren iki fonksiyondan generic bir fonksiyon oluşturmak için aynı tekniği kullanacağız. Ayrıca struct ve enum tanımlarında generic türlerin nasıl kullanılacağını açıklayacağız.

Ardından, davranışları generic bir biçimde tanımlamak için trait'leri nasıl kullanacağınızı öğreneceksiniz. Bir generic türü, herhangi bir tür yerine yalnızca belirli bir davranışa sahip türleri kabul etmeye kısıtlamak için trait'leri generic türlerle birleştirebilirsiniz.

Son olarak, _lifetime_'ları ele alacağız: derleyiciye reference'ların birbiriyle nasıl ilişki kurduğuna dair bilgi veren bir generic çeşidi. Lifetime'lar, ödünç alınmış değerler hakkında derleyiciye yeterli bilgi vermemizi sağlar; böylece derleyici, bizim yardımımız olmadan yapabileceğinden daha fazla durumda reference'ların geçerli olacağını güvence altına alabilir.

## Bir Fonksiyon Çıkararak Tekrarı Ortadan Kaldırma {#removing-duplication-by-extracting-a-function}

Generic'ler, kod tekrarını ortadan kaldırmak için belirli türleri birden çok türü temsil eden bir yer tutucuyla değiştirmemize olanak tanır. Generic sözdizimine dalmadan önce, önce generic türler içermeyen bir yolla tekrarı nasıl ortadan kaldıracağımıza bakalım: belirli değerleri birden çok değeri temsil eden bir yer tutucuyla değiştiren bir fonksiyon çıkararak. Ardından aynı tekniği bir generic fonksiyon çıkarmak için uygulayacağız! Bir fonksiyona çıkarabileceğiniz tekrarlanmış kodu nasıl tanıyacağınızı gördüğünüzde, generic'leri kullanabilecek tekrarlanmış kodu da tanımaya başlayacaksınız.

Bir sayı listesindeki en büyük sayıyı bulan Listing 10-1'deki kısa programla başlayacağız.

<Listing number="10-1" file-name="src/main.rs" caption="Bir sayı listesindeki en büyük sayıyı bulma">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-01/src/main.rs:here}}
```

</Listing>

Bir tamsayı listesini `number_list` değişkeninde saklıyoruz ve listedeki ilk sayıya bir reference'ı `largest` adlı değişkene yerleştiriyoruz. Ardından listedeki tüm sayılar üzerinde iterate ediyoruz ve o anki sayı `largest` içinde saklanan sayıdan büyükse o değişkendeki reference'ı değiştiriyoruz. Ancak o anki sayı şimdiye kadar görülen en büyük sayıya eşit veya ondan küçükse değişken değişmez ve kod listedeki bir sonraki sayıya geçer. Listedeki tüm sayılar dikkate alındıktan sonra `largest` en büyük sayıya işaret ediyor olmalıdır; bu durumda bu sayı 100'dür.

Şimdi bize iki farklı sayı listesindeki en büyük sayıyı bulma görevi verildi. Bunu yapmak için Listing 10-1'deki kodu çoğaltmayı ve aynı mantığı programın iki farklı yerinde kullanmayı seçebiliriz; Listing 10-2'de gösterildiği gibi.

<Listing number="10-2" file-name="src/main.rs" caption="*İki* sayı listesindeki en büyük sayıyı bulma kodu">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-02/src/main.rs}}
```

</Listing>

Bu kod çalışsa da kodu çoğaltmak sıkıcı ve hataya açıktır. Ayrıca değiştirmek istediğimizde kodu birden çok yerde güncellemeyi hatırlamamız gerekir.

Bu tekrarı ortadan kaldırmak için parametre olarak geçirilen herhangi bir tamsayı listesi üzerinde çalışan bir fonksiyon tanımlayarak bir soyutlama oluşturacağız. Bu çözüm kodumuzu daha anlaşılır hale getirir ve bir listedeki en büyük sayıyı bulma kavramını soyut biçimde ifade etmemizi sağlar.

Listing 10-3'te en büyük sayıyı bulan kodu `largest` adlı bir fonksiyona çıkarıyoruz. Ardından Listing 10-2'deki iki listede en büyük sayıyı bulmak için fonksiyonu çağırıyoruz. Gelecekte sahip olabileceğimiz herhangi başka bir `i32` değer listesinde de fonksiyonu kullanabiliriz.

<Listing number="10-3" file-name="src/main.rs" caption="İki listedeki en büyük sayıyı bulmak için soyutlanmış kod">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-03/src/main.rs:here}}
```

</Listing>

`largest` fonksiyonunun, fonksiyona geçirebileceğimiz herhangi bir somut `i32` değer slice'ını temsil eden `list` adlı bir parametresi vardır. Sonuç olarak, fonksiyonu çağırdığımızda kod geçirdiğimiz belirli değerler üzerinde çalışır.

Özetle, Listing 10-2'deki kodu Listing 10-3'e dönüştürmek için attığımız adımlar şunlardır:

1. Tekrarlanan kodu belirleyin.
1. Tekrarlanan kodu fonksiyonun gövdesine çıkarın ve bu kodun girdilerini ve dönüş değerlerini fonksiyon imzasında belirtin.
1. Tekrarlanan kodun iki örneğini, bunun yerine fonksiyonu çağıracak şekilde güncelleyin.

Sırada, kod tekrarını azaltmak için bu aynı adımları generic'lerle kullanacağız. Fonksiyon gövdesinin belirli değerler yerine soyut bir `list` üzerinde çalışabilmesi gibi, generic'ler de kodun soyut türler üzerinde çalışmasına olanak tanır.

Örneğin, iki fonksiyonumuz olduğunu varsayalım: biri bir `i32` değer slice'ındaki en büyük öğeyi, diğeri bir `char` değer slice'ındaki en büyük öğeyi bulsun. Bu tekrarı nasıl ortadan kaldırırdık? Hadi öğrenelim!
