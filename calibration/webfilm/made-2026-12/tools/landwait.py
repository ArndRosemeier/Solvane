p='C:/Projekte/Solvane-film/game/src/film.rs'; s=open(p,encoding='utf-8',newline='').read(); nl='\r\n' if '\r\n' in s else '\n'; s=s.replace('\r\n','\n')
def r(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
r("""                let still = (world.stream())
                    .is_none_or(|s| s.stats().jobs + s.stats().waiting == 0)
                    && !world.land_pending()
                    && here.missing.is_none();
""","""                let still = land_is_in(world, here);
""")
r("""                self.step = match left > 0.0 || waits {
""","""                // An event picks its own place: the land there has to come in as well.
                let loads = left <= 0.0 && !waits && self.land_waits < GIVE_UP_FRAMES;
                if loads && !land_is_in(world, here) {
                    self.land_waits += 1;
                    if self.land_waits == GIVE_UP_FRAMES {
                        println!("film: {} never came in: {:?}", scene.name, here.missing);
                    }
                    // Hardly any game time passes meanwhile, so the event is still there.
                    std::thread::sleep(LAND_WAIT);
                    return Ok(());
                }
                self.step = match left > 0.0 || waits {
""")
r("""    event_wait_s: f32,
""","""    event_wait_s: f32,
    /// Frames the scene has waited for the land after it settled.
    land_waits: u32,
""")
r("            event_wait_s: 0.0,\n","            event_wait_s: 0.0,\n            land_waits: 0,\n")
r("        self.event_wait_s = 0.0;\n","        self.event_wait_s = 0.0;\n        self.land_waits = 0;\n")
r("const FOV_DEG: f32 = 55.0;\n","""/// The pause between two looks at the land while a settled scene waits for it.
const LAND_WAIT: std::time::Duration = std::time::Duration::from_millis(100);
const FOV_DEG: f32 = 55.0;

/// Whether everything the camera sees of the land has come in.
fn land_is_in(world: &World, here: &Here) -> bool {
    (world.stream()).is_none_or(|s| s.stats().jobs + s.stats().waiting == 0)
        && !world.land_pending()
        && here.missing.is_none()
}
""")
open(p,'w',encoding='utf-8',newline='').write(s.replace('\n',nl))
