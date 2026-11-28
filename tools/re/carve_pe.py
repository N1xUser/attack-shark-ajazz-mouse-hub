import sys,struct
d=open(sys.argv[1],'rb').read(); out=sys.argv[2]; i=0
while True:
    i=d.find(b'MZ',i)
    if i<0: break
    try:
        e=struct.unpack_from('<I',d,i+0x3c)[0]
        if e<0x1000 and d[i+e:i+e+4]==b'PE\0\0':
            ns=struct.unpack_from('<H',d,i+e+6)[0]; osz=struct.unpack_from('<H',d,i+e+20)[0]
            magic=struct.unpack_from('<H',d,i+e+24)[0]
            st=i+e+24+osz; end=0
            for k in range(ns):
                raw,ptr=struct.unpack_from('<II',d,st+40*k+16); end=max(end,ptr+raw)
            # include security dir / overlay not handled
            dd=i+e+24+(96 if magic==0x10b else 112)
            sec_off,sec_sz=struct.unpack_from('<II',d,dd+8*4)
            if sec_off: end=max(end,sec_off+sec_sz)
            open(f'{out}/pe_{i:08x}.bin','wb').write(d[i:i+end]); print(hex(i),end,hex(magic)); i+=end; continue
    except Exception as ex: pass
    i+=2
