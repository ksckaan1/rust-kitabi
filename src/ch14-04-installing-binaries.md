<!-- Old headings. Do not remove or links may break. -->

<a id="installing-binaries-from-cratesio-with-cargo-install"></a>

## `cargo install` ile Binary'leri Yükleme {#installing-binaries-with-cargo-install}

`cargo install` komutu, binary crate'leri yerel olarak yüklemenize ve kullanmanıza olanak tanır. Bu, sistem paketlerinin yerini almak için tasarlanmamıştır; Rust geliştiricilerinin başkalarının [crates.io](https://crates.io/)<!-- ignore --> üzerinde paylaştığı araçları yüklemesi için pratik bir yol olması amaçlanmıştır. Yalnızca binary target'ı olan paketleri yükleyebileceğinizi unutmayın. Bir _binary target_, crate'in bir _src/main.rs_ dosyası veya binary olarak belirtilen başka bir dosyası varsa oluşturulan çalıştırılabilir programdır; kendi başına çalıştırılamayan ancak başka programların içine dahil edilmeye uygun olan library target'ının aksine. Genellikle crate'ler, bir crate'in library olup olmadığı, binary target'a sahip olup olmadığı veya her ikisine de sahip olup olmadığı hakkında README dosyasında bilgi içerir.

`cargo install` ile yüklenen tüm binary'ler, kurulum kökünün _bin_ klasöründe saklanır. Rust'u _rustup.rs_ ile yüklediyseniz ve özel bir yapılandırmanız yoksa, bu dizin *$HOME/.cargo/bin* olacaktır. `cargo install` ile yüklediğiniz programları çalıştırabilmek için bu dizinin `$PATH`'inizde olduğundan emin olun.

Örneğin, 12. Bölüm'de dosya aramak için `grep` aracının `ripgrep` adlı bir Rust implementasyonu olduğundan bahsetmiştik. `ripgrep`'i yüklemek için aşağıdakini çalıştırabiliriz:

<!-- manual-regeneration
cargo install something you don't have, copy relevant output below
-->

```console
$ cargo install ripgrep
    Updating crates.io index
  Downloaded ripgrep v14.1.1
  Downloaded 1 crate (213.6 KB) in 0.40s
  Installing ripgrep v14.1.1
--snip--
   Compiling grep v0.3.2
    Finished `release` profile [optimized + debuginfo] target(s) in 6.73s
  Installing ~/.cargo/bin/rg
   Installed package `ripgrep v14.1.1` (executable `rg`)
```

Çıktının sondan ikinci satırı, yüklenen binary'nin konumunu ve adını gösterir; `ripgrep` söz konusu olduğunda bu `rg`'dir. Daha önce belirtildiği gibi, kurulum dizini `$PATH`'inizde olduğu sürece `rg --help` komutunu çalıştırabilir ve dosya aramak için daha hızlı, daha Rust'vari bir araç kullanmaya başlayabilirsiniz!
