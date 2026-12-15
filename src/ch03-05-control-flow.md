## Kontrol Akışı {#control-flow}

Bir koşulun `true` olup olmamasına bağlı olarak bir miktar kod çalıştırabilme yeteneği ile bir koşul `true` olduğu sürece bir miktar kodu tekrar tekrar çalıştırabilme yeteneği, çoğu programlama dilinde temel yapı taşlarıdır. Rust kodunun yürütülme akışını kontrol etmenizi sağlayan en yaygın yapılar `if` ifadeleri ve döngülerdir.

### `if` İfadeleri {#if-expressions}

Bir `if` ifadesi, kodunuzu koşullara bağlı olarak dallandırmanıza olanak tanır. Bir koşul sağlarsınız ve ardından şunu belirtirsiniz: "Bu koşul karşılanırsa, bu kod bloğunu çalıştır. Koşul karşılanmazsa, bu kod bloğunu çalıştırma."

`if` ifadesini keşfetmek için _projects_ dizininizde _branches_ adında yeni bir proje oluşturun. _src/main.rs_ dosyasına aşağıdakini girin:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-26-if-true/src/main.rs}}
```

Tüm `if` ifadeleri `if` anahtar kelimesiyle başlar ve bunu bir koşul izler. Bu durumda koşul, `number` değişkeninin değerinin 5'ten küçük olup olmadığını denetler. Koşul `true` olduğunda çalıştırılacak kod bloğunu, koşulun hemen ardından süslü parantezler içine yerleştiririz. `if` ifadelerindeki koşullarla ilişkilendirilen kod bloklarına bazen _kollar_ (arms) denir; tıpkı Bölüm 2'deki [“Tahmini Gizli Sayıyla Karşılaştırma”][comparing-the-guess-to-the-secret-number]<!--
ignore --> bölümünde ele aldığımız `match` ifadelerindeki kollar gibi.

İsteğe bağlı olarak bir `else` ifadesi de ekleyebiliriz; burada bunu yapmayı seçtik, böylece koşul `false` olarak değerlendirildiğinde programın çalıştıracağı alternatif bir kod bloğu sağlamış oluruz. Bir `else` ifadesi sağlamazsanız ve koşul `false` ise, program `if` bloğunu atlar ve sonraki kod parçasına geçer.

Bu kodu çalıştırmayı deneyin; aşağıdaki çıktıyı görmelisiniz:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-26-if-true/output.txt}}
```

Şimdi `number` değerini, koşulu `false` yapacak bir değerle değiştirmeyi deneyelim ve ne olacağını görelim:

```rust,ignore
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-27-if-false/src/main.rs:here}}
```

Programı yeniden çalıştırın ve çıktıya bakın:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-27-if-false/output.txt}}
```

Şunu da belirtmek gerekir ki bu koddaki koşul _mutlaka_ bir `bool` olmalıdır. Koşul bir `bool` değilse bir hata alırız. Örneğin, aşağıdaki kodu çalıştırmayı deneyin:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-28-if-condition-must-be-bool/src/main.rs}}
```

Bu kez `if` koşulu `3` değerine değerlendirilir ve Rust bir hata verir:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-28-if-condition-must-be-bool/output.txt}}
```

Hata, Rust'ın bir `bool` beklediğini ancak bir tam sayı aldığını belirtir. Ruby ve JavaScript gibi dillerin aksine Rust, Boolean olmayan türleri otomatik olarak Boolean'a dönüştürmeye çalışmaz. Açık olmalısınız ve `if` ifadesine her zaman koşul olarak bir Boolean sağlamalısınız. Örneğin, `if` kod bloğunun yalnızca bir sayı `0` olmadığında çalışmasını istiyorsak, `if` ifadesini aşağıdaki gibi değiştirebiliriz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-29-if-not-equal-0/src/main.rs}}
```

Bu kodu çalıştırmak `number was something other than zero` yazdıracaktır.

#### `else if` ile Birden Fazla Koşulu Ele Alma {#handling-multiple-conditions-with-else-if}

`if` ve `else` ifadelerini bir `else if` expression içinde birleştirerek birden fazla koşul kullanabilirsiniz. Örneğin:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-30-else-if/src/main.rs}}
```

Bu programın izleyebileceği dört olası yol vardır. Çalıştırdıktan sonra aşağıdaki çıktıyı görmelisiniz:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-30-else-if/output.txt}}
```

Bu program çalıştığında her `if` expression'ını sırayla denetler ve koşulun `true` olarak değerlendirildiği ilk gövdeyi çalıştırır. 6, 2'ye kalansız bölünebilse de `number is divisible by 2` çıktısını görmediğimizi, ayrıca `else` bloğundaki `number is not divisible by 4, 3, or 2` metnini de görmediğimizi unutmayın. Bunun nedeni, Rust'ın yalnızca ilk `true` koşulun bloğunu çalıştırması ve bir tanesini bulduğunda geri kalanını artık denetlememesidir.

Çok fazla `else if` expression'ı kullanmak kodunuzu karmaşıklaştırabilir; bu nedenle birden fazlasına sahipseniz kodunuzu yeniden düzenlemek isteyebilirsiniz. Bölüm 6, bu gibi durumlar için `match` adlı güçlü bir Rust dallandırma yapısını açıklar.

#### Bir `let` statement'ında `if` Kullanmak {#using-if-in-a-let-statement}

`if` bir expression olduğundan, sonucunu bir değişkene atamak için onu Listing 3-2'deki gibi bir `let` statement'ının sağ tarafında kullanabiliriz.

<Listing number="3-2" file-name="src/main.rs" caption="Bir `if` expression'ının sonucunu bir değişkene atama">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-02/src/main.rs}}
```

</Listing>

`number` değişkeni, `if` expression'ının sonucuna bağlı olarak bir değere bağlanacaktır. Ne olduğunu görmek için bu kodu çalıştırın:

```console
{{#include ../listings/ch03-common-programming-concepts/listing-03-02/output.txt}}
```

Kod bloklarının içlerindeki son expression'a değerlendirildiğini ve sayıların da kendi başlarına expression olduğunu unutmayın. Bu durumda, `if` expression'ının tamamının değeri hangi kod bloğunun çalıştığına bağlıdır. Bu, `if`'in her bir kolundan sonuç olma potansiyeli taşıyan değerlerin aynı türde olması gerektiği anlamına gelir; Listing 3-2'de hem `if` kolunun hem de `else` kolunun sonuçları `i32` tamsayılarıydı. Aşağıdaki örnekte olduğu gibi türler uyuşmazsa bir hata alırız:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-31-arms-must-return-same-type/src/main.rs}}
```

Bu kodu derlemeye çalıştığımızda bir hata alırız. `if` ve `else` kollarının değer türleri birbiriyle uyumsuzdur ve Rust, programda sorunun tam olarak nerede bulunacağını belirtir:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-31-arms-must-return-same-type/output.txt}}
```

`if` bloğundaki expression bir tamsayıya, `else` bloğundaki expression ise bir string'e değerlendirilir. Bu çalışmayacaktır, çünkü değişkenlerin tek bir türü olmalıdır ve Rust'ın `number` değişkeninin türünü derleme zamanında kesin olarak bilmesi gerekir. `number`'ın türünü bilmek, derleyicinin `number`'ı kullandığımız her yerde türün geçerli olduğunu doğrulamasını sağlar. `number`'ın türü yalnızca çalışma zamanında belirlenseydi Rust bunu yapamazdı; herhangi bir değişken için birden fazla varsayımsal türü takip etmek zorunda kalsaydı derleyici daha karmaşık olur ve kod hakkında daha az garanti verirdi.

### Döngülerle Tekrar {#repetition-with-loops}

Bir kod bloğunu birden fazla kez çalıştırmak çoğu zaman yararlıdır. Bu görev için Rust, döngü gövdesindeki kodu sonuna kadar çalıştırıp hemen baştan başlayan birkaç _döngü_ sağlar. Döngülerle deney yapmak için _loops_ adında yeni bir proje oluşturalım.

Rust'ta üç tür döngü vardır: `loop`, `while` ve `for`. Gelin her birini deneyelim.

#### `loop` ile Kodu Tekrarlama {#repeating-code-with-loop}

`loop` anahtar kelimesi, Rust'a bir kod bloğunu ya sonsuza dek ya da siz açıkça durdurmasını söyleyene kadar tekrar tekrar çalıştırmasını söyler.

Örnek olarak _loops_ dizininizdeki _src/main.rs_ dosyasını şu şekilde değiştirin:

<span class="filename">Dosya adı: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-32-loop/src/main.rs}}
```

Bu programı çalıştırdığımızda, programı elle durdurana kadar `again!` çıktısının durmaksızın tekrar tekrar yazıldığını görürüz. Çoğu terminal, sürekli bir döngüde takılı kalmış bir programı kesmek için <kbd>ctrl</kbd>-<kbd>C</kbd> klavye kısayolunu destekler. Deneyin:

<!-- manual-regeneration
cd listings/ch03-common-programming-concepts/no-listing-32-loop
cargo run
CTRL-C
-->

```console
$ cargo run
   Compiling loops v0.1.0 (file:///projects/loops)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running `target/debug/loops`
again!
again!
again!
again!
^Cagain!
```

`^C` simgesi, <kbd>ctrl</kbd>-<kbd>C</kbd> tuşlarına bastığınız yeri gösterir.

Kesme sinyalini aldığında kodun döngünün neresinde olduğuna bağlı olarak, `^C` sonrasında `again!` sözcüğünün yazıldığını görüp görmeyebilirsiniz.

Neyse ki Rust, kod kullanarak bir döngüden çıkmanın bir yolunu da sunar. Programa döngüyü çalıştırmayı ne zaman durduracağını söylemek için döngünün içine `break` anahtar kelimesini yerleştirebilirsiniz. 2. Bölüm'ün [“Doğru Tahminden Sonra Çıkış”][quitting-after-a-correct-guess]<!-- ignore
--> bölümünde, kullanıcı doğru sayıyı tahmin ederek oyunu kazandığında programdan çıkmak için bunu tahmin oyununda yaptığımızı hatırlayın.

Tahmin oyununda `continue` da kullandık; bu, bir döngüde programa döngünün bu iterasyonunda kalan kodu atlamasını ve sonraki iterasyona geçmesini söyler.

#### Döngülerden Değer Döndürme {#returning-values-from-loops}

Bir `loop` kullanımı, bir thread'in işini tamamlayıp tamamlamadığını kontrol etmek gibi başarısız olabileceğini bildiğiniz bir işlemi yeniden denemektir. Bu işlemin sonucunu döngü dışına, kodunuzun geri kalanına aktarmanız da gerekebilir. Bunu yapmak için, döngüyü durdurmak amacıyla kullandığınız `break` ifadesinden sonra döndürülmesini istediğiniz değeri ekleyebilirsiniz; bu değer döngü dışına döndürülür, böylece onu aşağıda gösterildiği gibi kullanabilirsiniz:

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-33-return-value-from-loop/src/main.rs}}
```

Döngüden önce `counter` adında bir değişken tanımlar ve onu `0` ile başlatırız. Ardından, döngüden döndürülen değeri tutmak için `result` adında bir değişken tanımlarız. Döngünün her yinelemesinde `counter` değişkenine `1` ekler, sonra da `counter`'ın `10`'a eşit olup olmadığını kontrol ederiz. Eşit olduğunda, `break` anahtar kelimesini `counter * 2` değeriyle birlikte kullanırız. Döngüden sonra, değeri `result` değişkenine atayan ifadeyi sonlandırmak için noktalı virgül kullanırız. Son olarak, bu durumda `20` olan `result` içindeki değeri yazdırırız.

Bir döngünün içinden de `return` yapabilirsiniz. `break` yalnızca mevcut döngüden çıkarken, `return` her zaman mevcut fonksiyondan çıkar.

<!-- Old headings. Do not remove or links may break. -->
<a id="loop-labels-to-disambiguate-between-multiple-loops"></a>

#### Döngü Etiketleriyle Belirsizliği Giderme {#disambiguating-with-loop-labels}

İç içe döngüleriniz varsa, `break` ve `continue` o noktadaki en içteki döngüye uygulanır. İsteğe bağlı olarak bir döngüde _döngü etiketi_ belirleyebilir ve ardından `break` veya `continue` ile bu etiketi kullanarak bu anahtar kelimelerin en içteki döngü yerine etiketli döngüye uygulanmasını sağlayabilirsiniz. Döngü etiketleri tek bir kesme işaretiyle başlamalıdır. İşte iki iç içe döngü içeren bir örnek:

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-32-5-loop-labels/src/main.rs}}
```

Dış döngünün `'counting_up` etiketi vardır ve 0'dan 2'ye kadar yukarı doğru sayar. Etiketi olmayan iç döngü ise 10'dan 9'a kadar aşağı doğru sayar. Etiket belirtmeyen ilk `break`, yalnızca iç döngüden çıkar. `break
'counting_up;` ifadesi ise dış döngüden çıkar. Bu kod şunu yazdırır:

```console
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-32-5-loop-labels/output.txt}}
```

<!-- Old headings. Do not remove or links may break. -->
<a id="conditional-loops-with-while"></a>

#### Koşullu Döngüleri while ile Sadeleştirme {#streamlining-conditional-loops-with-while}

Bir programın genellikle bir döngü içinde bir koşulu değerlendirmesi gerekir. Koşul `true` olduğu sürece döngü çalışır. Koşul artık `true` olmadığında program `break` çağırır ve döngüyü durdurur. Bu tür bir davranışı `loop`, `if`, `else` ve `break` kombinasyonunu kullanarak uygulamak mümkündür; isterseniz bunu şimdi bir programda deneyebilirsiniz. Ancak bu kalıp o kadar yaygındır ki Rust bunun için `while` adında yerleşik bir dil yapısına sahiptir. Listing 3-3'te, programı üç kez döngüye sokmak için `while` kullanıyoruz; her seferinde geri sayıyoruz ve ardından döngüden sonra bir mesaj yazdırıp çıkıyoruz.

<Listing number="3-3" file-name="src/main.rs" caption="Bir koşul `true` olarak değerlendirildiği sürece kod çalıştırmak için `while` döngüsü kullanma">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-03/src/main.rs}}
```

</Listing>

Bu yapı, `loop`, `if`, `else` ve `break` kullansaydınız gerekli olacak pek çok iç içe geçmeyi ortadan kaldırır ve daha nettir. Bir koşul `true` olarak değerlendirildiği sürece kod çalışır; aksi halde döngüden çıkar.

#### Bir Koleksiyon Üzerinde `for` ile Döngü Kurma {#looping-through-a-collection-with-for}

Bir dizi gibi bir koleksiyonun öğeleri üzerinde döngü kurmak için `while` yapısını kullanmayı seçebilirsiniz. Örneğin, Listing 3-4'teki döngü `a` dizisindeki her öğeyi yazdırır.

<Listing number="3-4" file-name="src/main.rs" caption="Bir `while` döngüsü kullanarak bir koleksiyonun her öğesi üzerinde döngü kurma">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-04/src/main.rs}}
```

</Listing>

Burada kod, dizideki öğeler üzerinde ilerleyerek sayar. `0` indeksinden başlar ve dizideki son indekse ulaşana kadar döngü kurar (yani `index < 5` artık `true` olmadığında). Bu kodu çalıştırmak dizideki her öğeyi yazdıracaktır:

```console
{{#include ../listings/ch03-common-programming-concepts/listing-03-04/output.txt}}
```

Beş dizi değerinin tamamı beklendiği gibi terminalde görünür. `index` bir noktada `5` değerine ulaşacak olsa da döngü, diziden altıncı bir değer getirmeye çalışmadan önce çalışmayı durdurur.

Ancak bu yaklaşım hataya açıktır; indeks değeri veya test koşulu yanlışsa programın panic vermesine neden olabiliriz. Örneğin, `a` dizisinin tanımını dört öğeli olacak şekilde değiştirir ancak koşulu `while index < 4` olarak güncellemeyi unutursanız, kod panic verir. Ayrıca yavaştır, çünkü derleyici döngüdeki her yinelemede indeksin dizi sınırları içinde olup olmadığına ilişkin koşul kontrolünü gerçekleştirmek için çalışma zamanı kodu ekler.

Daha kısa bir alternatif olarak, bir `for` döngüsü kullanabilir ve bir koleksiyondaki her öğe için bir miktar kod çalıştırabilirsiniz. Bir `for` döngüsü Listing 3-5'teki koda benzer.

<Listing number="3-5" file-name="src/main.rs" caption="Bir `for` döngüsü kullanarak bir koleksiyonun her öğesi üzerinde döngü kurma">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-05/src/main.rs}}
```

</Listing>

Bu kodu çalıştırdığımızda Listing 3-4'tekiyle aynı çıktıyı görürüz. Daha da önemlisi, artık kodun güvenliğini artırdık ve dizinin sonunu aşmaktan ya da yeterince ilerlemeyip bazı öğeleri atlamaktan kaynaklanabilecek hata olasılığını ortadan kaldırdık. `for` döngülerinden üretilen makine kodu da daha verimli olabilir, çünkü her yinelemede indeksin dizi uzunluğuyla karşılaştırılması gerekmez.

`for` döngüsünü kullandığınızda, Listing 3-4'te kullanılan yöntemde olacağı gibi, dizideki değerlerin sayısını değiştirirseniz başka bir kodu değiştirmeyi hatırlamanız gerekmez.

`for` döngülerinin güvenliği ve kısalığı, onları Rust'ta en yaygın kullanılan döngü yapısı haline getirir. Listing 3-3'te `while` döngüsü kullanan geri sayım örneğinde olduğu gibi belirli bir sayıda kod çalıştırmak istediğiniz durumlarda bile Rustacean'ların çoğu bir `for` döngüsü kullanır. Bunu yapmanın yolu, standart kütüphane tarafından sağlanan ve bir sayıdan başlayıp başka bir sayıdan önce biten tüm sayıları sırayla üreten bir `Range` kullanmaktır.

İşte geri sayımın, bir `for` döngüsü ve henüz hakkında konuşmadığımız bir başka yöntem olan `rev` kullanılarak aralığı tersine çevirdiğimizde nasıl görüneceği:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-34-for-range/src/main.rs}}
```

Bu kod biraz daha hoş, değil mi?

## Özet {#summary}

Başardınız! Bu epey kapsamlı bir bölümdü: Değişkenler, skaler ve bileşik veri türleri, fonksiyonlar, yorumlar, `if` ifadeleri ve döngüler hakkında bilgi edindiniz! Bu bölümde ele alınan kavramlarla pratik yapmak için aşağıdaki görevleri yapan programlar yazmayı deneyin:

- Fahrenheit ve Celsius arasında sıcaklık dönüşümü yapın.
- *n*'inci Fibonacci sayısını üretin.
- Şarkıdaki tekrarından yararlanarak “The Twelve Days of Christmas” Noel ilahisinin sözlerini yazdırın.

Devam etmeye hazır olduğunuzda, Rust'ta diğer programlama dillerinde yaygın olarak _bulunmayan_ bir kavramdan söz edeceğiz: sahiplik.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.html#comparing-the-guess-to-the-secret-number
[quitting-after-a-correct-guess]: ch02-00-guessing-game-tutorial.html#quitting-after-a-correct-guess
