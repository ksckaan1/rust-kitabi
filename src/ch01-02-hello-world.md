## Merhaba, Dünya! {#hello-world}

Rust'ı kurduğunuza göre artık ilk Rust programınızı yazma zamanı geldi. Yeni bir dil öğrenirken ekrana `Hello, world!` metnini yazdıran küçük bir program yazmak gelenekseldir; biz de burada aynısını yapacağız!

> Not: Bu kitap, komut satırıyla temel düzeyde bir aşinalık varsayar. Rust; düzenleyiciniz, araçlarınız ya da kodunuzun nerede yaşadığı konusunda özel bir dayatma yapmaz. Dolayısıyla komut satırı yerine bir IDE kullanmayı tercih ediyorsanız, en sevdiğiniz IDE'yi kullanmaktan çekinmeyin. Günümüzde birçok IDE bir miktar Rust desteğine sahiptir; ayrıntılar için IDE'nin belgelerine göz atın. Rust ekibi, `rust-analyzer` aracılığıyla harika bir IDE desteği sağlamaya odaklanmıştır. Daha fazla ayrıntı için [Ek D][devtools]<!-- ignore --> bölümüne bakın.

<!-- Old headings. Do not remove or links may break. -->
<a id="creating-a-project-directory"></a>

### Proje Dizinini Kurma {#project-directory-setup}

Rust kodunuzu saklayacağınız bir dizin oluşturarak başlayacaksınız. Kodunuzun nerede yaşadığı Rust için önemli değildir; ancak bu kitaptaki alıştırmalar ve projeler için ev dizininizde bir _projects_ dizini oluşturmanızı ve tüm projelerinizi orada tutmanızı öneriyoruz.

Bir terminal açın ve bir _projects_ dizini ile bu dizinin içinde "Hello, world!" projesine ait bir dizin oluşturmak için aşağıdaki komutları girin.

Linux, macOS ve Windows üzerindeki PowerShell için şunu girin:

```console
$ mkdir ~/projects
$ cd ~/projects
$ mkdir hello_world
$ cd hello_world
```

Windows CMD için şunu girin:

```cmd
> mkdir "%USERPROFILE%\projects"
> cd /d "%USERPROFILE%\projects"
> mkdir hello_world
> cd hello_world
```

<!-- Old headings. Do not remove or links may break. -->
<a id="writing-and-running-a-rust-program"></a>

### Rust Programının Temelleri {#rust-program-basics}

Ardından yeni bir kaynak dosya oluşturun ve adını _main.rs_ koyun. Rust dosyaları her zaman _.rs_ uzantısıyla biter. Dosya adınızda birden fazla sözcük kullanıyorsanız, bunları ayırmak için alt çizgi kullanmak gelenekseldir. Örneğin, _helloworld.rs_ yerine _hello_world.rs_ kullanın.

Şimdi yeni oluşturduğunuz _main.rs_ dosyasını açın ve Listing 1-1'deki kodu girin.

<Listing number="1-1" file-name="main.rs" caption="`Hello, world!` yazdıran bir program">

```rust
fn main() {
    println!("Hello, world!");
}
```

</Listing>

Dosyayı kaydedin ve _~/projects/hello_world_ dizinindeki terminal pencerenize dönün. Linux veya macOS'ta dosyayı derleyip çalıştırmak için aşağıdaki komutları girin:

```console
$ rustc main.rs
$ ./main
Hello, world!
```

Windows'ta `./main` yerine `.\main` komutunu girin:

```powershell
> rustc main.rs
> .\main
Hello, world!
```

İşletim sisteminiz ne olursa olsun, terminale `Hello, world!` stringi yazdırılmalıdır. Bu çıktıyı görmüyorsanız, yardım almanın yolları için Kurulum bölümünün [“Sorun Giderme”][troubleshooting]<!-- ignore --> kısmına dönüp bakın.

`Hello, world!` yazdırıldıysa tebrikler! Resmen bir Rust programı yazmış oldunuz. Bu da sizi bir Rust programcısı yapıyor—hoş geldiniz!

<!-- Old headings. Do not remove or links may break. -->

<a id="anatomy-of-a-rust-program"></a>

### Bir Rust Programının Anatomisi {#the-anatomy-of-a-rust-program}

Bu “Hello, world!” programını ayrıntılı olarak inceleyelim. Bulmacanın ilk parçası şöyle:

```rust
fn main() {

}
```

Bu satırlar `main` adında bir function tanımlar. `main` function'ı özeldir: Her çalıştırılabilir Rust programında her zaman ilk çalışan kod odur. Burada ilk satır, parametre almayan ve hiçbir şey döndürmeyen `main` adında bir function bildirir. Parametreler olsaydı, parantezlerin (`()`) içine yazılırdı.

Function gövdesi `{}` içine alınır. Rust, tüm function gövdelerinin süslü parantezlerle sarılmasını gerektirir. Açılış süslü parantezini function bildirimiyle aynı satıra, aralarında bir boşluk bırakarak yerleştirmek iyi bir üsluptur.

> Not: Rust projeleri genelinde standart bir üsluba bağlı kalmak istiyorsanız, kodunuzu belirli bir üslupta biçimlendirmek için `rustfmt` adlı otomatik biçimlendirme aracını kullanabilirsiniz (`rustfmt` hakkında daha fazlası için [Ek D][devtools]<!-- ignore -->). Rust ekibi bu aracı, `rustc` gibi, standart Rust dağıtımına dahil etmiştir; dolayısıyla bilgisayarınızda zaten yüklü olmalıdır!

`main` function'ının gövdesi şu kodu içerir:

```rust
println!("Hello, world!");
```

Bu küçük programdaki tüm işi bu satır yapar: Ekrana metin yazdırır. Burada dikkat edilmesi gereken üç önemli ayrıntı vardır.

Birincisi, `println!` bir Rust macro'sunu çağırır. Bunun yerine bir function çağırsaydı, `println` olarak yazılırdı (`!` olmadan). Rust macro'ları, Rust sözdizimini genişletmek için kod üreten kod yazmanın bir yoludur; bunları [Bölüm 20][ch20-macros]<!-- ignore -->'de daha ayrıntılı olarak ele alacağız. Şimdilik yalnızca `!` kullanmanın normal bir function yerine bir macro çağırdığınız anlamına geldiğini ve macro'ların her zaman function'larla aynı kurallara uymadığını bilmeniz yeterlidir.

İkincisi, `"Hello, world!"` string'ini görürsünüz. Bu string'i `println!`'e bir argüman olarak iletiriz ve string ekrana yazdırılır.

Üçüncüsü, satırı bir noktalı virgülle (`;`) bitiririz; bu, bu ifadenin sona erdiğini ve bir sonrakine başlamaya hazır olunduğunu belirtir. Rust kodunun çoğu satırı noktalı virgülle biter.

<!-- Old headings. Do not remove or links may break. -->
<a id="compiling-and-running-are-separate-steps"></a>

### Derleme ve Çalıştırma {#compilation-and-execution}

Az önce yeni oluşturduğunuz bir programı çalıştırdınız; gelin bu süreçteki her adımı inceleyelim.

Bir Rust programını çalıştırmadan önce, `rustc` komutunu girip kaynak dosyanızın adını vererek Rust derleyicisini kullanmalı ve onu derlemelisiniz, şöyle:

```console
$ rustc main.rs
```

C veya C++ geçmişiniz varsa bunun `gcc` ya da `clang` kullanımına benzediğini fark edeceksiniz. Derleme başarılı olduktan sonra Rust ikili bir çalıştırılabilir dosya üretir.

Linux, macOS ve Windows üzerindeki PowerShell'de, shell'inizde `ls` komutunu girerek çalıştırılabilir dosyayı görebilirsiniz:

```console
$ ls
main  main.rs
```

Linux ve macOS'ta iki dosya görürsünüz. Windows'ta PowerShell kullanırken, CMD ile göreceğiniz aynı üç dosyayı görürsünüz. Windows'ta CMD ile aşağıdakini girersiniz:

```cmd
> dir /B %= /B seçeneği yalnızca dosya adlarını göstermeyi söyler =%
main.exe
main.pdb
main.rs
```

Bu, _.rs_ uzantılı kaynak kod dosyasını, çalıştırılabilir dosyayı (Windows'ta _main.exe_, diğer tüm platformlarda _main_) ve Windows kullanırken _.pdb_ uzantılı hata ayıklama bilgisi içeren bir dosyayı gösterir. Buradan _main_ ya da _main.exe_ dosyasını şöyle çalıştırırsınız:

```console
$ ./main # veya Windows'ta .\main
```

Eğer _main.rs_ “Hello, world!” programınızsa, bu satır terminalinize `Hello,
world!` yazar.

Ruby, Python veya JavaScript gibi dinamik bir dile daha aşinaysanız, bir programı derleme ve çalıştırma adımlarının ayrı olmasına alışkın olmayabilirsiniz. Rust, _ahead-of-time derlenen_ bir dildir; yani bir programı derleyip çalıştırılabilir dosyayı başka birine verebilirsiniz ve o kişi Rust kurulu olmasa bile onu çalıştırabilir. Birine _.rb_, _.py_ veya _.js_ dosyası verirseniz, ilgili dilin Ruby, Python ya da JavaScript implementasyonunun kurulu olması gerekir (sırasıyla). Ancak bu dillerde programınızı derlemek ve çalıştırmak için yalnızca tek bir komut gerekir. Dil tasarımında her şey bir ödünleşimdir.

Yalnızca `rustc` ile derlemek basit programlar için yeterlidir; ancak projeniz büyüdükçe tüm seçenekleri yönetmek ve kodunuzu paylaşmayı kolaylaştırmak isteyeceksiniz. Sırada, gerçek dünyadaki Rust programlarını yazmanıza yardımcı olacak Cargo aracını tanıtacağız.

[troubleshooting]: ch01-01-installation.html#troubleshooting
[devtools]: appendix-04-useful-development-tools.html
[ch20-macros]: ch20-05-macros.html
