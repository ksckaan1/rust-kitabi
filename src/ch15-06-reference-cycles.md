## Reference Cycle'lar Bellek Sızıntısına Yol Açabilir {#reference-cycles-can-leak-memory}

Rust'ın bellek güvenliği garantileri, hiç temizlenmeyen belleği yanlışlıkla oluşturmayı zorlaştırır, ancak imkânsız kılmaz (buna _bellek sızıntısı_ denir). Bellek sızıntılarını tamamen önlemek Rust'ın garantilerinden biri değildir; yani Rust'ta bellek sızıntıları bellek güvenlidir. `Rc<T>` ve `RefCell<T>` kullanarak Rust'ın bellek sızıntılarına izin verdiğini görebiliriz: öğelerin birbirine bir döngü içinde referans verdiği reference'lar oluşturmak mümkündür. Bu, bellek sızıntıları oluşturur çünkü döngüdeki her öğenin reference count'u asla 0'a ulaşmaz ve değerler asla drop edilmez.

### Reference Cycle Oluşturma {#creating-a-reference-cycle}

Bir reference cycle'ın nasıl oluşabileceğine ve nasıl önleneceğine, Listing 15-25'teki `List` enum tanımı ve bir `tail` method'uyla başlayarak bakalım.

<Listing number="15-25" file-name="src/main.rs" caption="`RefCell<T>` tutan bir cons list tanımı; böylece bir `Cons` variant'ının neye referans verdiğini değiştirebiliriz">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-25/src/main.rs:here}}
```

</Listing>

Listing 15-5'teki `List` tanımının başka bir varyasyonunu kullanıyoruz. `Cons` variant'ındaki ikinci öğe artık `RefCell<Rc<List>>`; bu, Listing 15-24'te yaptığımız gibi `i32` değerini değiştirme yeteneğine sahip olmak yerine, bir `Cons` variant'ının işaret ettiği `List` değerini değiştirmek istediğimiz anlamına gelir. Ayrıca, bir `Cons` variant'ımız varsa ikinci öğeye erişmeyi kolaylaştırmak için bir `tail` method'u ekliyoruz.

Listing 15-26'da, Listing 15-25'teki tanımları kullanan bir `main` fonksiyonu ekliyoruz. Bu kod, `a` içinde bir list ve `a` içindeki list'e işaret eden `b` içinde bir list oluşturur. Ardından, bir reference cycle oluşturarak `a` içindeki list'i `b`'a işaret edecek şekilde değiştirir. Bu süreçte çeşitli noktalarda reference count'ların ne olduğunu göstermek için yol boyunca `println!` statement vardır.

<Listing number="15-26" file-name="src/main.rs" caption="Birbirine işaret eden iki `List` değerinden oluşan bir reference cycle oluşturma">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-26/src/main.rs:here}}
```

</Listing>

`5, Nil` başlangıç listesiyle, `a` değişkeninde bir `List` değeri tutan bir `Rc<List>` instance'ı oluşturuyoruz. Ardından, `10` değerini içeren ve `a` içindeki list'e işaret eden `b` değişkeninde başka bir `List` değeri tutan bir `Rc<List>` instance'ı oluşturuyoruz.

`Nil` yerine `b`'a işaret etmesi için `a`'i değiştiriyoruz ve böylece bir döngü oluşturuyoruz. Bunu, `a` içindeki `RefCell<Rc<List>>`'e bir reference almak için `tail` method'unu kullanarak yapıyoruz; bu reference'ı `link` değişkenine koyuyoruz. Ardından, içindeki değeri bir `Nil` değeri tutan `Rc<List>`'tan `b` içindeki `Rc<List>`'a değiştirmek için `RefCell<Rc<List>>` üzerinde `borrow_mut` method'unu kullanıyoruz.

Bu kodu çalıştırdığımızda, son `println!`'ü şimdilik yorum satırı halinde bırakırsak şu çıktıyı alırız:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-26/output.txt}}
```

`a` içindeki list'i `b`'a işaret edecek şekilde değiştirdikten sonra hem `a` hem de `b` içindeki `Rc<List>` instance'larının reference count'u 2'dir. `main` sonunda Rust, `b` değişkenini drop eder; bu da `b` `Rc<List>` instance'ının reference count'unu 2'den 1'e düşürür. `Rc<List>` tarafından heap'te tutulan bellek bu noktada drop edilmez çünkü reference count'u 0 değil 1'dir. Ardından Rust, `a` değişkenini drop eder; bu da `a` `Rc<List>` instance'ının reference count'unu yine 2'den 1'e düşürür. Bu instance'ın belleği de drop edilemez çünkü diğer `Rc<List>` instance'ı hâlâ ona referans veriyor. List'e ayrılan bellek sonsuza dek toplanmadan kalacaktır. Bu reference cycle'ı görselleştirmek için Şekil 15-4'teki diyagramı oluşturduk.

<img alt="İçinde 5 tamsayısını barındıran bir dikdörtgene işaret eden 'a' etiketli bir dikdörtgen. İçinde 10 tamsayısını barındıran bir dikdörtgene işaret eden 'b' etiketli bir dikdörtgen. 5'i içeren dikdörtgen 10'u içeren dikdörtgene işaret eder ve 10'u içeren dikdörtgen de 5'i içeren dikdörtgene geri işaret ederek bir döngü oluşturur." src="img/trpl15-04.svg" class="center" />

<span class="caption">Şekil 15-4: Birbirine işaret eden `a` ve `b` list'lerinden oluşan bir reference cycle</span>

Son `println!` ifadesini yorumdan çıkarıp programı çalıştırırsanız Rust, bu döngüyü `a`'ün `b`'e, onun da `a`'ya işaret etmesi ve bu şekilde devam etmesiyle stack taşana kadar yazdırmaya çalışacaktır.

Gerçek dünyadaki bir programla karşılaştırıldığında, bu örnekte bir reference cycle oluşturmanın sonuçları çok da vahim değildir: Reference cycle'ı oluşturduktan hemen sonra program sona erer. Ancak daha karmaşık bir program bir döngü içinde çok fazla bellek ayırır ve bunu uzun süre elinde tutarsa, program ihtiyaç duyduğundan daha fazla bellek kullanır ve sistemi zorlayarak kullanılabilir belleğin tükenmesine neden olabilir.

Reference cycle oluşturmak kolay değildir, ancak imkânsız da değildir. `Rc<T>` değerleri veya interior mutability ve reference counting içeren türlerin benzer iç içe kombinasyonlarını içeren `RefCell<T>` değerleriniz varsa, döngüler oluşturmadığınızdan emin olmalısınız; bunları yakalaması için Rust'a güvenemezsiniz. Bir reference cycle oluşturmak, otomatik testler, code review'lar ve diğer yazılım geliştirme uygulamalarıyla en aza indirmeniz gereken bir mantık hatası olur.

Reference cycle'lardan kaçınmak için başka bir çözüm, bazı reference'ların sahipliği ifade etmesi ve bazılarının etmemesi için veri yapılarınızı yeniden düzenlemektir. Sonuç olarak, bazı sahiplik ilişkileri ve bazı sahiplik dışı ilişkilerden oluşan döngüleriniz olabilir ve bir değerin drop edilip edilemeyeceğini yalnızca sahiplik ilişkileri etkiler. Listing 15-25'te, `Cons` variant'larının her zaman kendi list'lerine sahip olmasını istiyoruz, bu nedenle veri yapısını yeniden düzenlemek mümkün değildir. Sahiplik dışı ilişkilerin reference cycle'ları önlemek için ne zaman uygun bir yol olduğunu görmek üzere, parent node'lar ve child node'lardan oluşan graph'lar kullanan bir örneğe bakalım.

<!-- Old headings. Do not remove or links may break. -->

<a id="preventing-reference-cycles-turning-an-rct-into-a-weakt"></a>

### `Weak<T>` Kullanarak Reference Cycle'ları Önleme {#preventing-reference-cycles-using-weakt}

Şimdiye kadar, `Rc::clone` çağrısının bir `Rc<T>` örneğinin `strong_count` değerini artırdığını ve bir `Rc<T>` örneğinin yalnızca `strong_count` değeri 0 olduğunda temizlendiğini göstermiştik. Ayrıca `Rc::downgrade` çağırarak ve `Rc<T>` değerine bir reference geçirerek bir `Rc<T>` örneği içindeki değere weak reference oluşturabilirsiniz. *Strong reference*'lar, bir `Rc<T>` örneğinin sahipliğini paylaşmanın yoludur. *Weak reference*'lar bir sahiplik ilişkisi ifade etmez ve sayıları bir `Rc<T>` örneğinin ne zaman temizleneceğini etkilemez. Bir reference cycle'a neden olmazlar; çünkü bazı weak reference'ları içeren herhangi bir döngü, ilgili değerlerin strong reference sayısı 0 olduğunda kırılır.

`Rc::downgrade` çağırdığınızda `Weak<T>` türünde bir smart pointer elde edersiniz. `Rc<T>` örneğindeki `strong_count` değerini 1 artırmak yerine, `Rc::downgrade` çağrısı `weak_count` değerini 1 artırır. `Rc<T>` türü, `strong_count` türüne benzer şekilde kaç tane `Weak<T>` reference bulunduğunu izlemek için `weak_count` kullanır. Fark, `Rc<T>` örneğinin temizlenmesi için `weak_count` değerinin 0 olması gerekmediğidir.

`Weak<T>` değerinin reference ettiği değer drop edilmiş olabileceğinden, bir `Weak<T>` değerinin işaret ettiği değerle herhangi bir şey yapmak için değerin hâlâ var olduğundan emin olmalısınız. Bunu, bir `Weak<T>` örneği üzerinde `Option<Rc<T>>` döndürecek olan `upgrade` metodunu çağırarak yapın. `Rc<T>` değeri henüz drop edilmediyse `Some` sonucunu, `Rc<T>` değeri drop edildiyse `None` sonucunu alırsınız. `upgrade` bir `Option<Rc<T>>` döndürdüğü için Rust, `Some` durumunun ve `None` durumunun ele alınmasını sağlar ve geçersiz bir pointer oluşmaz.

Örnek olarak, öğeleri yalnızca bir sonraki öğeyi bilen bir liste kullanmak yerine, öğeleri hem alt öğelerini _hem de_ üst öğelerini bilen bir ağaç oluşturacağız.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-a-tree-data-structure-a-node-with-child-nodes"></a>

#### Ağaç Veri Yapısı Oluşturma {#creating-a-tree-data-structure}

Başlamak için, alt düğümlerinden haberdar olan düğümlerden oluşan bir ağaç kuracağız.
Kendi `i32` değerinin yanı sıra alt `Node` değerlerine reference'lar da tutan
`Node` adlı bir struct oluşturacağız:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-27/src/main.rs:here}}
```

Bir `Node`'ün alt düğümlerine sahip olmasını ve bu sahipliği
değişkenlerle paylaşarak ağaçtaki her `Node`'e doğrudan erişebilmeyi istiyoruz. Bunu yapmak için
`Vec<T>` öğelerini `Rc<Node>` türünde değerler olarak tanımlıyoruz. Ayrıca
hangi düğümlerin başka bir düğümün alt düğümü olduğunu değiştirebilmek istiyoruz, bu yüzden
`children` içinde `Vec<Rc<Node>>` etrafında bir `RefCell<T>` bulunduruyoruz.

Ardından struct tanımımızı kullanarak `3` değerine sahip ve hiç alt düğümü
olmayan `leaf` adlı bir `Node` örneği ile `5` değerine sahip ve
alt düğümlerinden biri `leaf` olan `branch` adlı başka bir örnek oluşturacağız;
Listing 15-27'de gösterildiği gibi.

<Listing number="15-27" file-name="src/main.rs" caption="Alt düğümü olmayan bir `leaf` düğümü ile alt düğümlerinden biri `leaf` olan bir `branch` düğümü oluşturma">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-27/src/main.rs:there}}
```

</Listing>

`leaf` içindeki `Rc<Node>`'ü klonluyor ve bunu `branch` içinde saklıyoruz;
bu, `leaf` içindeki `Node`'nin artık iki sahibi olduğu anlamına gelir:
`leaf` ve `branch`. `branch.children` üzerinden `branch`'dan `leaf`'ye ulaşabiliriz,
ancak `leaf`'dan `branch`'a ulaşmanın bir yolu yoktur. Bunun nedeni
`leaf`'ün `branch`'a dair bir reference'ı olmaması ve aralarında bir ilişki
olduğunu bilmemesidir. `leaf`'ün `branch`'ün kendi üst düğümü olduğunu
bilmesini istiyoruz. Bunu sırada yapacağız.

#### Bir Çocuktan Ebeveyne Referans Ekleme {#adding-a-reference-from-a-child-to-its-parent}

Çocuk düğümün ebeveyninden haberdar olmasını sağlamak için `Node` struct tanımımıza bir `parent` alanı eklememiz gerekir. Sorun, `parent`'nin türünün ne olması gerektiğine karar vermekte. Bir `Rc<T>` içeremeyeceğini biliyoruz, çünkü bu, `leaf.parent`'ün `branch`'i işaret ettiği ve `branch.children`'nın `leaf`'yi işaret ettiği bir referans döngüsü yaratır ve bu da onların `strong_count` değerlerinin asla 0 olmamasına neden olur.

İlişkileri başka bir açıdan düşündüğümüzde, bir ebeveyn düğüm çocuklarına sahip olmalıdır: Bir ebeveyn düğüm drop edilirse çocuk düğümleri de drop edilmelidir. Ancak bir çocuk ebeveynine sahip olmamalıdır: Bir çocuk düğümü drop edersek ebeveyn hâlâ var olmalıdır. Bu durum weak reference'lar için biçilmiş kaftandır!

Dolayısıyla `Rc<T>` yerine, `parent`'nin türünün `Weak<T>` kullanmasını sağlayacağız, özellikle de bir `RefCell<Weak<Node>>`. Artık `Node` struct tanımımız şöyle görünüyor:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-28/src/main.rs:here}}
```

Bir düğüm ebeveyn düğümüne başvurabilecek ama ebeveynine sahip olmayacaktır. Listing 15-28'de, `leaf` düğümünün ebeveyni `branch`'ya başvurabilmesi için `main`'ü bu yeni tanımı kullanacak şekilde güncelliyoruz.

<Listing number="15-28" file-name="src/main.rs" caption="Ebeveyn düğümü `branch`'ye weak reference içeren bir `leaf` düğümü">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-28/src/main.rs:there}}
```

</Listing>

`leaf` düğümünü oluşturmak, `parent` alanı hariç Listing 15-27'ye benzer: `leaf` bir ebeveyn olmadan başlar, bu yüzden yeni ve boş bir `Weak<Node>` referans örneği oluştururuz.

Bu noktada, `upgrade` metodunu kullanarak `leaf`'nin ebeveynine bir referans almaya çalıştığımızda, bir `None` değeri elde ederiz. Bunu ilk `println!` ifadesinin çıktısında görüyoruz:

```text
leaf parent = None
```

`branch` düğümünü oluşturduğumuzda, `branch`'nun bir ebeveyn düğümü olmadığı için `parent` alanında yeni bir `Weak<Node>` referansı da olacaktır. Hâlâ `branch`'nin çocuklarından biri olarak `leaf`'e sahibiz. `branch` içinde `Node` örneğine sahip olduğumuzda, `leaf`'i değiştirerek ona ebeveynine bir `Weak<Node>` referansı verebiliriz. `leaf`'ın `parent` alanındaki `RefCell<Weak<Node>>` üzerinde `borrow_mut` metodunu kullanırız ve ardından `branch` içindeki `Rc<Node>`'ten `branch`'e bir `Weak<Node>` referansı oluşturmak için `Rc::downgrade` fonksiyonunu kullanırız.

`leaf`'nın ebeveynini tekrar yazdırdığımızda, bu sefer `branch`'i tutan bir `Some` varyantı elde ederiz: Artık `leaf` ebeveynine erişebilir! `leaf`'yi yazdırdığımızda, Listing 15-26'daki gibi sonunda stack overflow'a yol açan döngüden de kaçınırız; `Weak<Node>` referansları `(Weak)` olarak yazdırılır:

```text
leaf parent = Some(Node { value: 5, parent: RefCell { value: (Weak) },
children: RefCell { value: [Node { value: 3, parent: RefCell { value: (Weak) },
children: RefCell { value: [] } }] } })
```

Sonsuz çıktının olmaması, bu kodun bir referans döngüsü oluşturmadığını gösterir. Bunu, `Rc::strong_count` ve `Rc::weak_count` çağırarak elde ettiğimiz değerlere bakarak da anlayabiliriz.

#### `strong_count` ve `weak_count` Değişimlerini Görselleştirme {#visualizing-changes-to-strong_count-and-weak_count}

Yeni bir iç kapsam oluşturup `branch` oluşturmayı bu kapsama taşıyarak `Rc<Node>` örneklerinin `strong_count` ve `weak_count` değerlerinin nasıl değiştiğine bakalım. Böylece `branch` oluşturulduğunda ve ardından kapsam dışına çıktığında drop edildiğinde neler olduğunu görebiliriz. Değişiklikler Listing 15-29'da gösterilmiştir.

<Listing number="15-29" file-name="src/main.rs" caption="İç bir kapsamda `branch` oluşturma ve strong ile weak reference sayımlarını inceleme">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-29/src/main.rs:here}}
```

</Listing>

`leaf` oluşturulduktan sonra, onun `Rc<Node>` değerinin strong sayımı 1 ve weak sayımı 0'dır. İç kapsamda `branch` oluşturup bunu `leaf` ile ilişkilendiririz; bu noktada sayımları yazdırdığımızda `branch` içindeki `Rc<Node>` değerinin strong sayımı 1 ve weak sayımı 1 olur (`leaf.parent`, bir `Weak<Node>` ile `branch` değerine işaret ettiği için). `leaf` içindeki sayımları yazdırdığımızda ise strong sayımının 2 olduğunu görürüz, çünkü `branch` artık `branch.children` içinde saklanan `leaf` `Rc<Node>` değerinin bir clone'una sahiptir, ancak weak sayımı hâlâ 0'dır.

İç kapsam sona erdiğinde `branch` kapsam dışına çıkar ve `Rc<Node>` değerinin strong sayımı 0'a düşer, dolayısıyla onun `Node` drop edilir. `leaf.parent` değerinden gelen 1'lik weak sayımın, `Node` değerinin drop edilip edilmemesi üzerinde hiçbir etkisi yoktur; bu yüzden herhangi bir memory leak yaşamayız!

Kapsam sona erdikten sonra `leaf` değerinin parent'ına erişmeye çalışırsak, yine `None` alırız. Programın sonunda, `leaf` içindeki `Rc<Node>` değerinin strong sayımı 1 ve weak sayımı 0'dır, çünkü `leaf` değişkeni artık yine `Rc<Node>` değerine tek referanstır.

Sayımları ve değerlerin drop edilmesini yöneten tüm mantık, `Rc<T>` ve `Weak<T>` ile bunların `Drop` trait implementasyonlarına gömülüdür. `Node` tanımında child'dan parent'a olan ilişkinin bir `Weak<T>` reference olması gerektiğini belirterek, parent node'ların child node'lara ve bunun tersinin de bir reference cycle ve memory leak'ler oluşturmadan işaret etmesini sağlayabilirsiniz.

## Özet {#summary}

Bu bölümde, normal reference'ların Rust'ın varsayılan olarak sağladığından farklı garantiler ve ödünleşimler sunmak için smart pointer'ların nasıl kullanılacağını ele aldık. `Box<T>` türü, boyutu bilinen ve heap üzerinde tahsis edilmiş veriye işaret eden bir türdür. `Rc<T>` türü, heap üzerindeki veriye yönelik reference sayısını takip eder; böylece verinin birden fazla sahibi olabilir. İç mutability özelliğine sahip `RefCell<T>` türü, değiştirilemez bir türe ihtiyaç duyduğumuz ama bu türün içindeki bir değeri değiştirmemiz gerektiğinde kullanabileceğimiz bir tür sunar; ayrıca ödünç alma kurallarını derleme zamanı yerine çalışma zamanında uygular.

Ayrıca smart pointer'ların işlevselliğinin büyük kısmını olanaklı kılan `Deref` ve `Drop` trait'lerini de tartıştık. Bellek sızıntılarına yol açabilen reference cycle'ları ve bunları `Weak<T>` kullanarak nasıl önleyebileceğinizi inceledik.

Bu bölüm ilginizi çektiyse ve kendi smart pointer'larınızı geliştirmek istiyorsanız, daha fazla yararlı bilgi için [“The Rustonomicon”][nomicon] dokümanına göz atabilirsiniz.

Sırada Rust'ta eşzamanlılık var. Hatta birkaç yeni smart pointer da öğreneceksiniz.

[nomicon]: ../nomicon/index.html
