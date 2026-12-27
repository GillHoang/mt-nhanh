"""Dung bo chu Viet manh cho chu go thang trong MathType: net va dang nhu Euclid, dung va nghieng (viet2, viet2i chu thuong; viet3, viet3i chu hoa).
O cua tung chu lay theo src/bangviet.rs (chay tao-font-viet.py truoc). Goc: cmr10, cmti10 (BaKoMa) va dau hoi, moc cua STIXGeneral. Can: pip install fonttools matplotlib
  python tao-font-mong.py"""
import os,re,logging,unicodedata as U; logging.disable(50); os.chdir(os.path.dirname(os.path.abspath(__file__)))
from fontTools.ttLib import TTFont
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.boundsPen import BoundsPen
from PIL import Image,ImageDraw,ImageFont
B=__import__('matplotlib').get_data_path()+'/fonts/ttf/'
M={m[0]:(int(m[1]),int(m[2],16)) for m in re.findall(r"\('(.)', (\d), (0x[0-9a-f]+)",open('../src/bangviet.rs',encoding='utf8').read())}; assert len(M)==134
X=TTFont(B+'STIXGeneral.ttf'); xs=X.getGlyphSet(); xc=X.getBestCmap(); UPM=2048; XH=883
CM={'\u0300':'grave','\u0301':'acute','\u0303':'tilde','\u0302':'circumflex','\u0306':'breve'}
DAU='\u0300\u0301\u0309\u0303\u0323'
TEN=['MTNhanhMong','MTNhanhMongHoa']
def hop(g):
    p=BoundsPen(None); g.replay(p); return p.bounds
def doi(g,t):
    r=DecomposingRecordingPen(None); g.replay(TransformPen(r,t)); return r
def ghi(gs,n):
    r=DecomposingRecordingPen(gs); gs[n].draw(r); return r
def vach(fo,c,y):      # cac doan den cua chu c tren hang y
    im=Image.new('L',(3000,3000)); ImageDraw.Draw(im).text((400,2000),c,font=fo,fill=255,anchor='ls'); o=[]; t=None
    for x in range(3000):
        d=im.getpixel((x,2000-y))>127
        if d and t is None: t=x
        if not d and t is not None: o.append((t-400,x-400)); t=None
    return o
def thanh(x0,x1,y0,y1,xien):
    r=DecomposingRecordingPen(None); q=lambda x,y:(x+xien*(y-(y0+y1)/2),y); r.moveTo(q(x0,y0)); r.lineTo(q(x0,y1)); r.lineTo(q(x1,y1)); r.lineTo(q(x1,y0)); r.closePath(); return r
def dat_dau(gs,g,n,xien,cao):             # dat dau nhu lenh \accent cua TeX
    goc='dotlessi' if g=='i' else g
    return doi(ghi(gs,CM[n]),(1,0,0,1,(gs[goc].width-gs[CM[n]].width)/2+xien*(cao-XH),cao-XH))
def ve_d(gs,fo,xien,c):
    hoa=c.isupper(); g='D' if hoa else 'd'; ch=[ghi(gs,g)]; rong=gs[g].width
    if hoa: a,b=vach(fo,g,700)[0]; ch.append(thanh(a-190,b+330,672,735,xien))
    else: a,b=vach(fo,g,1170)[-1]; ch.append(thanh(a-330,b+150,1140,1200,xien))
    return ch,rong
def them_moc(gs,xs,xc,fo,xien,g,hoa,cao):
    if g in 'uU': y=cao-95
    elif g=='o': y=cao-185
    else: y=cao-215
    ph=vach(fo,g,y)[-1][1]; h=ghi(xs,xc[0x31b]); q=hop(h); s=2.35 if hoa else 2.05
    return doi(h,(s,0,s*xien,s,ph-38-s*q[0]-s*xien*q[1],y-20-s*q[1])),(95 if g in 'oO' else 45)+(35 if hoa else 0)
def dat_cham(gs,xien,NG,g,cao,b):
    r=ghi(gs,'period'); q=hop(r); s=.8
    if g!='y': cx=(b[0]+b[2])/2
    else: cx=(b[0]+b[2])/2+(400 if NG else 260)
    return doi(r,(s,0,0,s,cx-s*(q[0]+q[2])/2-xien*(cao/2+200),-160-s*q[3]))
def dat_tone(gs,xs,xc,xien,cao,g,n,tone,mu,giua,m):
    if tone=='\u0309':
        r=ghi(xs,xc[0x309]); s=1.5; r=doi(r,(s,0,s*xien,s,0,0)); q=hop(r)
        w=(gs[n].width)/2+xien*(cao-XH)+xien*(XH+330)-(0 if not xien else 60)
        r=doi(r,(1,0,0,1,w-(q[0]+q[2])/2,cao+145-q[1]))
    else: r=dat_dau(gs,g,tone,xien,cao)
    if mu:              # chong len mu, trang: thu nho, sac va hoi lech phai, huyen lech trai
        q=hop(r); s=.74
        if mu=='\u0302': lech={'\u0301':350,'\u0309':340,'\u0300':-350}.get(tone,0)
        else: lech=0
        y=m[3]+(-105 if lech else 45); cx=giua+lech+xien*(y+s*(q[3]-q[1])/2-(m[1]+m[3])/2)
        r=doi(r,(s,0,0,s,cx-s*(q[0]+q[2])/2,y-s*q[1]))
    return r
def ve(gs,xs,xc,fo,NG,xien,c):
    d=U.normalize('NFD',c); g=d[0]; hoa=g.isupper(); p=set(d[1:]); tone=next((x for x in d[1:] if x in DAU),None)
    if c in 'đĐ': return ve_d(gs,fo,xien,c)
    n='dotlessi' if g=='i' and tone and tone!='\u0323' else g
    ch=[ghi(gs,n)]; rong=gs[n].width; cao=1399 if hoa else XH; b=hop(ch[0]); giua=None; mu=None; m=None
    if '\u031b' in p:       # moc: noi vao vai phai cua chu
        h,rong_them=them_moc(gs,xs,xc,fo,xien,g,hoa,cao); ch.append(h); rong+=rong_them
    if '\u0302' in p or '\u0306' in p:
        mu='\u0302' if '\u0302' in p else '\u0306'
        ch.append(dat_dau(gs,g,mu,xien,cao)); m=hop(ch[-1]); giua=(m[0]+m[2])/2
    if tone=='\u0323': ch.append(dat_cham(gs,xien,NG,g,cao,b))
    elif tone: ch.append(dat_tone(gs,xs,xc,xien,cao,g,n,tone,mu,giua,m))
    return ch,rong
for NG,file,xien in ((0,'cmr10',0),(1,'cmti10',.25)):
    F=TTFont(B+file+'.ttf'); gs=F.getGlyphSet(); fo=ImageFont.truetype(B+file+'.ttf',UPM)
    for K in (0,1):
        G={'.notdef':TTGlyphPen(None).glyph(),'space':TTGlyphPen(None).glyph()}; W={'.notdef':1024,'space':682}; C={0x20:'space'}
        for c,(kk,o) in M.items():
            if kk!=K: continue
            ch,rong=ve(gs,xs,xc,fo,NG,xien,c); p=TTGlyphPen(None); [r.replay(p) for r in ch]; n='v%02x'%o; G[n]=p.glyph(); W[n]=rong; C[ord(bytes([o]).decode('cp1252'))]=n
        f=FontBuilder(UPM,isTTF=True); f.setupGlyphOrder(list(G)); f.setupCharacterMap(C); f.setupGlyf(G)
        f.setupHorizontalMetrics({n:(int(W[n]),getattr(f.font['glyf'][n],'xMin',0)) for n in G})
        A,D=2253,614; f.setupHorizontalHeader(ascent=A,descent=-D); kieu=('Regular','Italic')[NG]
        f.setupNameTable({'familyName':TEN[K],'styleName':kieu,'uniqueFontIdentifier':TEN[K]+kieu+'1','fullName':TEN[K]+' Italic'*NG,'psName':TEN[K]+'-'+kieu,'version':'Version 1.0',
            'copyright':'Letters modified from '+file+', Copyright (C) 1994, 1995, Basil K. Malyshev (BaKoMa Fonts Collection, http://www.ctan.org/tex-archive/fonts/cm/ps-type1/bakoma). Hook and horn from: '+X['name'].getDebugName(0),'licenseDescription':'See MTNhanhMong-LICENSE.txt'})
        f.setupOS2(sTypoAscender=A,sTypoDescender=-D,usWinAscent=A,usWinDescent=D,ulCodePageRange1=1,fsType=0,fsSelection=(0x40,1)[NG]); f.setupPost(italicAngle=(0,-14.04)[NG]); f.font['head'].macStyle=2*NG
        f.font['head'].created=f.font['head'].modified=0; f.save('viet%d%s.ttf'%(K+2,'i'*NG))
