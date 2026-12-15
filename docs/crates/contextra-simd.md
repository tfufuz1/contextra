# Crate `contextra-simd`

- Ring: Ring 0 · Reife: beta · Pfad: `crates/contextra-simd`
- Items: 81 (struct 5, enum 3, union 0, trait 0, type 2, impl 2, fn 69)

## `crates/contextra-simd/src/dispatch.rs`

### L34 · enum · `SimdTarget` · pub
```rust
pub enum SimdTarget {
    #[default]
    Auto,
    Scalar,
    Avx2,
    Avx512,
    Neon,
}
```

### L78 · struct · `Dispatcher` · pub
```rust
pub struct Dispatcher {
    target: SimdTarget,
}
```

### L87 · struct · `KernelSelection` · pub(crate)
```rust
pub(crate) struct KernelSelection {
    pub f32_backend: &'static str,
    pub f32_bytes_backend: &'static str,
    pub u8_dot_backend: &'static str,
    pub u8_euc_backend: &'static str,
    pub u8_cos_backend: &'static str,
}
```

### L97 · struct · `KernelTable` · pub
```rust
pub struct KernelTable {
    pub(crate) selection: KernelSelection,
    pub cosine_f32: unsafe fn(&[f32], &[f32]) -> f32,
    pub euclidean_f32: unsafe fn(&[f32], &[f32]) -> f32,
    pub dot_f32: unsafe fn(&[f32], &[f32]) -> f32,
    pub cosine_f32_bytes: unsafe fn(&[f32], &[u8]) -> f32,
    pub euclidean_f32_bytes: unsafe fn(&[f32], &[u8]) -> f32,
    pub dot_f32_bytes: unsafe fn(&[f32], &[u8]) -> f32,
    pub dot_u8: unsafe fn(&[u8], &[u8]) -> u32,
    pub euclidean_sq_u8: unsafe fn(&[u8], &[u8]) -> u32,
    pub cosine_parts_u8: unsafe fn(&[u8], &[u8]) -> CosineSimilarityPartsU8,
}
```

### L110 · impl · `KernelTable`
```rust
impl KernelTable {
    const fn scalar() -> Self
    pub(crate) fn for_target(target: SimdTarget) -> Result<Self>
}
```

- L217 · privat · `fn kernel_table() -> &'static KernelTable`
- L225 · pub · `pub fn detect_best_target() -> SimdTarget`
### L282 · impl · `Dispatcher`
```rust
impl Dispatcher {
    pub fn auto() -> Self
    pub const fn scalar() -> Self
    pub const fn new(target: SimdTarget) -> Self
    pub const fn target(&self) -> SimdTarget
    fn resolve_table(&self) -> Result<KernelTable>
    pub fn cosine_distance(&self, a: &[f32], b: &[f32]) -> Result<f32>
    pub fn euclidean_distance(&self, a: &[f32], b: &[f32]) -> Result<f32>
    pub fn dot_product_distance(&self, a: &[f32], b: &[f32]) -> Result<f32>
    pub fn cosine_distance_f32_bytes(&self, a: &[f32], b_bytes: &[u8]) -> Result<f32>
    pub fn euclidean_distance_f32_bytes(&self, a: &[f32], b_bytes: &[u8]) -> Result<f32>
    pub fn dot_product_distance_f32_bytes(&self, a: &[f32], b_bytes: &[u8]) -> Result<f32>
    pub fn dot_product_u8(&self, a: &[u8], b: &[u8]) -> Result<u32>
    pub fn euclidean_distance_sq_u8(&self, a: &[u8], b: &[u8]) -> Result<u32>
    pub fn cosine_similarity_parts_u8( &self, a: &[u8], b: &[u8], ) -> Result<CosineSimilarityPartsU8>
}
```

- L487 · pub · `pub fn cosine_distance(a: &[f32], b: &[f32]) -> Result<f32>`
- L530 · pub · `pub fn euclidean_distance(a: &[f32], b: &[f32]) -> Result<f32>`
- L573 · pub · `pub fn dot_product_distance(a: &[f32], b: &[f32]) -> Result<f32>`
- L616 · pub · `pub fn cosine_distance_f32_bytes(a: &[f32], b_bytes: &[u8]) -> Result<f32>`
- L663 · pub · `pub fn euclidean_distance_f32_bytes(a: &[f32], b_bytes: &[u8]) -> Result<f32>`
- L710 · pub · `pub fn dot_product_distance_f32_bytes(a: &[f32], b_bytes: &[u8]) -> Result<f32>`
- L758 · pub · `pub fn dot_product_u8(a: &[u8], b: &[u8]) -> Result<u32>`
- L801 · pub · `pub fn euclidean_distance_sq_u8(a: &[u8], b: &[u8]) -> Result<u32>`
- L845 · pub · `pub fn cosine_similarity_parts_u8(a: &[u8], b: &[u8]) -> Result<CosineSimilarityPartsU8>`

## `crates/contextra-simd/src/error.rs`

### L7 · enum · `SimdError` · pub
```rust
pub enum SimdError {
    #[error("invalid input: {0}")]
    InvalidInput(&'static str),
    #[error("dimension mismatch: left={left}, right={right}")]
    DimensionMismatch { left: usize, right: usize },
    #[error("unsupported metric")]
    UnsupportedMetric,
}
```

### L18 · type · `Result` · pub
```rust
pub type Result<T> = core::result::Result<T, SimdError>;
```

### L21 · type · `Error` · pub
```rust
pub type Error = SimdError;
```


## `crates/contextra-simd/src/kernels/avx2.rs`

- L36 · pub(crate) · `pub(crate) unsafe fn cosine_distance_avx2(a: &[f32], b: &[f32]) -> f32`
- L145 · pub(crate) · `pub(crate) unsafe fn euclidean_distance_avx2(a: &[f32], b: &[f32]) -> f32`
- L233 · pub(crate) · `pub(crate) unsafe fn dot_product_avx2(a: &[f32], b: &[f32]) -> f32`
- L318 · pub(crate) · `pub(crate) unsafe fn cosine_distance_f32_bytes_avx2(a: &[f32], b_bytes: &[u8]) -> f32`
- L436 · pub(crate) · `pub(crate) unsafe fn euclidean_distance_f32_bytes_avx2(a: &[f32], b_bytes: &[u8]) -> f32`
- L535 · pub(crate) · `pub(crate) unsafe fn dot_product_f32_bytes_avx2(a: &[f32], b_bytes: &[u8]) -> f32`
- L629 · pub(crate) · `pub(crate) unsafe fn hsum256_ps_avx(v: __m256) -> f32`
- L652 · pub(crate) · `pub(crate) unsafe fn dot_product_u8_avx2(a: &[u8], b: &[u8]) -> u32`
- L716 · pub(crate) · `pub(crate) unsafe fn euclidean_distance_sq_u8_avx2(a: &[u8], b: &[u8]) -> u32`
- L785 · pub(crate) · `pub(crate) unsafe fn cosine_similarity_parts_u8_avx2( a: &[u8], b: &[u8], ) -> CosineSimilarityPartsU8`
- L871 · pub(crate) · `pub(crate) unsafe fn hsum256_epi32_avx2(v: __m256i) -> i32`

## `crates/contextra-simd/src/kernels/avx512.rs`

- L36 · pub(crate) · `pub(crate) unsafe fn cosine_distance_avx512(a: &[f32], b: &[f32]) -> f32`
- L106 · pub(crate) · `pub(crate) unsafe fn euclidean_distance_avx512(a: &[f32], b: &[f32]) -> f32`
- L157 · pub(crate) · `pub(crate) unsafe fn dot_product_avx512(a: &[f32], b: &[f32]) -> f32`
- L205 · pub(crate) · `pub(crate) unsafe fn cosine_distance_f32_bytes_avx512(a: &[f32], b_bytes: &[u8]) -> f32`
- L287 · pub(crate) · `pub(crate) unsafe fn euclidean_distance_f32_bytes_avx512(a: &[f32], b_bytes: &[u8]) -> f32`
- L350 · pub(crate) · `pub(crate) unsafe fn dot_product_f32_bytes_avx512(a: &[f32], b_bytes: &[u8]) -> f32`
- L408 · pub(crate) · `pub(crate) unsafe fn hsum512_ps_avx(v: __m512) -> f32`
- L438 · pub(crate) · `pub(crate) unsafe fn dot_product_u8_avx512bw(a: &[u8], b: &[u8]) -> u32`
- L501 · pub(crate) · `pub(crate) unsafe fn dot_product_u8_avx512vnni(a: &[u8], b: &[u8]) -> u32`
- L566 · pub(crate) · `pub(crate) unsafe fn euclidean_distance_sq_u8_avx512(a: &[u8], b: &[u8]) -> u32`
- L635 · pub(crate) · `pub(crate) unsafe fn cosine_similarity_parts_u8_avx512bw( a: &[u8], b: &[u8], ) -> CosineSimilarityPartsU8`
- L700 · pub(crate) · `pub(crate) unsafe fn cosine_similarity_parts_u8_avx512vnni( a: &[u8], b: &[u8], ) -> CosineSimilarityPartsU8`
- L788 · pub(crate) · `pub(crate) unsafe fn hsum512_epi32_avx512(v: __m512i) -> i32`

## `crates/contextra-simd/src/kernels/neon.rs`

- L34 · pub(crate) · `pub(crate) unsafe fn cosine_distance_neon(a: &[f32], b: &[f32]) -> f32`
- L97 · pub(crate) · `pub(crate) unsafe fn euclidean_distance_neon(a: &[f32], b: &[f32]) -> f32`
- L143 · pub(crate) · `pub(crate) unsafe fn dot_product_neon(a: &[f32], b: &[f32]) -> f32`

## `crates/contextra-simd/src/kernels/scalar.rs`

### L27 · struct · `CosineSimilarityPartsU8` · pub
```rust
pub struct CosineSimilarityPartsU8 {
    pub dot: u32,
    pub norm_a_sq: u32,
    pub norm_b_sq: u32,
}
```

### L39 · struct · `CosineSimilarityPartsF32U8` · pub
```rust
pub struct CosineSimilarityPartsF32U8 {
    pub dot: f32,
    pub norm_a_sq: f32,
    pub norm_b_sq: f32,
}
```

- L60 · pub · `pub fn cosine_distance_scalar(a: &[f32], b: &[f32]) -> f32`
- L119 · pub · `pub fn euclidean_distance_scalar(a: &[f32], b: &[f32]) -> f32`
- L158 · pub · `pub fn dot_product_scalar(a: &[f32], b: &[f32]) -> f32`
- L192 · pub · `pub fn cosine_distance_f32_bytes_scalar(a: &[f32], b_bytes: &[u8]) -> f32`
- L228 · pub · `pub fn euclidean_distance_f32_bytes_scalar(a: &[f32], b_bytes: &[u8]) -> f32`
- L253 · pub · `pub fn dot_product_f32_bytes_scalar(a: &[f32], b_bytes: &[u8]) -> f32`
- L277 · pub · `pub fn dot_product_u8_scalar(a: &[u8], b: &[u8]) -> u32`
- L296 · pub · `pub fn euclidean_distance_sq_u8_scalar(a: &[u8], b: &[u8]) -> u32`
- L317 · pub · `pub fn cosine_similarity_parts_u8_scalar(a: &[u8], b: &[u8]) -> CosineSimilarityPartsU8`
- L348 · pub · `pub fn dot_product_f32_u8(a: &[f32], b: &[u8]) -> f32`
- L367 · pub · `pub fn euclidean_distance_sq_f32_u8(a: &[f32], b: &[u8], alphas: &[f32], mins: &[f32]) -> f32`
- L390 · pub · `pub fn cosine_similarity_parts_f32_u8(a: &[f32], b: &[u8]) -> CosineSimilarityPartsF32U8`
- L419 · pub · `pub fn normalize_inplace(v: &mut [f32])`

## `crates/contextra-simd/src/lib.rs`

- L74 · pub · `pub fn compute_distance_trusted(a: &[f32], b: &[f32], metric: KernelMetric) -> Result<f32>`
- L101 · pub · `pub fn compute_distance_f32_bytes_trusted( a: &[f32], b_bytes: &[u8], metric: KernelMetric, ) -> Result<f32>`

## `crates/contextra-simd/src/metric.rs`

### L8 · enum · `KernelMetric` · pub
```rust
pub enum KernelMetric {
    Cosine,
    Euclidean,
    DotProduct,
}
```


