const CACHE_LINE: usize = core::mem::align_of::<crossbeam_utils::CachePadded<u8>>();

#[inline(always)]
pub fn mismatch_u8(a: &[u8], b: &[u8]) -> usize {
    const CHUNK_SIZE: usize = CACHE_LINE / core::mem::size_of::<u8>();
    mismatch_chunks::<_, CHUNK_SIZE>(a, b)
}

#[allow(dead_code)]
#[inline(always)]
pub fn mismatch_u16(a: &[u16], b: &[u16]) -> usize {
    const CHUNK_SIZE: usize = CACHE_LINE / core::mem::size_of::<u16>();
    mismatch_chunks::<_, CHUNK_SIZE>(a, b)
}

#[allow(dead_code)]
#[inline(always)]
pub fn mismatch_u32(a: &[u32], b: &[u32]) -> usize {
    const CHUNK_SIZE: usize = CACHE_LINE / core::mem::size_of::<u32>();
    mismatch_chunks::<_, CHUNK_SIZE>(a, b)
}

#[inline(always)]
fn mismatch_chunks<T, const N: usize>(a: &[T], b: &[T]) -> usize
where
    T: PartialEq,
{
    let off = core::iter::zip(a.chunks_exact(N), b.chunks_exact(N))
        .take_while(|(a, b)| a == b)
        .count()
        * N;
    off + core::iter::zip(&a[off..], &b[off..])
        .take_while(|(a, b)| a == b)
        .count()
}
