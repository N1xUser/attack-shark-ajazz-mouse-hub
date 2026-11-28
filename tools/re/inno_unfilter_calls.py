import sys
P=bytearray(open(sys.argv[1],'rb').read()); B=0x10000
for base in range(0,len(P),B):
    size=min(B,len(P)-base)
    if size<5: continue
    lim=size-4; i=0
    while i<lim:
        if P[base+i] in (0xE8,0xE9):
            i+=1
            j=base+i
            if P[j+3] in (0,0xFF):
                addr=(base+i+4)&0xFFFFFF
                rel=P[j]|(P[j+1]<<8)|(P[j+2]<<16)
                rel=(rel-addr)&0xFFFFFF
                if rel&0x800000: P[j+3]^=0xFF
                P[j]=rel&0xFF;P[j+1]=(rel>>8)&0xFF;P[j+2]=(rel>>16)&0xFF
            i+=4
        else: i+=1
open(sys.argv[2],'wb').write(P)
