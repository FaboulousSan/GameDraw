//! Header dimensions only; no decompression or allocation proportional to pixels.
//! Used exclusively for automatic Steam covers, not user-selected imports.
fn be16(b: &[u8]) -> u32 { u16::from_be_bytes([b[0], b[1]]) as u32 }
fn be32(b: &[u8]) -> u32 { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) }
fn le24(b: &[u8]) -> u32 { b[0] as u32 | (b[1] as u32) << 8 | (b[2] as u32) << 16 }
fn le32(b: &[u8]) -> u32 { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) }

fn jpeg_dimensions(b: &[u8]) -> Option<(u32, u32)> {
    let mut i = 2;
    while i < b.len() {
        if b[i] != 0xff { return None; }
        while b.get(i) == Some(&0xff) { i += 1; }
        let marker = *b.get(i)?; i += 1;
        if marker == 0xda || marker == 0xd9 || marker == 0 || marker == 0xd8 { return None; }
        if marker == 1 { continue; }
        if (0xd0..=0xd7).contains(&marker) { return None; }
        let len = be16(b.get(i..i.checked_add(2)?)?) as usize;
        if len < 2 { return None; }
        let end = i.checked_add(len)?;
        let seg = b.get(i..end)?;
        if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            if seg.len() < 8 || seg[7] == 0 || seg.len() != 8 + 3 * seg[7] as usize { return None; }
            return Some((be16(&seg[5..7]), be16(&seg[3..5])));
        }
        i = end;
    }
    None
}

fn webp_dimensions(b: &[u8]) -> Option<(u32, u32)> {
    let end = (le32(b.get(4..8)?) as usize).checked_add(8)?;
    if end > b.len() || end < 20 { return None; }
    let len = le32(b.get(16..20)?) as usize;
    let chunk_end = 20usize.checked_add(len)?;
    if chunk_end.checked_add(len % 2)? > end { return None; }
    let d = b.get(20..chunk_end)?;
    match b.get(12..16)? {
        b"VP8X" if d.len() == 10 => Some((1 + le24(&d[4..7]), 1 + le24(&d[7..10]))),
        b"VP8L" if d.len() >= 5 && d[0] == 0x2f && d[4] >> 5 == 0 => {
            let bits = le32(&d[1..5]); Some((1 + (bits & 0x3fff), 1 + ((bits >> 14) & 0x3fff)))
        }
        b"VP8 " if d.len() >= 10 && d[0] & 1 == 0 && d[3..6] == [0x9d, 0x01, 0x2a] => {
            Some(((u16::from_le_bytes([d[6], d[7]]) & 0x3fff) as u32, (u16::from_le_bytes([d[8], d[9]]) & 0x3fff) as u32))
        }
        _ => None,
    }
}

pub fn dimensions(b: &[u8]) -> Option<(u32, u32)> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") && b.len() >= 33 && b[8..16] == *b"\0\0\0\rIHDR" {
        Some((be32(&b[16..20]), be32(&b[20..24])))
    } else if b.starts_with(&[0xff, 0xd8, 0xff]) {
        jpeg_dimensions(b)
    } else if b.starts_with(b"RIFF") && b.get(8..12) == Some(&b"WEBP"[..]) {
        webp_dimensions(b)
    } else { None }
}

pub fn validate(b: &[u8]) -> Result<(), String> {
    match dimensions(b) {
        Some((w, h)) if w > 0 && h > w => Ok(()),
        _ => Err("La ressource Steam n'est pas une jaquette portrait reconnue.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn png(w: u32,h: u32) -> Vec<u8> {
        let mut b=b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        b.extend(w.to_be_bytes()); b.extend(h.to_be_bytes()); b.resize(33,0); b
    }
    fn jpeg(w: u16,h: u16, marker: u8) -> Vec<u8> {
        let mut b=vec![0xff,0xd8,0xff,0xe0,0,4,0,0,0xff,marker,0,11,8];
        b.extend(h.to_be_bytes()); b.extend(w.to_be_bytes()); b.extend([1,1,0x11,0]); b
    }
    fn webp(tag: &[u8;4], data: &[u8]) -> Vec<u8> {
        let mut b=b"RIFF".to_vec(); b.extend((12+data.len() as u32+(data.len()%2) as u32).to_le_bytes());
        b.extend(b"WEBP"); b.extend(tag); b.extend((data.len() as u32).to_le_bytes()); b.extend(data); if data.len()%2!=0 {b.push(0);} b
    }
    #[test] fn png_and_jpeg_portrait_only() {
        for (w,h) in [(600,900),(1200,1800),(900,600),(512,512),(0,100),(100,0)] {
            for b in [png(w,h),jpeg(w as u16,h as u16,0xc0),jpeg(w as u16,h as u16,0xc2)] {
                assert_eq!(dimensions(&b),Some((w,h))); assert_eq!(validate(&b).is_ok(),w>0 && h>w);
            }
        }
    }
    #[test] fn webp_three_header_types() {
        let (w,h)=(600u32,900u32);
        let mut x=vec![0;10]; x[4..7].copy_from_slice(&(w-1).to_le_bytes()[..3]); x[7..10].copy_from_slice(&(h-1).to_le_bytes()[..3]);
        let mut l=vec![0x2f]; l.extend(((w-1)|((h-1)<<14)).to_le_bytes());
        let mut p=vec![0,0,0,0x9d,1,0x2a]; p.extend((w as u16).to_le_bytes()); p.extend((h as u16).to_le_bytes());
        for b in [webp(b"VP8X",&x),webp(b"VP8L",&l),webp(b"VP8 ",&p)] { assert_eq!(dimensions(&b),Some((w,h))); assert!(validate(&b).is_ok()); }
    }
    #[test] fn malformed_and_truncated_headers() {
        for b in [png(600,900),jpeg(600,900,0xc0),webp(b"VP8X",&[0;10])] { for i in 0..b.len() { assert!(dimensions(&b[..i]).is_none()); } }
        assert!(validate(b"<html>not an image</html>").is_err());
        let mut b=jpeg(600,900,0xc0); b[4]=255; assert!(validate(&b).is_err());
        let mut b=webp(b"VP8X",&[0;10]); b[16..20].copy_from_slice(&u32::MAX.to_le_bytes()); assert!(validate(&b).is_err());
    }
}
