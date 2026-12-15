<!-- Old headings. Do not remove or links may break. -->

<a id="writing-error-messages-to-standard-error-instead-of-standard-output"></a>

## Hataları Standart Hataya Yönlendirme {#redirecting-errors-to-standard-error}

Şu anda tüm çıktımızı `println!` macro'sunu kullanarak terminale yazdırıyoruz. Çoğu terminalde iki tür çıktı vardır: genel bilgiler için _standart çıktı_ (`stdout`) ve hata mesajları için _standart hata_ (`stderr`). Bu ayrım, kullanıcıların bir programın başarılı çıktısını bir dosyaya yönlendirmeyi seçerken hata mesajlarını yine de ekrana yazdırabilmesini sağlar.

`println!` macro'su yalnızca standart çıktıya yazdırabilir, bu yüzden standart hataya yazdırmak için başka bir şey kullanmamız gerekir.

### Hataların Nereye Yazıldığını Kontrol Etme {#checking-where-errors-are-written}

Öncelikle, `minigrep` tarafından yazdırılan içeriğin, bunun yerine standart hataya yazmak istediğimiz hata mesajları da dahil olmak üzere, şu anda standart çıktıya nasıl yazıldığını gözlemleyelim. Bunu, kasıtlı olarak bir hata oluştururken standart çıktı akışını bir dosyaya yönlendirerek yapacağız. Standart hata akışını yönlendirmeyeceğiz, bu nedenle standart hataya gönderilen herhangi bir içerik ekranda görüntülenmeye devam edecektir.

Komut satırı programlarının hata mesajlarını standart hata akışına göndermesi beklenir; böylece standart çıktı akışını bir dosyaya yönlendirsek bile hata mesajlarını ekranda görebiliriz. Programımız şu anda doğru davranmıyor: Hata mesajı çıktısını bunun yerine bir dosyaya kaydettiğini birazdan göreceğiz!

Bu davranışı göstermek için programı `>` ve standart çıktı akışını yönlendirmek istediğimiz _output.txt_ dosya yoluyla çalıştıracağız. Hiçbir argüman geçirmeyeceğiz, bu da bir hataya neden olmalıdır:

```console
$ cargo run > output.txt
```

`>` söz dizimi, kabuğa standart çıktının içeriğini ekran yerine _output.txt_ dosyasına yazmasını söyler. Ekrana yazdırılmasını beklediğimiz hata mesajını görmedik, bu da mesajın dosyaya gitmiş olması gerektiği anlamına gelir. _output.txt_ dosyasının içeriği şudur:

```text
Problem parsing arguments: not enough arguments
```

Evet, hata mesajımız standart çıktıya yazdırılıyor. Bunun gibi hata mesajlarının standart hataya yazdırılması, dosyaya yalnızca başarılı bir çalıştırmadan gelen verilerin gitmesi açısından çok daha kullanışlıdır. Bunu değiştireceğiz.

### Hataları Standart Hataya Yazdırma {#printing-errors-to-standard-error}

Hata mesajlarının nasıl yazdırılacağını değiştirmek için Listing 12-24'teki kodu kullanacağız. Bu bölümde daha önce yaptığımız refactoring sayesinde, hata mesajlarını yazdıran kodun tamamı tek bir fonksiyonda, `main` içinde yer alıyor. Standart kütüphane, standart hata akışına yazdıran `eprintln!` macro'sunu sağlar; o halde hataları yazdırmak için `println!` çağırdığımız iki yeri `eprintln!` kullanacak şekilde değiştirelim.

<Listing number="12-24" file-name="src/main.rs" caption="`eprintln!` kullanarak hata mesajlarını standart çıktı yerine standart hataya yazma">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-24/src/main.rs:here}}
```

</Listing>

Şimdi programı aynı şekilde, hiç argüman olmadan ve standart çıktıyı `>` ile yönlendirerek yeniden çalıştıralım:

```console
$ cargo run > output.txt
Problem parsing arguments: not enough arguments
```

Artık hatayı ekranda görüyoruz ve _output.txt_ hiçbir şey içermiyor; bu da komut satırı programlarından beklediğimiz davranıştır.

Şimdi programı, hataya yol açmayan ancak yine de standart çıktıyı bir dosyaya yönlendiren argümanlarla yeniden çalıştıralım:

```console
$ cargo run -- to poem.txt > output.txt
```

Terminale herhangi bir çıktı görmeyeceğiz ve _output.txt_ sonuçlarımızı içerecek:

<span class="filename">Dosya adı: output.txt</span>

```text
Are you nobody, too?
How dreary to be somebody!
```

Bu, artık başarılı çıktı için standart çıktıyı, hata çıktısı için de standart hatayı uygun şekilde kullandığımızı gösterir.

## Özet {#summary}

Bu bölüm, şimdiye kadar öğrendiğiniz bazı önemli kavramları özetledi ve Rust'ta yaygın G/Ç işlemlerinin nasıl gerçekleştirileceğini ele aldı. Komut satırı argümanlarını, dosyaları, ortam değişkenlerini ve hataları yazdırmak için `eprintln!` macro'sunu kullanarak artık komut satırı uygulamaları yazmaya hazırsınız. Önceki bölümlerdeki kavramlarla birleştirildiğinde kodunuz düzenli olacak, verileri uygun veri yapıları içinde etkili biçimde depolayacak, hataları düzgünce ele alacak ve iyi test edilmiş olacak.

Sırada, fonksiyonel dillerden etkilenmiş bazı Rust özelliklerini inceleyeceğiz: closure'lar ve iterator'lar.
