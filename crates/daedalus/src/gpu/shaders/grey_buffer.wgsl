// The grey images as one storage buffer of packed u32 words: image `i` at
// byte `i * image_bytes`, rows of `width` bytes, four pixels to a word.

@group(0) @binding(2) var<storage, read> grey: array<u32>;

fn grey_at(image: u32, x: u32, y: u32) -> u32 {
    let i = image * level.image_bytes + y * level.width + x;
    return (grey[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}
