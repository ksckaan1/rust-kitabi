<!-- Old headings. Do not remove or links may break. -->

<a id="the-match-control-flow-operator"></a>

## `match` Kontrol Akışı Yapısı {#the-match-control-flow-construct}

Rust, `match` adında son derece güçlü bir kontrol akışı yapısına sahiptir; bu yapı
bir değeri bir dizi pattern ile karşılaştırmanıza ve ardından hangi patternin
eşleştiğine bağlı olarak kod çalıştırmanıza olanak tanır. Patternler literal
değerlerden, değişken adlarından, joker karakterlerden ve daha birçok şeyden
oluşturulabilir; [19. Bölüm][ch19-00-patterns]<!-- ignore --> tüm farklı pattern
türlerini ve ne yaptıklarını ele alır. `match`in gücü, patternlerin ifade
gücünden ve derleyicinin tüm olası durumların ele alındığını doğrulamasından
gelir.

Bir `match` ifadesini bozuk para ayırma makinesi gibi düşünün: Paralar, üzerinde
farklı boyutlarda delikler bulunan bir ray boyunca kayar ve her para, içine
sığdığı ilk delikten aşağı düşer. Aynı şekilde, değerler bir `match` içindeki her
patternin içinden geçer ve değerin "sığdığı" ilk patternde, değer çalıştırma
sırasında kullanılmak üzere ilgili kod bloğuna düşer.

Paralardan söz açılmışken, gelin bunları `match` kullanarak bir örnek olarak ele
alalım! Bilinmeyen bir ABD madeni parasını alan ve sayma makinesine benzer bir
şekilde hangi para olduğunu belirleyip değerini sent cinsinden döndüren bir
fonksiyon yazabiliriz; bu, Listeleme 6-3'te gösterilmektedir.

<Listing number="6-3" caption="Bir enum ve varyantlarını pattern olarak kullanan bir `match` ifadesi">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-03/src/main.rs:here}}
```

</Listing>

`value_in_cents` fonksiyonundaki `match`i parçalarına ayıralım. Önce `match`
anahtar kelimesini, ardından bu durumda `coin` değeri olan bir ifadeyi
listeleriz. Bu, `if` ile kullanılan koşullu bir ifadeye oldukça benzer görünür,
ancak büyük bir fark vardır: `if` ile koşulun bir Boolean değerine
değerlendirilmesi gerekirken burada herhangi bir tür olabilir. Bu örnekte
`coin`in türü, ilk satırda tanımladığımız `Coin` enumudur.

Sıradaki şey `match` kollarıdır. Bir kolun iki parçası vardır: bir pattern ve bir
miktar kod. Buradaki ilk kol, değeri `Coin::Penny` olan bir patterne ve ardından
patterni çalıştırılacak koddan ayıran `=>` operatörüne sahiptir. Bu durumda kod
yalnızca `1` değeridir. Her kol bir sonrakinden virgülle ayrılır.

`match` ifadesi çalıştırıldığında, ortaya çıkan değeri her kolun patterniyle sıraya
göre karşılaştırır. Bir pattern değerle eşleşirse, o patternle ilişkili kod
çalıştırılır. O pattern değerle eşleşmezse, tıpkı bir para ayırma makinesindeki
gibi çalıştırma bir sonraki kolla devam eder. İhtiyacımız olduğu kadar kola
sahip olabiliriz: Listeleme 6-3'te `match`imizin dört kolu vardır.

Her kolla ilişkili kod bir ifadedir ve eşleşen koldaki ifadenin ortaya çıkan
değeri, tüm `match` ifadesi için döndürülen değerdir.

Listeleme 6-3'teki gibi her kolun yalnızca bir değer döndürdüğü kısa match kolu
kodlarında genellikle süslü parantez kullanmayız. Bir match kolunda birden fazla
satır kod çalıştırmak isterseniz süslü parantez kullanmanız gerekir; bu durumda
koldan sonra gelen virgül isteğe bağlıdır. Örneğin, aşağıdaki kod metodu
`Coin::Penny` ile her çağrıldığında "Lucky penny!" yazdırır, ancak yine de
bloğun son değeri olan `1`i döndürür:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-08-match-arm-multiple-lines/src/main.rs:here}}
```

### Değerlere Bağlanan Pattern'ler {#patterns-that-bind-to-values}

match kollarının bir başka kullanışlı özelliği, pattern'e uyan değerlerin parçalarına bağlanabilmeleridir. enum varyantlarından değerleri bu şekilde çıkarabiliriz.

Örnek olarak, enum varyantlarımızdan birini içinde veri tutacak şekilde değiştirelim. 1999'dan 2008'e kadar Amerika Birleşik Devletleri, bir yüzünde 50 eyaletin her biri için farklı tasarımlar bulunan çeyreklikler bastı. Başka hiçbir madeni para eyalet tasarımı almadı, dolayısıyla bu ekstra değere yalnızca çeyreklikler sahip. Bu bilgiyi, `Quarter` varyantını içinde saklanan bir `UsState` değeri barındıracak şekilde değiştirerek `enum`'umuza ekleyebiliriz; Listing 6-4'te bunu yaptık.

<Listing number="6-4" caption="`Quarter` varyantının içinde bir `UsState` değeri de barındırdığı `Coin` enum'u">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-04/src/main.rs:here}}
```

</Listing>

Bir arkadaşımızın 50 eyalet çeyrekliğinin tamamını toplamaya çalıştığını düşünelim. Bozuk paralarımızı madeni para türüne göre ayırırken, her bir çeyreklikle ilişkili eyaletin adını da sesli olarak söyleyeceğiz; böylece arkadaşımızda olmayan bir paraysa koleksiyonuna ekleyebilir.

Bu kodun match ifadesinde, `Coin::Quarter` varyantının değerleriyle eşleşen pattern'e `state` adında bir değişken ekliyoruz. Bir `Coin::Quarter` eşleştiğinde, `state` değişkeni o çeyrekliğin eyalet değerine bağlanır. Ardından bu koldaki kodda `state`'i kullanabiliriz, şöyle ki:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-09-variable-in-pattern/src/main.rs:here}}
```

`value_in_cents(Coin::Quarter(UsState::Alaska))` çağrısı yaparsaydık, `coin` değeri `Coin::Quarter(UsState::Alaska)` olurdu. Bu değeri match kollarının her biriyle karşılaştırdığımızda, `Coin::Quarter(state)`'e gelene kadar hiçbiri eşleşmez. O noktada `state` için bağlama, `UsState::Alaska` değeri olur. Ardından bu bağlamayı `println!` ifadesinde kullanabilir ve böylece `Quarter` için `Coin` enum varyantının içindeki eyalet değerini çıkarabiliriz.

<!-- Old headings. Do not remove or links may break. -->

<a id="matching-with-optiont"></a>

### `Option<T>` `match` Deseni {#the-optiont-match-pattern}


Önceki bölümde, `Option<T>` kullanırken `Some` durumundaki iç `T` değerini almak istemiştik; `Coin` enum'unda yaptığımız gibi `Option<T>`'yi de `match` ile ele alabiliriz! Bozuk paraları karşılaştırmak yerine `Option<T>`'nin varyantlarını karşılaştıracağız, ancak `match` ifadesinin çalışma biçimi aynı kalır.

Diyelim ki bir `Option<i32>` alan ve içinde bir değer varsa o değere 1 ekleyen bir fonksiyon yazmak istiyoruz. İçinde bir değer yoksa fonksiyon `None` değerini döndürmeli ve herhangi bir işlem yapmaya çalışmamalıdır.

Bu fonksiyonu yazmak `match` sayesinde çok kolaydır ve Listing 6-5'teki gibi görünecektir.

<Listing number="6-5" caption="Bir `Option<i32>` üzerinde `match` ifadesi kullanan bir fonksiyon">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-05/src/main.rs:here}}
```

</Listing>

`plus_one` fonksiyonunun ilk çalıştırılışını daha ayrıntılı inceleyelim. `plus_one(five)` çağrısını yaptığımızda, `plus_one` gövdesindeki `x` değişkeni `Some(5)` değerine sahip olur. Ardından bunu her bir match koluyla karşılaştırırız:

```rust,ignore
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-05/src/main.rs:first_arm}}
```

`Some(5)` değeri `None` deseniyle eşleşmez, bu yüzden sonraki kola geçeriz:

```rust,ignore
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-05/src/main.rs:second_arm}}
```

`Some(5)` ile `Some(i)` eşleşir mi? Evet, eşleşir! Varyantlarımız aynıdır. `i`, `Some` içinde bulunan değere bağlanır, böylece `i` `5` değerini alır. Ardından match kolundaki kod çalıştırılır; `i`'nin değerine 1 ekleriz ve içinde toplam `6` olan yeni bir `Some` değeri oluştururuz.

Şimdi Listing 6-5'teki, `x`in `None` olduğu ikinci `plus_one` çağrısını ele alalım. `match` ifadesine girer ve ilk kolla karşılaştırırız:

```rust,ignore
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-05/src/main.rs:first_arm}}
```

Eşleşir! Eklenecek bir değer yoktur, bu nedenle program durur ve `=>` işaretinin sağ tarafındaki `None` değerini döndürür. İlk kol eşleştiği için başka hiçbir kolla karşılaştırma yapılmaz.

`match` ile enum'ları birleştirmek birçok durumda faydalıdır. Bu deseni Rust kodunda çok sık görürsünüz: bir enum üzerinde `match` yapmak, içindeki veriye bir değişken bağlamak ve ardından buna dayalı olarak kod çalıştırmak. Başta biraz zorlayıcıdır, ancak alıştığınızda tüm dillerde buna sahip olmak istersiniz. Sürekli olarak kullanıcıların gözdesidir.

### match İfadeleri Kapsayıcıdır {#matches-are-exhaustive}

`match` ile ilgili tartışmamız gereken bir başka yön daha var: Kolların pattern'leri tüm olasılıkları kapsamalıdır. Bir hatası olan ve derlenmeyecek olan `plus_one` fonksiyonumuzun şu sürümünü ele alalım:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-10-non-exhaustive-match/src/main.rs:here}}
```

`None` durumunu ele almadık, dolayısıyla bu kod bir hataya yol açacaktır. Neyse ki bu, Rust'ın nasıl yakalayacağını bildiği bir hatadır. Bu kodu derlemeye çalışırsak şu hatayı alırız:

```console
{{#include ../listings/ch06-enums-and-pattern-matching/no-listing-10-non-exhaustive-match/output.txt}}
```

Rust, olası her durumu kapsamadığımızı bilir ve hatta hangi pattern'i unuttuğumuzu bile bilir! Rust'taki match ifadeleri _kapsayıcıdır_: Kodun geçerli olabilmesi için son olasılığa kadar her durumu kapsamalıyız. Özellikle `Option<T>` durumunda, Rust `None` durumunu açıkça ele almayı unutmamızı engellediğinde, bir değerimiz olduğunu varsaymamıza karşı bizi korur; oysa null olabilir; böylece daha önce tartışılan milyar dolarlık hatayı olanaksız hale getirir.

### Her Şeyi Yakalayan Desenler ve `_` Yer Tutucusu {#catch-all-patterns-and-the-_-placeholder}

Enum’ları kullanarak birkaç belirli değer için özel eylemler gerçekleştirebilir, ancak diğer tüm değerler için tek bir varsayılan eylem uygulayabiliriz. Bir zar atışında 3 atarsanız oyuncunuzun hareket etmediği, bunun yerine şık yeni bir şapka aldığı bir oyun uyguladığımızı düşünün. 7 atarsanız oyuncunuz şık bir şapkasını kaybeder. Diğer tüm değerlerde oyuncunuz oyun tahtasında o sayı kadar ilerler. İşte bu mantığı uygulayan bir `match`; zar atışının sonucu rastgele bir değer yerine sabit kodlanmış ve diğer tüm mantık, gerçekten uygulamak bu örneğin kapsamı dışında olduğundan gövdeleri olmayan fonksiyonlarla temsil edilmiştir:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-15-binding-catchall/src/main.rs:here}}
```

İlk iki kol için desenler `3` ve `7` sabit değerleridir. Diğer tüm olası değerleri kapsayan son kol için desen, `other` adını vermeyi seçtiğimiz değişkendir. `other` kolu için çalışan kod, bu değişkeni `move_player` fonksiyonuna geçirerek kullanır.

Bu kod, bir `u8` değerinin sahip olabileceği tüm olası değerleri listelememiş olsak da derlenir; çünkü son desen, özellikle listelenmemiş tüm değerlerle eşleşecektir. Bu her şeyi yakalayan desen, `match` ifadesinin tüm durumları kapsaması gereksinimini karşılar. Desenler sırayla değerlendirildiği için her şeyi yakalayan kolu en sona koymamız gerektiğine dikkat edin. Her şeyi yakalayan kolu daha önce koysaydık diğer kollar asla çalışmazdı; dolayısıyla her şeyi yakalayan bir koldan sonra kollar eklersek Rust bizi uyarır!

Rust ayrıca, her şeyi yakalayan bir desen istediğimizde ancak yakaladığı değeri _kullanmak_ istemediğimizde kullanabileceğimiz bir desene de sahiptir: `_`, herhangi bir değerle eşleşen ve o değere bağlanmayan özel bir desendir. Bu, Rust’a değeri kullanmayacağımızı söyler; böylece Rust kullanılmayan bir değişken konusunda bizi uyarmaz.

Oyunun kurallarını değiştirelim: Artık 3 veya 7 dışında bir şey atarsanız yeniden zar atmalısınız. Artık yakalanan değeri kullanmamıza gerek yok, bu yüzden kodu `other` adlı değişken yerine `_` kullanacak şekilde değiştirebiliriz:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-16-underscore-catchall/src/main.rs:here}}
```

Bu örnek de tüm durumları kapsama gereksinimini karşılar; çünkü son kolda diğer tüm değerleri açıkça yok sayıyoruz; hiçbir şeyi unutmadık.

Son olarak, oyunun kurallarını bir kez daha değiştirelim; öyle ki 3 veya 7 dışında bir şey atarsanız sıranızda başka hiçbir şey olmasın. Bunu, `_` koluyla birlikte gelen kod olarak unit değerini ([“Tuple Türü”][tuples]<!-- ignore --> bölümünde bahsettiğimiz boş tuple türü) kullanarak ifade edebiliriz:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-17-underscore-unit/src/main.rs:here}}
```

Burada Rust’a, önceki bir koldaki desenle eşleşmeyen başka hiçbir değeri kullanmayacağımızı ve bu durumda herhangi bir kod çalıştırmak istemediğimizi açıkça söylüyoruz.

Desenler ve eşleştirme hakkında daha fazlasını [19. Bölüm][ch19-00-patterns]<!-- ignore -->de ele alacağız. Şimdilik, `match` ifadesinin biraz hantal kaldığı durumlarda yararlı olabilecek `if let` sözdizimine geçiyoruz.

[tuples]: ch03-02-data-types.html#the-tuple-type
[ch19-00-patterns]: ch19-00-patterns.html
