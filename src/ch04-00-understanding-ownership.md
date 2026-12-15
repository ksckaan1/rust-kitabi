# Sahipliği Anlamak {#understanding-ownership}

Sahiplik, Rust'ın en kendine özgü özelliğidir ve dilin geri kalanı üzerinde derin
etkileri vardır. Rust'ın bir garbage collector'a ihtiyaç duymadan bellek güvenliği
garantileri verebilmesini sağlar; bu nedenle sahipliğin nasıl çalıştığını anlamak
önemlidir. Bu bölümde sahipliğin yanı sıra birkaç ilgili özellikten de söz
edeceğiz: ödünç alma, slice'lar ve Rust'ın verileri bellekte nasıl düzenlediği.
