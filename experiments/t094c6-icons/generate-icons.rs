#![forbid(unsafe_code)]
// Deterministic, fixed-input Lucide icon converter. No runtime dependency,
// SVG interpreter, network, floating point, timestamps or original Iced font.
// SVG paths are reviewed and transcribed into eighth-unit polylines below.
// Curved book corners are quantized quarter arcs; the stroke union is sampled
// on a 192x192 grid, then traced into non-overlapping TrueType contours.
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::Path;

type P = (i32, i32);
type Edge = (P, P);
type Bytes = Vec<u8>;
const GRID: i32 = 192;
const RADIUS: i64 = 16; // doubled grid coordinates (one SVG unit)
const ADVANCE: u16 = 1024;
const ASCENT: i16 = 900;
const DESCENT: i16 = -124;
const CPS: [u16; 7] = [0xe800, 0xe801, 0xe802, 0xe803, 0xe804, 0xe805, 0xf00c];
const FAMILY: &str = "ABT UI Icons";

fn v16(b: &mut Bytes, n: u16) { b.extend(n.to_be_bytes()); }
fn i16b(b: &mut Bytes, n: i16) { b.extend(n.to_be_bytes()); }
fn v32(b: &mut Bytes, n: u32) { b.extend(n.to_be_bytes()); }
fn set32(b: &mut [u8], at: usize, n: u32) { b[at..at+4].copy_from_slice(&n.to_be_bytes()); }
fn pad(b: &mut Bytes) { while b.len() % 4 != 0 { b.push(0); } }
fn sum(b: &[u8]) -> u32 {
    b.chunks(4).fold(0u32, |acc, c| {
        let mut word = [0u8; 4];
        word[..c.len()].copy_from_slice(c);
        acc.wrapping_add(u32::from_be_bytes(word))
    })
}
fn scale(p: P) -> P { (p.0 * 8, p.1 * 8) }
fn seg(a: P, b: P) -> Edge { (scale(a), scale(b)) }

// Only the fixed, reviewed SVG source paths are supported; CI additionally
// verifies full Git blob hashes of every SVG, metadata and license file.
fn check_source(svg: &str, paths: &[&str]) {
    assert!(svg.len() <= 2048);
    for required in ["viewBox=\"0 0 24 24\"", "stroke-width=\"2\"",
                     "stroke-linecap=\"round\"", "stroke-linejoin=\"round\"",
                     "fill=\"none\""] {
        assert!(svg.contains(required));
    }
    let actual: Vec<&str> = svg.lines().filter_map(|l| {
        l.trim().strip_prefix("<path d=\"")?.strip_suffix("\" />")
    }).collect();
    assert_eq!(actual, paths);
}
fn source_segments(index: usize) -> Vec<Edge> {
    let (svg, paths, lines): (&str, &[&str], Vec<Edge>) = match index {
        0 => (include_str!("sources/chevron-down.svg"), &["m6 9 6 6 6-6"],
              vec![seg((6,9),(12,15)), seg((12,15),(18,9))]),
        1 => {
            // M3 18 ... z: exact straight endpoints; rounded arcs sampled
            // at fixed integer subdivisions, no trigonometric rounding.
            let outline = [
                (24,144),(21,143),(18,142),(17,139),(16,136),
                (16,32),(17,29),(18,26),(21,25),(24,24),
                (64,24),(76,26),(87,33),(94,44),(96,56),
                (98,44),(105,33),(116,26),(128,24),
                (168,24),(171,25),(174,26),(175,29),(176,32),
                (176,136),(175,139),(174,142),(171,143),(168,144),
                (120,144),(111,146),(103,151),(98,159),(96,168),
                (94,159),(89,151),(81,146),(72,144),(24,144),
            ];
            let mut s = vec![seg((12,7),(12,21))];
            s.extend(outline.windows(2).map(|p| (p[0],p[1])));
            (include_str!("sources/book-open.svg"),
             &["M12 7v14", "M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"], s)
        }
        2 => (include_str!("sources/arrow-up.svg"), &["m5 12 7-7 7 7","M12 19V5"],
              vec![seg((5,12),(12,5)),seg((12,5),(19,12)),seg((12,19),(12,5))]),
        3 => (include_str!("sources/arrow-down.svg"), &["M12 5v14","m19 12-7 7-7-7"],
              vec![seg((12,5),(12,19)),seg((19,12),(12,19)),seg((12,19),(5,12))]),
        4 => (include_str!("sources/arrow-left.svg"), &["m12 19-7-7 7-7","M19 12H5"],
              vec![seg((12,19),(5,12)),seg((5,12),(12,5)),seg((19,12),(5,12))]),
        5 => (include_str!("sources/arrow-right.svg"), &["M5 12h14","m12 5 7 7-7 7"],
              vec![seg((5,12),(19,12)),seg((12,5),(19,12)),seg((19,12),(12,19))]),
        6 => (include_str!("sources/check.svg"), &["M20 6 9 17l-5-5"],
              vec![seg((20,6),(9,17)),seg((9,17),(4,12))]),
        _ => panic!("unsupported glyph"),
    };
    check_source(svg, paths);
    assert!(lines.len() <= 64);
    lines
}

// Squared distance from the center of a grid cell to a line segment,
// with integer projection and round endpoint caps. Union supplies joins.
fn inside(x: i32, y: i32, (a,b): Edge) -> bool {
    let px = i64::from(2*x+1-2*a.0);
    let py = i64::from(2*y+1-2*a.1);
    let dx = i64::from(2*(b.0-a.0));
    let dy = i64::from(2*(b.1-a.1));
    let d = dx*dx+dy*dy;
    let q = px*dx+py*dy;
    let r2 = RADIUS*RADIUS;
    if d == 0 || q <= 0 { px*px+py*py <= r2 }
    else if q >= d { (px-dx)*(px-dx)+(py-dy)*(py-dy) <= r2 }
    else { let cross=px*dy-py*dx; cross*cross <= r2*d }
}
fn direction(a:P,b:P)->usize {
    match (b.0-a.0,b.1-a.1) {
        (1,0)=>0,(0,1)=>1,(-1,0)=>2,(0,-1)=>3,_=>panic!("non-grid edge")
    }
}
fn contours(lines: &[Edge]) -> Vec<Vec<P>> {
    let mut pixels = vec![false; (GRID*GRID) as usize];
    for y in 0..GRID {
        for x in 0..GRID {
            pixels[(y*GRID+x) as usize] = lines.iter().any(|&e|inside(x,y,e));
        }
    }
    let has = |x:i32,y:i32| (0..GRID).contains(&x) && (0..GRID).contains(&y)
        && pixels[(y*GRID+x) as usize];
    let mut edges:BTreeSet<Edge>=BTreeSet::new();
    for y in 0..GRID { for x in 0..GRID {
        if !has(x,y) {continue;}
        if !has(x,y-1) {edges.insert(((x,y),(x+1,y)));}
        if !has(x+1,y) {edges.insert(((x+1,y),(x+1,y+1)));}
        if !has(x,y+1) {edges.insert(((x+1,y+1),(x,y+1)));}
        if !has(x-1,y) {edges.insert(((x,y+1),(x,y)));}
    }}
    let dirs=[(1,0),(0,1),(-1,0),(0,-1)];
    let mut result=Vec::new();
    while let Some(&(start,next))=edges.iter().next() {
        let mut raw=vec![start];
        let (mut a,mut b)=(start,next);
        loop {
            assert!(edges.remove(&(a,b)));
            if b==start {break;}
            raw.push(b);
            assert!(raw.len() <= 8192);
            let d=direction(a,b);
            let c=[(d+1)%4,d,(d+3)%4,(d+2)%4].iter()
                .map(|&i|(b.0+dirs[i].0,b.1+dirs[i].1))
                .find(|&c|edges.contains(&(b,c))).expect("closed union");
            a=b;b=c;
        }
        let n=raw.len();
        let clean:Vec<P>=(0..n).filter_map(|i| {
            let a=raw[(i+n-1)%n];let b=raw[i];let c=raw[(i+1)%n];
            if direction(a,b)==direction(b,c) {None} else {Some(b)}
        }).collect();
        assert!(clean.len()>=4);
        result.push(clean);
        assert!(result.len()<=64);
    }
    // The signed outline area must equal the stroke union area exactly.
    // Hole contours have the opposite winding. No overlapping filled cells.
    let area:i64=result.iter().map(|c| {
        (0..c.len()).map(|i| {
            let a=c[i];let b=c[(i+1)%c.len()];
            i64::from(a.0*b.1-b.0*a.1)
        }).sum::<i64>()
    }).sum();
    assert_eq!(area,2*pixels.iter().filter(|&&p|p).count() as i64);
    assert!(area>0);
    result
}

#[derive(Clone, Copy)]
struct Bounds { x0:i16,y0:i16,x1:i16,y1:i16 }
impl Bounds {
    fn write(self,b:&mut Bytes) { for v in [self.x0,self.y0,self.x1,self.y1] {i16b(b,v);} }
    fn union(self,o:Self)->Self {Self{x0:self.x0.min(o.x0),y0:self.y0.min(o.y0),
        x1:self.x1.max(o.x1),y1:self.y1.max(o.y1)}}
}
struct Glyph { bytes:Bytes, bounds:Bounds, points:u16, contours:u16 }
fn glyph(lines:&[Edge])->Glyph {
    let cs=contours(lines);
    let ps:Vec<(i16,i16)>=cs.iter().flatten().map(|&(x,y)|
        ((32+5*x) as i16,(860-5*y) as i16)).collect();
    assert!(!ps.is_empty() && ps.len()<=4096);
    let bounds=Bounds{x0:ps.iter().map(|p|p.0).min().unwrap(),y0:ps.iter().map(|p|p.1).min().unwrap(),
        x1:ps.iter().map(|p|p.0).max().unwrap(),y1:ps.iter().map(|p|p.1).max().unwrap()};
    let mut b=Vec::new();
    i16b(&mut b,cs.len() as i16);bounds.write(&mut b);
    let mut n=0usize;
    for c in &cs {n+=c.len();v16(&mut b,(n-1) as u16);}
    v16(&mut b,0); // no hint instructions
    b.resize(b.len()+ps.len(),1); // every point is on-curve, signed 16-bit deltas
    for axis in 0..2 {
        let mut prev=0;
        for &(x,y) in &ps {
            let v=if axis==0{x}else{y};i16b(&mut b,v-prev);prev=v;
        }
    }
    pad(&mut b);
    Glyph{bytes:b,bounds,points:ps.len() as u16,contours:cs.len() as u16}
}
fn cmap()->Bytes {
    let mut b=Vec::new();v16(&mut b,0);v16(&mut b,2);
    for (p,e) in [(0,3),(3,1)] {v16(&mut b,p);v16(&mut b,e);v32(&mut b,20);}
    v16(&mut b,4);v16(&mut b,40);v16(&mut b,0);
    v16(&mut b,6);v16(&mut b,4);v16(&mut b,1);v16(&mut b,2);
    for x in [0xe805,0xf00c,0xffff,0,0xe800,0xf00c,0xffff,
              1u16.wrapping_sub(0xe800),7u16.wrapping_sub(0xf00c),1,0,0,0] {
        v16(&mut b,x);
    }
    assert_eq!(b.len(),60);b
}
fn name_table()->Bytes {
    let records=[
        (0,"Copyright: Lucide contributors 2022; Feather portions Cole Bemis 2013-2022. See accompanying ISC and MIT notices."),
        (1,FAMILY),(2,"Regular"),(3,"ABT UI Icons 1.0 deterministic Lucide subset"),
        (4,"ABT UI Icons Regular"),(5,"Version 1.000"),(6,"ABTUIIcons-Regular"),
        (8,"Lucide and Feather contributors; deterministic conversion for AI Book Translator"),
        (13,"Derived from Lucide (ISC) and Feather (MIT) artwork. Original copyright and permission notices accompany the font."),
        (14,"https://github.com/lucide-icons/lucide/blob/f12b0de177fbc2a6795e99be065887e72b237123/LICENSE"),
    ];
    let mut b=Vec::new();let mut storage=Vec::new();
    v16(&mut b,0);v16(&mut b,records.len() as u16);v16(&mut b,(6+12*records.len()) as u16);
    for (id,s) in records {
        let at=storage.len();for n in s.encode_utf16(){v16(&mut storage,n);}
        for n in [3,1,0x409,id,(storage.len()-at) as u16,at as u16] {v16(&mut b,n);}
    }
    b.extend(storage);b
}
fn make_font()->Bytes {
    let glyphs:Vec<Glyph>=(0..CPS.len()).map(|i|glyph(&source_segments(i))).collect();
    let bounds=glyphs.iter().map(|g|g.bounds).reduce(Bounds::union).unwrap();
    let mut tables:BTreeMap<[u8;4],Bytes>=BTreeMap::new();
    let mut glyf=Vec::new();let mut loca=Vec::new();
    v32(&mut loca,0);v32(&mut loca,0); // empty .notdef
    for g in &glyphs {glyf.extend(&g.bytes);v32(&mut loca,glyf.len() as u32);}
    tables.insert(*b"glyf",glyf);tables.insert(*b"loca",loca);
    let mut head=Vec::new();
    for n in [0x00010000,0x00010000,0,0x5f0f3cf5]{v32(&mut head,n);}
    v16(&mut head,3);v16(&mut head,1024);head.extend([0;16]);
    bounds.write(&mut head);for n in [0,8,2,1,0]{v16(&mut head,n);}
    assert_eq!(head.len(),54);tables.insert(*b"head",head);
    let mut hhea=Vec::new();v32(&mut hhea,0x00010000);
    i16b(&mut hhea,ASCENT);i16b(&mut hhea,DESCENT);i16b(&mut hhea,0);v16(&mut hhea,ADVANCE);
    for n in [0, (ADVANCE as i16)-bounds.x1,bounds.x1,1,0,0,0,0,0,0,0,8] {i16b(&mut hhea,n);}
    assert_eq!(hhea.len(),36);tables.insert(*b"hhea",hhea);
    let mut hmtx=Vec::new();v16(&mut hmtx,ADVANCE);i16b(&mut hmtx,0);
    for g in &glyphs {v16(&mut hmtx,ADVANCE);i16b(&mut hmtx,g.bounds.x0);}
    tables.insert(*b"hmtx",hmtx);
    let mut maxp=Vec::new();v32(&mut maxp,0x00010000);v16(&mut maxp,8);
    for n in [glyphs.iter().map(|g|g.points).max().unwrap(),
        glyphs.iter().map(|g|g.contours).max().unwrap(),0,0,1,0,0,0,0,0,0,0,0] {
        v16(&mut maxp,n);
    }
    assert_eq!(maxp.len(),32);tables.insert(*b"maxp",maxp);
    let mut os=Vec::new();for n in [4,ADVANCE,400,5,0] {v16(&mut os,n);}
    os.extend([0;22]); // sub/superscript, strikeout, family class
    os.extend([0;10]); // panose
    for n in [0,1<<28,0,0] {v32(&mut os,n);}
    os.extend(b"ABT ");
    v16(&mut os,0x40);v16(&mut os,CPS[0]);v16(&mut os,CPS[6]);
    i16b(&mut os,ASCENT);i16b(&mut os,DESCENT);i16b(&mut os,0);
    v16(&mut os,ASCENT as u16);v16(&mut os,(-DESCENT) as u16);
    v32(&mut os,0);v32(&mut os,0);
    for n in [0,0,0,0,1] {v16(&mut os,n);}
    assert_eq!(os.len(),96);tables.insert(*b"OS/2",os);
    let mut post=Vec::new();v32(&mut post,0x00030000);post.extend([0;28]);
    tables.insert(*b"post",post);tables.insert(*b"name",name_table());tables.insert(*b"cmap",cmap());
    let n=tables.len();
    let mut font=Vec::new();v32(&mut font,0x00010000);v16(&mut font,n as u16);
    let power=1usize<<(usize::BITS-1-n.leading_zeros());
    v16(&mut font,(16*power) as u16);v16(&mut font,power.trailing_zeros() as u16);
    v16(&mut font,(16*(n-power)) as u16);
    font.resize(12+16*n,0);
    let mut adj=0;
    for (i,(tag,table)) in tables.into_iter().enumerate() {
        let off=font.len();let at=12+i*16;
        font[at..at+4].copy_from_slice(&tag);
        set32(&mut font,at+4,sum(&table));set32(&mut font,at+8,off as u32);
        set32(&mut font,at+12,table.len() as u32);
        if tag==*b"head" {adj=off+8;}
        font.extend(table);pad(&mut font);
    }
    assert!(adj>0 && font.len()<128*1024);
    let correction=0xb1b0afbau32.wrapping_sub(sum(&font));
    set32(&mut font,adj,correction);
    assert_eq!(sum(&font),0xb1b0afba);
    font
}
fn main()->io::Result<()> {
    let args:Vec<_>=std::env::args_os().collect();
    if args.len()!=2 {return Err(io::Error::new(io::ErrorKind::InvalidInput,"usage: generate-icons OUTPUT.ttf"));}
    let font=make_font();
    // Never overwrite an existing path (including links); CI chooses a fresh one.
    let mut f=std::fs::OpenOptions::new().write(true).create_new(true).open(Path::new(&args[1]))?;
    f.write_all(&font)?;
    println!("ABT-ICON-FONT-GENERATED {}",font.len());Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn deterministic() {assert_eq!(make_font(),make_font());}
    #[test] fn shapes_have_bounds_and_distinct_contours() {
        let g:Vec<_>=(0..7).map(|i|glyph(&source_segments(i))).collect();
        for x in &g {
            assert!(x.points>=4 && x.contours>0 && x.bounds.x0>=0 && x.bounds.x1<=1024);
            assert!(x.bounds.y0>=DESCENT && x.bounds.y1<=ASCENT);
        }
        for i in 0..7 {for j in i+1..7 {assert_ne!(g[i].bytes,g[j].bytes);}}
    }
    #[test] #[should_panic] fn altered_source_rejected() {
        check_source(include_str!("sources/check.svg"), &["M0 0 24 24"]);
    }
    #[test] #[should_panic] fn unsupported_glyph_rejected() {source_segments(7);}
    #[test] fn checksum_and_cmap_length() {
        assert_eq!(sum(&make_font()),0xb1b0afba);
        assert_eq!(cmap().len(),60);
    }
}
