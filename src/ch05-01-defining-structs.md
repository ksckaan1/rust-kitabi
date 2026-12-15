## Struct Tanımlama ve Örnek Oluşturma {#defining-and-instantiating-structs}

Struct'lar, [“Tuple Türü”][tuples]<!--
ignore --> bölümünde ele alınan tuple'lara benzer; her ikisi de birden fazla ilişkili değeri barındırır. Tuple'lar gibi, bir struct'ın parçaları da farklı türlerde olabilir. Tuple'lardan farklı olarak, bir struct'ta her veri parçasını adlandırırsınız, böylece değerlerin ne anlama geldiği açık olur. Bu adları eklemek, struct'ları tuple'lardan daha esnek hale getirir: Bir örneğin değerlerini belirtmek veya bunlara erişmek için verinin sırasına güvenmek zorunda kalmazsınız.

Bir struct tanımlamak için `struct` anahtar kelimesini girer ve tüm struct'ı adlandırırız. Bir struct'ın adı, birlikte gruplanan veri parçalarının önemini açıklamalıdır. Ardından, küme parantezleri içinde, _field_ adını verdiğimiz veri parçalarının adlarını ve türlerini tanımlarız. Örneğin, Listing 5-1 bir kullanıcı hesabıyla ilgili bilgileri saklayan bir struct gösterir.

<Listing number="5-1" file-name="src/main.rs" caption="Bir `User` struct tanımı">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-01/src/main.rs:here}}
```

</Listing>

Bir struct'ı tanımladıktan sonra kullanmak için, her field'a somut değerler belirterek o struct'ın bir _örneğini_ oluştururuz. Bir örnek oluştururken struct'ın adını belirtir, ardından _`key: value`_ çiftlerini içeren küme parantezlerini ekleriz; burada anahtarlar field'ların adları, değerler ise o field'larda saklamak istediğimiz verilerdir. Field'ları struct içinde bildirdiğimiz sırayla belirtmek zorunda değiliz. Başka bir deyişle, struct tanımı tür için genel bir şablon gibidir; örnekler ise bu şablonu belirli verilerle doldurarak türün değerlerini oluşturur. Örneğin, Listing 5-2'de gösterildiği gibi belirli bir kullanıcıyı bildirebiliriz.

<Listing number="5-2" file-name="src/main.rs" caption="`User` struct'ının bir örneğini oluşturma">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-02/src/main.rs:here}}
```

</Listing>

Bir struct'tan belirli bir değer almak için nokta gösterimini kullanırız. Örneğin, bu kullanıcının e-posta adresine erişmek için `user1.email` ifadesini kullanırız. Örnek mutable ise, nokta gösterimini kullanıp belirli bir field'a atama yaparak bir değeri değiştirebiliriz. Listing 5-3, mutable bir `User` örneğinin `email` field'ındaki değeri nasıl değiştireceğinizi gösterir.

<Listing number="5-3" file-name="src/main.rs" caption="Bir `User` örneğinin `email` field'ındaki değeri değiştirme">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-03/src/main.rs:here}}
```

</Listing>

Örneğin tamamının mutable olması gerektiğini unutmayın; Rust yalnızca belirli field'ları mutable olarak işaretlememize izin vermez. Herhangi bir ifadede olduğu gibi, struct'ın yeni bir örneğini fonksiyon gövdesindeki son ifade olarak oluşturup o yeni örneği dolaylı olarak döndürebiliriz.

Listing 5-4, verilen email ve kullanıcı adıyla bir `User` örneği döndüren bir `build_user` fonksiyonunu gösterir. `active` field'ı `true` değerini alır ve `sign_in_count` değeri `1` olur.

<Listing number="5-4" file-name="src/main.rs" caption="Bir email ve kullanıcı adı alıp bir `User` örneği döndüren `build_user` fonksiyonu">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-04/src/main.rs:here}}
```

</Listing>

Fonksiyon parametrelerini struct field'larıyla aynı adla adlandırmak mantıklıdır, ancak `email` ve `username` field adlarını ve değişkenlerini tekrar etmek biraz sıkıcıdır. Struct'ın daha fazla field'ı olsaydı, her adı tekrar etmek daha da can sıkıcı olurdu. Neyse ki kullanışlı bir kısayol var!

<!-- Old headings. Do not remove or links may break. -->

<a id="using-the-field-init-shorthand-when-variables-and-fields-have-the-same-name"></a>

### Field Init Kısayolunu Kullanma {#using-the-field-init-shorthand}

Listing 5-4'te parametre adları ve struct alan adları tamamen aynı olduğundan, `build_user` fonksiyonunu `username` ve `email` tekrarı olmadan tamamen aynı şekilde çalışacak biçimde yeniden yazmak için _field init shorthand_ sözdizimini kullanabiliriz; Listing 5-5'te gösterildiği gibi.

<Listing number="5-5" file-name="src/main.rs" caption="`username` ve `email` parametreleri struct alanlarıyla aynı ada sahip olduğundan field init shorthand kullanan bir `build_user` fonksiyonu">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-05/src/main.rs:here}}
```

</Listing>

Burada, `email` adında bir alana sahip olan `User` struct'ının yeni bir örneğini oluşturuyoruz. `email` alanının değerini `build_user` fonksiyonunun `email` parametresindeki değere ayarlamak istiyoruz. `email` alanı ile `email` parametresi aynı ada sahip olduğundan, `email: email` yerine yalnızca `email` yazmamız yeterli.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-instances-from-other-instances-with-struct-update-syntax"></a>

### Struct Güncelleme Sözdizimiyle Örnek Oluşturma {#creating-instances-with-struct-update-syntax}

Aynı türden başka bir örneğin değerlerinin çoğunu içeren, ancak bazılarını
değiştiren yeni bir struct örneği oluşturmak çoğu zaman yararlıdır. Bunu struct
güncelleme sözdizimini kullanarak yapabilirsiniz.

Önce, Listing 5-6'da `user2` içinde yeni bir `User` örneğini güncelleme
sözdizimi olmadan, normal yolla nasıl oluşturacağımızı gösteriyoruz. `email`
için yeni bir değer belirliyoruz, ancak bunun dışında Listing 5-2'de
oluşturduğumuz `user1` içindeki aynı değerleri kullanıyoruz.

<Listing number="5-6" file-name="src/main.rs" caption="`user1` içindeki değerlerin biri hariç tümünü kullanarak yeni bir `User` örneği oluşturma">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-06/src/main.rs:here}}
```

</Listing>

Struct güncelleme sözdizimini kullanarak aynı etkiyi Listing 5-7'de gösterildiği
gibi daha az kodla elde edebiliriz. `..` sözdizimi, açıkça ayarlanmamış kalan
alanların verilen örnekteki alanlarla aynı değere sahip olması gerektiğini
belirtir.

<Listing number="5-7" file-name="src/main.rs" caption="Bir `User` örneği için yeni bir `email` değeri ayarlamak, ancak kalan değerleri `user1` içinden kullanmak üzere struct güncelleme sözdizimini kullanma">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-07/src/main.rs:here}}
```

</Listing>

Listing 5-7'deki kod ayrıca `user2` içinde, `email` için farklı bir değere
sahip olan ancak `username`, `active` ve `sign_in_count` alanları için
`user1` içindeki aynı değerlere sahip bir örnek oluşturur. Kalan tüm alanların
değerlerini `user1` içindeki karşılık gelen alanlardan alması gerektiğini
belirtmek için `..user1` en sonda gelmelidir; ancak struct tanımındaki alanların
sırasından bağımsız olarak, istediğimiz kadar çok alan için değer
belirleyebiliriz.

Struct güncelleme sözdiziminin bir atama gibi `=` kullandığını unutmayın;
bunun nedeni, [“Değişkenlerin ve Verilerin Move ile Etkileşimi”][move]<!-- ignore -->
bölümünde gördüğümüz gibi veriyi taşımasıdır. Bu örnekte, `user2`'yi
oluşturduktan sonra artık `user1`'i kullanamayız, çünkü `user1`'in `username`
alanındaki `String`, `user2`'ye taşınmıştır. `user2`'ye hem `email` hem de
`username` için yeni `String` değerleri verseydik ve böylece `user1`'den yalnızca
`active` ve `sign_in_count` değerlerini kullansaydık, `user2`'yi oluşturduktan
sonra `user1` hâlâ geçerli olurdu. Hem `active` hem de `sign_in_count`, `Copy`
trait'ini implemente eden türlerdir, dolayısıyla [“Yalnızca Stack Verisi:
Copy”][copy]<!-- ignore --> bölümünde ele aldığımız davranış geçerli olurdu. Bu
örnekte `user1.email`'i de kullanabiliriz, çünkü değeri `user1`'den dışarı
taşınmamıştır.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-tuple-structs-without-named-fields-to-create-different-types"></a>

### Tuple Struct'lar ile Farklı Türler Oluşturma {#creating-different-types-with-tuple-structs}

Rust ayrıca tuple'lara benzeyen struct'ları da destekler; bunlara _tuple struct_ adı verilir. Tuple struct'lar, struct adının sağladığı ek anlamı taşır ancak alanlarıyla ilişkili adlara sahip değildir; bunun yerine yalnızca alanların türlerine sahiptir. Tuple struct'lar, tüm tuple'a bir ad vermek ve bu tuple'ı diğer tuple'lardan farklı bir tür yapmak istediğinizde ve normal bir struct'taki gibi her alanı adlandırmak gereksiz yere uzun ya da tekrarlı olacaksa kullanışlıdır.

Bir tuple struct tanımlamak için `struct` anahtar kelimesi ve struct adıyla başlayın, ardından tuple içindeki türleri yazın. Örneğin, burada `Color` ve `Point` adında iki tuple struct tanımlayıp kullanıyoruz:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-01-tuple-structs/src/main.rs}}
```

</Listing>

`black` ve `origin` değerlerinin farklı türler olduğuna dikkat edin; çünkü bunlar farklı tuple struct'ların örnekleridir. Tanımladığınız her struct, içindeki alanlar aynı türlere sahip olsa bile kendi türüdür. Örneğin, `Color` türünde bir parametre alan bir fonksiyon, her iki tür de üç adet `i32` değerinden oluşsa bile bir `Point`'i argüman olarak alamaz. Bunun dışında tuple struct örnekleri, tek tek parçalarına ayrıştırılabildikleri ve bir değere erişmek için `.` ve indeks kullanılabildiği için tuple'lara benzer. Tuple'lardan farklı olarak tuple struct'lar, ayrıştırma yaparken struct'ın türünü adlandırmanızı gerektirir. Örneğin, `origin` point'indeki değerleri `x`, `y` ve `z` adlı değişkenlere ayrıştırmak için `let Point(x, y, z) = origin;` yazardık.

<!-- Old headings. Do not remove or links may break. -->

<a id="unit-like-structs-without-any-fields"></a>

### Unit-Like Struct Tanımlama {#defining-unit-like-structs}

Hiç alanı olmayan struct'lar da tanımlayabilirsiniz! Bunlara _unit-like struct_ denir, çünkü [“Tuple Türü”][tuples]<!-- ignore --> bölümünde bahsettiğimiz `()` unit türüne benzer şekilde davranırlar. Unit-like struct'lar, bir tür üzerinde bir trait uygulamanız gerektiğinde ancak türün kendisinde saklamak istediğiniz bir veri olmadığında faydalı olabilir. Trait'leri Bölüm 10'da ele alacağız. Aşağıda `AlwaysEqual` adlı bir unit struct'ı bildirme ve örnekleme örneği yer alıyor:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-04-unit-like-structs/src/main.rs}}
```

</Listing>

`AlwaysEqual`'i tanımlamak için `struct` anahtar kelimesini, istediğimiz adı ve ardından bir noktalı virgül kullanırız. Süslü parantez veya paranteze gerek yok! Ardından `AlwaysEqual`'ten bir örneği `subject` değişkeninde benzer şekilde alabiliriz: tanımladığımız adı kullanarak, herhangi bir süslü parantez veya parantez olmadan. Farz edin ki ileride bu tür için bir davranış uygulayacağız; öyle ki `AlwaysEqual`'in her örneği, başka herhangi bir türün her örneğine her zaman eşit olsun, belki de test amacıyla bilinen bir sonuç elde etmek için. Bu davranışı uygulamak için herhangi bir veriye ihtiyacımız olmazdı! Bölüm 10'da trait'lerin nasıl tanımlanacağını ve unit-like struct'lar dahil herhangi bir tür üzerinde nasıl uygulanacağını göreceksiniz.

> ### Struct Verisinin Sahipliği {#ownership-of-struct-data}
>
> Listing 5-1'deki `User` struct tanımında, `&str` string slice türü yerine sahiplenilen `String` türünü kullandık. Bu bilinçli bir tercihtir, çünkü bu struct'ın her örneğinin tüm verisine sahip olmasını ve bu verinin struct'ın tamamı geçerli olduğu sürece geçerli olmasını istiyoruz.
>
> Struct'ların, başka bir şeye ait verilere referans saklaması da mümkündür, ancak bunu yapmak _lifetime_'ların kullanımını gerektirir; bu, Bölüm 10'da ele alacağımız bir Rust özelliğidir. Lifetime'lar, bir struct tarafından referans verilen verinin, struct geçerli olduğu sürece geçerli olmasını sağlar. Diyelim ki lifetime'ları belirtmeden bir struct'ta referans saklamayı deniyorsunuz, aşağıdaki *src/main.rs* örneğindeki gibi; bu çalışmayacaktır:
>
> <Listing file-name="src/main.rs">
>
> <!-- CAN'T EXTRACT SEE https://github.com/rust-lang/mdBook/issues/1127 -->
>
> ```rust,ignore,does_not_compile
> struct User {
>     active: bool,
>     username: &str,
>     email: &str,
>     sign_in_count: u64,
> }
>
> fn main() {
>     let user1 = User {
>         active: true,
>         username: "someusername123",
>         email: "someone@example.com",
>         sign_in_count: 1,
>     };
> }
> ```
>
> </Listing>
>
> Derleyici, lifetime belirteçlerine ihtiyaç duyduğunu bildirerek şikâyet edecektir:
>
> ```console
> $ cargo run
>    Compiling structs v0.1.0 (file:///projects/structs)
> error[E0106]: missing lifetime specifier
>  --> src/main.rs:3:15
>   |
> 3 |     username: &str,
>   |               ^ expected named lifetime parameter
>   |
> help: consider introducing a named lifetime parameter
>   |
> 1 ~ struct User<'a> {
> 2 |     active: bool,
> 3 ~     username: &'a str,
>   |
>
> error[E0106]: missing lifetime specifier
>  --> src/main.rs:4:12
>   |
> 4 |     email: &str,
>   |            ^ expected named lifetime parameter
>   |
> help: consider introducing a named lifetime parameter
>   |
> 1 ~ struct User<'a> {
> 2 |     active: bool,
> 3 |     username: &str,
> 4 ~     email: &'a str,
>   |
>
> For more information about this error, try `rustc --explain E0106`.
> error: could not compile `structs` (bin "structs") due to 2 previous errors
> ```
>
> Bölüm 10'da, struct'larda referans saklayabilmeniz için bu hataların nasıl düzeltileceğini ele alacağız; ancak şimdilik bu tür hataları `&str` gibi referanslar yerine `String` gibi sahiplenilen türleri kullanarak düzelteceğiz.

<!-- manual-regeneration
for the error above
after running update-rustc.sh:
pbcopy < listings/ch05-using-structs-to-structure-related-data/no-listing-02-reference-in-struct/output.txt
paste above
add `> ` before every line -->

[tuples]: ch03-02-data-types.html#the-tuple-type
[move]: ch04-01-what-is-ownership.html#variables-and-data-interacting-with-move
[copy]: ch04-01-what-is-ownership.html#stack-only-data-copy
