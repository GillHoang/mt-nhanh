//! Ky hieu it gap: (lenh TeX, Unicode, font, o trong font). Font tu 0x80 la kieu san cua MathType (0x86 Euclid Symbol, 0x8b Euclid Extra); so nho la font phai khai rieng, xem `Bo::ext`.
//! O va ma lay tu bang ma nam trong MathType.exe, khop voi ten o trong cac file .afm cua bo Euclid.
const S: u8 = 0x86; const X: u8 = 0x8b;
pub const M1: u8 = 10; pub const M2: u8 = 6; pub const FRAK: u8 = 11; pub const WING: u8 = 12;

pub const KHAC: &[(&str, u16, u8, u8)] = &[
    // Euclid Symbol
    ("\\bullet", 0x2022, S, 0xb7), ("\\diamond", 0x22c4, S, 0xe0), ("\\aleph", 0x2135, S, 0xc0), ("\\Im", 0x2111, S, 0xc1), ("\\Re", 0x211c, S, 0xc2), ("\\wp", 0x2118, S, 0xc3), ("\\ni", 0x220b, S, 0x27),
    ("\\Uparrow", 0x21d1, S, 0xdd), ("\\Downarrow", 0x21d3, S, 0xdf), ("\\clubsuit", 0x2663, S, 0xa7), ("\\diamondsuit", 0x2666, S, 0xa8), ("\\heartsuit", 0x2665, S, 0xa9), ("\\spadesuit", 0x2660, S, 0xaa),
    // Euclid Extra
    ("\\simeq", 0x2243, X, 0x3b), ("\\triangleq", 0x225c, X, 0x40), ("\\doteq", 0x2250, X, 0x42), ("\\measuredangle", 0x2221, X, 0x52), ("\\sphericalangle", 0x2222, X, 0x53), ("\\odot", 0x2299, X, 0x65), ("\\hbar", 0x210f, X, 0x68),
    ("\\updownarrow", 0x2195, X, 0x62), ("\\Updownarrow", 0x21d5, X, 0x63), ("\\rightleftarrows", 0x21c4, X, 0x80), ("\\rightleftharpoons", 0x21cc, X, 0x83), ("\\lhd", 0x22b2, X, 0x3c), ("\\rhd", 0x22b3, X, 0x3e), ("\\frown", 0x2322, X, 0x29), ("\\smile", 0x2323, X, 0x28),
    ("\\coprod", 0x2210, X, 0x43), ("\\iddots", 0x22f0, X, 0x4e), ("\\mho", 0x2127, X, 0x4a), ("\\bigcirc", 0x25cb, X, 0x64),
    // Euclid Math One
    ("\\ominus", 0x2296, M1, 0x24), ("\\oslash", 0x2298, M1, 0x25), ("\\circledcirc", 0x229a, M1, 0x22), ("\\circledast", 0x229b, M1, 0x23), ("\\boxminus", 0x229f, M1, 0x27), ("\\boxplus", 0x229e, M1, 0x28), ("\\boxtimes", 0x22a0, M1, 0x29), ("\\boxdot", 0x22a1, M1, 0x2a), ("\\blacksquare", 0x25a0, M1, 0x2b),
    ("\\nmid", 0x2224, M1, 0x8c), ("\\nparallel", 0x2226, M1, 0x8d), ("\\vdash", 0x22a2, M1, 0x90), ("\\models", 0x22a8, M1, 0x91), ("\\Vdash", 0x22a9, M1, 0x92), ("\\dashv", 0x22a3, M1, 0x94), ("\\top", 0x22a4, M1, 0x95), ("\\nvdash", 0x22ac, M1, 0x96), ("\\nvDash", 0x22ad, M1, 0x97),
    ("\\circeq", 0x2257, M1, 0xa1), ("\\eqcirc", 0x2256, M1, 0xa2), ("\\risingdotseq", 0x2253, M1, 0xa3), ("\\doteqdot", 0x2251, M1, 0xa4), ("\\fallingdotseq", 0x2252, M1, 0xa5), ("\\bumpeq", 0x224f, M1, 0xa6), ("\\Bumpeq", 0x224e, M1, 0xa7), ("\\multimap", 0x22b8, M1, 0xa8), ("\\asymp", 0x224d, M1, 0xa9), ("\\wr", 0x2240, M1, 0xaa),
    ("\\eqsim", 0x2242, M1, 0xab), ("\\approxeq", 0x224a, M1, 0xac), ("\\nsim", 0x2241, M1, 0xad), ("\\ncong", 0x2247, M1, 0xae),
    ("\\rightarrowtail", 0x21a3, M1, 0xb0), ("\\twoheadrightarrow", 0x21a0, M1, 0xb2), ("\\leftharpoonup", 0x21bc, M1, 0xb4), ("\\leftharpoondown", 0x21bd, M1, 0xb5), ("\\rightharpoonup", 0x21c0, M1, 0xb6), ("\\rightharpoondown", 0x21c1, M1, 0xb7),
    ("\\nleftarrow", 0x219a, M1, 0xbc), ("\\nrightarrow", 0x219b, M1, 0xbd), ("\\nLeftarrow", 0x21cd, M1, 0xbe), ("\\nRightarrow", 0x21cf, M1, 0xbf), ("\\nleftrightarrow", 0x21ae, M1, 0xc0), ("\\nLeftrightarrow", 0x21ce, M1, 0xc1),
    ("\\leftleftarrows", 0x21c7, M1, 0xc2), ("\\rightrightarrows", 0x21c9, M1, 0xc3), ("\\upuparrows", 0x21c8, M1, 0xc4), ("\\downdownarrows", 0x21ca, M1, 0xc5), ("\\leftrightarrows", 0x21c6, M1, 0xc6), ("\\leftrightharpoons", 0x21cb, M1, 0xc7),
    ("\\rightsquigarrow", 0x21dd, M1, 0xce), ("\\leftrightsquigarrow", 0x21ad, M1, 0xcf), ("\\curvearrowright", 0x21b7, M1, 0xd0), ("\\curvearrowleft", 0x21b6, M1, 0xd1), ("\\circlearrowright", 0x21bb, M1, 0xd2), ("\\circlearrowleft", 0x21ba, M1, 0xd3),
    ("\\star", 0x22c6, M1, 0xe5), ("\\divideontimes", 0x22c7, M1, 0xe6), ("\\ltimes", 0x22c9, M1, 0xe2), ("\\rtimes", 0x22ca, M1, 0xe3), ("\\flat", 0x266d, M1, 0xe7), ("\\natural", 0x266e, M1, 0xe8), ("\\sharp", 0x266f, M1, 0xe9), ("\\dotplus", 0x2214, M1, 0xea),
    ("\\complement", 0x2201, M1, 0xf0), ("\\varrho", 0x03f1, M1, 0xf1), ("\\nexists", 0x2204, M1, 0xf3), ("\\digamma", 0x03dc, M1, 0xf4), ("\\imath", 0x0131, M1, 0xf7), ("\\jmath", 0xed02, M1, 0xf8), ("\\varkappa", 0x03f0, M1, 0xf9), ("\\intercal", 0x22ba, M1, 0xfa),
    // Euclid Math Two
    ("\\bigtriangleup", 0x25b3, M2, 0x21), ("\\triangledown", 0x25bd, M2, 0x22), ("\\blacktriangle", 0x25b2, M2, 0x23), ("\\blacktriangledown", 0x25bc, M2, 0x24), ("\\blacktriangleright", 0x25b6, M2, 0x25), ("\\blacktriangleleft", 0x25c0, M2, 0x26),
    ("\\trianglerighteq", 0x22b5, M2, 0x27), ("\\trianglelefteq", 0x22b4, M2, 0x28), ("\\ntriangleright", 0x22eb, M2, 0x29), ("\\ntriangleleft", 0x22ea, M2, 0x2a),
    ("\\lesssim", 0x2272, M2, 0x88), ("\\gtrsim", 0x2273, M2, 0x89), ("\\lll", 0x22d8, M2, 0x8c), ("\\ggg", 0x22d9, M2, 0x8d), ("\\nless", 0x226e, M2, 0x8e), ("\\ngtr", 0x226f, M2, 0x8f), ("\\nleq", 0x2270, M2, 0x92), ("\\ngeq", 0x2271, M2, 0x93), ("\\lneqq", 0x2268, M2, 0x98), ("\\gneqq", 0x2269, M2, 0x99),
    ("\\lessgtr", 0x2276, M2, 0xa3), ("\\gtrless", 0x2277, M2, 0xa4), ("\\veebar", 0x22bb, M2, 0xa9), ("\\preceq", 0x227c, M2, 0xb0), ("\\succeq", 0x227d, M2, 0xb1), ("\\nprec", 0x2280, M2, 0xba), ("\\nsucc", 0x2281, M2, 0xbb),
    ("\\Subset", 0x22d0, M2, 0xd0), ("\\Supset", 0x22d1, M2, 0xd1), ("\\subsetneq", 0x228a, M2, 0xd6), ("\\supsetneq", 0x228b, M2, 0xd7), ("\\nsubseteq", 0x2288, M2, 0xda), ("\\nsupseteq", 0x2289, M2, 0xdb), ("\\uplus", 0x228e, M2, 0xe2), ("\\pitchfork", 0x22d4, M2, 0xe3),
    ("\\sqsubset", 0x228f, M2, 0xf0), ("\\sqsupset", 0x2290, M2, 0xf1), ("\\sqcup", 0x2294, M2, 0xf2), ("\\sqcap", 0x2293, M2, 0xf3), ("\\sqsubseteq", 0x2291, M2, 0xf4), ("\\sqsupseteq", 0x2292, M2, 0xf5),
    // chu dung cua font Euclid
    ("\\pounds", 0xa3, 0x81, 0xa3), ("\\S", 0xa7, 0x81, 0xa7), ("\\dagger", 0x2020, 0x81, 0x86), ("\\ddagger", 0x2021, 0x81, 0x87), ("\\euro", 0x20ac, 0x81, 0x80), ("\\copyright", 0xa9, 0x81, 0xa9), ("\\yen", 0xa5, 0x81, 0xa5),
    // bo Euclid khong co: muon Wingdings, may Windows nao cung san
    ("\\checkmark", 0x2713, WING, 0xfc), ("\\bigstar", 0x2605, WING, 0xab)];

/// Ten khac cua mot lenh da co
pub const DONG_NGHIA: &[(&str, &str)] = &[
    ("\\Longrightarrow", "\\Rightarrow"), ("\\Longleftarrow", "\\Leftarrow"), ("\\impliedby", "\\Leftarrow"), ("\\Longleftrightarrow", "\\Leftrightarrow"), ("\\longleftrightarrow", "\\leftrightarrow"), ("\\longleftarrow", "\\leftarrow"), ("\\gets", "\\leftarrow"),
    ("\\ast", "*"), ("\\lnot", "\\neg"), ("\\degree", "°"), ("\\textdegree", "°"), ("\\&", "&"), ("\\#", "#"), ("\\gt", ">"), ("\\lt", "<"), ("\\colon", ":"), ("\\leqq", "\\le"), ("\\geqq", "\\ge"), ("\\centerdot", "\\cdot"), ("\\cdotp", "\\cdot"), ("\\smallsetminus", "\\setminus"),
    ("\\hdots", "\\ldots"), ("\\dotsc", "\\ldots"), ("\\dotso", "\\ldots"), ("\\dotsb", "\\cdots"), ("\\dotsm", "\\cdots"), ("\\dotsi", "\\cdots"), ("\\Diamond", "\\diamond"), ("\\lozenge", "\\diamond"), ("\\vartriangle", "\\bigtriangleup"), ("\\bigtriangledown", "\\triangledown"),
    ("\\vartriangleleft", "\\lhd"), ("\\triangleleft", "\\lhd"), ("\\vartriangleright", "\\rhd"), ("\\triangleright", "\\rhd"), ("\\unlhd", "\\trianglelefteq"), ("\\unrhd", "\\trianglerighteq"), ("\\vDash", "\\models"), ("\\owns", "\\ni"), ("\\hslash", "\\hbar"), ("\\Doteq", "\\doteqdot"), ("\\preccurlyeq", "\\preceq"), ("\\succcurlyeq", "\\succeq"), ("\\nshortparallel", "\\nparallel"), ("\\nshortmid", "\\nmid"), ("\\leadsto", "\\rightsquigarrow"), ("\\varsubsetneq", "\\subsetneq"), ("\\varsupsetneq", "\\supsetneq"),
    ("\\bm", "\\mathbf"), ("\\pmb", "\\mathbf"), ("\\mathnormal", "\\mathbf"), ("\\mathsf", "\\mathrm"), ("\\mathtt", "\\mathrm"), ("\\textsf", "\\text"), ("\\texttt", "\\text"), ("\\frak", "\\mathfrak"), ("\\cfrac", "\\frac"), ("\\substack", "\\bang"), ("\\mod", "\\bmod"), ("\\tag*", "\\tag"), ("\\underbar", "\\underline"),
    ("\\nonumber", " "), ("\\notag", " "), ("\\scriptstyle", " "), ("\\scriptscriptstyle", " "), ("\\negthinspace", " "), ("\\enspace", "\\,"), ("\\enskip", "\\,"), ("\\thinspace", "\\,"), ("\\medspace", "\\,"), ("\\thickspace", "\\,"), ("\\>", "\\,")];

/// \not di voi ky hieu da co san hinh gach cheo; con lai thi gach cheo len chinh ky hieu do
pub const PHU: &[(&str, &str)] = &[
    ("\\in", "\\notin"), ("=", "\\ne"), ("|", "\\nmid"), ("\\parallel", "\\nparallel"), ("\\exists", "\\nexists"), ("\\subseteq", "\\nsubseteq"), ("\\supseteq", "\\nsupseteq"), ("<", "\\nless"), (">", "\\ngtr"), ("\\le", "\\nleq"), ("\\ge", "\\ngeq"), ("\\sim", "\\nsim"), ("\\cong", "\\ncong"),
    ("\\to", "\\nrightarrow"), ("\\leftarrow", "\\nleftarrow"), ("\\leftrightarrow", "\\nleftrightarrow"), ("\\Rightarrow", "\\nRightarrow"), ("\\Leftarrow", "\\nLeftarrow"), ("\\Leftrightarrow", "\\nLeftrightarrow"), ("\\vdash", "\\nvdash"), ("\\models", "\\nvDash"), ("\\prec", "\\nprec"), ("\\succ", "\\nsucc")];

/// Ngoac co khuon tu co gian: (mo, dong, so khuon, ma mo, ma dong). Ma theo bang khuon trong MathType.exe, khong phai ma Unicode cua dau ngoac
pub const NGOAC: &[(char, char, u8, u16, u16)] = &[('⟨', '⟩', 0, 0x2329, 0x232a), ('‖', '‖', 5, 0xec09, 0xec0a), ('⌊', '⌋', 6, 0xf8f0, 0xf8fb), ('⌈', '⌉', 7, 0xf8ee, 0xf8f9)];
/// Lenh ngoac trong TeX
pub const LENH_NGOAC: &[(&str, char, bool)] = &[("\\langle", '⟨', true), ("\\rangle", '⟩', false), ("\\lfloor", '⌊', true), ("\\rfloor", '⌋', false), ("\\lceil", '⌈', true), ("\\rceil", '⌉', false)];

/// Chu trong khoi chu toan cua Unicode (𝔸, 𝒫, 𝔤, 𝛼, 𝟏...) -> (kieu, chu thuong). Kieu: b so tap hop, c viet tay, f Fraktur, ' ' thuong
pub fn chu_toan(c: char) -> Option<(char, char)> {
    let la = |k: u32| (if k < 26 { b'A' + k as u8 } else { b'a' + k as u8 - 26 }) as char; let u = c as u32;
    Some(match u {
        0x1d538..=0x1d56b => ('b', la(u - 0x1d538)), 0x1d49c..=0x1d4cf => ('c', la(u - 0x1d49c)), 0x1d4d0..=0x1d503 => ('c', la(u - 0x1d4d0)), 0x1d504..=0x1d537 => ('f', la(u - 0x1d504)), 0x1d56c..=0x1d59f => ('f', la(u - 0x1d56c)),
        0x210d => ('b', 'H'), 0x2119 => ('b', 'P'), 0x212c => ('c', 'B'), 0x2130 => ('c', 'E'), 0x2131 => ('c', 'F'), 0x210b => ('c', 'H'), 0x2110 => ('c', 'I'), 0x2112 => ('c', 'L'), 0x2133 => ('c', 'M'), 0x211b => ('c', 'R'), 0x212d => ('f', 'C'), 0x210c => ('f', 'H'), 0x2128 => ('f', 'Z'),
        0x1d7ce..=0x1d7ff => (' ', (b'0' + ((u - 0x1d7ce) % 10) as u8) as char),
        0x1d6a8..=0x1d7c9 => (' ', match (u - 0x1d6a8) % 58 { 17 => 'Θ', k @ 0..=24 => char::from_u32(0x391 + k)?, 25 => '∇', k @ 26..=50 => char::from_u32(0x3b1 + k - 26)?, 51 => '∂', 52 => 'ε', 53 => 'ϑ', 54 => 'ϰ', 55 => 'ϕ', 56 => 'ϱ', _ => 'ϖ' }),
        _ => return None,
    })
}

#[cfg(test)]
mod thu {
    use super::*;
    /// Khong ten nao khai hai lan, moi ten khac tro toi mot lenh that
    #[test] fn bang_sach() {
        let mut v: Vec<&str> = KHAC.iter().map(|x| x.0).chain(DONG_NGHIA.iter().map(|x| x.0)).collect(); let n = v.len(); v.sort(); v.dedup(); assert_eq!(v.len(), n);
        let mut v: Vec<(u8, u8)> = KHAC.iter().map(|x| (x.2, x.3)).collect(); let n = v.len(); v.sort(); v.dedup(); assert_eq!(v.len(), n);
        for (a, b) in DONG_NGHIA.iter().filter(|x| !["\\mathbf", "\\mathrm", "\\text", "\\mathfrak", "\\frac", "\\bang", "\\tag", "\\underline", " "].contains(&x.1)) { assert_eq!(crate::mtef::tu_tex(&format!("a{a} b")), crate::mtef::tu_tex(&format!("a{b} b")), "{a}"); assert!(crate::mtef::tu_tex(&format!("a{a} b")).is_ok(), "{a} -> {b}") }
        for (k, ..) in KHAC.iter().filter(|x| x.0 != "\\coprod") { if let Err(e) = crate::mtef::tu_tex(&format!("a{k} b")) { panic!("{k}: {e}") } }
    }
    #[test] fn khoi_chu() { for (c, k) in [('𝔸', ('b', 'A')), ('𝕫', ('b', 'z')), ('𝒫', ('c', 'P')), ('𝔤', ('f', 'g')), ('𝚨', (' ', 'Α')), ('𝛀', (' ', 'Ω')), ('𝛼', (' ', 'α')), ('𝜔', (' ', 'ω')), ('𝜕', (' ', '∂')), ('𝟎', (' ', '0')), ('𝟿', (' ', '9'))] { assert_eq!(chu_toan(c), Some(k), "{c}") } assert_eq!(chu_toan('a'), None); }
}
