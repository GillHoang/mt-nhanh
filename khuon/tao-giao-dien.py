"""Dung font va logo cho cua so chinh: ui.ttf, ui-dam.ttf (Montserrat rut gon, doi ten "TDE UI"), logo.bin. Can: pip install fonttools pillow
  python tao-giao-dien.py [THU_MUC_CO_Montserrat-Regular.ttf_VA_Montserrat-SemiBold.ttf]"""
import sys,os,zlib; os.chdir(os.path.dirname(os.path.abspath(__file__)))
from fontTools.ttLib import TTFont
from fontTools import subset
from PIL import Image
D=sys.argv[1] if len(sys.argv)>1 else os.path.join(os.environ['LOCALAPPDATA'],r'Microsoft\Windows\Fonts')
# ten file, ten de co the co chu Latin bat ky; dau tieng Viet nam o 1EA0-1EF9
U=list(range(0x20,0x7f))+list(range(0xa0,0x180))+[0x1a0,0x1a1,0x1af,0x1b0]+list(range(0x1ea0,0x1efa))+[0x300,0x301,0x303,0x309,0x323,0x2013,0x2014,0x2018,0x2019,0x201c,0x201d,0x2022,0x2026,0x2212]
for src,ra,ten,w in (('Montserrat-Regular','ui','Regular',400),('Montserrat-SemiBold','ui-dam','SemiBold',600)):
    f=TTFont(f'{D}/{src}.ttf'); o=subset.Options(); o.layout_features=['kern','mark','mkmk','ccmp','locl']; o.hinting='--hint' in sys.argv; o.name_IDs=[0,1,2,3,4,5,6,13,14]; o.notdef_outline=True
    s=subset.Subsetter(o); s.populate(unicodes=U); s.subset(f); n=f['name']; bq=n.getDebugName(0); n.names=[]
    for i,t in ((0,bq),(1,'TDE UI'),(2,'Regular'),(3,f'TDE UI {ten}'),(4,f'TDE UI {ten}'),(5,'Version 1.0'),(6,f'TDEUI-{ten}'),(13,'This Font Software is licensed under the SIL Open Font License, Version 1.1.'),(14,'https://openfontlicense.org')): n.setName(t,i,3,1,0x409)
    f['OS/2'].usWeightClass=w; f.save(ra+'.ttf'); print(ra,os.path.getsize(ra+'.ttf'),len(f.getBestCmap()))
# logo: chi giu do dam (kenh alpha), luc ve moi to mau
a=Image.open('logo.png').convert('RGBA').getchannel('A'); b=a.getbbox(); a=a.crop(b); d=a.tobytes(); z=zlib.compress(d,9); open('logo.bin','wb').write(z); h=a.crop((0,0,340,a.height)).getbbox(); print('logo',a.size,'hinh',h,len(z))
