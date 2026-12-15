## Yorumlar {#comments}

Tüm programcılar kodlarını anlaşılır hale getirmeye çalışır, ancak bazen ek açıklama yapmak gerekir. Bu durumlarda programcılar kaynak kodlarında _yorumlar_ bırakırlar; derleyici bunları yok sayar, fakat kaynak kodu okuyan kişiler için yararlı olabilirler.

İşte basit bir yorum:

```rust
// merhaba, dünya
```

Rust'ta deyimsel yorum stili, yorumu iki eğik çizgiyle başlatır ve yorum satır sonuna kadar devam eder. Tek satırı aşan yorumlar için her satıra `//` eklemeniz gerekir, şöyle:

```rust
// Burada karmaşık bir şey yapıyoruz, bunu yapmak için birden fazla satır
// yorum yazmamız gerekecek kadar uzun! Vay canına! Umarım bu yorum
// neler olup bittiğini açıklar.
```

Yorumlar kod içeren satırların sonuna da yerleştirilebilir:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-24-comments-end-of-line/src/main.rs}}
```

Ancak bunları daha çok, açıkladıkları kodun üstünde ayrı bir satırda yer alan şu biçimde görürsünüz:

<span class="filename">Dosya adı: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-25-comments-above-line/src/main.rs}}
```

Rust'ta bir de belgelendirme yorumları adında başka bir yorum türü daha vardır; bunu 14. Bölüm'ün [“Bir Crate'i Crates.io'ya Yayımlama”][publishing]<!-- ignore --> kısmında ele alacağız.

[publishing]: ch14-02-publishing-to-crates-io.html
