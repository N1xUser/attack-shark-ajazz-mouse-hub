import lzma, sys, struct, os
data=open(sys.argv[1],'rb').read(); out=sys.argv[2]
i=0;n=0
while True:
    i=data.find(b'zlb\x1a',i)
    if i<0: break
    p=data[i+4:i+9]
    res=None
    for kind in ('lzma1','lzma2'):
        try:
            if kind=='lzma1':
                props=p[0]; lc=props%9; r=props//9; lp=r%5; pb=r//5
                dsz=struct.unpack('<I',p[1:5])[0]
                f=[{'id':lzma.FILTER_LZMA1,'lc':lc,'lp':lp,'pb':pb,'dict_size':dsz}]; start=i+9
            else:
                f=[{'id':lzma.FILTER_LZMA2,'dict_size':1<<26}]; start=i+5
            d=lzma.LZMADecompressor(lzma.FORMAT_RAW,filters=f)
            res=d.decompress(data[start:])
            if len(res)>1000: break
        except Exception as e: res=None
    if res:
        fn=f'{out}/chunk_{i:08x}.bin'; open(fn,'wb').write(res); print(fn,len(res),kind); n+=1
    i+=4
print('chunks',n)
