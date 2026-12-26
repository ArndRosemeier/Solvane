import sys
p=sys.argv[1]; b=open(p,'rb').read(); a=b"            for _ in 0..400 {"; assert b.count(a)==1
nl=b"\r\n" if b"\r\n" in b else b"\n"
open(p,'wb').write(b.replace(a,b"            // A picture is 23 MB: never let them pile up in memory (two minutes, then the disk is stuck)."+nl+b"            for _ in 0..24_000 {"))
