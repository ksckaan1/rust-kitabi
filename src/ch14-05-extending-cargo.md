## Cargo'yu Özel Komutlarla Genişletme {#extending-cargo-with-custom-commands}

Cargo, onu değiştirmek zorunda kalmadan yeni alt komutlarla genişletebileceğiniz şekilde tasarlanmıştır. `$PATH` dizininizde `cargo-something` adlı bir binary varsa, `cargo something` komutunu çalıştırarak onu sanki bir Cargo alt komutuymuş gibi çalıştırabilirsiniz. Bu tür özel komutlar `cargo --list` komutunu çalıştırdığınızda da listelenir. Uzantıları kurmak için `cargo install` komutunu kullanıp ardından bunları yerleşik Cargo araçları gibi çalıştırabilmek, Cargo tasarımının son derece kullanışlı bir faydasıdır!

## Özet {#summary}

Kodu Cargo ve [crates.io](https://crates.io/)<!-- ignore --> ile paylaşmak, Rust ekosistemini pek çok farklı görev için faydalı kılan şeylerin bir parçasıdır. Rust'ın standart kütüphanesi küçük ve kararlıdır; ancak crate'leri paylaşmak, kullanmak ve dilin zaman çizelgesinden farklı bir zaman çizelgesinde geliştirmek kolaydır. Sizin için faydalı olan kodu [crates.io](https://crates.io/)<!-- ignore
--> üzerinde paylaşmaktan çekinmeyin; büyük ihtimalle bir başkası için de faydalı olacaktır!
