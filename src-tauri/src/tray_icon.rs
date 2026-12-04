//! Windows için dinamik tepsi simgesi: en düşük pil yüzdesini çizer (macOS'ta menü çubuğu başlığı kullanılır).

const GLYPHS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

pub const SIZE: usize = 32;

/// 0–99 için iki haneli simge (RGBA, 32x32). 100 ve üstü çağıran tarafından varsayılan simgeyle gösterilir.
pub fn digits_icon(percent: u8, light_text: bool) -> Vec<u8> {
    let p = percent.min(99);
    let digits: Vec<usize> = if p >= 10 { vec![(p / 10) as usize, (p % 10) as usize] } else { vec![p as usize] };
    let scale = if digits.len() == 1 { 6usize } else { 4usize };
    let gap = 1usize;
    let w = digits.len() * 3 * scale + (digits.len() - 1) * gap * scale;
    let h = 5 * scale;
    let ox = (SIZE - w) / 2;
    let oy = (SIZE - h) / 2;
    let c: u8 = if light_text { 255 } else { 20 };
    let mut px = vec![0u8; SIZE * SIZE * 4];
    for (di, d) in digits.iter().enumerate() {
        for (row, bits) in GLYPHS[*d].iter().enumerate() {
            for col in 0..3 {
                if bits & (0b100 >> col) != 0 {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            let x = ox + di * (3 + gap) * scale + col * scale + dx;
                            let y = oy + row * scale + dy;
                            let i = (y * SIZE + x) * 4;
                            px[i] = c;
                            px[i + 1] = c;
                            px[i + 2] = c;
                            px[i + 3] = 255;
                        }
                    }
                }
            }
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_has_pixels_and_right_size() {
        let a = digits_icon(23, true);
        assert_eq!(a.len(), SIZE * SIZE * 4);
        assert!(a.chunks(4).any(|p| p[3] == 255));
        assert_ne!(digits_icon(23, true), digits_icon(24, true));
        assert_eq!(digits_icon(100, true), digits_icon(99, true));
        let _ = digits_icon(0, false);
    }
}
