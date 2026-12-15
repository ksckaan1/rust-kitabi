# İleri Düzey Özellikler {#advanced-features}

Bu noktaya kadar Rust programlama dilinin en yaygın kullanılan kısımlarını öğrendiniz. 21. Bölüm'de bir proje daha yapmadan önce, dilin ara sıra karşınıza çıkabilecek ama her gün kullanmayabileceğiniz birkaç yönüne bakacağız. Bu bölümü, bilinmeyen bir şeyle karşılaştığınızda başvuru kaynağı olarak kullanabilirsiniz. Burada ele alınan özellikler çok özel durumlarda işe yarar. Onlara sık sık başvurmasanız da Rust'ın sunduğu tüm özellikleri kavradığınızdan emin olmak istiyoruz.

Bu bölümde şunları ele alacağız:

- Unsafe Rust: Rust'ın bazı garantilerinden nasıl vazgeçilir ve bu garantileri elle koruma sorumluluğu nasıl üstlenilir
- İleri düzey trait'ler: Associated type'lar, varsayılan tür parametreleri, tam nitelikli sözdizimi, supertrait'ler ve trait'lerle ilişkili olarak newtype deseni
- İleri düzey türler: Newtype deseni hakkında daha fazlası, tür takma adları, never type ve dinamik olarak boyutlandırılmış türler
- İleri düzey fonksiyonlar ve closure'lar: Fonksiyon pointer'ları ve closure döndürme
- Makrolar: Derleme zamanında daha fazla kod tanımlayan kodu tanımlama yolları

Bu, herkese uygun bir şeyler barındıran bir Rust özellikleri yelpazesi! Hadi başlayalım!
