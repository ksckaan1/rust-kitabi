# Smart Pointer'lar {#smart-pointers}

Bir pointer, bellekte bir adres içeren değişken için genel bir kavramdır. Bu adres başka bir veriye atıfta bulunur ya da onu "işaret eder". Rust'ta en yaygın pointer türü, 4. Bölüm'de öğrendiğiniz reference'tır. Reference'lar `&` simgesiyle gösterilir ve işaret ettikleri değeri ödünç alır. Veriye atıfta bulunmaktan başka özel bir yetenekleri yoktur ve ek bir maliyetleri de yoktur.

_Smart pointer_'lar ise pointer gibi davranan ama aynı zamanda ek metadata ve yeteneklere de sahip olan veri yapılarıdır. Smart pointer kavramı Rust'a özgü değildir: Smart pointer'lar C++'ta ortaya çıkmıştır ve başka dillerde de bulunur. Rust, standart kütüphanede tanımlanmış ve reference'ların sunduğundan daha fazla işlevsellik sağlayan çeşitli smart pointer'lara sahiptir. Genel kavramı keşfetmek için, bir _reference counting_ smart pointer türü de dahil olmak üzere birkaç farklı smart pointer örneğine bakacağız. Bu pointer, sahiplerin sayısını takip ederek ve hiç sahip kalmadığında veriyi temizleyerek verinin birden fazla sahibi olmasına izin verir.

Sahiplik ve ödünç alma kavramına sahip olan Rust'ta, reference'lar ile smart pointer'lar arasında ek bir fark daha vardır: Reference'lar yalnızca veriyi ödünç alırken, smart pointer'lar çoğu durumda işaret ettikleri veriye _sahiptir_.

Smart pointer'lar genellikle struct kullanılarak gerçekleştirilir. Sıradan bir struct'ın aksine, smart pointer'lar `Deref` ve `Drop` trait'lerini implement eder. `Deref` trait'i, smart pointer struct'ının bir örneğinin reference gibi davranmasını sağlar; böylece kodunuzu hem reference'larla hem de smart pointer'larla çalışacak şekilde yazabilirsiniz. `Drop` trait'i ise smart pointer'ın bir örneği kapsam dışına çıktığında çalışan kodu özelleştirmenize olanak tanır. Bu bölümde her iki trait'i de ele alacak ve smart pointer'lar için neden önemli olduklarını göstereceğiz.

Smart pointer deseni Rust'ta sıkça kullanılan genel bir tasarım deseni olduğundan, bu bölüm mevcut her smart pointer'ı kapsamayacaktır. Birçok kütüphanenin kendi smart pointer'ları vardır ve hatta kendinizinkini de yazabilirsiniz. Standart kütüphanedeki en yaygın smart pointer'ları ele alacağız:

- Heap üzerinde değer ayırmak için `Box<T>`
- Birden fazla sahipliğe olanak tanıyan reference counting türü `Rc<T>`
- `RefCell<T>` üzerinden erişilen, ödünç alma kurallarını derleme zamanı yerine çalışma zamanında zorlayan bir tür olan `Ref<T>` ve `RefMut<T>`

Ayrıca, değiştirilemez bir türün iç değeri değiştirmek için bir API sunduğu _interior mutability_ desenini de ele alacağız. Reference cycle'lardan da bahsedeceğiz: bunların belleği nasıl sızdırabildiğini ve nasıl önleneceğini göreceğiz.

Hadi başlayalım!
