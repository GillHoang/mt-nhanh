"""Rút gọn một file format chuẩn của trung tâm thành khuôn để nhúng vào chương trình.

python khuon/tao-form.py sach    FORMAT-SOAN-SACH.docx khuon/form.docx
python khuon/tao-form.py tam-duc Form_Tam_Duc.docx     khuon/form-tam-duc.docx
python khuon/tao-form.py de-on   FORMAT-DE-ON.docx     khuon/form-de-on.docx
Giữ nguyên từng khối, bỏ câu mẫu, bỏ style và danh sách không dùng, bỏ tên người soạn. Làm form.docx trước:
hai khuôn sau mượn ảnh trùng và khối còn thiếu của nó (ảnh trùng không cất lại, src/form.rs lấy từ form.docx).
Thứ tự khối trong khuôn (src/form.rs lấy theo số này):
0 banner | 1 tên bài | 2 hoa văn | 3 thanh dạng | 4 khung lý thuyết | 5 bảng dòng chấm | 6 Trả lời | 7 khung thông tin, điểm
đề ôn có thêm: 8 thanh phần | 9 dòng chữ "Trả lời:" đi sau khối 6
"""
import copy, hashlib, os, re, sys, zipfile
from lxml import etree

loai, nguon, dich = sys.argv[1:4]
WORD = 'word/'
DOC = WORD + 'document.xml'
MEDIA = WORD + 'media/'
CT = '[Content_Types].xml'
GOC = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'form.docx')
W = '{http://schemas.openxmlformats.org/wordprocessingml/2006/main}'; WP = '{http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing}'
T = lambda s: etree.fromstring(s)
z = zipfile.ZipFile(nguon); doc = {n: z.read(n) for n in z.namelist()}
# (ma trong file nguon, ma chung cua cac khuon): style va danh sach
STYLE = {'de-on': {'ListParagraph': 'oancuaDanhsach', 'ListParagraphChar': 'oancuaDanhsachChar2', 'TableGrid': 'LiBang', 'Hyperlink': 'Siuktni'}}.get(loai, {})
SO = {'sach': {'16': '16', '15': '15'}, 'tam-duc': {'33': '16', '34': '15'}, 'de-on': {'49': '16'}}[loai]
for n in doc:
    if n.endswith('.xml') and n.startswith(WORD):
        s = doc[n].decode('utf8')
        for a, b in STYLE.items(): s = re.sub(rf'(<w:(?:pStyle|rStyle|tblStyle|basedOn|link|next) w:val="|w:styleId="){a}"', rf'\g<1>{b}"', s)
        if loai == 'tam-duc': s = s.replace('iCiel Panton Black', 'Segoe UI Black')      # font it may co, hai mau kia dung Segoe UI Black
        doc[n] = s.encode('utf8')
chu = lambda n: doc[n].decode('utf8')
goc = T(doc[DOC]); body = goc.find(W + 'body'); con = list(body)
if loai == 'sach': khoi = [con[i] for i in (0, 1, 2, 3, 4, 7, 14, 18)]
elif loai == 'tam-duc':
    khoi = [con[i] for i in (0, 1, 2, 3, 4, 8, 16, 9)]; tc = khoi[4].find(f'.//{W}tc'); [tc.remove(p) for p in tc.findall(W + 'p')[1:]]; [tc.remove(t) for t in tc.findall(W + 'tbl')]
    khoi[4].find(f'.//{W}trHeight').set(W + 'val', '1300')
else:
    muon = list(T(zipfile.ZipFile(GOC).read(DOC)).find(W + 'body')); run = lambda p: p.findall(W + 'r')
    b = con[0]; b.remove(run(b)[-1])                                                     # dau cham thua sau hoa van
    for x in b.findall(W + 'bookmarkStart') + b.findall(W + 'bookmarkEnd'): b.remove(x)
    hoa = T('<w:p xmlns:w="%s"><w:pPr><w:jc w:val="center"/></w:pPr></w:p>' % W[1:-1]); hoa.append(copy.deepcopy(run(b)[-1]))
    tt = con[1]; tt.remove(run(tt)[0])                                                   # thanh phan I neo nham o doan nay
    ly = T(etree.tostring(muon[4]).replace(b'"11015"', b'"10206"').replace(b'"10688"', b'"9880"'))
    dong = con[113]; pr = dong.find(W + 'tblPr'); pr.remove(pr.find(W + 'tblpPr')); w = pr.find(W + 'tblW'); jc = etree.SubElement(pr, W + 'jc'); jc.set(W + 'val', 'center'); w.addnext(jc)
    phan = con[68]; r = run(phan); [phan.remove(x) for x in r[2:]]; r[1].find(W + 't').text = 'PHẦN'
    for x in r[0].findall(W + 'lastRenderedPageBreak'): r[0].remove(x)
    pp = phan.find(W + 'pPr'); pp.insert(0, T('<w:pStyle xmlns:w="%s" w:val="Dng"/>' % W[1:-1])); pp.insert(1, T('<w:shd xmlns:w="%s" w:val="clear" w:color="auto" w:fill="auto"/>' % W[1:-1]))
    khoi = [b, muon[1], hoa, muon[3], ly, dong, con[72], tt, phan, con[73]]
sect = body.find(W + 'sectPr')
for e in tuple(body): body.remove(e)
for e in khoi + [sect]: body.append(e)
for e in goc.iter():
    for k in tuple(e.attrib):
        if 'rsid' in k or k.endswith('}gfxdata') or k.endswith('}paraId') or k.endswith('}textId'): del e.attrib[k]
xml = re.sub(r'(<w:numId w:val=")(\d+)"', lambda m: m[1] + SO.get(m[2], m[2]) + '"', etree.tostring(goc, encoding='unicode'))
xml = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n' + xml).encode('utf8') if loai != 'sach' else etree.tostring(goc, encoding='UTF-8', xml_declaration=True, standalone=True)

bo = {'word/footnotes.xml', 'word/endnotes.xml', 'docProps/custom.xml', 'docProps/core.xml', 'docProps/app.xml'} | {n for n in doc if n.startswith('customXml')}
# anh trung (trong file, va voi form.docx) thi dung chung mot ban
bam = lambda b: hashlib.sha256(b).hexdigest(); chung = {}; doi = {}
if loai != 'sach': g = zipfile.ZipFile(GOC); chung = {bam(g.read(n)): n for n in g.namelist() if n.startswith(MEDIA)}
def ten_anh(t):
    if loai == 'sach' or not t.startswith(MEDIA): return t
    h = bam(doc[t])
    if h not in chung: chung[h] = t.replace(MEDIA, MEDIA + loai.replace('-', '') + '_'); doi[chung[h]] = doc[t]
    return chung[h]
rel = T(doc[WORD + '_rels/document.xml.rels']); song = xml.decode('utf8'); dung = set()
for r in tuple(rel):
    t = WORD + r.get('Target'); kieu = r.get('Type').rsplit('/', 1)[1]
    if r.get('Target').startswith('../') or t in bo or (kieu in ('image', 'oleObject', 'hyperlink') and f'"{r.get("Id")}"' not in song): rel.remove(r)
    else:
        if t == MEDIA + 'image2.png' and doc[t] == doc[MEDIA + 'image1.png'] and loai == 'sach': t = MEDIA + 'image1.png'; r.set('Target', 'media/image1.png')
        m = ten_anh(t); r.set('Target', m[5:])
        if m == t and (loai == 'sach' or not t.startswith(MEDIA)): dung.add(t)
rel_con = {}
for n in tuple(dung):
    k = n.replace(WORD, WORD + '_rels/') + '.rels'
    if k in doc:
        x = T(doc[k])
        for r in x:
            m = ten_anh(WORD + r.get('Target'))
            if m == WORD + r.get('Target') and loai == 'sach': dung.add(m)
            r.set('Target', m[5:])
        rel_con[k] = doc[k] if loai == 'sach' else etree.tostring(x, encoding='UTF-8', xml_declaration=True, standalone=True)

# style: chi giu cai co dung va cac style no dua vao
st = T(doc['word/styles.xml']); ds = {s.get(W + 'styleId'): s for s in st.findall(W + 'style')}
can = {i for i, s in ds.items() if s.get(W + 'default') == '1'} | {'LiBang', 'oancuaDanhsach', 'Bi', 'Dng'} | ({'Siuktni'} if loai != 'sach' else set())
for n in [DOC] + sorted(dung):
    if n.endswith('.xml') and 'header' in n or 'footer' in n or n == DOC:
        if n == DOC:
            nguon_style = song
        elif n.endswith('.xml'):
            nguon_style = chu(n)
        else:
            nguon_style = ''
        can |= set(re.findall(r'<w:(?:pStyle|rStyle|tblStyle) w:val="([^"]+)"', nguon_style))
dem = -1
while dem != len(can):
    dem = len(can)
    for i in tuple(can):
        if i in ds:
            for k in ('basedOn', 'link', 'next'):
                x = ds[i].find(W + k)
                if x is not None: can.add(x.get(W + 'val'))
for i, s in ds.items():
    if i not in can: st.remove(s)
nu = T(doc['word/numbering.xml']); so = {n.get(W + 'numId'): n for n in nu.findall(W + 'num')}
can_so = set(SO) | set(re.findall(r'<w:numId w:val="(\d+)"', etree.tostring(st, encoding='unicode')))
ab = {so[i].find(W + 'abstractNumId').get(W + 'val') for i in can_so if i in so}
for i, n in so.items():
    if i not in can_so: nu.remove(n)
    elif SO.get(i, i) != i: assert SO[i] not in can_so; n.set(W + 'numId', SO[i])
for a in nu.findall(W + 'abstractNum'):
    if a.get(W + 'abstractNumId') not in ab: nu.remove(a)
for a in nu.findall(W + 'numPicBullet'): nu.remove(a)
se = T(doc['word/settings.xml'])
for k in ('rsids', 'footnotePr', 'endnotePr', 'attachedTemplate', 'docVars'):
    for x in se.findall(W + k): se.remove(x)

ra = {DOC: xml}
for n, t in (('word/styles.xml', st), ('word/numbering.xml', nu), ('word/settings.xml', se), (WORD + '_rels/document.xml.rels', rel)): ra[n] = etree.tostring(t, encoding='UTF-8', xml_declaration=True, standalone=True)
ra.update(rel_con); ra.update(doi)
for n in dung: ra.setdefault(n, doc[n])
goi = T(doc['_rels/.rels'])
for r in tuple(goi):
    if not r.get('Type').endswith('/officeDocument'): goi.remove(r)
ra['_rels/.rels'] = etree.tostring(goi, encoding='UTF-8', xml_declaration=True, standalone=True)
ct = T(doc[CT])
for x in tuple(ct):
    p = x.get('PartName')
    if p and p[1:] not in ra: ct.remove(x)
if loai != 'sach':
    co = {x.get('Extension') for x in ct}
    for x in T(zipfile.ZipFile(GOC).read(CT)):
        if x.get('Extension') and x.get('Extension') not in co: ct.insert(0, x)
dau = etree.tostring(ct, encoding='UTF-8', xml_declaration=True, standalone=True)
with zipfile.ZipFile(dich, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as o:
    for n, b in [(CT, dau)] + sorted(ra.items()):
        o.writestr(zipfile.ZipInfo(n, (2026, 1, 1, 0, 0, 0)), b, zipfile.ZIP_DEFLATED)
print(loai, len(can), 'style,', len(ab), 'danh sach,', os.path.getsize(dich) // 1024, 'KB')
