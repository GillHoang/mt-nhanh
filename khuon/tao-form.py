"""Rút gọn FORMAT-SOAN-SACH.docx thành khuon/form.docx để nhúng vào chương trình.

python khuon/tao-form.py FORMAT-SOAN-SACH.docx khuon/form.docx
Giữ nguyên từng khối, bỏ câu mẫu, bỏ style và danh sách không dùng, bỏ tên người soạn.
Thứ tự khối trong form.docx (src/form.rs lấy theo số này):
0 banner chương | 1 tên bài | 2 hoa văn | 3 thanh dạng | 4 khung lý thuyết | 5 bảng dòng chấm | 6 Trả lời | 7 khung thông tin, điểm
"""
import re, sys, zipfile

GIU = [0, 1, 2, 3, 4, 7, 14, 18]
z = zipfile.ZipFile(sys.argv[1]); doc = {n: z.read(n) for n in z.namelist()}
chu = lambda n: doc[n].decode('utf8')
from lxml import etree
W = '{http://schemas.openxmlformats.org/wordprocessingml/2006/main}'
T = lambda s: etree.fromstring(s)
goc = T(doc['word/document.xml']); body = goc.find(W + 'body'); con = list(body)
for i, e in enumerate(con):
    if i not in GIU and e.tag != W + 'sectPr': body.remove(e)
for e in goc.iter():
    for k in list(e.attrib):
        if 'rsid' in k or k.endswith('}gfxdata') or k.endswith('}paraId') or k.endswith('}textId'): del e.attrib[k]
xml = etree.tostring(goc, encoding='UTF-8', xml_declaration=True, standalone=True)

bo = {'word/footnotes.xml', 'word/endnotes.xml', 'docProps/custom.xml', 'docProps/core.xml', 'docProps/app.xml'} | {n for n in doc if n.startswith('customXml')}
rel = T(doc['word/_rels/document.xml.rels']); song = xml.decode('utf8'); dung = set()
for r in list(rel):
    t = 'word/' + r.get('Target'); loai = r.get('Type').rsplit('/', 1)[1]
    if r.get('Target').startswith('../') or t in bo or (loai in ('image', 'oleObject', 'hyperlink') and f'"{r.get("Id")}"' not in song): rel.remove(r)
    else:
        if t == 'word/media/image2.png' and doc[t] == doc['word/media/image1.png']: t = 'word/media/image1.png'; r.set('Target', 'media/image1.png')
        dung.add(t)
for n in list(dung):
    k = n.replace('word/', 'word/_rels/') + '.rels'
    if k in doc: dung.add(k); dung |= {'word/' + r.get('Target') for r in T(doc[k])}

# style: chi giu cai co dung va cac style no dua vao
st = T(doc['word/styles.xml']); ds = {s.get(W + 'styleId'): s for s in st.findall(W + 'style')}
can = {i for i, s in ds.items() if s.get(W + 'default') == '1'} | {'LiBang', 'oancuaDanhsach', 'Bi', 'Dng'}
for n in ['word/document.xml'] + sorted(dung):
    if n.endswith('.xml') and 'header' in n or 'footer' in n or n == 'word/document.xml':
        can |= set(re.findall(r'<w:(?:pStyle|rStyle|tblStyle) w:val="([^"]+)"', song if n == 'word/document.xml' else (chu(n) if n.endswith('.xml') else '')))
dem = -1
while dem != len(can):
    dem = len(can)
    for i in list(can):
        if i in ds:
            for k in ('basedOn', 'link', 'next'):
                x = ds[i].find(W + k)
                if x is not None: can.add(x.get(W + 'val'))
for i, s in ds.items():
    if i not in can: st.remove(s)
nu = T(doc['word/numbering.xml']); so = {n.get(W + 'numId'): n for n in nu.findall(W + 'num')}
can_so = {'15', '16'} | set(re.findall(r'<w:numId w:val="(\d+)"', etree.tostring(st, encoding='unicode')))
ab = {so[i].find(W + 'abstractNumId').get(W + 'val') for i in can_so if i in so}
for i, n in so.items():
    if i not in can_so: nu.remove(n)
for a in nu.findall(W + 'abstractNum'):
    if a.get(W + 'abstractNumId') not in ab: nu.remove(a)
for a in nu.findall(W + 'numPicBullet'): nu.remove(a)
se = T(doc['word/settings.xml'])
for k in ('rsids', 'footnotePr', 'endnotePr', 'attachedTemplate', 'docVars'):
    for x in se.findall(W + k): se.remove(x)

ra = {'word/document.xml': xml}
for n, t in (('word/styles.xml', st), ('word/numbering.xml', nu), ('word/settings.xml', se), ('word/_rels/document.xml.rels', rel)): ra[n] = etree.tostring(t, encoding='UTF-8', xml_declaration=True, standalone=True)
for n in dung: ra.setdefault(n, doc[n])
goi = T(doc['_rels/.rels'])
for r in list(goi):
    if not r.get('Type').endswith('/officeDocument'): goi.remove(r)
ra['_rels/.rels'] = etree.tostring(goi, encoding='UTF-8', xml_declaration=True, standalone=True)
ct = T(doc['[Content_Types].xml'])
for x in list(ct):
    p = x.get('PartName')
    if p and p[1:] not in ra: ct.remove(x)
dau = etree.tostring(ct, encoding='UTF-8', xml_declaration=True, standalone=True)
with zipfile.ZipFile(sys.argv[2], 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as o:
    for n, b in [('[Content_Types].xml', dau)] + sorted(ra.items()):
        o.writestr(zipfile.ZipInfo(n, (2026, 1, 1, 0, 0, 0)), b, zipfile.ZIP_DEFLATED)
print(len(can), 'style,', len(ab), 'danh sach,', sum(map(len, ra.values())) // 1024, 'KB chua nen')
