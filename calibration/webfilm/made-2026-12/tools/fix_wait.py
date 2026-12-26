p='C:/Projekte/Solvane-film/game/src/film.rs'; s=open(p,encoding='utf-8',newline='').read()
a="""        // Whoever makes the film of them may take the pictures away now.
        self.wait_for_disk(0);"""
assert s.count(a)==1
s=s.replace(a,"""        // Whoever makes the film of them may take the pictures away soon. The
        // last one is only taken when this frame ends: never wait for it here.
        self.wait_for_disk(1);""")
open(p,'w',encoding='utf-8',newline='').write(s)
