//! Tepsi simgeleri: her cihaz için «tür glifi + pil göstergesi» (44×44 RGBA; 22 pt @2x, 22 px'e iki kat indirilir).
//! Renk tek tonludur: macOS'ta şablon (siyah + alfa, sistem renklendirir), Windows'ta açık/koyu görev çubuğuna göre
//! beyaz ya da koyu. Düzey, alt taraftaki gösterge dolgusunun genişliğiyle okunur; yazı yoktur.

pub const SIZE: usize = 44;

struct Tuval {
    px: Vec<u8>,
    c: u8,
}

impl Tuval {
    fn yeni(c: u8) -> Self {
        Self { px: vec![0; SIZE * SIZE * 4], c }
    }
    fn nokta(&mut self, x: i32, y: i32) {
        if x < 0 || y < 0 || x >= SIZE as i32 || y >= SIZE as i32 {
            return;
        }
        let i = (y as usize * SIZE + x as usize) * 4;
        self.px[i] = self.c;
        self.px[i + 1] = self.c;
        self.px[i + 2] = self.c;
        self.px[i + 3] = 255;
    }
    /// Dolu dikdörtgen [x0,x1) × [y0,y1)
    fn dolu(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0..y1 {
            for x in x0..x1 {
                self.nokta(x, y);
            }
        }
    }
    /// Çerçeve (kalınlık k)
    fn cerceve(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, k: i32) {
        self.dolu(x0, y0, x1, y0 + k);
        self.dolu(x0, y1 - k, x1, y1);
        self.dolu(x0, y0, x0 + k, y1);
        self.dolu(x1 - k, y0, x1, y1);
    }
    /// Halka dilimi: merkez (cx,cy), iç/dış yarıçap, yalnız `ust` ise merkezin üstü
    fn halka(&mut self, cx: i32, cy: i32, r0: i32, r1: i32, ust: bool) {
        for y in cy - r1..=cy + r1 {
            for x in cx - r1..=cx + r1 {
                let d2 = (x - cx) * (x - cx) + (y - cy) * (y - cy);
                if d2 >= r0 * r0 && d2 <= r1 * r1 && (!ust || y <= cy) {
                    self.nokta(x, y);
                }
            }
        }
    }
}

/// Cihaz türü glifi: üst bölge (y 2..26).
fn glif(t: &mut Tuval, kind: &str) {
    match kind {
        "keyboard" => {
            t.cerceve(4, 5, 40, 25, 2);
            for x in [9, 15, 21, 27, 33] {
                t.dolu(x, 9, x + 3, 12);
            }
            for x in [11, 17, 23, 29] {
                t.dolu(x, 14, x + 3, 17);
            }
            t.dolu(13, 19, 31, 22);
        }
        "mouse" => {
            t.cerceve(13, 2, 31, 26, 2);
            t.dolu(21, 2, 23, 13);
            t.dolu(13, 12, 31, 14);
        }
        "trackpad" => {
            t.cerceve(7, 4, 37, 26, 2);
            t.dolu(7, 20, 37, 22);
        }
        "headset" => {
            t.halka(22, 16, 10, 13, true);
            t.dolu(7, 15, 13, 26);
            t.dolu(31, 15, 37, 26);
        }
        "gamepad" => {
            t.cerceve(4, 8, 40, 25, 2);
            t.dolu(10, 14, 18, 16); // artı
            t.dolu(13, 11, 15, 19);
            t.dolu(27, 12, 31, 16); // düğmeler
            t.dolu(33, 15, 37, 19);
        }
        "computer" => {
            t.cerceve(9, 4, 35, 21, 2);
            t.dolu(3, 23, 41, 26);
        }
        _ => {
            t.halka(22, 14, 8, 11, false);
            t.dolu(20, 12, 24, 16);
        }
    }
}

/// Pil göstergesi: alt bölge (y 30..42). `pct` None ise dolgu yok, ortada kısa çizgi.
fn gosterge(t: &mut Tuval, pct: Option<u8>) {
    t.cerceve(3, 30, 38, 42, 2);
    t.dolu(38, 33, 41, 39);
    match pct {
        Some(p) => {
            let ic = 38 - 3 - 4; // iç genişlik (x 5..36 → 31 px) ≈ 30
            let w = ((ic - 3) as f32 * (p.min(100) as f32) / 100.0).round() as i32;
            let w = if p > 0 { w.max(2) } else { 0 };
            t.dolu(6, 33, 6 + w, 39);
        }
        None => t.dolu(15, 35, 27, 37),
    }
}

/// Cihaz simgesi. `acik_yazi`: koyu görev çubuğunda beyaz, açıkta koyu. `sablon`: macOS şablonu (siyah).
pub fn device_icon(kind: &str, pct: Option<u8>, acik_yazi: bool, sablon: bool) -> Vec<u8> {
    let c = if sablon { 0 } else if acik_yazi { 255 } else { 20 };
    let mut t = Tuval::yeni(c);
    glif(&mut t, kind);
    gosterge(&mut t, pct);
    t.px
}

// 3×5 rakam yazı tipi (özet simgesi için)
const RAKAM: [[u8; 5]; 10] = [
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

/// Özet simgesi: «+N» (sınırı aşan cihaz sayısı). N en çok 9 gösterilir (9+ → 9).
pub fn summary_icon(extra: usize, acik_yazi: bool, sablon: bool) -> Vec<u8> {
    let c = if sablon { 0 } else if acik_yazi { 255 } else { 20 };
    let mut t = Tuval::yeni(c);
    let s = 6; // piksel ölçeği
    let d = extra.clamp(1, 9);
    // artı (3 hücre genişlik) + boşluk + rakam (3 hücre): toplam 7 hücre
    let (ox, oy) = ((SIZE as i32 - 7 * s) / 2, (SIZE as i32 - 5 * s) / 2);
    t.dolu(ox, oy + 2 * s, ox + 3 * s, oy + 3 * s);
    t.dolu(ox + s, oy + s, ox + 2 * s, oy + 4 * s);
    for (r, bits) in RAKAM[d].iter().enumerate() {
        for k in 0..3 {
            if bits & (0b100 >> k) != 0 {
                let x = ox + (4 + k as i32) * s;
                let y = oy + r as i32 * s;
                t.dolu(x, y, x + s, y + s);
            }
        }
    }
    t.px
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dolu_piksel(a: &[u8]) -> usize {
        a.chunks(4).filter(|p| p[3] == 255).count()
    }

    #[test]
    fn icons_have_right_size_and_differ_by_level_and_kind() {
        let a = device_icon("keyboard", Some(20), true, false);
        assert_eq!(a.len(), SIZE * SIZE * 4);
        assert!(dolu_piksel(&a) > 0);
        assert_ne!(a, device_icon("keyboard", Some(80), true, false));
        assert_ne!(a, device_icon("mouse", Some(20), true, false));
        assert_ne!(device_icon("mouse", Some(20), true, false), device_icon("mouse", None, true, false));
        // seviye arttıkça dolu piksel artar
        let n = |p| dolu_piksel(&device_icon("headset", Some(p), true, false));
        assert!(n(10) < n(50) && n(50) < n(100));
        // şablon siyahtır
        assert!(device_icon("gamepad", Some(50), false, true).chunks(4).all(|p| p[3] == 0 || p[0] == 0));
    }

    #[test]
    fn summary_differs_by_count() {
        assert_ne!(summary_icon(2, true, false), summary_icon(3, true, false));
        assert_eq!(summary_icon(12, true, false), summary_icon(9, true, false));
    }

    /// Önizleme: `ONIZLEME_DIZIN=<klasör> cargo test tray_icon::tests::onizleme -- --ignored`
    #[test]
    #[ignore]
    fn onizleme() {
        let Ok(dir) = std::env::var("ONIZLEME_DIZIN") else { return };
        let turler = ["keyboard", "mouse", "trackpad", "headset", "gamepad", "computer", "other"];
        // Şerit: 7 tür × (%100,%50,%18) + özet; koyu ve açık zemin, 44 px ve 22 px (2x indirgenmiş)
        for (ad, zemin, yazi) in [("koyu", 40u8, true), ("acik", 235u8, false)] {
            for (olcek_ad, bol) in [("44", 1usize), ("22", 2usize)] {
                let hucre = SIZE / bol;
                let sutun = turler.len() + 1;
                let (w, h) = (sutun * (hucre + 4) + 4, 3 * (hucre + 4) + 4);
                let mut img = vec![zemin; w * h * 3];
                let mut koy = |ix: usize, iy: usize, ic: &[u8]| {
                    for y in 0..hucre {
                        for x in 0..hucre {
                            let (mut a, mut sum) = (0u32, 0u32);
                            for dy in 0..bol {
                                for dx in 0..bol {
                                    let i = ((y * bol + dy) * SIZE + x * bol + dx) * 4;
                                    a += ic[i + 3] as u32;
                                    sum += ic[i] as u32 * ic[i + 3] as u32 / 255;
                                }
                            }
                            let n = (bol * bol) as u32;
                            let al = a / n;
                            let fg = if al > 0 { (sum / n * 255 / al.max(1)).min(255) } else { 0 };
                            let o = ((iy + y) * w + ix + x) * 3;
                            for k in 0..3 {
                                img[o + k] = ((fg * al + zemin as u32 * (255 - al)) / 255) as u8;
                            }
                        }
                    }
                };
                for (r, p) in [100u8, 50, 18].iter().enumerate() {
                    for (c, t) in turler.iter().enumerate() {
                        let ic = device_icon(t, Some(*p), yazi, false);
                        koy(4 + c * (hucre + 4), 4 + r * (hucre + 4), &ic);
                    }
                }
                koy(4 + turler.len() * (hucre + 4), 4, &summary_icon(3, yazi, false));
                std::fs::write(format!("{dir}/tepsi-{ad}-{olcek_ad}.ppm"), [format!("P6\n{w} {h}\n255\n").into_bytes(), img].concat()).unwrap();
            }
        }
    }
}
