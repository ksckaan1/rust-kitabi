## Ek D: Faydalı Geliştirme Araçları {#appendix-d-useful-development-tools}

Bu ekte, Rust projesinin sağladığı bazı faydalı geliştirme araçlarından söz edeceğiz. Otomatik biçimlendirmeye, uyarı düzeltmelerini hızlıca uygulama yollarına, bir linter'a ve IDE'lerle entegrasyona bakacağız.

### `rustfmt` ile Otomatik Biçimlendirme {#automatic-formatting-with-rustfmt}

`rustfmt` aracı, kodunuzu topluluk kod stilisine göre yeniden biçimlendirir. Birçok ortak proje, Rust yazarken hangi stilin kullanılacağına dair tartışmaları önlemek için `rustfmt` kullanır: Herkes kodunu bu araçla biçimlendirir.

Rust kurulumları `rustfmt` aracını varsayılan olarak içerir, dolayısıyla `rustfmt` ve `cargo-fmt` programları sisteminizde zaten bulunuyor olmalıdır. Bu iki komut, `rustfmt` daha ince taneli kontrol sağlaması ve `cargo-fmt` Cargo kullanan bir projenin geleneklerini anlaması bakımından `rustc` ve `cargo` ile benzerdir. Herhangi bir Cargo projesini biçimlendirmek için aşağıdakini girin:

```console
$ cargo fmt
```

Bu komutu çalıştırmak, geçerli crate'teki tüm Rust kodunu yeniden biçimlendirir. Bu yalnızca kod stilini değiştirmeli, kodun anlambilimini değil. `rustfmt` hakkında daha fazla bilgi için [dokümantasyonuna][rustfmt] bakın.

### Kodunuzu `rustfix` ile Düzeltin {#fix-your-code-with-rustfix}

`rustfix` aracı Rust kurulumlarıyla birlikte gelir ve derleyici uyarılarını, sorunu düzeltmenin net bir yolu varsa ve bu büyük olasılıkla istediğiniz şeyse, otomatik olarak düzeltebilir. Derleyici uyarılarını daha önce görmüşsünüzdür. Örneğin, şu kodu ele alalım:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
fn main() {
    let mut x = 42;
    println!("{x}");
}
```

Burada `x` değişkenini mutable olarak tanımlıyoruz, ancak aslında onu hiç mutate etmiyoruz. Rust bizi bu konuda uyarır:

```console
$ cargo build
   Compiling myprogram v0.1.0 (file:///projects/myprogram)
warning: variable does not need to be mutable
 --> src/main.rs:2:9
  |
2 |     let mut x = 0;
  |         ----^
  |         |
  |         help: remove this `mut`
  |
  = note: `#[warn(unused_mut)]` on by default
```

Uyarı, `mut` anahtar kelimesini kaldırmamızı öneriyor. `cargo fix` komutunu çalıştırarak bu öneriyi `rustfix` aracıyla otomatik olarak uygulayabiliriz:

```console
$ cargo fix
    Checking myprogram v0.1.0 (file:///projects/myprogram)
      Fixing src/main.rs (1 fix)
    Finished dev [unoptimized + debuginfo] target(s) in 0.59s
```

_src/main.rs_ dosyasına tekrar baktığımızda, `cargo fix` komutunun kodu değiştirdiğini göreceğiz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
fn main() {
    let x = 42;
    println!("{x}");
}
```

`x` değişkeni artık immutable ve uyarı bir daha görünmüyor.

Kodunuzu farklı Rust edition'ları arasında geçirmek için de `cargo fix` komutunu kullanabilirsiniz. Edition'lar [Ek E][editions]<!--
ignore --> bölümünde ele alınmaktadır.

### Clippy ile Daha Fazla Lint {#more-lints-with-clippy}

Clippy aracı, kodunuzu analiz eden ve böylece yaygın hataları yakalayıp Rust kodunuzu iyileştirebilmenizi sağlayan bir lint koleksiyonudur. Clippy, standart Rust kurulumlarıyla birlikte gelir.

Herhangi bir Cargo projesinde Clippy'nin lint'lerini çalıştırmak için aşağıdakini girin:

```console
$ cargo clippy
```

Örneğin, bu programın yaptığı gibi pi gibi bir matematiksel sabitin yaklaşık bir değerini kullanan bir program yazdığınızı düşünün:

<Listing file-name="src/main.rs">

```rust
fn main() {
    let x = 3.1415;
    let r = 8.0;
    println!("the area of the circle is {}", x * r * r);
}
```

</Listing>

Bu projede `cargo clippy` çalıştırmak şu hatayı verir:

```text
error: approximate value of `f{32, 64}::consts::PI` found
 --> src/main.rs:2:13
  |
2 |     let x = 3.1415;
  |             ^^^^^^
  |
  = note: `#[deny(clippy::approx_constant)]` on by default
  = help: consider using the constant directly
  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#approx_constant
```

Bu hata, Rust'ta hâlihazırda daha kesin bir `PI` sabitinin tanımlı olduğunu ve bunun yerine bu sabiti kullansanız programınızın daha doğru olacağını size bildirir. Ardından kodunuzu `PI` sabitini kullanacak şekilde değiştirirsiniz.

Aşağıdaki kod Clippy'den herhangi bir hata veya uyarı almaz:

<Listing file-name="src/main.rs">

```rust
fn main() {
    let x = std::f64::consts::PI;
    let r = 8.0;
    println!("the area of the circle is {}", x * r * r);
}
```

</Listing>

Clippy hakkında daha fazla bilgi için [belgelerine][clippy] bakın.

### `rust-analyzer` Kullanarak IDE Entegrasyonu {#ide-integration-using-rust-analyzer}

IDE entegrasyonuna yardımcı olmak için Rust topluluğu
[`rust-analyzer`][rust-analyzer]<!-- ignore --> aracını kullanmanızı önerir. Bu araç,
[Language Server Protocol][lsp]<!--
ignore --> konuşan, derleyici merkezli yardımcı programlar kümesidir; LSP, IDE'lerin ve
programlama dillerinin birbirleriyle iletişim kurması için bir spesifikasyondur.
Farklı istemciler `rust-analyzer` aracını kullanabilir; örneğin
[Visual Studio Code için Rust analyzer eklentisi][vscode].

Kurulum talimatları için `rust-analyzer` projesinin [ana sayfasını][rust-analyzer]<!-- ignore -->
ziyaret edin, ardından kullandığınız IDE'de dil sunucusu desteğini yükleyin. IDE'niz
otomatik tamamlama, tanıma gitme ve satır içi hatalar gibi yetenekler kazanacaktır.

[rustfmt]: https://github.com/rust-lang/rustfmt
[editions]: appendix-05-editions.md
[clippy]: https://github.com/rust-lang/rust-clippy
[rust-analyzer]: https://rust-analyzer.github.io
[lsp]: http://langserver.org/
[vscode]: https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer
