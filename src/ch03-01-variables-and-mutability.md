## Değişkenler ve Değiştirilebilirlik {#variables-and-mutability}

[“Değerleri Değişkenlerle Saklamak”][storing-values-with-variables]<!-- ignore --> bölümünde belirtildiği gibi, varsayılan olarak değişkenler değiştirilemezdir. Bu, Rust'ın size sunduğu güvenlik ve kolay eşzamanlılıktan yararlanacak şekilde kod yazmanız için verdiği pek çok küçük teşvikten biridir. Yine de değişkenlerinizi değiştirilebilir yapma seçeneğiniz vardır. Gelin Rust'ın neden değiştirilemezliği tercih etmenizi teşvik ettiğini ve bazen neden bundan vazgeçmek isteyebileceğinizi inceleyelim.

Bir değişken değiştirilemez olduğunda, bir değer bir ada bağlandıktan sonra o değeri değiştiremezsiniz. Bunu göstermek için _projects_ dizininizde `cargo new variables` komutunu kullanarak _variables_ adlı yeni bir proje oluşturun.

Ardından, yeni _variables_ dizininizde _src/main.rs_ dosyasını açın ve kodunu henüz derlenmeyecek olan aşağıdaki kodla değiştirin:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-01-variables-are-immutable/src/main.rs}}
```

Programı kaydedin ve `cargo run` komutunu kullanarak çalıştırın. Aşağıdaki çıktıda gösterildiği gibi, değiştirilemezlik hatasıyla ilgili bir hata mesajı almalısınız:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-01-variables-are-immutable/output.txt}}
```

Bu örnek, derleyicinin programlarınızdaki hataları bulmanıza nasıl yardımcı olduğunu gösterir. Derleyici hataları sinir bozucu olabilir, ancak aslında yalnızca programınızın henüz istediğiniz şeyi güvenli biçimde yapmadığı anlamına gelir; iyi bir programcı olmadığınız anlamına _gelmez_! Deneyimli Rustacean'lar bile derleyici hataları alır.

Değiştirilemez `x` değişkenine ikinci bir değer atamaya çalıştığınız için `` cannot assign twice to immutable variable `x` `` hata mesajını aldınız.

Değiştirilemez olarak belirlenmiş bir değeri değiştirmeye çalıştığımızda derleme zamanı hataları almamız önemlidir, çünkü tam da bu durum hatalara yol açabilir. Kodumuzun bir kısmı bir değerin asla değişmeyeceği varsayımıyla çalışıyor ve kodumuzun başka bir kısmı da bu değeri değiştiriyorsa, kodun ilk kısmının tasarlandığı gibi çalışmaması mümkündür. Bu tür bir hatanın nedenini sonradan bulmak zor olabilir, özellikle de ikinci kod parçası değeri yalnızca _bazen_ değiştiriyorsa. Rust derleyicisi, bir değerin değişmeyeceğini belirttiğinizde gerçekten değişmeyeceğini garanti eder; böylece bunu kendiniz takip etmek zorunda kalmazsınız. Dolayısıyla kodunuz hakkında akıl yürütmek daha kolay olur.

Ancak değiştirilebilirlik çok yararlı olabilir ve kodu yazmayı daha pratik hale getirebilir. Değişkenler varsayılan olarak değiştirilemez olsa da, [2. Bölüm][storing-values-with-variables]<!-- ignore -->'de yaptığınız gibi değişken adının önüne `mut` ekleyerek onları değiştirilebilir yapabilirsiniz. `mut` eklemek ayrıca, kodun diğer kısımlarının bu değişkenin değerini değiştireceğini belirterek kodun gelecekteki okuyucularına niyetinizi de aktarır.

Örneğin, _src/main.rs_ dosyasını aşağıdaki gibi değiştirelim:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-02-adding-mut/src/main.rs}}
```

Programı şimdi çalıştırdığımızda şunu alırız:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-02-adding-mut/output.txt}}
```

`mut` kullanıldığında `x`e bağlı değeri `5`ten `6`ya değiştirmemize izin verilir. Sonuçta, değiştirilebilirlik kullanıp kullanmamaya karar vermek size bağlıdır ve o belirli durumda neyin en anlaşılır olduğunu düşündüğünüze bağlıdır.

<!-- Old headings. Do not remove or links may break. -->
<a id="constants"></a>

### Sabit Tanımlama {#declaring-constants}

Değiştirilemez değişkenler gibi, _sabitler_ de bir ada bağlanan ve değişmesine izin verilmeyen değerlerdir, ancak sabitler ile değişkenler arasında birkaç fark vardır.

İlk olarak, sabitlerle `mut` kullanmanıza izin verilmez. Sabitler yalnızca varsayılan olarak değiştirilemez değildir—her zaman değiştirilemezler. Sabitleri `let` anahtar kelimesi yerine `const` anahtar kelimesini kullanarak tanımlarsınız ve değerin türü _mutlaka_ belirtilmelidir. Türleri ve tür açıklamalarını bir sonraki bölümde, [“Veri Türleri”][data-types]<!-- ignore --> başlığı altında ele alacağız, bu yüzden şimdilik ayrıntılar için endişelenmeyin. Sadece türü her zaman belirtmeniz gerektiğini bilin.

Sabitler, global kapsam dahil olmak üzere herhangi bir kapsamda tanımlanabilir; bu da onları kodun birçok bölümünün bilmesi gereken değerler için kullanışlı kılar.

Son fark ise sabitlerin yalnızca bir sabit ifadeye ayarlanabilmesidir; yalnızca çalışma zamanında hesaplanabilecek bir değerin sonucuna değil.

İşte bir sabit tanımlama örneği:

```rust
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
```

Sabitin adı `THREE_HOURS_IN_SECONDS`'tir ve değeri, 60'ı (bir dakikadaki saniye sayısı) 60'la (bir saatteki dakika sayısı) ve 3'le (bu programda saymak istediğimiz saat sayısı) çarpmanın sonucuna ayarlanır. Rust'ın sabitler için adlandırma geleneği, sözcükler arasında alt çizgi bulunan tamamen büyük harf kullanmaktır. Derleyici, derleme zamanında sınırlı bir dizi işlemi değerlendirebilir; bu da bu sabiti 10,800 değerine ayarlamak yerine, bu değeri anlaşılması ve doğrulanması daha kolay bir şekilde yazmayı seçmemize olanak tanır. Sabit tanımlarken hangi işlemlerin kullanılabileceği hakkında daha fazla bilgi için [Rust Reference'ın sabit değerlendirme bölümüne][const-eval] bakın.

Sabitler, tanımlandıkları kapsam içinde, programın çalıştığı süre boyunca geçerlidir. Bu özellik, sabitleri, uygulama alanınızdaki, programın birden çok bölümünün bilmesi gerekebilecek değerler için kullanışlı kılar; örneğin bir oyundaki herhangi bir oyuncunun kazanmasına izin verilen en fazla puan sayısı ya da ışık hızı gibi.

Programınız genelinde kullanılan sabit kodlanmış değerleri sabit olarak adlandırmak, bu değerin anlamını kodun gelecekteki bakımcılarına aktarmada faydalıdır. Ayrıca, sabit kodlanmış değerin gelecekte güncellenmesi gerekirse kodunuzda değiştirmeniz gereken tek bir yerin olması da yardımcı olur.

### Gölgeleme {#shadowing}

[Bölüm 2][comparing-the-guess-to-the-secret-number]<!-- ignore -->'deki tahmin oyunu eğitiminde gördüğünüz gibi, önceki bir değişkenle aynı ada sahip yeni bir değişken tanımlayabilirsiniz. Rust geliştiricileri, ilk değişkenin ikincisi tarafından _gölgelendiğini_ söyler; bu, değişkenin adını kullandığınızda derleyicinin göreceği şeyin ikinci değişken olacağı anlamına gelir. Gerçekte ikinci değişken birincisinin üzerine gölge düşürür ve değişken adının tüm kullanımlarını, kendisi yeniden gölgelenene ya da kapsam sona erene kadar kendisine alır. Bir değişkeni, aynı değişken adını kullanıp `let` anahtar kelimesinin kullanımını yineleyerek aşağıdaki gibi gölgeleyebiliriz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-03-shadowing/src/main.rs}}
```

Bu program önce `x`'i `5` değerine bağlar. Ardından `let x =` ifadesini yineleyerek yeni bir `x` değişkeni oluşturur, özgün değeri alıp `1` ekler; böylece `x`'in değeri `6` olur. Sonra, süslü parantezlerle oluşturulan iç kapsamda üçüncü `let` ifadesi de `x`'i gölgeler ve yeni bir değişken oluşturur; önceki değeri `2` ile çarparak `x`'e `12` değerini verir. Bu kapsam sona erdiğinde iç gölgeleme biter ve `x` yeniden `6` olur. Bu programı çalıştırdığımızda aşağıdaki çıktıyı üretir:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-03-shadowing/output.txt}}
```

Gölgeleme, bir değişkeni `mut` olarak işaretlemekten farklıdır; çünkü `let` anahtar kelimesini kullanmadan bu değişkene yanlışlıkla yeniden değer atamaya çalışırsak derleme zamanı hatası alırız. `let` kullanarak bir değer üzerinde birkaç dönüşüm yapabilir, ancak bu dönüşümler tamamlandıktan sonra değişkeni değiştirilemez halde bırakabiliriz.

`mut` ile gölgeleme arasındaki diğer bir fark ise, `let` anahtar kelimesini yeniden kullandığımızda fiilen yeni bir değişken oluşturduğumuz için değerin türünü değiştirebilip aynı adı yeniden kullanabilmemizdir. Örneğin, programımızın bir kullanıcıdan boşluk karakterleri girerek bir metin arasında kaç boşluk istediğini belirtmesini istediğini ve sonra bu girdiyi bir sayı olarak saklamak istediğimizi düşünelim:

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-04-shadowing-can-change-types/src/main.rs:here}}
```

İlk `spaces` değişkeni bir string türündedir, ikinci `spaces` değişkeni ise bir sayı türündedir. Dolayısıyla gölgeleme bizi `spaces_str` ve `spaces_num` gibi farklı adlar bulma zorunluluğundan kurtarır; bunun yerine daha basit olan `spaces` adını yeniden kullanabiliriz. Ancak bunun için burada gösterildiği gibi `mut` kullanmaya çalışırsak derleme zamanı hatası alırız:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-05-mut-cant-change-types/src/main.rs:here}}
```

Hata, bir değişkenin türünü değiştirmemize izin verilmediğini söyler:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-05-mut-cant-change-types/output.txt}}
```

Artık değişkenlerin nasıl çalıştığını incelediğimize göre, sahip olabilecekleri diğer veri türlerine bakalım.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.html#comparing-the-guess-to-the-secret-number
[data-types]: ch03-02-data-types.html#data-types
[storing-values-with-variables]: ch02-00-guessing-game-tutorial.html#storing-values-with-variables
[const-eval]: ../reference/const_eval.html
