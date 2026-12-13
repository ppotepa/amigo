pub fn vertices_as_bytes(vertices: &[super::ColorVertex]) -> &[u8] {
    let byte_len = std::mem::size_of_val(vertices);
    // SAFETY: the slice is valid for `size_of_val(slice)` contiguous bytes for the whole
    // borrow and u8 has alignment 1; callers pass only `#[repr(C)]` `ColorVertex` elements
    // without pointers, whose bytes are only copied into GPU buffers.
    unsafe { std::slice::from_raw_parts(vertices.as_ptr().cast::<u8>(), byte_len) }
}

pub fn texture_vertices_as_bytes(vertices: &[super::TextureVertex]) -> &[u8] {
    let byte_len = std::mem::size_of_val(vertices);
    // SAFETY: the slice is valid for `size_of_val(slice)` contiguous bytes for the whole
    // borrow and u8 has alignment 1; callers pass only `#[repr(C)]` `TextureVertex` elements
    // without pointers, whose bytes are only copied into GPU buffers.
    unsafe { std::slice::from_raw_parts(vertices.as_ptr().cast::<u8>(), byte_len) }
}
