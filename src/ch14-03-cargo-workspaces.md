## Cargo Workspace'leri {#cargo-workspaces}

12. Bölüm'de bir binary crate ve bir library crate içeren bir paket oluşturmuştuk. Projeniz geliştikçe library crate'in büyümeye devam ettiğini fark edebilir ve paketinizi daha fazla library crate'e bölmek isteyebilirsiniz. Cargo, birlikte geliştirilen birden fazla ilgili paketi yönetmeye yardımcı olabilecek _workspace_ adlı bir özellik sunar.

### Bir Workspace Oluşturma {#creating-a-workspace}

Bir _workspace_, aynı _Cargo.lock_ dosyasını ve çıktı dizinini paylaşan bir dizi pakettir. Bir workspace kullanarak bir proje yapalım; workspace'in yapısına odaklanabilmek için basit kod kullanacağız. Bir workspace'i yapılandırmanın birden çok yolu vardır; biz yalnızca yaygın bir yolunu göstereceğiz. Bir binary ve iki kütüphane içeren bir workspace'imiz olacak. Ana işlevselliği sağlayacak olan binary, iki kütüphaneye bağımlı olacak. Kütüphanelerden biri bir `add_one` işlevi, diğeri ise bir `add_two` işlevi sağlayacak. Bu üç crate aynı workspace'in parçası olacak. Workspace için yeni bir dizin oluşturarak başlayalım:

```console
$ mkdir add
$ cd add
```

Ardından _add_ dizininde tüm workspace'i yapılandıracak _Cargo.toml_ dosyasını oluştururuz. Bu dosyada bir `[package]` bölümü olmayacak. Bunun yerine, workspace'e üyeler eklememize olanak tanıyan bir `[workspace]` bölümüyle başlayacak. Ayrıca `resolver` değerini `"3"` olarak ayarlayarak workspace'imizde Cargo'nun resolver algoritmasının en yeni ve en gelişmiş sürümünü kullanmaya özen gösteriyoruz:

<span class="filename">Dosya adı: Cargo.toml</span>

```toml
{{#include ../listings/ch14-more-about-cargo/no-listing-01-workspace/add/Cargo.toml}}
```

Ardından, _add_ dizini içinde `cargo new` komutunu çalıştırarak `adder` binary crate'ini oluşturacağız:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/output-only-01-adder-crate/add
remove `members = ["adder"]` from Cargo.toml
rm -rf adder
cargo new adder
copy output below
-->

```console
$ cargo new adder
     Created binary (application) `adder` package
      Adding `adder` as member of workspace at `file:///projects/add`
```

Bir workspace içinde `cargo new` çalıştırmak, yeni oluşturulan paketi workspace _Cargo.toml_ dosyasındaki `[workspace]` tanımında `members` anahtarına da otomatik olarak ekler; şöyle:

```toml
{{#include ../listings/ch14-more-about-cargo/output-only-01-adder-crate/add/Cargo.toml}}
```

Bu noktada `cargo build` çalıştırarak workspace'i derleyebiliriz. _add_ dizininizdeki dosyalar şöyle görünmelidir:

```text
├── Cargo.lock
├── Cargo.toml
├── adder
│   ├── Cargo.toml
│   └── src
│       └── main.rs
└── target
```

Workspace'in üst düzeyinde, derlenmiş çıktıların yerleştirileceği tek bir _target_ dizini vardır; `adder` paketinin kendi _target_ dizini yoktur. _adder_ dizini içinden `cargo build` çalıştırsak bile derlenmiş çıktılar _add/adder/target_ yerine yine _add/target_ içine yerleşecektir. Cargo bir workspace'teki _target_ dizinini bu şekilde yapılandırır, çünkü bir workspace içindeki crate'lerin birbirine bağımlı olması amaçlanır. Her crate'in kendi _target_ dizini olsaydı, her crate çıktıları kendi _target_ dizinine yerleştirmek için workspace'teki diğer crate'lerin her birini yeniden derlemek zorunda kalırdı. Tek bir _target_ dizinini paylaşarak crate'ler gereksiz yeniden derlemelerden kaçınabilir.

### Workspace'te İkinci Paketi Oluşturma {#creating-the-second-package-in-the-workspace}

Şimdi workspace'te başka bir üye paket oluşturalım ve ona `add_one` adını verelim. Adı `add_one` olan yeni bir library crate oluşturun:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/output-only-02-add-one/add
remove `"add_one"` from `members` list in Cargo.toml
rm -rf add_one
cargo new add_one --lib
copy output below
-->

```console
$ cargo new add_one --lib
     Created library `add_one` package
      Adding `add_one` as member of workspace at `file:///projects/add`
```

Üst düzey _Cargo.toml_ artık _add_one_ yolunu `members` listesine dahil edecektir:

<span class="filename">Dosya adı: Cargo.toml</span>

```toml
{{#include ../listings/ch14-more-about-cargo/no-listing-02-workspace-with-two-crates/add/Cargo.toml}}
```

_add_ dizininiz artık şu dizinleri ve dosyaları içermelidir:

```text
├── Cargo.lock
├── Cargo.toml
├── add_one
│   ├── Cargo.toml
│   └── src
│       └── lib.rs
├── adder
│   ├── Cargo.toml
│   └── src
│       └── main.rs
└── target
```

_add_one/src/lib.rs_ dosyasında bir `add_one` fonksiyonu ekleyelim:

<span class="filename">Dosya adı: add_one/src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch14-more-about-cargo/no-listing-02-workspace-with-two-crates/add/add_one/src/lib.rs}}
```

Artık binary'mizi içeren `adder` paketinin, library'mizi içeren `add_one` paketine bağımlı olmasını sağlayabiliriz. İlk olarak, _adder/Cargo.toml_ dosyasına `add_one` için bir path bağımlılığı eklememiz gerekir.

<span class="filename">Dosya adı: adder/Cargo.toml</span>

```toml
{{#include ../listings/ch14-more-about-cargo/no-listing-02-workspace-with-two-crates/add/adder/Cargo.toml:6:7}}
```

Cargo, bir workspace'teki crate'lerin birbirine bağımlı olacağını varsaymaz; bu nedenle bağımlılık ilişkilerini açıkça belirtmemiz gerekir.

Şimdi `adder` crate'inde (`add_one` crate'inden gelen) `add_one` fonksiyonunu kullanalım. _adder/src/main.rs_ dosyasını açın ve Listing 14-7'de olduğu gibi `add_one` fonksiyonunu çağırması için `main` fonksiyonunu değiştirin.

<Listing number="14-7" file-name="adder/src/main.rs" caption="`add_one` library crate'ini `adder` crate'inden kullanma">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-07/add/adder/src/main.rs}}
```

</Listing>

Üst düzey _add_ dizininde `cargo build` komutunu çalıştırarak workspace'i derleyelim!

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/listing-14-07/add
cargo build
copy output below; the output updating script doesn't handle subdirectories in paths properly
-->

```console
$ cargo build
   Compiling add_one v0.1.0 (file:///projects/add/add_one)
   Compiling adder v0.1.0 (file:///projects/add/adder)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.22s
```

Binary crate'i _add_ dizininden çalıştırmak için `-p` argümanını ve `cargo run` ile paket adını kullanarak workspace'te hangi paketi çalıştırmak istediğimizi belirtebiliriz:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/listing-14-07/add
cargo run -p adder
copy output below; the output updating script doesn't handle subdirectories in paths properly
-->

```console
$ cargo run -p adder
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running `target/debug/adder`
Hello, world! 10 plus one is 11!
```

Bu, `add_one` crate'ine bağımlı olan _adder/src/main.rs_ içindeki kodu çalıştırır.

<!-- Old headings. Do not remove or links may break. -->

<a id="depending-on-an-external-package-in-a-workspace"></a>

### Harici Bir Pakete Bağımlı Olmak {#depending-on-an-external-package}

Çalışma alanının, her crate'in kendi dizininde ayrı bir _Cargo.lock_ dosyası bulundurmak yerine en üst düzeyde yalnızca tek bir _Cargo.lock_ dosyasına sahip olduğuna dikkat edin. Bu, tüm crate'lerin tüm bağımlılıkların aynı sürümünü kullanmasını sağlar. _adder/Cargo.toml_ ve _add_one/Cargo.toml_ dosyalarına `rand` paketini eklersek, Cargo bunların her ikisini de `rand`'in tek bir sürümüne çözer ve bunu tek _Cargo.lock_ dosyasına kaydeder. Çalışma alanındaki tüm crate'lerin aynı bağımlılıkları kullanmasını sağlamak, crate'lerin her zaman birbiriyle uyumlu olacağı anlamına gelir. `add_one` crate'inde `rand` crate'ini kullanabilmek için _add_one/Cargo.toml_ dosyasındaki `[dependencies]` bölümüne `rand` crate'ini ekleyelim:

<!-- When updating the version of `rand` used, also update the version of
`rand` used in these files so they all match:

* ch01-01-installation.md
* ch02-00-guessing-game-tutorial.md
* ch07-04-bringing-paths-into-scope-with-the-use-keyword.md
-->

<span class="filename">Dosya adı: add_one/Cargo.toml</span>

```toml
{{#include ../listings/ch14-more-about-cargo/no-listing-03-workspace-with-external-dependency/add/add_one/Cargo.toml:6:7}}
```

Artık _add_one/src/lib.rs_ dosyasına `use rand;` ekleyebiliriz ve _add_ dizininde `cargo build` komutunu çalıştırarak tüm çalışma alanını derlemek `rand` crate'ini getirip derleyecektir. Kapsama getirdiğimiz `rand`'e başvurmadığımız için bir uyarı alacağız:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/no-listing-03-workspace-with-external-dependency/add
cargo build
copy output below; the output updating script doesn't handle subdirectories in paths properly
-->

```console
$ cargo build
    Updating crates.io index
  Downloaded rand v0.10.1
   --snip--
   Compiling rand v0.10.1
   Compiling add_one v0.1.0 (file:///projects/add/add_one)
warning: unused import: `rand`
 --> add_one/src/lib.rs:1:5
  |
1 | use rand;
  |     ^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `add_one` (lib) generated 1 warning (run `cargo fix --lib -p add_one` to apply 1 suggestion)
   Compiling adder v0.1.0 (file:///projects/add/adder)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
```

Üst düzey _Cargo.lock_ artık `add_one`'ün `rand`'e olan bağımlılığı hakkında bilgi içerir. Ancak, `rand` çalışma alanının bir yerinde kullanılsa da, _Cargo.toml_ dosyalarına `rand` eklemedikçe çalışma alanındaki diğer crate'lerde onu kullanamayız. Örneğin, `adder` paketi için _adder/src/main.rs_ dosyasına `use rand;` eklersek bir hata alırız:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/output-only-03-use-rand/add
cargo build
copy output below; the output updating script doesn't handle subdirectories in paths properly
-->

```console
$ cargo build
  --snip--
   Compiling adder v0.1.0 (file:///projects/add/adder)
error[E0432]: unresolved import `rand`
 --> adder/src/main.rs:2:5
  |
2 | use rand;
  |     ^^^^ no external crate `rand`
```

Bunu düzeltmek için `adder` paketinin _Cargo.toml_ dosyasını düzenleyin ve `rand`'nin de bunun için bir bağımlılık olduğunu belirtin. `adder` paketini derlemek, _Cargo.lock_ içindeki `adder` için bağımlılıklar listesine `rand` ekleyecektir, ancak `rand`'ün ek kopyaları indirilmeyecektir. Cargo, çalışma alanındaki her pakette bulunan ve `rand` paketini kullanan her crate'in, uyumlu `rand` sürümleri belirttikleri sürece aynı sürümü kullanmasını sağlayacaktır; bu da bizden yer tasarrufu sağlar ve çalışma alanındaki crate'lerin birbiriyle uyumlu olmasını garanti eder.

Çalışma alanındaki crate'ler aynı bağımlılığın uyumsuz sürümlerini belirtirse, Cargo bunların her birini çözecek, ancak yine de mümkün olduğunca az sürüm çözmeye çalışacaktır.

### Bir Workspace'e Test Ekleme {#adding-a-test-to-a-workspace}

Başka bir geliştirme olarak, `add_one` crate'i içinde `add_one::add_one` fonksiyonuna bir test ekleyelim:

<span class="filename">Dosya adı: add_one/src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch14-more-about-cargo/no-listing-04-workspace-with-tests/add/add_one/src/lib.rs}}
```

Şimdi üst düzey _add_ dizininde `cargo test` komutunu çalıştırın. Bu gibi yapılandırılmış bir workspace'te `cargo test` çalıştırmak, workspace'teki tüm crate'lerin testlerini çalıştıracaktır:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/no-listing-04-workspace-with-tests/add
cargo test
copy output below; the output updating script doesn't handle subdirectories in
paths properly
-->

```console
$ cargo test
   Compiling add_one v0.1.0 (file:///projects/add/add_one)
   Compiling adder v0.1.0 (file:///projects/add/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.20s
     Running unittests src/lib.rs (target/debug/deps/add_one-93c49ee75dc46543)

running 1 test
test tests::it_works ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/adder-3a47283c568d2b6a)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests add_one

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Çıktının ilk bölümü, `add_one` crate'indeki `it_works` testinin geçtiğini gösterir. Sonraki bölüm, `adder` crate'inde sıfır test bulunduğunu, son bölüm ise `add_one` crate'inde sıfır dokümantasyon testi bulunduğunu gösterir.

Ayrıca, test etmek istediğimiz crate'in adını belirterek `-p` flag'ini kullanarak üst düzey dizinden bir workspace'teki belirli bir crate'in testlerini çalıştırabiliriz:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/no-listing-04-workspace-with-tests/add
cargo test -p add_one
copy output below; the output updating script doesn't handle subdirectories in paths properly
-->

```console
$ cargo test -p add_one
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/add_one-93c49ee75dc46543)

running 1 test
test tests::it_works ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests add_one

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Bu çıktı, `cargo test` komutunun yalnızca `add_one` crate'inin testlerini çalıştırdığını ve `adder` crate'inin testlerini çalıştırmadığını gösterir.

Workspace'teki crate'leri [crates.io](https://crates.io/)<!-- ignore --> üzerine yayımlarsanız, workspace'teki her crate'in ayrı ayrı yayımlanması gerekecektir. `cargo test` gibi, yayımlamak istediğimiz crate'in adını belirterek `-p` flag'ini kullanarak workspace'imizdeki belirli bir crate'i yayımlayabiliriz.

Ek alıştırma için, `add_one` crate'ine benzer bir şekilde bu workspace'e bir `add_two` crate'i ekleyin!

Projeniz büyüdükçe bir workspace kullanmayı düşünün: Tek bir büyük kod yığını yerine daha küçük, anlaşılması daha kolay bileşenlerle çalışmanızı sağlar. Ayrıca, crate'leri bir workspace içinde tutmak, sıklıkla aynı anda değiştiriliyorlarsa crate'ler arasındaki koordinasyonu kolaylaştırabilir.
