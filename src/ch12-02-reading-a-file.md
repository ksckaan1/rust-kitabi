## Bir Dosyayı Okuma {#reading-a-file}

Şimdi `file_path` argümanında belirtilen dosyayı okuma işlevselliğini ekleyeceğiz. Önce test etmek için örnek bir dosyaya ihtiyacımız var: Birden fazla satıra yayılmış az miktarda metin içeren ve bazı sözcüklerin tekrarlandığı bir dosya kullanacağız. Listing 12-3'te iyi iş görecek bir Emily Dickinson şiiri var! Projenizin kök düzeyinde _poem.txt_ adlı bir dosya oluşturun ve "I'm Nobody! Who are you?" şiirini içine yazın.

<Listing number="12-3" file-name="poem.txt" caption="Emily Dickinson'ın bir şiiri iyi bir test durumu oluşturur.">

```text
{{#include ../listings/ch12-an-io-project/listing-12-03/poem.txt}}
```

</Listing>

Metin yerindeyken _src/main.rs_ dosyasını düzenleyin ve Listing 12-4'te gösterildiği gibi dosyayı okuyacak kodu ekleyin.

<Listing number="12-4" file-name="src/main.rs" caption="İkinci argümanla belirtilen dosyanın içeriğini okuma">

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-04/src/main.rs:here}}
```

</Listing>

İlk olarak, bir `use` ifadesiyle standart kütüphanenin ilgili bir bölümünü içeri alıyoruz: Dosyaları işlemek için `std::fs`'ye ihtiyacımız var.

`main` içinde yeni `fs::read_to_string` ifadesi `file_path` değerini alır, o dosyayı açar ve dosyanın içeriğini barındıran `std::io::Result<String>` türünde bir değer döndürür.

Bunun ardından, programın buraya kadar çalıştığını doğrulayabilmek için dosya okunduktan sonra `contents` değerini yazdıran geçici bir `println!` ifadesini yine ekliyoruz.

Bu kodu, ilk komut satırı argümanı olarak herhangi bir string ile (çünkü arama kısmını henüz uygulamadık) ve ikinci argüman olarak _poem.txt_ dosyasıyla çalıştıralım:

```console
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-04/output.txt}}
```

Harika! Kod dosyanın içeriğini okuyup yazdırdı. Ancak kodun birkaç kusuru var. Şu anda `main` işlevinin birden fazla sorumluluğu var: Genel olarak, her işlev yalnızca tek bir fikirden sorumlu olduğunda işlevler daha nettir ve bakımı daha kolaydır. Diğer sorun ise hataları olabildiğince iyi işlemiyor olmamız. Program hâlâ küçük, dolayısıyla bu kusurlar büyük bir sorun değil, ama program büyüdükçe bunları temiz bir şekilde düzeltmek zorlaşacak. Bir program geliştirirken erken aşamada refactoring'e başlamak iyi bir pratiktir, çünkü daha az miktarda kodu refactor etmek çok daha kolaydır. Bunu birazdan yapacağız.
