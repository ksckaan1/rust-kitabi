## Merhaba, Cargo! {#hello-cargo}

Cargo, Rust'ın derleme sistemi ve paket yöneticisidir. Çoğu Rustacean, Rust projelerini yönetmek için bu aracı kullanır; çünkü Cargo kodunuzu derlemek, kodunuzun bağımlı olduğu kütüphaneleri indirmek ve bu kütüphaneleri derlemek gibi birçok görevi sizin için yerine getirir. (Kodunuzun ihtiyaç duyduğu kütüphanelere _bağımlılık_ deriz.)

Şimdiye kadar yazdığımız gibi en basit Rust programlarının hiçbir bağımlılığı yoktur. "Hello, world!" projesini Cargo ile derlemiş olsaydık, Cargo'nun yalnızca kodunuzu derleme kısmını kullanırdı. Daha karmaşık Rust programları yazdıkça bağımlılıklar ekleyeceksiniz ve bir projeye Cargo ile başlarsanız, bağımlılık eklemek çok daha kolay olacaktır.

Rust projelerinin büyük çoğunluğu Cargo kullandığından, bu kitabın geri kalanı da sizin Cargo kullandığınızı varsayar. Rust'ı ["Kurulum"][installation]<!-- ignore --> bölümünde anlatılan resmi yükleyicileri kullanarak yüklediyseniz, Cargo Rust ile birlikte kurulu gelir. Rust'ı başka bir yolla yüklediyseniz, terminalinize aşağıdakini girerek Cargo'nun kurulu olup olmadığını kontrol edin:

```console
$ cargo --version
```

Bir sürüm numarası görüyorsanız, kurdunuz demektir! `command
not found` gibi bir hata görüyorsanız, Cargo'yu ayrı olarak nasıl kuracağınızı belirlemek için kullandığınız yükleme yönteminin belgelerine bakın.

### Cargo ile Proje Oluşturma {#creating-a-project-with-cargo}

Cargo kullanarak yeni bir proje oluşturalım ve bunun orijinal "Hello, world!" projemizden nasıl farklılaştığına bakalım. _projects_ dizininize (ya da kodunuzu saklamaya karar verdiğiniz herhangi bir yere) geri dönün. Ardından, herhangi bir işletim sisteminde aşağıdakileri çalıştırın:

```console
$ cargo new hello_cargo
$ cd hello_cargo
```

İlk komut _hello_cargo_ adında yeni bir dizin ve proje oluşturur. Projemizi _hello_cargo_ olarak adlandırdık ve Cargo dosyalarını aynı adlı bir dizinde oluşturur.

_hello_cargo_ dizinine gidin ve dosyaları listeleyin. Cargo'nun bizim için iki dosya ve bir dizin oluşturduğunu göreceksiniz: bir _Cargo.toml_ dosyası ve içinde bir _main.rs_ dosyası bulunan bir _src_ dizini.

Ayrıca bir _.gitignore_ dosyasıyla birlikte yeni bir Git deposu da başlattı. Mevcut bir Git deposu içinde `cargo new` çalıştırırsanız Git dosyaları oluşturulmaz; `cargo new --vcs=git` kullanarak bu davranışı geçersiz kılabilirsiniz.

> Not: Git yaygın bir sürüm kontrol sistemidir. `--vcs` bayrağını kullanarak `cargo new` komutunu farklı bir sürüm kontrol sistemi kullanacak şekilde ya da hiçbir sürüm kontrol sistemi kullanmayacak şekilde değiştirebilirsiniz. Kullanılabilir seçenekleri görmek için `cargo new --help` komutunu çalıştırın.

Tercih ettiğiniz metin düzenleyicide _Cargo.toml_ dosyasını açın. Listing 1-2'deki koda benzer görünmelidir.

<Listing number="1-2" file-name="Cargo.toml" caption="`cargo new` tarafından oluşturulan *Cargo.toml* içeriği">

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
```

</Listing>

Bu dosya, Cargo'nun yapılandırma biçimi olan [_TOML_][toml]<!-- ignore --> (_Tom's Obvious, Minimal Language_) biçimindedir.

İlk satır olan `[package]`, izleyen ifadelerin bir paketi yapılandırdığını belirten bir bölüm başlığıdır. Bu dosyaya daha fazla bilgi ekledikçe başka bölümler de ekleyeceğiz.

Sonraki üç satır, Cargo'nun programınızı derlemek için ihtiyaç duyduğu yapılandırma bilgilerini ayarlar: ad, sürüm ve kullanılacak Rust edition'ı. `edition` anahtarından [Ek E][appendix-e]<!-- ignore --> bölümünde bahsedeceğiz.

Son satır olan `[dependencies]`, projenizin bağımlılıklarını listeleyebileceğiniz bir bölümün başlangıcıdır. Rust'ta kod paketleri _crate_ olarak adlandırılır. Bu proje için başka crate'e ihtiyacımız olmayacak, ancak Bölüm 2'deki ilk projede ihtiyacımız olacak, o zaman bu bağımlılıklar bölümünü kullanacağız.

Şimdi _src/main.rs_ dosyasını açın ve bir göz atın:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
fn main() {
    println!("Hello, world!");
}
```

Cargo sizin için, Listing 1-1'de yazdığımız gibi bir "Hello, world!" programı oluşturdu! Şimdiye kadar projemiz ile Cargo'nun oluşturduğu proje arasındaki farklar şunlardır: Cargo kodu _src_ dizinine yerleştirdi ve üst dizinde bir _Cargo.toml_ yapılandırma dosyamız var.

Cargo, kaynak dosyalarınızın _src_ dizini içinde bulunmasını bekler. Üst düzey proje dizini yalnızca README dosyaları, lisans bilgileri, yapılandırma dosyaları ve kodunuzla ilgili olmayan diğer şeyler içindir. Cargo kullanmak projelerinizi düzenlemenize yardımcı olur. Her şeyin bir yeri vardır ve her şey yerindedir.

Bizim "Hello, world!" projesinde yaptığımız gibi Cargo kullanmayan bir proje başlattıysanız, bunu Cargo kullanan bir projeye dönüştürebilirsiniz. Proje kodunu _src_ dizinine taşıyın ve uygun bir _Cargo.toml_ dosyası oluşturun. Bu _Cargo.toml_ dosyasını elde etmenin kolay bir yolu, sizin için otomatik olarak oluşturacak olan `cargo init` komutunu çalıştırmaktır.

### Bir Cargo Projesini Derleme ve Çalıştırma {#building-and-running-a-cargo-project}

Şimdi “Hello, world!” programını Cargo ile derleyip çalıştırdığımızda nelerin farklı olduğuna bakalım! _hello_cargo_ dizininizden aşağıdaki komutu girerek projenizi derleyin:

```console
$ cargo build
   Compiling hello_cargo v0.1.0 (file:///projects/hello_cargo)
    Finished dev [unoptimized + debuginfo] target(s) in 2.85 secs
```

Bu komut, çalıştırılabilir dosyayı geçerli dizininizde değil, _target/debug/hello_cargo_ (veya Windows'ta _target\debug\hello_cargo.exe_) içinde oluşturur. Varsayılan derleme bir debug derlemesi olduğundan Cargo, binary'yi _debug_ adlı bir dizine koyar. Çalıştırılabilir dosyayı şu komutla çalıştırabilirsiniz:

```console
$ ./target/debug/hello_cargo # veya Windows'ta .\target\debug\hello_cargo.exe
Hello, world!
```

Her şey yolunda giderse terminale `Hello, world!` yazdırılmalıdır. `cargo build` komutunu ilk kez çalıştırmak ayrıca Cargo'nun üst düzeyde yeni bir dosya oluşturmasına neden olur: _Cargo.lock_. Bu dosya, projenizdeki bağımlılıkların tam sürümlerini izler. Bu projede bağımlılık yoktur, dolayısıyla dosya biraz yalındır. Bu dosyayı hiçbir zaman elle değiştirmeniz gerekmeyecek; Cargo içeriğini sizin için yönetir.

Az önce bir projeyi `cargo build` ile derledik ve `./target/debug/hello_cargo` ile çalıştırdık; ancak kodu derleyip ortaya çıkan çalıştırılabilir dosyayı tek bir komutta çalıştırmak için `cargo run` da kullanabiliriz:

```console
$ cargo run
    Finished dev [unoptimized + debuginfo] target(s) in 0.0 secs
     Running `target/debug/hello_cargo`
Hello, world!
```

`cargo run` kullanmak, önce `cargo
build` komutunu çalıştırmayı hatırlayıp ardından binary'nin tam yolunu kullanmaktan daha uygundur; bu yüzden çoğu geliştirici `cargo
run` kullanır.

Bu kez Cargo'nun `hello_cargo` programını derlediğini gösteren bir çıktı görmediğimize dikkat edin. Cargo, dosyaların değişmediğini anladı; bu yüzden projeyi yeniden derlemedi, yalnızca binary'yi çalıştırdı. Kaynak kodunuzu değiştirmiş olsaydınız Cargo, projeyi çalıştırmadan önce yeniden derlerdi ve şu çıktıyı görürdünüz:

```console
$ cargo run
   Compiling hello_cargo v0.1.0 (file:///projects/hello_cargo)
    Finished dev [unoptimized + debuginfo] target(s) in 0.33 secs
     Running `target/debug/hello_cargo`
Hello, world!
```

Cargo ayrıca `cargo check` adlı bir komut da sağlar. Bu komut, kodunuzun derlendiğinden emin olmak için hızlıca kontrol yapar ancak çalıştırılabilir bir dosya üretmez:

```console
$ cargo check
   Checking hello_cargo v0.1.0 (file:///projects/hello_cargo)
    Finished dev [unoptimized + debuginfo] target(s) in 0.32 secs
```

Neden çalıştırılabilir bir dosya istemeyesiniz ki? Çoğu zaman `cargo check`, çalıştırılabilir bir dosya üretme adımını atladığı için `cargo build`'ten çok daha hızlıdır. Kod yazarken çalışmanızı sürekli kontrol ediyorsanız, `cargo check` kullanmak projenizin hâlâ derlenip derlenmediğini size bildirme sürecini hızlandıracaktır! Bu nedenle birçok Rustacean, programını yazarken derlendiğinden emin olmak için düzenli olarak `cargo check` çalıştırır. Ardından çalıştırılabilir dosyayı kullanmaya hazır olduklarında `cargo build` çalıştırırlar.

Şimdiye kadar Cargo hakkında öğrendiklerimizi özetleyelim:

- `cargo new` kullanarak bir proje oluşturabiliriz.
- `cargo build` kullanarak bir proje derleyebiliriz.
- `cargo run` kullanarak bir projeyi tek adımda derleyip çalıştırabiliriz.
- Hataları kontrol etmek için binary üretmeden bir projeyi `cargo check` kullanarak derleyebiliriz.
- Cargo, derlemenin sonucunu kodumuzla aynı dizinde saklamak yerine _target/debug_ dizininde saklar.

Cargo kullanmanın ek bir avantajı da, komutların hangi işletim sisteminde çalıştığınızdan bağımsız olarak aynı olmasıdır. Dolayısıyla bu noktadan itibaren Linux ve macOS ile Windows için ayrı talimatlar vermeyeceğiz.

### Release için Derleme {#building-for-release}

Projeniz sonunda release için hazır olduğunda, optimizasyonlarla derlemek için `cargo build
--release` komutunu kullanabilirsiniz. Bu komut, _target/debug_ yerine _target/release_
içinde bir çalıştırılabilir dosya oluşturacaktır. Optimizasyonlar Rust kodunuzun daha hızlı
çalışmasını sağlar, ancak bunları açmak programınızın derlenme süresini uzatır. Bu yüzden
iki farklı profil vardır: biri geliştirme içindir, hızlı ve sık sık yeniden derleme yapmak
istediğiniz zamanlarda kullanılır; diğeri ise kullanıcıya vereceğiniz nihai programı
derlemek içindir, tekrar tekrar yeniden derlenmez ve olabildiğince hızlı çalışır. Kodunuzun
çalışma süresini ölçüyorsanız, `cargo build --release` komutunu çalıştırdığınızdan ve
ölçümü _target/release_ içindeki çalıştırılabilir dosyayla yaptığınızdan emin olun.

<!-- Old headings. Do not remove or links may break. -->
<a id="cargo-as-convention"></a>

### Cargo'nun Konvansiyonlarından Yararlanmak {#leveraging-cargos-conventions}

Basit projelerde Cargo, yalnızca `rustc` kullanmaya kıyasla çok fazla değer sunmaz, ancak
programlarınız karmaşıklaştıkça kendi değerini kanıtlayacaktır. Programlar birden fazla
dosyaya yayıldığında ya da bir bağımlılığa ihtiyaç duyduğunda, derlemeyi Cargo'nun
koordine etmesine izin vermek çok daha kolaydır.

`hello_cargo` projesi basit olsa da, artık Rust kariyerinizin geri kalanında kullanacağınız
gerçek araçların çoğunu kullanıyor. Aslında, mevcut herhangi bir proje üzerinde çalışmak
için aşağıdaki komutları kullanarak kodu Git ile çekebilir, o projenin dizinine geçebilir ve
derleyebilirsiniz:

```console
$ git clone example.org/someproject
$ cd someproject
$ cargo build
```

Cargo hakkında daha fazla bilgi için [belgelerine][cargo] göz atın.

## Özet {#summary}

Rust yolculuğunuza şimdiden harika bir başlangıç yaptınız! Bu bölümde şunları öğrendiniz:

- `rustup` kullanarak Rust'ın en son kararlı sürümünü kurmak.
- Daha yeni bir Rust sürümüne güncelleme yapmak.
- Yerel olarak kurulu belgeleri açmak.
- `rustc` ile doğrudan bir "Merhaba, dünya!" programı yazıp çalıştırmak.
- Cargo'nun kurallarına uygun yeni bir proje oluşturup çalıştırmak.

Rust kodu okumaya ve yazmaya alışmak için daha kapsamlı bir program oluşturmak için harika bir zaman. Bu yüzden 2. Bölüm'de bir tahmin oyunu programı oluşturacağız. Rust'ta yaygın programlama kavramlarının nasıl çalıştığını öğrenerek başlamayı tercih ederseniz 3. Bölüm'e bakıp ardından 2. Bölüm'e dönebilirsiniz.

[installation]: ch01-01-installation.html#installation
[toml]: https://toml.io
[appendix-e]: appendix-05-editions.html
[cargo]: https://doc.rust-lang.org/cargo/
