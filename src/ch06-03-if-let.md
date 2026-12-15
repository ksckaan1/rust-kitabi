## `if let` ve `let...else` ile Kısa Kontrol Akışı {#concise-control-flow-with-if-let-and-letelse}

`if let` sözdizimi, bir desene uyan değerleri ele alırken geri kalanını yok saymanız için `if` ile `let`'i daha az ayrıntılı bir şekilde birleştirmenize olanak tanır. `config_max` değişkenindeki bir `Option<u8>` değeri üzerinden eşleştirme yapan ancak yalnızca değer `Some` varyantıysa kod çalıştırmak isteyen Listing 6-6'daki programı ele alın.

<Listing number="6-6" caption="Yalnızca değer `Some` olduğunda kod çalıştırmayı önemseyen bir `match`">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-06/src/main.rs:here}}
```

</Listing>

Değer `Some` ise, desendeki değeri `max` değişkenine bağlayarak `Some` varyantındaki değeri yazdırırız. `None` değeriyle hiçbir şey yapmak istemeyiz. `match` ifadesini doyurmak için, tek bir varyantı işledikten sonra `_ => ()` eklememiz gerekir; bu da eklenmesi can sıkıcı bir kalıp koddur.

Bunun yerine, bunu `if let` kullanarak daha kısa bir şekilde yazabiliriz. Aşağıdaki kod, Listing 6-6'daki `match` ile aynı şekilde davranır:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-12-if-let/src/main.rs:here}}
```

`if let` sözdizimi, bir desen ve eşittir işaretiyle ayrılmış bir ifade alır. `match` ile aynı şekilde çalışır; burada ifade `match`'e verilir ve desen onun ilk kolu olur. Bu durumda desen `Some(max)`'tır ve `max`, `Some` içindeki değere bağlanır. Ardından `max`'ı `if let` bloğunun gövdesinde, karşılık gelen `match` kolunda `max`'ı kullandığımız şekilde kullanabiliriz. `if let` bloğundaki kod yalnızca değer desenle eşleşirse çalışır.

`if let` kullanmak daha az yazma, daha az girinti ve daha az kalıp kod anlamına gelir. Ancak, `match`'in uyguladığı ve herhangi bir durumu ele almayı unutmadığınızdan emin olan kapsamlı denetimi kaybedersiniz. `match` ile `if let` arasında seçim yapmak, özel durumunuzda ne yaptığınıza ve kısalık kazanmanın kapsamlı denetimi kaybetmeye değer bir ödünleşim olup olmadığına bağlıdır.

Diğer bir deyişle, `if let`'i, değer bir desenle eşleştiğinde kod çalıştıran ve ardından diğer tüm değerleri yok sayan bir `match` için sözdizimsel şeker olarak düşünebilirsiniz.

`if let` ile bir `else` ekleyebiliriz. `else` ile birlikte giden kod bloğu, `if let` ve `else`'e eşdeğer olan `match` ifadesindeki `_` durumuyla birlikte gidecek kod bloğuyla aynıdır. Listing 6-4'teki `Coin` enum tanımını hatırlayın; burada `Quarter` varyantı da bir `UsState` değeri tutuyordu. Gördüğümüz quarter olmayan tüm madeni paraları sayarken aynı zamanda quarter'ların durumunu da duyurmak isteseydik, bunu aşağıdaki gibi bir `match` ifadesiyle yapabilirdik:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-13-count-and-announce-match/src/main.rs:here}}
```

Ya da aşağıdaki gibi bir `if let` ve `else` ifadesi kullanabilirdik:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-14-count-and-announce-if-let-else/src/main.rs:here}}
```

## `let...else` ile “Happy Path”te Kalmak {#staying-on-the-happy-path-with-letelse}

Yaygın kalıp, bir değer mevcut olduğunda bir miktar hesaplama yapmak, aksi takdirde varsayılan bir değer döndürmektir. `UsState` değerine sahip bozuk paralar örneğimizle devam edersek, çeyrekteki eyaletin ne kadar eski olduğuna bağlı olarak komik bir şey söylemek isteseydik, aşağıdaki gibi bir eyaletin yaşını kontrol etmek için `UsState` üzerine bir metot ekleyebilirdik:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-07/src/main.rs:state}}
```

Ardından, Listing 6-7'de olduğu gibi, bozuk para türü üzerinde eşleşme yapmak için `if let` kullanabilir ve koşulun gövdesi içinde bir `state` değişkeni tanıtabilirdik.

<Listing number="6-7" caption="Bir `if let` içine iç içe yerleştirilmiş koşullu ifadeler kullanarak bir eyaletin 1900'de var olup olmadığını kontrol etme">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-07/src/main.rs:describe}}
```

</Listing>

Bu işi görür, ancak işi `if let` ifadesinin gövdesine itmiş olur ve yapılacak iş daha karmaşıksa, üst düzey dalların tam olarak nasıl ilişkili olduğunu takip etmek zor olabilir. Ayrıca, ifadelerin bir değer ürettiği gerçeğinden yararlanarak, Listing 6-8'de olduğu gibi ya `if let`'ten `state` üretebilir ya da erken dönebiliriz. (Benzer bir şeyi bir `match` ile de yapabilirsiniz.)

<Listing number="6-8" caption="Bir değer üretmek veya erken dönmek için `if let` kullanma">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-08/src/main.rs:describe}}
```

</Listing>

Ancak bu da kendi içinde takip etmesi biraz can sıkıcıdır! `if let`'in bir dalı bir değer üretir, diğeri ise fonksiyondan tamamen döner.

Bu yaygın kalıbı ifade etmeyi daha güzel hale getirmek için Rust'ta `let...else` vardır. `let...else` sözdizimi sol tarafta bir pattern, sağ tarafta bir ifade alır; `if let`'e çok benzer, ancak bir `if` dalı yoktur, yalnızca bir `else` dalı vardır. Pattern eşleşirse, pattern'den gelen değeri dış kapsamda bağlar. Pattern eşleşmezse, program, fonksiyondan dönmesi gereken `else` koluna akar.

Listing 6-9'da, `if let` yerine `let...else` kullanıldığında Listing 6-8'in nasıl göründüğünü görebilirsiniz.

<Listing number="6-9" caption="Fonksiyon boyunca akışı netleştirmek için `let...else` kullanma">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-09/src/main.rs:describe}}
```

</Listing>

Bu şekilde, `if let`'in yaptığı gibi iki dal için önemli ölçüde farklı kontrol akışına sahip olmadan, fonksiyonun ana gövdesinde “happy path”te kaldığına dikkat edin.

Programınızda bir `match` kullanarak ifade etmek için fazla ayrıntılı olan bir mantığınız varsa, `if let` ve `let...else`'in de Rust araç kutunuzda olduğunu unutmayın.

## Özet {#summary}

Şimdi, enum'ları kullanarak bir dizi numaralandırılmış değerden biri olabilen özel türler oluşturmayı ele aldık. Standart kütüphanenin `Option<T>` türünün, tür sistemini hataları önlemek için nasıl kullanmanıza yardımcı olduğunu gösterdik. Enum değerleri içlerinde veri taşıdığında, ele almanız gereken durum sayısına bağlı olarak bu değerleri çıkarmak ve kullanmak için `match` ya da `if let` kullanabilirsiniz.

Rust programlarınız artık alanınızdaki kavramları struct ve enum kullanarak ifade edebilir. API'nizde kullanmak üzere özel türler oluşturmak tür güvenliğini sağlar: derleyici, fonksiyonlarınızın yalnızca her fonksiyonun beklediği türden değerler almasını güvence altına alır.

Kullanıcılarınıza kullanımı kolay, iyi düzenlenmiş ve yalnızca kullanıcılarınızın ihtiyaç duyacağı şeyleri açığa çıkaran bir API sunmak için şimdi Rust'ın modüllerine dönelim.
