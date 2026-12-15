## Fonksiyonlar {#functions}

Fonksiyonlar Rust kodunda yaygındır. Dildeki en önemli fonksiyonlardan birini zaten gördünüz: birçok programın giriş noktası olan `main` fonksiyonu. Ayrıca yeni fonksiyonlar tanımlamanıza olanak tanıyan `fn` anahtar kelimesini de gördünüz.

Rust kodu, fonksiyon ve değişken adları için geleneksel stil olarak _snake case_ kullanır; bu stilde tüm harfler küçüktür ve sözcükler alt çizgiyle ayrılır. İşte örnek bir fonksiyon tanımı içeren bir program:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-16-functions/src/main.rs}}
```

Rust'ta bir fonksiyonu, `fn` yazıp ardından bir fonksiyon adı ve bir çift parantez girerek tanımlarız. Süslü parantezler, derleyiciye fonksiyon gövdesinin nerede başlayıp nerede bittiğini söyler.

Tanımladığımız herhangi bir fonksiyonu, adını ve ardından bir çift parantez yazarak çağırabiliriz. `another_function` program içinde tanımlandığı için `main` fonksiyonunun içinden çağrılabilir. Kaynak kodda `another_function` fonksiyonunu `main` fonksiyonundan _sonra_ tanımladığımıza dikkat edin; onu öncesinde de tanımlayabilirdik. Rust, fonksiyonlarınızı nerede tanımladığınızla ilgilenmez; yalnızca çağıran tarafından görülebilen bir kapsamda bir yerde tanımlanmış olmaları yeterlidir.

Fonksiyonları daha ayrıntılı incelemek için _functions_ adlı yeni bir binary proje başlatalım. `another_function` örneğini _src/main.rs_ dosyasına yerleştirin ve çalıştırın. Aşağıdaki çıktıyı görmelisiniz:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-16-functions/output.txt}}
```

Satırlar, `main` fonksiyonunda göründükleri sırayla yürütülür. Önce “Hello, world!” mesajı yazdırılır, ardından `another_function` çağrılır ve onun mesajı yazdırılır.

### Parametreler {#parameters}

Fonksiyonları, fonksiyon imzasının bir parçası olan özel değişkenler olan _parametrelere_ sahip olacak şekilde tanımlayabiliriz. Bir fonksiyon parametrelere sahip olduğunda, ona bu parametreler için somut değerler sağlayabilirsiniz. Teknik olarak somut değerlere _argüman_ denir, ancak günlük konuşmada insanlar _parametre_ ve _argüman_ sözcüklerini, fonksiyonun tanımındaki değişkenler ya da fonksiyonu çağırdığınızda iletilen somut değerler için birbirinin yerine kullanma eğilimindedir.

`another_function`'ın bu sürümünde bir parametre ekliyoruz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-17-functions-with-parameters/src/main.rs}}
```

Bu programı çalıştırmayı deneyin; aşağıdaki çıktıyı almalısınız:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-17-functions-with-parameters/output.txt}}
```

`another_function` bildiriminin `x` adında bir parametresi vardır. `x`'in türü `i32` olarak belirtilmiştir. `another_function`'a `5` ilettiğimizde, `println!` makrosu `5`'i format string'inde `x` içeren küme parantezlerinin olduğu yere yerleştirir.

Fonksiyon imzalarında her parametrenin türünü _belirtmelisiniz_. Bu, Rust'ın tasarımındaki bilinçli bir karardır: Fonksiyon tanımlarında tür açıklamaları gerektirmek, derleyicinin kastettiğiniz türü anlamak için kodun başka yerlerinde neredeyse hiçbir zaman bunları kullanmanıza ihtiyaç duymaması anlamına gelir. Derleyici ayrıca fonksiyonun hangi türleri beklediğini biliyorsa daha yararlı hata mesajları verebilir.

Birden fazla parametre tanımlarken, parametre bildirimlerini aşağıdaki gibi virgüllerle ayırın:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-18-functions-with-multiple-parameters/src/main.rs}}
```

Bu örnek, `print_labeled_measurement` adında iki parametreli bir fonksiyon oluşturur. İlk parametrenin adı `value`'dur ve bir `i32`'dir. İkincisinin adı `unit_label`'dır ve türü `char`'dır. Fonksiyon daha sonra hem `value` hem de `unit_label` içeren bir metin yazdırır.

Bu kodu çalıştırmayı deneyelim. Şu anda _functions_ projenizin _src/main.rs_ dosyasında bulunan programı önceki örnekle değiştirin ve `cargo run` komutunu kullanarak çalıştırın:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-18-functions-with-multiple-parameters/output.txt}}
```

Fonksiyonu `value` için değer olarak `5` ve `unit_label` için değer olarak `'h'` ile çağırdığımız için program çıktısı bu değerleri içerir.

### Deyimler ve İfadeler {#statements-and-expressions}

Fonksiyon gövdeleri, isteğe bağlı olarak bir ifadeyle sonlanan bir dizi deyimden oluşur. Şimdiye kadar ele aldığımız fonksiyonlar sonlandırıcı bir ifade içermiyordu, ancak bir ifadeyi bir deyimin parçası olarak görmüştünüz. Rust ifade tabanlı bir dil olduğu için bu ayrımı anlamak önemlidir. Diğer dillerde aynı ayrımlar yoktur; bu nedenle deyimlerin ve ifadelerin ne olduğuna ve aralarındaki farkların fonksiyon gövdelerini nasıl etkilediğine bakalım.

- _Deyimler_, bir eylem gerçekleştiren ve bir değer döndürmeyen talimatlardır.
- _İfadeler_, sonuç olarak bir değere indirgenir.

Bazı örneklere bakalım.

Aslında deyimleri ve ifadeleri zaten kullanmıştık. Bir değişken oluşturmak ve `let` anahtar sözcüğüyle ona bir değer atamak bir deyimdir. Listing 3-1'de `let y = 6;` bir deyimdir.

<Listing number="3-1" file-name="src/main.rs" caption="Tek bir deyim içeren bir `main` fonksiyonu bildirimi">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-01/src/main.rs}}
```

</Listing>

Fonksiyon tanımları da deyimlerdir; önceki örneğin tamamı başlı başına bir deyimdir. (Birazdan göreceğimiz gibi, bir fonksiyonu çağırmak yine de bir deyim değildir.)

Deyimler değer döndürmez. Bu nedenle, aşağıdaki kodun yapmaya çalıştığı gibi bir `let` deyimini başka bir değişkene atayamazsınız; bir hata alırsınız:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-19-statements-vs-expressions/src/main.rs}}
```

Bu programı çalıştırdığınızda alacağınız hata şöyle görünür:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-19-statements-vs-expressions/output.txt}}
```

`let y = 6` deyimi bir değer döndürmediği için `x`in bağlanabileceği bir şey yoktur. Bu, C ve Ruby gibi atamanın atamanın değerini döndürdüğü diğer dillerde olanlardan farklıdır. Bu dillerde `x = y = 6` yazabilir ve hem `x` hem de `y`nin `6` değerine sahip olmasını sağlayabilirsiniz; Rust'ta durum böyle değildir.

İfadeler bir değere indirgenir ve Rust'ta yazacağınız kodun geri kalanının çoğunu oluşturur. `11` değerine indirgenen bir ifade olan `5 + 6` gibi bir matematik işlemini düşünün. İfadeler deyimlerin parçası olabilir: Listing 3-1'de `let y = 6;` deyimindeki `6`, `6` değerine indirgenen bir ifadedir. Bir fonksiyonu çağırmak bir ifadedir. Bir macro'yu çağırmak bir ifadedir. Süslü parantezlerle oluşturulan yeni bir kapsam bloğu bir ifadedir, örneğin:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-20-blocks-are-expressions/src/main.rs}}
```

Bu ifade:

```rust,ignore
{
    let x = 3;
    x + 1
}
```

bu durumda `4` değerine indirgenen bir bloktur. Bu değer, `let` deyiminin bir parçası olarak `y`ye bağlanır. Sonunda noktalı virgül bulunmayan `x + 1` satırına dikkat edin; bu, şimdiye kadar gördüğünüz satırların çoğundan farklıdır. İfadeler sonlandırıcı noktalı virgül içermez. Bir ifadenin sonuna noktalı virgül eklerseniz onu bir deyime dönüştürürsünüz ve artık bir değer döndürmez. Fonksiyon dönüş değerlerini ve ifadeleri incelerken bunu aklınızda tutun.

### Dönüş Değeri Olan Fonksiyonlar {#functions-with-return-values}

Fonksiyonlar, kendilerini çağıran koda değer döndürebilir. Dönüş değerlerini adlandırmayız, ancak türlerini bir okun (`->`) ardından bildirmemiz gerekir. Rust'ta bir fonksiyonun dönüş değeri, fonksiyonun gövdesindeki bloğun son expression'ının değeriyle eş anlamlıdır. `return` anahtar kelimesini kullanarak ve bir değer belirterek fonksiyondan erken dönebilirsiniz, ancak çoğu fonksiyon son expression'ı örtük olarak döndürür. İşte bir değer döndüren bir fonksiyon örneği:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-21-function-return-values/src/main.rs}}
```

`five` fonksiyonunda hiç fonksiyon çağrısı, macro ya da `let` statement'ı yoktur—yalnızca tek başına `5` sayısı vardır. Bu, Rust'ta tamamen geçerli bir fonksiyondur. Fonksiyonun dönüş türünün de `-> i32` olarak belirtildiğine dikkat edin. Bu kodu çalıştırmayı deneyin; çıktı şöyle görünmelidir:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-21-function-return-values/output.txt}}
```

`five` içindeki `5`, fonksiyonun dönüş değeridir; dönüş türünün `i32` olmasının nedeni budur. Buna daha ayrıntılı bakalım. İki önemli nokta vardır: Birincisi, `let x = five();` satırı, bir değişkeni başlatmak için bir fonksiyonun dönüş değerini kullandığımızı gösterir. `five` fonksiyonu bir `5` döndürdüğünden, bu satır aşağıdakiyle aynıdır:

```rust
let x = 5;
```

İkincisi, `five` fonksiyonunun parametresi yoktur ve dönüş değerinin türünü tanımlar, ancak fonksiyonun gövdesi noktalı virgülsüz, tek başına bir `5`tir; çünkü bu, değerini döndürmek istediğimiz bir expression'dır.

Başka bir örneğe bakalım:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-22-function-parameter-and-return/src/main.rs}}
```

Bu kodu çalıştırmak `The value of x is: 6` yazdıracaktır. Ancak `x + 1` içeren satırın sonuna bir noktalı virgül koyup onu expression'dan statement'a dönüştürürsek ne olur?

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-23-statements-dont-return-values/src/main.rs}}
```

Bu kodu derlemek aşağıdaki gibi bir hataya yol açacaktır:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-23-statements-dont-return-values/output.txt}}
```

Ana hata mesajı olan `mismatched types`, bu koddaki temel sorunu ortaya koyar. `plus_one` fonksiyonunun tanımı bir `i32` döndüreceğini söyler, ancak statement'lar bir değere değerlendirilmez; bu da `()`, yani unit türüyle ifade edilir. Dolayısıyla hiçbir şey döndürülmez; bu da fonksiyon tanımıyla çelişir ve bir hatayla sonuçlanır. Bu çıktıda Rust, sorunu düzeltmeye yardımcı olabilecek bir mesaj sunar: noktalı virgülün kaldırılmasını önerir; bu da hatayı düzeltecektir.
