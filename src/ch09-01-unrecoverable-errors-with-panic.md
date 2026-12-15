## `panic!` ile Kurtarılamayan Hatalar {#unrecoverable-errors-with-panic}

Bazen kodunuzda kötü şeyler olur ve bununla ilgili yapabileceğiniz hiçbir şey yoktur. Bu durumlarda Rust'ın `panic!` macro'su vardır. Pratikte bir panic'e yol açmanın iki yolu vardır: kodumuzun panic'e girmesine neden olan bir eylemde bulunmak (örneğin bir array'in sonunu geçen bir öğeye erişmek) veya `panic!` macro'sunu açıkça çağırmak. Her iki durumda da programımızda bir panic'e neden oluruz. Varsayılan olarak bu panic'ler bir hata iletisi yazdırır, unwind eder, stack'i temizler ve çıkar. Bir ortam değişkeni aracılığıyla Rust'ın bir panic oluştuğunda call stack'i görüntülemesini de sağlayabilirsiniz; bu, panic'in kaynağını bulmayı kolaylaştırır.

> ### Bir Panic'e Yanıt Olarak Stack'i Unwind Etmek veya Abort Etmek {#unwinding-the-stack-or-aborting-in-response-to-a-panic}
>
> Varsayılan olarak bir panic oluştuğunda program _unwinding_ işlemine başlar; bu, Rust'ın stack'te geriye doğru yürüyerek karşılaştığı her fonksiyonun verilerini temizlemesi anlamına gelir. Ancak geriye yürümek ve temizlemek çok fazla iştir. Bu nedenle Rust, hemen _abort_ etme alternatifini seçmenize izin verir; bu, temizlik yapmadan programı sonlandırır.
>
> Programın kullanmakta olduğu belleğin daha sonra işletim sistemi tarafından temizlenmesi gerekir. Projenizde ortaya çıkan binary'yi olabildiğince küçük tutmanız gerekiyorsa, _Cargo.toml_ dosyanızdaki uygun `[profile]` bölümlerine `panic = 'abort'` ekleyerek panic durumunda unwinding'den aborting'e geçebilirsiniz. Örneğin, release modunda panic durumunda abort etmek istiyorsanız şunu ekleyin:
>
> ```toml
> [profile.release]
> panic = 'abort'
> ```

Basit bir programda `panic!` çağırmayı deneyelim:

<Listing file-name="src/main.rs">

```rust,should_panic,panics
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-01-panic/src/main.rs}}
```

</Listing>

Programı çalıştırdığınızda şuna benzer bir şey görürsünüz:

```console
{{#include ../listings/ch09-error-handling/no-listing-01-panic/output.txt}}
```

`panic!` çağrısı, son iki satırda yer alan hata iletisine neden olur. İlk satır panic iletimizi ve panic'in kaynak kodumuzda gerçekleştiği yeri gösterir: _src/main.rs:2:5_, _src/main.rs_ dosyamızın ikinci satırının beşinci karakteri olduğunu belirtir.

Bu durumda belirtilen satır kodumuzun bir parçasıdır ve o satıra gittiğimizde `panic!` macro çağrısını görürüz. Diğer durumlarda `panic!` çağrısı kodumuzun çağırdığı kodda olabilir ve hata iletisinin bildirdiği dosya adı ve satır numarası, `panic!` çağrısına sonunda yol açan kod satırımız değil, `panic!` macro'sunun çağrıldığı başka birinin kodu olacaktır.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-a-panic-backtrace"></a>

Soruna neden olan kod parçamızı bulmak için `panic!` çağrısının geldiği fonksiyonların backtrace'ini kullanabiliriz. Bir `panic!` backtrace'inin nasıl kullanılacağını anlamak için başka bir örneğe bakalım ve `panic!` çağrısının macro'yu doğrudan çağıran kodumuzdan değil de kodumuzdaki bir hata nedeniyle bir kütüphaneden geldiğinde durumun nasıl olduğunu görelim. Listing 9-1'de geçerli indeks aralığının ötesindeki bir vector indeksine erişmeye çalışan bir kod var.

<Listing number="9-1" file-name="src/main.rs" caption="Bir vector'ün sonunun ötesindeki bir öğeye erişmeye çalışmak, bu da `panic!` çağrısına neden olur">

```rust,should_panic,panics
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-01/src/main.rs}}
```

</Listing>

Burada vector'ümüzün 100. öğesine erişmeye çalışıyoruz (indeksleme sıfırdan başladığı için bu, 99. indekstedir), ancak vector'ün yalnızca üç öğesi vardır. Bu durumda Rust panic'e girer. `[]` kullanımının bir öğe döndürmesi beklenir, ancak geçersiz bir indeks verirseniz burada Rust'ın döndürebileceği doğru bir öğe yoktur.

C'de bir veri yapısının sonunun ötesini okumaya çalışmak tanımsız davranıştır. Veri yapısındaki o öğeye karşılık gelecek bellek konumunda ne varsa onu elde edebilirsiniz; üstelik o bellek yapıya ait olmasa bile. Buna _buffer overread_ denir ve bir saldırgan, veri yapısının ardından depolanan, erişmemesi gereken verileri okuyacak şekilde indeksi manipüle edebilirse güvenlik açıklarına yol açabilir.

Programınızı bu tür bir güvenlik açığından korumak için, var olmayan bir indeksteki bir öğeyi okumaya çalışırsanız Rust çalıştırmayı durdurur ve devam etmeyi reddeder. Deneyip görelim:

```console
{{#include ../listings/ch09-error-handling/listing-09-01/output.txt}}
```

Bu hata, `v` içindeki vector'ün 99. indeksine erişmeye çalıştığımız _main.rs_ dosyamızın 4. satırını işaret eder.

`note:` satırı, hataya neyin neden olduğunu tam olarak gösteren bir backtrace almak için `RUST_BACKTRACE` ortam değişkenini ayarlayabileceğimizi söyler. Bir _backtrace_, bu noktaya gelmek için çağrılan tüm fonksiyonların listesidir. Rust'taki backtrace'ler diğer dillerdeki gibi çalışır: Backtrace'i okumanın anahtarı, en üstten başlayıp kendi yazdığınız dosyaları görene kadar okumaktır. Sorunun ortaya çıktığı yer burasıdır. Bu noktanın üstündeki satırlar kodunuzun çağırdığı koddur; altındaki satırlar ise kodunuzu çağıran koddur. Bu önceki ve sonraki satırlar core Rust kodunu, standart kütüphane kodunu veya kullandığınız crate'leri içerebilir. `RUST_BACKTRACE` ortam değişkenini `0` dışında herhangi bir değere ayarlayarak bir backtrace almaya çalışalım. Listing 9-2, göreceğinize benzer bir çıktı gösterir.

<!-- manual-regeneration
cd listings/ch09-error-handling/listing-09-01
RUST_BACKTRACE=1 cargo run
copy the backtrace output below
check the backtrace number mentioned in the text below the listing
-->

<Listing number="9-2" caption="`RUST_BACKTRACE` ortam değişkeni ayarlandığında görüntülenen, `panic!` çağrısının ürettiği backtrace">

```console
$ RUST_BACKTRACE=1 cargo run
thread 'main' panicked at src/main.rs:4:6:
index out of bounds: the len is 3 but the index is 99
stack backtrace:
   0: rust_begin_unwind
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/std/src/panicking.rs:692:5
   1: core::panicking::panic_fmt
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:75:14
   2: core::panicking::panic_bounds_check
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:273:5
   3: <usize as core::slice::index::SliceIndex<[T]>>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:274:10
   4: core::slice::index::<impl core::ops::index::Index<I> for [T]>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:16:9
   5: <alloc::vec::Vec<T,A> as core::ops::index::Index<I>>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:3361:9
   6: panic::main
             at ./src/main.rs:4:6
   7: core::ops::function::FnOnce::call_once
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
```

</Listing>

Bu oldukça fazla çıktı! Gördüğünüz çıktı, işletim sisteminize ve Rust sürümünüze bağlı olarak farklılık gösterebilir. Bu bilgilerle backtrace'ler elde etmek için debug symbols etkinleştirilmiş olmalıdır. Debug symbols, burada olduğu gibi `--release` flag'i olmadan `cargo build` veya `cargo run` kullanıldığında varsayılan olarak etkindir.

Listing 9-2'deki çıktıda, backtrace'in 6. satırı projemizde soruna neden olan satırı işaret eder: _src/main.rs_ dosyasının 4. satırı. Programımızın panic yapmasını istemiyorsak, incelememize yazdığımız bir dosyadan bahseden ilk satırın işaret ettiği konumdan başlamalıyız. Kasıtlı olarak panic yapacak kod yazdığımız Listing 9-1'de, panic'i düzeltmenin yolu vector indekslerinin aralığının ötesinde bir eleman talep etmemektir. Gelecekte kodunuz panic yaptığında, panic'e neden olmak için kodun hangi değerlerle hangi işlemi yaptığını ve kodun bunun yerine ne yapması gerektiğini bulmanız gerekecek.

Bu bölümün ilerleyen kısımlarında, `panic!` kullanımına ve hata koşullarını ele almak için `panic!` kullanmamız gereken ve gerekmeyen durumlara [“`panic!` mi yoksa `panic!` değil mi?”][to-panic-or-not-to-panic]<!-- ignore --> bölümünde geri döneceğiz. Ardından, bir hatadan `Result` kullanarak nasıl kurtulacağımıza bakacağız.

[to-panic-or-not-to-panic]: ch09-03-to-panic-or-not-to-panic.html#to-panic-or-not-to-panic
