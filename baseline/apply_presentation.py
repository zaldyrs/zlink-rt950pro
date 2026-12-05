"""Experimental Z-Link presentation overlay on the exact Ferrite baseline.

Noncommercial derivative; preserve upstream notices. No device access, build,
packaging or installation. Apply only to a clean, separate checkout.
"""
import argparse
import re
import subprocess
from pathlib import Path

PIN = "b5fd2a7baa71a3cea2b58ac99e045617849b8c73"
BOOT = "crates/ferrite-ui/src/boot.rs"
INFO = "crates/ferrite-app/src/screens/info.rs"
TEST = "crates/ferrite-app/src/tests_d.rs"
PARTS = "sim/src/parts.rs"

def git(root,*args):
    return subprocess.check_output(["git","-C",str(root),*args],text=True).strip()

def once(s,old,new):
    if s.count(old)!=1:
        raise ValueError("unexpected baseline text: "+old[:80])
    return s.replace(old,new,1)

def between(s,start,end,replacement):
    if s.count(start)!=1 or s.count(end)!=1:
        raise ValueError("unexpected baseline boundaries")
    i=s.index(start);j=s.index(end,i)
    return s[:i]+replacement+s[j:]

def boot(s):
    s=between(s,"//! The boot screen:","use crate::assets::*;",'''//! Experimental Z-Link boot presentation, derived from Ferrite.
//! Copyright 2026 Alex Harvey; PolyForm Noncommercial 1.0.0.
//! Original checks, owner card and status/update behavior retained.
//! Z-Link is unofficial and not supported by FerriteFW.
''')
    s=once(s,"use crate::bootanim::{self, Logo, Name, WINDINGS};\n","")
    s=once(s,"use crate::gfx::{blend, text4_ink, text4_width, Align, Gfx, BG, BLUE, LINE, RED, SUB, TEXT};","use crate::gfx::{Align, Gfx, BG, LINE, RED, SUB, TEXT};")
    s=once(s,"use crate::theme::{ink_on, map, map_bg};\n","")
    s=between(s,"/// BOOT-18: the animation's length, ms:","fn paint(lcd:",'''/// Preserve the upstream boot animation time budget.
pub const ANIM_MS: u32 = 1300;
pub const FLASH_AT: u32 = 600;
#[cfg(test)]
const NAME_Y: (i32, i32) = (148, 196);

#[inline(never)]
fn brand(lcd: &mut dyn Panel) {
    // Full ASCII name font; WORD_40 only contains the old brand's glyphs.
    lcd.text4_aligned(120, 175, Align::Center, b"Z-LINK OS", &NAME_26, TEXT, BG);
    lcd.text4_aligned(120, 192, Align::Center, b"UNOFFICIAL EXPERIMENT", &UI_12, SUB, BG);
}

#[inline(never)]
fn anim(lcd: &mut dyn Panel, t: u32) {
    if t >= FLASH_AT { brand(lcd); }
}

''')
    s=once(s,'            still_logo(lcd);\n            lcd.text4_aligned(120, 188, Align::Center, b"FERRITE", &WORD_40, TEXT, BG);','            brand(lcd);')
    if s.count('b"FERRITE"')!=2:
        raise ValueError("unexpected owner card wordmarks")
    s=s.replace('b"FERRITE"','b"Z-LINK"')
    s=once(s,'        assert!(count(&fb, 28, 140, BLUE) > 100, "the logo");','        assert!(count(&fb, 28, 140, BG) == 112 * 240, "no upstream logo");\n        assert!(count(&fb, 148, 196, TEXT) > 50, "Z-Link wordmark");')
    s=between(s,"    fn nib(raw:","    /// BOOT-18.1: from", "")
    # Replace only the two obsolete logo animation tests with a test of the
    # replacement behavior; retain failure, owner, status and frame tests.
    s=between(s,"    /// BOOT-18.1: the windings fill in turn,","    /// BOOT-18.4:",'''    #[test]
    fn experimental_wordmark_replaces_original_logo() {
        let b = info(None, &[]);
        let mut fb = FrameBuffer::new();
        draw_at(&mut fb, &b, FLASH_AT - 1);
        assert!(shot(&fb, 0, NAME_Y.1).iter().all(|&c| c == BG));
        draw_at(&mut fb, &b, FLASH_AT);
        assert!(count(&fb, 148, 196, TEXT) > 50);
        assert_eq!(count(&fb, 28, 140, BG), 112 * 240);
    }

''')
    return s

def about(s):
    s=once(s,'Copyright 2026 Alex Harvey. Free for any noncommercial use: PolyForm Noncommercial 1.0.0. To update, hold PF1 + PF2 while switching on.','Unofficial Z-Link experiment based on Ferrite 0.9.10. Not supported by FerriteFW. Copyright 2026 Alex Harvey. PolyForm Noncommercial 1.0.0.')
    return s

def owner_test(s):
    return once(s,'    assert!(count_px(&fb, 40, 120, |c| c != BG) > 2000, "the logo");',
        '    assert_eq!(count_px(&fb, 40, 120, |c| c != BG), 0, "no original logo");\n    assert!(count_px(&fb, 148, 196, |c| c != BG) > 200, "Z-Link wordmark");')

def parts(s):
    # Two 112x112 transparent masks: each row is 64 + 48 zero pixels.
    # Keep the FLGO part, header, size limits and original storage layout.
    return once(s,'                b"FLGO" => ferrite_ui::logo::body(),', '''                b"FLGO" => {
                    let mut blank = Vec::with_capacity(452);
                    blank.extend_from_slice(&224u16.to_le_bytes());
                    blank.extend_from_slice(&224u16.to_le_bytes());
                    for _ in 0..224 { blank.extend_from_slice(&[63, 47]); }
                    blank
                },''')

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("checkout",type=Path)
    a=ap.parse_args()
    root=a.checkout.resolve()
    if git(root,"rev-parse","HEAD")!=PIN or git(root,"status","--porcelain"):
        raise SystemExit("Require clean exact upstream checkout")
    for p in ("LICENSE.md","THIRD-PARTY-LICENSES.md","TRADEMARKS.md"):
        if not (root/p).is_file():raise SystemExit("Missing upstream notice: "+p)
    changes={BOOT:boot((root/BOOT).read_text()),INFO:about((root/INFO).read_text()),
             TEST:owner_test((root/TEST).read_text()),PARTS:parts((root/PARTS).read_text())}
    for p,s in changes.items():
        (root/p).write_text(s,encoding="utf-8",newline="\n")
    modified=set(git(root,"diff","--name-only").splitlines())
    if modified!=set(changes):raise SystemExit("Unexpected modified paths")
    print("Experimental presentation overlay applied; no hardware source changed.")
    print("No installation artifact generated.")
if __name__=="__main__":main()
