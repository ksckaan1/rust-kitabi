## Kurulum {#installation}

İlk adım Rust'ı kurmaktır. Rust'ı, Rust sürümlerini ve ilgili araçları yönetmek için bir komut satırı aracı olan `rustup` üzerinden indireceğiz. İndirme için bir internet bağlantısına ihtiyacınız olacak.

> Not: Herhangi bir nedenle `rustup` kullanmamayı tercih ederseniz, diğer seçenekler için lütfen [Diğer Rust Kurulum Yöntemleri sayfasına][otherinstall] bakın.

Aşağıdaki adımlar Rust derleyicisinin en son kararlı sürümünü kurar. Rust'ın kararlılık garantileri, kitaptaki derlenen tüm örneklerin daha yeni Rust sürümleriyle de derlenmeye devam edeceğini garanti eder. Rust hata mesajlarını ve uyarılarını sıklıkla iyileştirdiğinden çıktı sürümler arasında biraz farklılık gösterebilir. Bir başka deyişle, bu adımları kullanarak kurduğunuz daha yeni, kararlı bir Rust sürümü bu kitabın içeriğiyle beklendiği gibi çalışmalıdır.

> ### Komut Satırı Gösterimi {#command-line-notation}
>
> Bu bölümde ve kitap boyunca terminalde kullanılan bazı komutları göstereceğiz. Terminale girmeniz gereken satırların tümü `$` ile başlar. `$` karakterini yazmanıza gerek yoktur; bu, her komutun başlangıcını belirtmek için gösterilen komut satırı istemidir. `$` ile başlamayan satırlar genellikle önceki komutun çıktısını gösterir. Ayrıca PowerShell'e özgü örnekler `$` yerine `>` kullanacaktır.

### Linux veya macOS'ta `rustup` Kurulumu {#installing-rustup-on-linux-or-macos}

Linux veya macOS kullanıyorsanız bir terminal açın ve aşağıdaki komutu girin:

```console
$ curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
```

Bu komut bir script indirir ve Rust'ın en son kararlı sürümünü kuran `rustup` aracının kurulumunu başlatır. Sizden parolanız istenebilir. Kurulum başarılı olursa aşağıdaki satır görünecektir:

```text
Rust is installed now. Great!
```

Ayrıca bir _linker_'a da ihtiyacınız olacak; bu, Rust'ın derlenmiş çıktılarını tek bir dosyada birleştirmek için kullandığı bir programdır. Muhtemelen zaten bir tanesine sahipsinizdir. Linker hataları alırsanız genellikle bir linker içeren bir C derleyicisi kurmalısınız. C derleyicisi, bazı yaygın Rust paketleri C koduna bağlı olduğundan ve bir C derleyicisine ihtiyaç duyacağından da faydalıdır.

macOS'ta aşağıdaki komutu çalıştırarak bir C derleyicisi edinebilirsiniz:

```console
$ xcode-select --install
```

Linux kullanıcıları, dağıtımlarının belgelerine göre genellikle GCC veya Clang kurmalıdır. Örneğin Ubuntu kullanıyorsanız `build-essential` paketini kurabilirsiniz.

### Windows'ta `rustup` Kurulumu {#installing-rustup-on-windows}

Windows'ta [https://www.rust-lang.org/tools/install][install]<!-- ignore
--> adresine gidip Rust kurulumu için verilen talimatları izleyin. Kurulumun bir noktasında Visual Studio'yu yüklemeniz istenecektir. Bu, programları derlemek için gereken bir linker ve yerel kütüphaneleri sağlar. Bu adımda daha fazla yardıma ihtiyacınız olursa [https://rust-lang.github.io/rustup/installation/windows-msvc.html][msvc]<!--
ignore --> sayfasına bakın.

Bu kitabın geri kalanında hem _cmd.exe_ hem de PowerShell'de çalışan komutlar kullanılmaktadır. Belirli farklılıklar varsa hangisini kullanmanız gerektiğini açıklayacağız.

### Sorun Giderme {#troubleshooting}

Rust'ın doğru şekilde yüklenip yüklenmediğini kontrol etmek için bir shell açın ve şu satırı girin:

```console
$ rustc --version
```

Yayımlanmış en son kararlı sürümün sürüm numarasını, commit hash'ini ve commit tarihini aşağıdaki biçimde görmelisiniz:

```text
rustc x.y.z (abcabcabc yyyy-mm-dd)
```

Bu bilgileri görüyorsanız Rust'ı başarıyla yüklemişsiniz demektir! Bu bilgileri görmüyorsanız Rust'ın `%PATH%` sistem değişkeninizde olduğunu aşağıdaki şekilde kontrol edin.

Windows CMD'de şunu kullanın:

```console
> echo %PATH%
```

PowerShell'de şunu kullanın:

```powershell
> echo $env:Path
```

Linux ve macOS'ta şunu kullanın:

```console
$ echo $PATH
```

Tüm bunlar doğruysa ve Rust hâlâ çalışmıyorsa yardım alabileceğiniz birçok yer var. Diğer Rustacean'larla (kendimize taktığımız komik bir lakap) nasıl iletişime geçeceğinizi [topluluk sayfasında][community] öğrenebilirsiniz.

### Güncelleme ve Kaldırma {#updating-and-uninstalling}

Rust, `rustup` ile kurulduktan sonra yeni yayımlanan bir sürüme güncelleme
yapmak kolaydır. Kabuğunuzdan aşağıdaki güncelleme script'ini çalıştırın:

```console
$ rustup update
```

Rust ve `rustup`'ı kaldırmak için kabuğunuzdan aşağıdaki kaldırma script'ini
çalıştırın:

```console
$ rustup self uninstall
```

<!-- Old headings. Do not remove or links may break. -->
<a id="local-documentation"></a>

### Yerel Dokümantasyonu Okuma {#reading-the-local-documentation}

Rust kurulumu, dokümantasyonun yerel bir kopyasını da içerir; böylece onu
çevrimdışı olarak okuyabilirsiniz. Yerel dokümantasyonu tarayıcınızda açmak için
`rustup doc` komutunu çalıştırın.

Standard kütüphane tarafından sağlanan bir tür veya fonksiyonun ne yaptığından ya
da nasıl kullanılacağından emin olmadığınız her durumda, öğrenmek için uygulama
programlama arayüzü (API) dokümantasyonunu kullanın!

<!-- Old headings. Do not remove or links may break. -->
<a id="text-editors-and-integrated-development-environments"></a>

### Metin Düzenleyicileri ve IDE'ler Kullanmak {#using-text-editors-and-ides}

Bu kitap, Rust kodu yazmak için hangi araçları kullandığınıza dair hiçbir varsayımda bulunmaz.
Neredeyse herhangi bir metin düzenleyici işi görür! Ancak birçok metin düzenleyici ve
tümleşik geliştirme ortamı (IDE), Rust için yerleşik desteğe sahiptir. Rust web sitesindeki
[araçlar sayfasında][tools] birçok düzenleyici ve IDE'nin oldukça güncel bir listesini
her zaman bulabilirsiniz.

### Bu Kitapla Çevrimdışı Çalışmak {#working-offline-with-this-book}

Birkaç örnekte standart kütüphanenin ötesinde Rust paketleri kullanacağız. Bu örnekler
üzerinde çalışabilmek için ya bir internet bağlantınızın olması ya da bu bağımlılıkları
önceden indirmiş olmanız gerekir. Bağımlılıkları önceden indirmek için aşağıdaki
komutları çalıştırabilirsiniz. (`cargo`'nun ne olduğunu ve bu komutların her birinin ne
yaptığını ileride ayrıntılı olarak açıklayacağız.)

<!-- When updating the version of `rand` used, also update the version of
`rand` used in these files so they all match:

* ch02-00-guessing-game-tutorial.md
* ch07-04-bringing-paths-into-scope-with-the-use-keyword.md
* ch14-03-cargo-workspaces.md
-->

```console
$ cargo new get-dependencies
$ cd get-dependencies
$ cargo add rand@0.10.1 trpl@0.2.0
```

Bu, bu paketlerin indirmelerini önbelleğe alır; böylece bunları daha sonra indirmeniz
gerekmez. Bu komutu bir kez çalıştırdıktan sonra `get-dependencies` klasörünü tutmanız
gerekmez. Bu komutu çalıştırdıysanız, ağ kullanmayı denemek yerine bu önbelleğe alınmış
sürümleri kullanmak için kitabın geri kalanındaki tüm `cargo` komutlarında `--offline`
bayrağını kullanabilirsiniz.

[otherinstall]: https://forge.rust-lang.org/infra/other-installation-methods.html
[install]: https://www.rust-lang.org/tools/install
[msvc]: https://rust-lang.github.io/rustup/installation/windows-msvc.html
[community]: https://www.rust-lang.org/community
[tools]: https://www.rust-lang.org/tools
