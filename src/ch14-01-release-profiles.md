## Release Profilleri ile Build'leri Özelleştirme {#customizing-builds-with-release-profiles}

Rust'ta _release profilleri_, kod derleme seçenekleri üzerinde programcıya daha fazla kontrol sağlayan, farklı yapılandırmalara sahip önceden tanımlanmış ve özelleştirilebilir profillerdir. Her profil diğerlerinden bağımsız olarak yapılandırılır.

Cargo'nun iki ana profili vardır: `cargo build` çalıştırdığınızda Cargo'nun kullandığı `dev` profili ve `cargo build --release` çalıştırdığınızda Cargo'nun kullandığı `release` profili. `dev` profili geliştirme için iyi varsayılanlarla tanımlanmıştır; `release` profili ise release build'leri için iyi varsayılanlara sahiptir.

Bu profil adları, build çıktılarınızdan tanıdık gelebilir:

<!-- manual-regeneration
anywhere, run:
cargo build
cargo build --release
and ensure output below is accurate
-->

```console
$ cargo build
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
$ cargo build --release
    Finished `release` profile [optimized] target(s) in 0.32s
```

`dev` ve `release`, derleyicinin kullandığı bu farklı profillerdir.

Cargo, projenin _Cargo.toml_ dosyasına açıkça herhangi bir `[profile.*]` bölümü eklemediğinizde geçerli olan, her profil için varsayılan ayarlara sahiptir. Özelleştirmek istediğiniz herhangi bir profil için `[profile.*]` bölümleri ekleyerek varsayılan ayarların herhangi bir alt kümesini geçersiz kılabilirsiniz. Örneğin, `dev` ve `release` profilleri için `opt-level` ayarının varsayılan değerleri şunlardır:

<span class="filename">Dosya adı: Cargo.toml</span>

```toml
[profile.dev]
opt-level = 0

[profile.release]
opt-level = 3
```

`opt-level` ayarı, Rust'ın kodunuza uygulayacağı optimizasyon sayısını 0 ile 3 arasında bir aralıkta kontrol eder. Daha fazla optimizasyon uygulamak derleme süresini uzatır; bu nedenle geliştirme aşamasındaysanız ve kodunuzu sık sık derliyorsanız, ortaya çıkan kod daha yavaş çalışsa bile daha hızlı derleme için daha az optimizasyon istersiniz. Bu yüzden `dev` için varsayılan `opt-level` değeri `0`'dır. Kodunuzu yayımlamaya hazır olduğunuzda derlemeye daha fazla zaman ayırmak en iyisidir. Release modunda yalnızca bir kez derleme yaparsınız, ancak derlenen programı birçok kez çalıştırırsınız; bu nedenle release modu, daha uzun derleme süresini daha hızlı çalışan kodla değiş tokuş eder. Bu, `release` profili için varsayılan `opt-level` değerinin neden `3` olduğunu açıklar.

_Cargo.toml_ içinde farklı bir değer ekleyerek varsayılan bir ayarı geçersiz kılabilirsiniz. Örneğin, development profilinde optimizasyon seviyesi 1 kullanmak istiyorsak projemizin _Cargo.toml_ dosyasına şu iki satırı ekleyebiliriz:

<span class="filename">Dosya adı: Cargo.toml</span>

```toml
[profile.dev]
opt-level = 1
```

Bu kod, `0` varsayılan ayarını geçersiz kılar. Artık `cargo build` çalıştırdığımızda Cargo, `dev` profili için varsayılanları ve `opt-level` özelleştirmemizi kullanır. `opt-level` değerini `1` olarak ayarladığımız için Cargo varsayılandan daha fazla optimizasyon uygular, ancak bir release build'deki kadar fazla olmaz.

Her profil için yapılandırma seçeneklerinin ve varsayılanların tam listesi için [Cargo'nun dokümantasyonuna](https://doc.rust-lang.org/cargo/reference/profiles.html) bakın.
