"""Dung hai font chu Viet va src/bangviet.rs tu STIXGeneral.ttf. Can: pip install fonttools matplotlib (matplotlib co san STIX); pala.ttf cua Windows chi doc be rong.
  python tao-font-viet.py [THU_MUC_CO_STIXGeneral.ttf]"""
import sys,json,unicodedata as U; import os; os.chdir(os.path.dirname(os.path.abspath(__file__)))
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.boundsPen import BoundsPen
DAU='\u0300\u0301\u0309\u0303\u0323'
if len(sys.argv)>1:
    STIX=Path(sys.argv[1]).resolve()
else:
    STIX=Path(__import__('matplotlib').get_data_path())/'fonts'/'ttf'
if not (STIX/'STIXGeneral.ttf').is_file() or not (STIX/'LICENSE_STIX').is_file():
    raise SystemExit('khong thay STIXGeneral.ttf / LICENSE_STIX trong '+str(STIX))
STIX=str(STIX)
LIC=open(STIX+'/LICENSE_STIX',encoding='utf8').read().split('-----------------------------------------------------------',1)[1].strip()
S=TTFont(STIX+'/STIXGeneral.ttf'); gs=S.getGlyphSet(); cm=S.getBestCmap(); upm=S['head'].unitsPerEm; k=upm/1000
def bb(c):
    p=BoundsPen(gs); gs[cm[ord(c)]].draw(p); return p.bounds
low=[]
for v in 'aăâeêioôơuưy':
    for m in ['']+list(DAU):
        c=U.normalize('NFC',v+m)
        if not c.isascii(): low.append(c)
low.append('đ'); vn=low+[c.upper() for c in low]; assert len(vn)==134
HONG={0x81,0x8d,0x8f,0x90,0x9d,0xa0,0xad,0x85,0x95,0x96,0x97,0xa6,0xaa,0xac,0xb1,0xb7,0xba,0xd7,0xf7}   # o trong, hoac MathType tuong la dau phep tinh nen gian chu
slots=[b for b in range(0x80,0x100) if b not in HONG][:67]
M={c:(k,b) for k,v in ((0,low),(1,vn[67:])) for c,b in zip(v,slots)}; assert len(M)==134
def vi_tri_dau(t,d,base,src):
    b=bb(src); m=bb(t); core=bb(U.normalize('NFD',base)[0]) if base!='i' else b
    cx=(core[0]+core[2])/2; circ='\u0302' in d or '\u0306' in d
    if t=='\u0323': return 1,cx,-70*k-m[3]
    if circ:
        s=.78
        if t in '\u0301\u0309' and '\u0302' in d: lech=150*k
        elif t=='\u0300' and '\u0302' in d: lech=-150*k
        else: lech=0
        x=cx+lech
        if '\u0302' in d and t!='\u0303': y=b[3]-70*k-m[1]*s
        else: y=b[3]+25*k-m[1]*s
        return s,x,y
    return 1,cx,core[3]+45*k-m[1]
def draw(c):
    d=U.normalize('NFD',c); tone=[x for x in d[1:] if x in DAU]
    base=U.normalize('NFC',''.join(x for x in d if x not in tone)); src=base
    if tone and tone[0]!='\u0323' and base=='i': src='\u0131'
    parts=[(src,(1,0,0,1,0,0))]
    if tone:
        t=tone[0]; m=bb(t); s,x,y=vi_tri_dau(t,d,base,src)
        parts.append((t,(s,0,0,s,x-s*(m[0]+m[2])/2,y)))
    r=DecomposingRecordingPen(gs)
    for ch,tr in parts: gs[cm[ord(ch)]].draw(TransformPen(r,tr))
    p=TTGlyphPen(None); r.replay(p); g=p.glyph(); return g,gs[cm[ord(src)]].width
PL=TTFont(r'C:/Windows/Fonts/pala.ttf'); pc=PL.getBestCmap(); pw=PL['hmtx']; pu=PL['head'].unitsPerEm
def rong(c): return round(pw[pc[ord(c)]][0]*upm/pu)
TEN=['MTNhanhViet','MTNhanhHoa']
for K in (0,1):
    G={'.notdef':TTGlyphPen(None).glyph()}; W={'.notdef':500*int(k)}; C={}
    used=set()
    for b in range(0x20,0x7f):
        if b in used: continue
        n='a%02x'%b; G[n],_=draw(chr(b)); W[n]=rong(chr(b)); C[b]=n
        if b==0x20: W[n]=round(.32*upm)
    for c,(kk,b) in M.items():
        if kk!=K: continue
        n='v%02x'%b; G[n],_=draw(c); W[n]=rong(c); C[ord(bytes([b]).decode('cp1252'))]=n
    f=FontBuilder(upm,isTTF=True); f.setupGlyphOrder(list(G)); f.setupCharacterMap(C); f.setupGlyf(G)
    f.setupHorizontalMetrics({n:(int(W[n]),f.font['glyf'][n].xMin if hasattr(f.font['glyf'][n],'xMin') else 0) for n in G})
    A,D=int(1100*k),int(300*k); f.setupHorizontalHeader(ascent=A,descent=-D)
    f.setupNameTable({'familyName':TEN[K],'styleName':'Regular','uniqueFontIdentifier':TEN[K]+'1','fullName':TEN[K],'psName':TEN[K]+'-Regular','version':'Version 1.0','copyright':S['name'].getDebugName(0)+' Modified: Vietnamese letters composed, renamed.','licenseDescription':LIC,'licenseInfoURL':'https://scripts.sil.org/OFL'})
    f.setupOS2(sTypoAscender=A,sTypoDescender=-D,usWinAscent=A,usWinDescent=D,ulCodePageRange1=1,fsType=0); f.setupPost(); f.font['head'].created=f.font['head'].modified=0; f.save('viet%d.ttf'%K)


def e58(c):
    try: return c.encode('cp1258')
    except UnicodeEncodeError:
        d=U.normalize('NFD',c); t=[x for x in d[1:] if x in DAU]
        return U.normalize('NFC',''.join(x for x in d if x not in t)).encode('cp1258')+t[0].encode('cp1258')
o='/// Sinh tu dong: (chu, font 0 thuong 1 hoa, o trong font, ma Windows-1258, chu goc, dau to hop)\npub const BANG: &[(char, usize, u8, &[u8], char, u32)] = &[\n'
for c,(k_,b) in M.items():
    d=U.normalize('NFD',c); t=[x for x in d[1:] if x in DAU]
    if t: m=t[0]
    elif len(d)>1: m=d[1]
    else: m='\0'
    if m!='\0': g=U.normalize('NFC',''.join(x for x in d if x!=m))
    else: g=c
    o+="    ('%s', %d, 0x%02x, &[%s], '%s', 0x%x),\n"%(c,k_,b,', '.join('0x%02x'%x for x in e58(c)),g,ord(m))
open('../src/bangviet.rs','w',encoding='utf8',newline='\n').write(o+'];\n')
open('viet-OFL.txt','w',encoding='utf8').write(LIC)
