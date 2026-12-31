"""Every sound effect of the game: what to ask the sound model for.

A set is one kind of sound in several variants, so the game never plays the
same file twice in a row. `S(id, prompt, n)` asks for n takes of one sound;
`split` sets ask for a row of events (steps, hammer blows) and cut them apart;
`loop` sets become seamless beds. See make.py for the modes.

The game does not read this file: it plays what data/sounds.json names. A new
set here needs a line there before anything is heard.
"""

FX = ", no voices, no music"
VOICE = ", no words, no speech, no music"
TONE = ", no voices, no melody, no music"

_sets = []


def S(id, prompt, n=3, cap=2.0, level=-18.0, tail="", end=FX, tail_db=-42.0):
    """n takes of one sound."""
    _sets.append(dict(id=id, prompt="The sound of " + prompt + tail + end, mode="one", n_takes=n,
                      want=n, cap=cap, level_db=level, tail_db=tail_db))


def SPLIT(id, prompt, want, takes=3, cap=0.6, level=-22.0, end=FX, soft=False, hit=False, dark=False, **_):
    """Several events per take, cut apart. `soft`: polished as quiet foley
    (make.py `soften`), and only the most alike events kept. `hit`: each
    cut starts at its one hit, for sounds timed to a frame (make.py `on_hit`). `dark`: the dullest cuts kept (soft ground)."""
    _sets.append(dict(id=id, prompt="The sound of " + prompt + end, mode="split", n_takes=takes,
                      want=want, cap=cap, level_db=level, soft=soft, hit=hit, dark=dark))


def BED(id, prompt, n=2, takes=5, level=-34.0, end=", no voices, no music, no wind"):
    """A bed: the plain, even air of a place, under everything else. Nothing
    in it may stand out (no call, no voice, no single event: those come from
    their sources in the world), so make.py keeps only calm takes (CALM_DB)."""
    _sets.append(dict(id=id, prompt="The sound of " + prompt + ", very quiet, a steady even background ambience where nothing stands out" + end,
                      mode="loop", n_takes=takes, want=n, cap=0.0, level_db=level, stereo=True, calm=True))


def LOOP(id, prompt, n=2, level=-27.0, stereo=True, end=FX):
    """A steady bed that loops."""
    _sets.append(dict(id=id, prompt="The sound of " + prompt + ", a steady continuous ambience" + end,
                      mode="loop", n_takes=n, want=n, cap=0.0, level_db=level, stereo=stereo))


def NOTES(id, prompt, hz, cap=3.2, level=-22.0):
    """One take of a struck or blown note, played at every pitch of `hz` (name: pitch): a set
    `<id>_<name>` each, so the game plays the tune and can break off at any note."""
    for name, pitch in hz.items():
        _sets.append(dict(id="%s_%s" % (id, name), take_id=id, prompt="The sound of " + prompt + ", no voices, no melody", mode="one", n_takes=1,
                          want=1, cap=cap, level_db=level, tail_db=-52.0, hz=pitch))


# ------------------------------------------------------------------ combat
# Swings: the weapon through the air, before anything is hit.
S("combat/swing_blade_light", "a thin light blade whipping very fast through the air, a single quick high swish", 4, cap=0.6, level=-22)
S("combat/swing_blade", "a sword swung hard through the air, a single sharp whoosh", 5, cap=0.8, level=-22)
S("combat/swing_blade_heavy", "a huge two-handed sword swung through the air, a single deep heavy whoosh", 4, cap=1.0, level=-22)
S("combat/swing_blunt", "a wooden club swung hard through the air, a single dull low whoosh", 4, cap=0.8, level=-22)
S("combat/swing_blunt_heavy", "a massive war hammer swung slowly through the air, a single very deep heavy whoosh", 3, cap=1.1, level=-22)
S("combat/swing_staff", "a long wooden staff swung fast through the air, a single hollow whoosh", 3, cap=0.8, level=-22)
S("combat/swing_fist", "a fast punch thrown through the air, a single short snap of cloth and a swish", 4, cap=0.5, level=-23)
S("combat/swing_claw", "a beast's claws swiping fast through the air, a single quick raking swish", 4, cap=0.6, level=-22)
S("combat/bow_shot", "a longbow released, a string twang and an arrow whistling away", 4, cap=1.2, level=-20)
S("combat/crossbow_shot", "a crossbow fired, a hard mechanical clack and a bolt whizzing away", 3, cap=1.2, level=-20)
S("combat/throw", "a throwing knife thrown, spinning away through the air, a single short whirring swish", 3, cap=0.8, level=-22)

# Hits: what the blow does to what it lands on.
S("combat/hit_slash_flesh", "a sword blade slashing into flesh, a single wet cutting slice with a soft thud", 4, cap=0.9)
S("combat/hit_pierce_flesh", "a dagger stabbing into flesh, a single short wet stab", 4, cap=0.8)
S("combat/hit_blunt_flesh", "a heavy club hitting a body, a single dull meaty thud", 4, cap=0.8)
S("combat/hit_slash_leather", "a blade slashing across hardened leather armour, a single tearing scrape and a thump", 3, cap=0.9)
S("combat/hit_pierce_leather", "a blade point punching through leather armour, a single short tough pop and thud", 3, cap=0.8)
S("combat/hit_blunt_leather", "a mace hitting leather armour, a single muffled heavy thump with a creak", 3, cap=0.8)
S("combat/hit_slash_chain", "a sword striking chainmail armour, a single harsh metallic crunch with jingling rings", 3, cap=1.0)
S("combat/hit_pierce_chain", "a spear point striking chainmail armour, a single sharp metallic chink and a rattle of rings", 3, cap=0.9)
S("combat/hit_blunt_chain", "a mace smashing into chainmail armour, a single heavy thud with jingling rings", 3, cap=0.9)
S("combat/hit_slash_plate", "a sword clanging against steel plate armour, a single loud ringing metal clang", 4, cap=1.2)
S("combat/hit_pierce_plate", "a blade point glancing off steel plate armour, a single sharp screech and clink", 3, cap=1.0)
S("combat/hit_blunt_plate", "a war hammer smashing into steel plate armour, a single deep metal bang", 3, cap=1.1)
S("combat/hit_bone", "a weapon cracking against dry old bones, a single hard clack with splintering bone", 4, cap=0.9)
S("combat/hit_stone", "a metal weapon striking solid stone, a single sharp crack with falling stone chips", 4, cap=0.9)
S("combat/hit_wood", "an axe chopping into thick living wood, a single hard woody chop", 4, cap=0.9)
S("combat/hit_ooze", "a weapon plunging into thick slime, a single wet squelching splat", 3, cap=0.9)
S("combat/hit_spectral", "a blade cutting through a ghost, a single cold airy hiss with a faint hollow moan", 3, cap=1.2)
S("combat/hit_bite", "a beast's jaws biting hard into flesh, a single snapping crunch and a wet tear", 4, cap=0.8)
S("combat/hit_claw", "sharp claws raking across flesh, a single quick tearing scratch", 4, cap=0.7)
S("combat/hit_fist", "a hard punch landing on a body, a single tight smacking thud", 4, cap=0.6)
S("combat/hit_arrow_flesh", "an arrow striking deep into flesh, a single short thwack", 3, cap=0.6)
S("combat/hit_arrow_armour", "an arrow striking steel armour and glancing off, a single sharp tick and clatter", 3, cap=0.8)
S("combat/crit", "a brutal bone crunching heavy impact, a single deep boom with a crack", 3, cap=1.0, level=-17)

# Blows that do not land.
S("combat/block_wood", "a sword blow blocked by a wooden shield, a single hard wooden knock", 3, cap=0.8)
S("combat/block_metal", "a heavy blow blocked by a steel shield, a single loud dull metal bong", 4, cap=1.1)
S("combat/parry", "two sword blades clashing, a single bright ring of steel on steel and a short scrape", 5, cap=1.1)
S("combat/parry_wood", "a wooden staff blocking a blade, a single sharp wooden clack", 3, cap=0.7)
S("combat/dodge", "a fighter dodging quickly aside, a rustle of cloth and leather and a scuff of boots on dirt", 3, cap=0.8, level=-23)
S("combat/resist", "a magic spell fizzling out harmlessly, a short sputtering fizz and a fading shimmer", 3, cap=1.0, level=-22)
S("combat/immune", "a blow glancing off harmlessly, a single dull hollow tonk", 2, cap=0.7, level=-21)

# Bodies and moves.
S("combat/body_fall", "a body collapsing onto the ground, a single heavy soft thud with a rustle of clothing", 4, cap=1.2, level=-20)
S("combat/body_fall_armour", "an armoured warrior collapsing to the ground, a heavy thud and a clatter of metal", 3, cap=1.5, level=-20)
S("combat/body_fall_bones", "a skeleton collapsing into a heap of dry rattling bones", 3, cap=1.6, level=-20)
S("combat/body_fall_beast", "a large animal collapsing heavily onto dry grass, a single heavy thud", 3, cap=1.2, level=-20)
S("combat/charge", "a warrior rushing forward very fast, a rush of air and three pounding steps", 2, cap=1.0, level=-21)
S("combat/knockback", "a body thrown back by a heavy force, a whump of air and a tumbling thud", 2, cap=1.1, level=-20)
S("combat/draw_blade", "a sword drawn from a scabbard, a single ringing slide of steel", 3, cap=1.0, level=-22)
S("combat/sheathe_blade", "a sword pushed back into a leather scabbard, a single slide and a soft click", 2, cap=1.0, level=-24)
S("combat/ready_blunt", "a heavy wooden weapon lifted and gripped, a single creak of leather and a low thump into the palm", 2, cap=0.8, level=-24)

# ------------------------------------------------------------------- voice
for who, word in (("m", "a man"), ("f", "a woman")):
    S("voice/human_%s_hurt" % who, word + " grunting sharply in pain when hit, a single short grunt", 5, cap=0.9, level=-21, end=VOICE)
    S("voice/human_%s_effort" % who, word + " giving a single short forceful battle grunt while swinging a weapon", 4, cap=0.8, level=-23, end=VOICE)
    S("voice/human_%s_death" % who, word + " dying, a pained groan that fades into a last breath", 3, cap=2.2, level=-21, end=VOICE)
    S("voice/human_%s_shout" % who, word + " shouting a fierce wordless war cry, a single short roar", 3, cap=1.5, level=-19, end=VOICE)

S("voice/gnoll_attack", "a hyena-like beast man snarling and snapping as it attacks, a single short vicious guttural snarl", 5, cap=1.1, level=-20, end=VOICE)
S("voice/gnoll_hurt", "a hyena-like beast man yelping in pain when hit, a single sharp hoarse yelp", 5, cap=0.9, level=-20, end=VOICE)
S("voice/gnoll_death", "a hyena-like beast man dying, a gurgling whining howl that fades away", 4, cap=2.4, level=-20, end=VOICE)
S("voice/gnoll_aggro", "a hyena-like beast man spotting an enemy, an angry harsh whooping bark", 4, cap=1.4, level=-19, end=VOICE)
S("voice/gnoll_idle", "a hyena cackling and giggling quietly to itself, a short low chattering laugh", 5, cap=2.0, level=-23, end=VOICE)
S("voice/gnoll_howl", "a hyena whooping in the distance at night, one long rising whoop", 3, cap=2.5, level=-23, end=VOICE)

S("voice/wolf_growl", "a wolf growling low and threatening, a single short growl", 4, cap=1.6, level=-21, end=VOICE)
S("voice/wolf_attack", "a wolf snarling and snapping its jaws as it lunges, a single short snarl", 3, cap=1.0, level=-20, end=VOICE)
S("voice/wolf_hurt", "a wolf yelping in pain, a single sharp yelp", 3, cap=0.8, level=-20, end=VOICE)
S("voice/wolf_death", "a wolf dying, a pained whine that fades", 3, cap=2.0, level=-21, end=VOICE)
S("voice/wolf_howl", "a grey wolf howling in a forest, a single long howl that rises, holds and falls", 3, cap=4.5, level=-23, end=VOICE)

S("voice/boar_grunt", "a wild boar grunting and snuffling, a short low grunt", 4, cap=1.2, level=-22, end=VOICE)
S("voice/boar_attack", "an angry wild boar charging, a single harsh squealing roar", 3, cap=1.2, level=-20, end=VOICE)
S("voice/boar_hurt", "a wild boar squealing in pain, a single sharp squeal", 3, cap=1.0, level=-20, end=VOICE)
S("voice/boar_death", "a wild boar dying, a long squeal that fades into a wheeze", 2, cap=2.2, level=-20, end=VOICE)

S("voice/bear_growl", "a large bear growling, a single deep rumbling growl", 3, cap=1.8, level=-20, end=VOICE)
S("voice/bear_roar", "a large bear roaring in anger, a single mighty roar", 3, cap=2.2, level=-18, end=VOICE)
S("voice/lion_roar", "a male lion roaring deep in a large cave, one long rolling roar that ends in grunts", 3, cap=3.4, level=-18, end=VOICE)
S("voice/hyena_laugh", "a single spotted hyena whooping and then giggling, in a cave, some way off", 3, cap=2.8, level=-18, end=VOICE)
S("voice/bear_hurt", "a large bear bellowing in pain, a single short deep bellow", 3, cap=1.4, level=-19, end=VOICE)
S("voice/bear_death", "a large bear dying, a deep groaning moan that fades", 2, cap=2.6, level=-20, end=VOICE)

S("voice/cat_big_growl", "a large wild cat, a mountain lion, snarling, a single raspy snarl", 3, cap=1.5, level=-20, end=VOICE)
S("voice/cat_big_hurt", "a mountain lion screaming in pain, a single sharp yowl", 2, cap=1.2, level=-20, end=VOICE)
S("voice/cat_big_death", "a mountain lion dying, a hoarse fading yowl", 2, cap=2.2, level=-20, end=VOICE)

S("voice/deer_alarm", "a deer giving a sharp barking alarm snort, a single short bark", 3, cap=0.9, level=-22, end=VOICE)
S("voice/deer_hurt", "a deer bleating in pain, a single short bleat", 2, cap=0.9, level=-21, end=VOICE)
S("voice/deer_death", "a deer dying, a weak bleat and a heavy breath out", 2, cap=1.8, level=-22, end=VOICE)
S("voice/stag_bellow", "a red deer stag bellowing in autumn, one deep roaring bellow", 3, cap=2.6, level=-22, end=VOICE)
S("voice/fox_bark", "a fox barking, a single sharp raspy yap", 3, cap=0.9, level=-23, end=VOICE)
S("voice/fox_hurt", "a fox yelping in pain, a single high yelp", 2, cap=0.8, level=-21, end=VOICE)
S("voice/rabbit_squeal", "a rabbit squealing in fright, a single short high squeal", 2, cap=0.8, level=-23, end=VOICE)
S("voice/pheasant_call", "a pheasant crowing, a single loud hoarse double call followed by a whirr of wings", 3, cap=1.4, level=-22, end=VOICE)
S("voice/pheasant_flush", "a pheasant bursting up out of the grass, a loud clatter of wings and a cackle", 2, cap=1.6, level=-21, end=VOICE)

S("voice/skeleton_attack", "an undead skeleton attacking, a dry rattling hiss and a clatter of bones", 3, cap=1.2, level=-21, end=VOICE)
S("voice/skeleton_hurt", "an undead skeleton struck, a hollow rattle and a dry rasping gasp", 3, cap=0.9, level=-21, end=VOICE)
S("voice/borer_attack", "a giant metal-eating beetle biting, a single hard clack of iron jaws with a short rasping creak", 3, cap=1.0, level=-21, end=VOICE)
S("voice/borer_hurt", "a giant beetle hurt, a single short grinding squeal like metal scraped on stone", 2, cap=0.9, level=-21, end=VOICE)
S("voice/borer_death", "a giant beetle dying, a long rasping creak that breaks up into slow dry clicks", 2, cap=1.8, level=-21, end=VOICE)
S("voice/borer_aggro", "a giant beetle threatening, a fast hollow rattling of its shell and one sharp clack of iron jaws", 2, cap=1.5, level=-20, end=VOICE)
S("voice/spider_attack", "a giant spider hissing and clicking its fangs, a single short chittering hiss", 3, cap=1.0, level=-21, end=VOICE)
S("voice/spider_hurt", "a giant spider screeching in pain, a single thin shrill screech", 2, cap=0.9, level=-21, end=VOICE)
S("voice/spider_death", "a giant spider dying, a shrill screech that crumples into wet clicking", 2, cap=1.8, level=-21, end=VOICE)
S("voice/ghost_wail", "a ghost wailing as it attacks, a single cold hollow moaning wail", 3, cap=2.0, level=-21, end=VOICE)
S("voice/ghost_hurt", "a ghost shrieking as it is struck, a single thin airy shriek", 2, cap=1.2, level=-21, end=VOICE)
S("voice/ghost_death", "a ghost dissolving, a long fading sigh that thins into nothing", 2, cap=2.6, level=-22, end=VOICE)
S("voice/ooze_attack", "a large blob of slime lunging, a thick bubbling gurgling slurp", 2, cap=1.2, level=-21, end=VOICE)
S("voice/ooze_death", "a large blob of slime bursting apart, a wet splatter and bubbling that dies away", 2, cap=1.8, level=-21, end=VOICE)
S("voice/giant_roar", "a huge giant roaring, a single enormous deep bellowing roar", 3, cap=2.4, level=-18, end=VOICE)
S("voice/giant_hurt", "a huge giant grunting in pain, a single very deep grunt", 2, cap=1.2, level=-19, end=VOICE)
S("voice/giant_death", "a huge giant dying, a very deep groan that fades", 2, cap=2.8, level=-19, end=VOICE)
S("voice/dragon_roar", "a dragon roaring, a single fierce rasping reptilian roar", 3, cap=2.4, level=-18, end=VOICE)
S("voice/dragon_hurt", "a dragon shrieking in pain, a single harsh reptilian screech", 2, cap=1.3, level=-19, end=VOICE)
S("voice/dragon_death", "a dragon dying, a long rasping groan that fades with a hiss", 2, cap=3.0, level=-19, end=VOICE)
S("voice/reptile_hiss", "a large lizard hissing in threat, a single long harsh hiss", 3, cap=1.5, level=-21, end=VOICE)
S("voice/reptile_hurt", "a large lizard struck, a single short raspy croaking hiss", 2, cap=0.9, level=-21, end=VOICE)
S("voice/treant_groan", "an ancient living tree moving, a deep groaning creak of thick wood", 3, cap=2.2, level=-20, end=VOICE)
S("voice/elemental_roar", "a creature of living fire and stone roaring, a deep rumbling roar with a rush of flames", 3, cap=2.0, level=-19, end=VOICE)
S("voice/elemental_death", "a creature of living fire and stone falling apart, crumbling rock and a dying rush of flames", 2, cap=2.4, level=-20, end=VOICE)
S("voice/construct_attack", "a stone golem attacking, grinding stone and a heavy mechanical groan", 3, cap=1.6, level=-20, end=VOICE)
S("voice/construct_death", "a stone golem breaking down, grinding stone that crumbles into rubble", 2, cap=2.4, level=-20, end=VOICE)
S("voice/works_attack", "an old steam automaton striking, a short hiss of steam, iron joints creaking and a heavy metal clank", 3, cap=1.5, level=-20, end=VOICE)
S("voice/works_aggro", "an old clockwork automaton waking to attack, a rising whirr of gears, a relay clunks, a sharp blast of a small steam whistle", 2, cap=2.0, level=-19, end=VOICE)
S("voice/works_death", "an old steam automaton breaking down, a spring snaps, gears grind to a halt, iron parts clatter to a stone floor, steam sighs out", 2, cap=3.0, level=-19, end=VOICE)
S("voice/monster_growl", "a savage monster growling as it attacks, a single short deep snarl", 4, cap=1.3, level=-20, end=VOICE)
S("voice/monster_hurt", "a savage monster grunting in pain when struck, a single short harsh grunt", 3, cap=0.9, level=-20, end=VOICE)
S("voice/monster_death", "a savage monster dying, a deep rattling groan that fades", 3, cap=2.4, level=-20, end=VOICE)
S("voice/harpy_screech", "a harpy screeching, a single piercing bird-like woman's shriek", 3, cap=1.5, level=-20, end=VOICE)

# ---------------------------------------------------------------- footsteps
# Arnd (2026-12-15): steps must be subtle. Ask for soft, quiet, close and dry
# foley (that wording gave the darkest, most even takes of three tried), take
# many variants so a walk never repeats itself, and polish them in make.py
# (`soft`: rumble and hiss cut, the bright click tamed, the tail closed).
STEP = "quiet, soft footsteps of a person in soft leather boots walking slowly and calmly on %s, gentle muted steps, one every second, recorded close and dry, natural foley"
SPLIT("step/grass", STEP % "short grass", 10, takes=4, soft=True)
SPLIT("step/dirt", STEP % "a packed dirt path", 10, takes=4, soft=True)
SPLIT("step/gravel", STEP % "a gravel road", 10, takes=4, soft=True)
SPLIT("step/stone", STEP % "stone cobbles", 10, takes=4, soft=True)
SPLIT("step/wood", STEP % "a wooden plank floor indoors", 10, takes=4, soft=True)
SPLIT("step/sand", STEP % "soft sand", 10, takes=4, soft=True)
SPLIT("step/mud", STEP % "wet soft mud", 10, takes=4, soft=True)
SPLIT("step/water", STEP % "ankle-deep shallow water, a soft splash with each step", 10, takes=4, cap=0.8, soft=True)
S("step/splash_in", "a person falling feet first into a deep lake, one big heavy splash of water and a gulp of bubbles, then calm", 4, cap=1.6, level=-18)
S("step/swim_stroke", "a single breaststroke arm pull of a swimmer in a calm lake, one soft swish and gentle splash of water, then quiet", 6, cap=1.0, level=-26)
S("step/dive", "a swimmer ducking under the surface of a calm lake, a soft gulp of water and a short burble of rising bubbles", 3, cap=1.2, level=-23)
S("step/surface", "a swimmer's head breaking up through the surface of a calm lake, water streaming and dripping off", 3, cap=1.1, level=-23)
SPLIT("step/snow", STEP % "fresh snow", 10, takes=4, soft=True)
SPLIT("step/leaves", STEP.replace("steps,", "steps with silence between,") % "a firm forest path with a few dry leaves", 10, takes=5, soft=True)
SPLIT("step/paws", "the soft padded paws of a large beast trotting on dry dirt, separate quick steps, close up", 5, takes=2, level=-25)
# A ridden horse: one hoofbeat a sound, played where each hoof lands in the
# walk, trot and gallop clips (gait sets the volume). Asked as a slow walk so
# every hoof comes out apart and cuts clean.
HOOF = "the hooves of a single heavy horse with iron shoes walking slowly on %s, separate clear hoofbeats with a short silence between each, recorded close and dry, natural foley"
SPLIT("step/hoof_grass", HOOF % "a grassy meadow, soft muffled thuds", 8, takes=6, cap=0.5, hit=True, dark=True)
SPLIT("step/hoof_dirt", HOOF % "a packed dirt road, dull solid thuds", 8, takes=6, cap=0.5, hit=True)
SPLIT("step/hoof_gravel", HOOF % "a gravel road, a crunch with each hoof", 8, takes=6, cap=0.5, hit=True)
SPLIT("step/hoof_stone", HOOF % "stone cobbles, hard clear clops", 8, takes=6, cap=0.5, hit=True)
SPLIT("step/hoof_wood", HOOF % "a wooden plank bridge, hollow knocks", 8, takes=6, cap=0.5, hit=True)
SPLIT("step/hoof_water", HOOF % "a shallow ford, a splash of water with each hoof", 8, takes=6, cap=0.7, hit=True)
SPLIT("step/hoof_mud", HOOF % "wet deep mud, a sucking squelch with each hoof", 8, takes=6, cap=0.6, hit=True, dark=True)
SPLIT("step/hoof_snow", HOOF % "fresh deep snow, a soft muffled crunch with each hoof", 8, takes=6, cap=0.5, hit=True, dark=True)
SPLIT("step/gear_chain", "a chainmail shirt shifting very softly with each calm step of a walking warrior, a faint muted jingle every second, close and dry", 8, takes=3, level=-28, soft=True)
SPLIT("step/gear_plate", "steel plate armour shifting softly with each calm step of a walking knight, a faint muted clink every second, close and dry", 8, takes=3, level=-28, soft=True)
SPLIT("step/gear_leather", "leather armour and straps creaking very softly with each calm step of a walking ranger, a faint creak every second, close and dry", 6, takes=3, level=-29, soft=True)
S("step/jump", "a person jumping up, a single short push off the ground with a rustle of clothes", 2, cap=0.6, level=-24)
S("step/land_soft", "a person landing on grass after a jump, a single soft double thud", 3, cap=0.7, level=-21)
# A giant on a stone floor, heard through two rooms: the weight, a little of the stone's answer.
SPLIT("step/giant", "a colossal stone giant walking slowly through a huge stone hall, six separate very heavy deep footsteps with a long pause after each, massive low thud, faint rattle of grit, no voice, no music", 6, takes=5, cap=3.6)
S("step/land_hard", "a person landing hard on the ground after a long fall, a single heavy thud and a scuff", 3, cap=0.9, level=-19)

# ---------------------------------------------------------------------- ui
# The moon-glass HUD: glass, crystal, soft and short.
UI = dict(level=-24.0, end=TONE)
S("ui/click", "a single soft glassy user interface click, a tiny crystal tick, very short", 3, cap=0.35, **UI)
S("ui/hover", "a single extremely soft tiny glass tick, barely there, very short", 2, cap=0.25, level=-28, end=TONE)
S("ui/open", "a soft glassy panel sliding open in a user interface, a short airy rising shimmer", 2, cap=0.9, **UI)
S("ui/close", "a soft glassy panel sliding shut in a user interface, a short airy falling shimmer", 2, cap=0.9, **UI)
S("ui/tab", "a single paper page flick with a faint glass ting, very short", 2, cap=0.5, **UI)
S("ui/error", "a soft low muted double knock on thick glass, a gentle refusal, short", 2, cap=0.6, **UI)
S("ui/target", "a single soft quick glass ping, a clean short select tone", 2, cap=0.5, **UI)
S("ui/not_ready", "a single dull soft click of a lever that will not move, very short", 2, cap=0.4, **UI)
S("ui/shutter", "a single crisp mechanical camera shutter click, a soft quick snap of an old film camera, very short", 3, cap=0.5, **UI)
S("ui/lever", "a heavy cast-iron lever dropping into its notch, a single soft muffled metal clunk with a faint spring click, close and dry, not loud", 2, cap=0.6, level=-27, end=FX)
SPLIT("ui/ratchet", "a small brass clock wheel turned one notch at a time, six separate soft crisp mechanical clicks with a long silence between them, close and dry", want=4, takes=4, cap=0.12, level=-27, hit=True)
S("ui/item_pick", "a small object picked up from a wooden table, a single quick soft lift and rustle", 2, cap=0.5, **UI)
S("ui/item_metal", "a metal weapon set down on a wooden table, a single short clank", 3, cap=0.7, **UI)
S("ui/item_leather", "a piece of leather armour dropped on a wooden table, a single soft flop and creak", 2, cap=0.7, **UI)
S("ui/item_cloth", "folded cloth dropped on a table, a single soft rustling flop", 2, cap=0.6, **UI)
S("ui/item_wood", "a wooden staff set down on a wooden table, a single hollow knock", 2, cap=0.6, **UI)
S("ui/item_jewel", "a small ring dropped into a dish, a single tiny bright tinkle", 2, cap=0.6, **UI)
S("ui/item_potion", "a small glass bottle of liquid set down, a single clink and a slosh", 2, cap=0.7, **UI)
S("ui/equip_plate", "a piece of steel plate armour buckled on, a short metallic clatter and a strap pulled tight", 2, cap=1.0, **UI)
S("ui/equip_chain", "a chainmail shirt pulled on, a short cascade of jingling rings", 2, cap=1.0, **UI)
S("ui/equip_leather", "leather armour pulled on and buckled, a short creak and a strap pulled tight", 2, cap=1.0, **UI)
S("ui/equip_cloth", "a cloth robe thrown on, a single soft swish of fabric", 2, cap=0.8, **UI)
S("ui/coins", "a few gold coins dropping into a leather pouch, a short bright jingle", 4, cap=0.9, **UI)
S("ui/loot_open", "a leather bag opened and rummaged through, a short rustle", 2, cap=0.8, **UI)
S("ui/loot_uncommon", "a small treasure found, a single short soft sparkle chime", 2, cap=1.2, **UI)
S("ui/loot_rare", "a rare treasure found, a short bright glassy sparkle rising with a clear bell tone", 2, cap=1.6, **UI)
S("ui/loot_exquisite", "an exquisite treasure found, a rich shimmering cascade of crystal chimes with a warm swell", 2, cap=2.2, **UI)
S("ui/loot_mythic", "a legendary treasure found, a deep resonant bell and a grand shimmering swell of crystal chimes", 2, cap=3.0, **UI)
S("ui/quest_accept", "a quill signing parchment followed by a single soft warm chime", 2, cap=1.5, **UI)
S("ui/quest_progress", "a single soft glass bell ting, small and clear", 2, cap=0.9, **UI)
S("ui/quest_complete", "a quest fulfilled, a short warm triumphant swell of glassy chimes over a deep soft bell", 2, cap=2.6, **UI)
S("ui/learn", "a page turning and a bright rising magical shimmer, a new skill learned, short", 2, cap=1.6, **UI)
S("ui/death", "a deep sorrowful bell toll fading into a low hollow drone", 2, cap=4.0, level=-22, end=TONE)
S("ui/revive", "life returning, a gentle swelling shimmer of light and a soft rush of breath", 2, cap=2.5, **UI)
S("ui/discover", "a new place discovered, a short soft swelling tone like a far horn with a glassy shimmer", 2, cap=2.4, **UI)
S("ui/attune", "a crystal resonating and locking in, a rising glass hum ending in a clear ping", 2, cap=2.2, **UI)
S("ui/combat_start", "a single low taut drum hit with a short dark swell, danger near", 2, cap=1.2, level=-23, end=TONE)
S("ui/said", "a tiny soft rustle of parchment with a single small chime, very short", 2, cap=0.5, **UI)
S("ui/buy", "coins counted onto a wooden counter, a short clinking slide", 2, cap=0.9, **UI)

# ------------------------------------------------------------------- spells
# cast: the spell gathering in the hand. impact: it strikes.
ELEMENTS = {
    "fire": ("a fire spell igniting in a hand, a short rising whoosh of flames with crackling",
             "a fireball exploding against a creature, a deep fiery boom followed by crackling flames"),
    "frost": ("ice crystals forming in the air, a crackling glassy shimmer and a cold breathy hiss",
              "an ice bolt shattering on impact, a sharp crystalline crack and tinkling ice shards"),
    "lightning": ("electricity gathering in a hand, a rising crackling buzz of sparks",
                  "a lightning bolt striking close by, a violent electric crack and a short thunder boom"),
    "shadow": ("a dark curse being cast, a low ominous rushing whisper of air and a deep droning hum",
               "a shadow curse striking a creature, a deep muffled thump and a dark hissing swirl that fades"),
    "radiant": ("holy light gathering in a hand, a bright warm rising choir-like shimmer",
                "a bolt of holy light striking a creature, a bright ringing burst and a warm fading glow"),
    "arcane": ("an arcane spell gathering in a hand, a bright humming magical charge rising in pitch with sparkling crackles",
               "an arcane bolt striking a creature, a punchy energetic burst with a ringing magical shimmer that fades"),
    "psychic": ("a mind spell gathering, an eerie warbling whine that rises with whispering echoes",
                "a mind blast striking, a sharp warping pulse and a dizzy ringing that fades"),
    "astral": ("starlight gathering in a hand, a high glittering shimmer with a deep soft cosmic hum",
               "a bolt of starlight striking, a sparkling burst with a deep echoing boom"),
    "nature": ("nature magic gathering, a rustle of growing leaves and vines with a soft woody hum",
               "a nature spell striking, a whipping crack of vines and a burst of leaves"),
    "poison": ("a poison spell gathering, a bubbling sickly hiss with a wet gurgle",
               "a glob of poison striking a creature, a wet splat and a sizzling acid hiss"),
    "disease": ("a plague spell gathering, a buzzing swarm of flies with a low sick moaning drone",
                "a plague spell striking, a wet rotten thump and a buzzing swarm that fades"),
    "spirit": ("spirits being called, a breathy ghostly whisper rising with a hollow drum-like pulse",
               "a spirit bolt striking, a hollow howling rush and a ghostly thump")
}
for el, (cast, impact) in ELEMENTS.items():
    S("spell/cast_" + el, cast, 3, cap=1.7, level=-21)
    S("spell/impact_" + el, impact, 3, cap=1.9, level=-18)
    S("spell/tick_" + el, impact.split(",")[0] + ", but very small and soft, a single brief pulse", 2, cap=0.7, level=-24)

S("spell/heal", "a warm healing spell, a soft shimmering bell-like chime swelling upward with a gentle airy hum", 4, cap=2.0, level=-21, end=TONE)
S("spell/heal_big", "a mighty healing spell, a deep warm swell of light with rich shimmering chimes blooming and fading", 2, cap=3.0, level=-20, end=TONE)
S("spell/tick_heal", "a small healing pulse, a single soft warm chime, very short", 3, cap=0.7, level=-25, end=TONE)
S("spell/tick_bleed", "a short wet flesh tear and a small spatter of blood drops, quiet and close", 3, cap=0.8, level=-24)
S("spell/buff", "a blessing settling on a warrior, a warm soft rising shimmer and a gentle hum", 3, cap=1.6, level=-22, end=TONE)
S("spell/debuff", "a curse settling on a creature, a sour sinking tone with a dark whisper of air", 3, cap=1.6, level=-22, end=TONE)
S("spell/buff_fade", "a magical blessing fading away, a soft falling shimmer that thins out", 2, cap=1.2, level=-25, end=TONE)
S("spell/cure", "an affliction being cleansed away, a bright airy sweep and a light tinkle", 2, cap=1.4, level=-22, end=TONE)
S("spell/shield_on", "a magical barrier forming around a warrior, a rising glassy hum that locks with a soft thrum", 2, cap=1.6, level=-21, end=TONE)
S("spell/shield_hit", "a blow absorbed by a magical barrier, a single deep glassy thrum", 3, cap=0.9, level=-20)
S("spell/shield_break", "a magical barrier shattering, a burst of breaking glass with a falling hum", 2, cap=1.4, level=-19)
S("spell/fear", "a terrifying spectral shriek rushing past with a dark rumble", 2, cap=1.8, level=-20)
S("spell/silence", "all sound suddenly sucked away, a muffled reverse whoosh ending in a low thump", 2, cap=1.2, level=-21)
S("spell/snare", "limbs slowed by a heavy cold weight, a low dragging groan of ice and chains", 2, cap=1.5, level=-21)
S("spell/stun", "a creature being stunned, a sharp dull thud followed by a brief dizzy ringing", 3, cap=1.2, level=-20, end=TONE)
S("spell/mez", "a hypnotic enchantment spell, delicate glassy ringing tones and a soft resonant shimmering hum", 3, cap=2.4, level=-22, end=TONE)
S("spell/root", "roots and vines bursting out of the earth and wrapping tight, creaking wood and cracking soil", 3, cap=2.0, level=-20)
S("spell/fizzle", "a spell interrupted and collapsing, a short sputtering crackle that falls in pitch and dies", 3, cap=1.0, level=-22)
S("spell/summon", "a creature summoned out of the ether, a deep swirling rush ending in a heavy thud", 2, cap=2.2, level=-20)
S("spell/resurrect", "a fallen hero called back to life, a deep bell-like swell rising into bright shimmering light", 2, cap=3.0, level=-20, end=TONE)
S("spell/shout", "a thunderous battle roar shockwave, a booming blast of air rolling outward", 3, cap=1.5, level=-18)
S("spell/stealth", "a rogue vanishing into shadow, a quick soft whoosh of cloth and a fading hush", 2, cap=1.0, level=-24)
S("spell/haste", "a burst of speed, a quick rising rush of air with a bright flutter", 2, cap=1.2, level=-22)
LOOP("spell/channel_elemental", "a wizard holding a charge of raw elemental energy, a humming crackling magical charge", 2, level=-26, stereo=False)
LOOP("spell/channel_holy", "a prayer of light being held, a warm soft glowing shimmer, a gentle airy hum like a ringing crystal bowl", 2, level=-27, stereo=False, end=TONE)
LOOP("spell/channel_dark", "a necromancer holding a dark spell, a low droning hum with whispering air", 2, level=-27, stereo=False)
LOOP("spell/channel_nature", "a druid holding a spell of growth, a soft woody hum with rustling leaves", 2, level=-27, stereo=False)
LOOP("spell/flight_frost", "an ice bolt flying through the air, a cold hissing rush with a glassy ring", 1, level=-24, stereo=False)
LOOP("spell/flight_shadow", "a bolt of shadow flying through the air, a dark hollow rushing whisper", 1, level=-24, stereo=False)
LOOP("spell/flight_magic", "a bolt of magic flying through the air, a bright humming shimmering rush", 1, level=-24, stereo=False)

# ------------------------------------------------------------------ animals
AN = dict(level=-22.0, end=VOICE)
S("animal/sheep", "a sheep bleating once, a single baa, outdoors", 6, cap=1.6, **AN)
S("animal/pig", "a pig grunting and oinking, a single short oink", 6, cap=1.2, **AN)
S("animal/cow", "a cow mooing once, a single long moo, outdoors", 5, cap=2.6, **AN)
S("animal/calf", "a young calf calling once, a single short high moo", 3, cap=1.6, **AN)
S("animal/horse_neigh", "a horse neighing once, a single whinny", 3, cap=2.4, **AN)
S("animal/horse_snort", "a horse snorting and blowing through its lips, a single short snort", 4, cap=1.2, **AN)
S("animal/donkey", "a donkey braying once, a single hee-haw", 3, cap=2.4, **AN)
S("animal/goat", "a goat bleating once, a single short nasal bleat", 5, cap=1.4, **AN)
S("animal/hen", "a hen clucking quietly, a few soft clucks", 6, cap=1.6, **AN)
S("animal/rooster", "a rooster crowing once at dawn, a single cock-a-doodle-doo", 3, cap=2.8, **AN)
S("animal/goose", "a goose honking, a single loud double honk", 4, cap=1.4, **AN)
S("animal/duck", "a duck quacking, a few short quacks", 4, cap=1.4, **AN)
S("animal/dog_bark", "a farm dog barking, two short barks", 5, cap=1.4, **AN)
S("animal/dog_whine", "a dog whining softly, a single short whine", 2, cap=1.2, **AN)
S("animal/cat_meow", "a house cat meowing once, a single meow", 6, cap=1.3, **AN)
S("animal/cat_trill", "a house cat giving a short friendly chirping trill", 3, cap=0.9, **AN)
S("animal/cat_hiss", "a house cat hissing and spitting, a single short hiss", 3, cap=1.0, **AN)
LOOP("animal/cat_purr", "a house cat purring contentedly, close up", 2, level=-28, stereo=False, end=VOICE)
S("animal/blackbird", "a blackbird singing one short melodious phrase", 4, cap=3.0, **AN)
S("animal/robin", "a robin singing one short bright warbling phrase", 3, cap=3.0, **AN)
S("animal/finch", "a finch giving a few quick cheerful chirps", 4, cap=1.8, **AN)
S("animal/sparrow", "a sparrow chirping a few times", 3, cap=1.6, **AN)
S("animal/lark", "a skylark singing high above a field, one short stream of trills", 2, cap=3.5, **AN)
S("animal/cuckoo", "a cuckoo calling twice in the distance", 2, cap=2.4, **AN)
S("animal/dove", "a wood pigeon cooing softly, one short phrase", 3, cap=3.0, **AN)
S("animal/woodpecker", "a woodpecker drumming on a tree trunk, one short burst", 3, cap=1.6, **AN)
S("animal/crow", "a crow cawing, two harsh caws", 4, cap=1.8, **AN)
S("animal/gull", "a seagull crying over the sea, a single long mewing cry", 5, cap=2.4, **AN)
S("animal/hawk", "a hawk crying high in the sky, a single piercing descending scream", 3, cap=1.8, **AN)
S("animal/owl", "an owl hooting at night, a single soft hoot hoo-hoo", 4, cap=2.6, **AN)
S("animal/wings", "a small flock of songbirds taking off, a quick flutter of many wings", 4, cap=1.4, level=-23, end=FX)
S("animal/frog", "a frog croaking, a single short croak", 4, cap=0.9, **AN)
S("animal/bee", "a bumblebee flying past close by, a short buzzing pass", 2, cap=1.6, level=-26, end=FX)

# ----------------------------------------------------------------- ambience
# Beds (`ambience/bed_<place>`): plain even air, quiet, no wind. Birds, barks,
# bells and work come from their sources in the world, never from a bed.
NOBODY = ", no voices, no people, no animals, no birds, no music, no wind"
BED("ambience/bed_open_day", "open countryside on a calm summer day, a faint far even hum of insects in the grass", end=", no voices, no people, no birds, no music, no wind")
BED("ambience/bed_wood_day", "the inside of a still forest by day, a soft deep even hush of the woods", end=NOBODY)
BED("ambience/bed_evening", "a still summer evening in the countryside, a far soft even chirping of crickets", end=", no voices, no people, no birds, no music, no wind")
BED("ambience/bed_night", "a warm still summer night in the countryside, a far soft even chorus of crickets", end=", no voices, no people, no birds, no music, no wind")
BED("ambience/bed_shore", "a calm sea shore, small waves lapping softly and evenly on sand", end=NOBODY)
BED("ambience/bed_cave", "the inside of a large cave, a deep soft hollow air tone", end=", no dripping, no voices, no animals, no music, no wind")
BED("ambience/bed_town_day", "a quiet village lane on a calm day, soft even open air", end=NOBODY)
BED("ambience/bed_town_night", "a sleeping village at night, still air with a far faint even chirping of crickets", takes=14, end=", no voices, no people, no birds, no dogs, no music, no wind")
BED("ambience/bed_room", "the inside of a quiet wooden house, a soft even room tone", end=NOBODY)
BED("ambience/bed_hall", "the inside of a great empty stone hall, a soft even hollow air", takes=9, end=", no footsteps" + NOBODY)
# Sources that stand in the world (mono, heard from where they are).
LOOP("ambience/fire_camp", "a campfire burning, crackling and popping wood", 3, level=-25, stereo=False)
LOOP("ambience/fire_hearth", "a fire burning in a stone fireplace indoors, a soft roar and crackle", 2, level=-26, stereo=False)
LOOP("ambience/fire_forge", "a blacksmith's forge fire roaring, with slow bellows breathing", 2, level=-25, stereo=False)
LOOP("ambience/torch", "a single burning torch, the flame fluttering softly", 2, level=-28, stereo=False)
LOOP("ambience/fountain", "a small stone fountain, water trickling and splashing into a basin", 2, level=-26, stereo=False)
LOOP("ambience/brook", "a small brook babbling over stones", 2, level=-26, stereo=False)
LOOP("ambience/cookpot", "a stew bubbling in an iron pot over a fire", 1, level=-28, stereo=False)
SPLIT("ambience/smith_hammer", "a blacksmith hammering hot iron on an anvil, separate ringing blows, one blow every second", 6, takes=3, per_take=3, cap=0.9, level=-20)
SPLIT("ambience/wood_chop", "an axe chopping firewood on a block, separate chops, one chop every two seconds", 5, takes=3, per_take=2, cap=0.9, level=-20)
SPLIT("ambience/drip", "single drops of water falling into a pool in a cave, one drop every second, with echo", 6, takes=3, per_take=3, cap=1.0, level=-26)
S("ambience/war_drum", "a huge hide war drum beaten slowly and heavily with two mallets outdoors, four deep booming strokes in a grim marching rhythm", 5, cap=6.0, level=-20, end=TONE, tail_db=-50.0)
S("ambience/war_horn", "a great bone war horn blown once, a long low rough blast rolling over open land", 3, cap=5.0, level=-20, end=TONE, tail_db=-50.0)
S("ambience/bell", "a bronze temple bell tolling once over a town, a single deep toll ringing out", 3, cap=5.0, level=-22, end=TONE, tail_db=-50.0)
S("ambience/keys", "a heavy iron ring of big old keys jangling at a jailer's belt as he walks through a long stone cellar, slow steps, five or six metallic clinks with a cold echo", 3, cap=4.5, level=-22, tail_db=-50.0)
S("ambience/picks", "somebody digging steadily in a deep clay pit: a heavy iron pick bites into stiff wet clay three times, evenly, a clod breaks off and drops, dull echo in a large earthen cave", 3, cap=5.0, level=-22, tail_db=-50.0)
LOOP("ambience/organ_wood", "wind blowing slowly and steadily across the open tops of a row of huge hollow dead tree trunks, a soft breathy low wooden drone of two deep notes, eerie, outdoors in a still forest", 1, level=-27, stereo=False)
S("ambience/organ_note", "one huge hollow tree trunk sounding a single long low note by itself in the wind like a giant wooden organ pipe, the breathy tone swells, wavers a little and dies away, outdoors in a still forest", 6, cap=6.0, level=-21, end=TONE, tail_db=-50.0)
LOOP("ambience/steam_clock", "a tall old clock's heavy brass clockwork ticking slowly and evenly, with a soft low hiss of steam", 1, level=-27, stereo=False)
S("ambience/steam_whistle", "a row of brass steam whistles blown together in one mellow chord over a harbour town, held for three seconds, then the steam hissing out", 2, cap=6.0, level=-21, end=TONE, tail_db=-50.0)
S("ambience/tide_organ", "an enormous ancient sea organ on a cliff, the rising tide pushing air through long marble pipes: a slow deep moaning chord of several low hollow notes swells up, breathy wind in the pipes, holds, then sinks and fades away, no melody, no voice", 2, cap=28.0, level=-20, end=TONE, tail_db=-50.0)
S("crew/pipes", "a boatswain's pipe blown once in a stone chamber: a thin shrill silver whistle that starts low, leaps to a high piercing note, trills and falls away, eerie, with echo", 3, cap=2.0, level=-21, end=TONE, tail_db=-50.0)
S("crew/ship_bell", "an old bronze ship's bell struck twice in a quick pair inside a flooded wooden hold, clear and bright strokes that ring on over water, eerie, with echo", 3, cap=4.5, level=-20, end=TONE, tail_db=-50.0)
LOOP("ambience/ore_mine", "a row of heavy wooden ore stamps pounding rock one after another in a steady slow rhythm inside a great stone hall, timber creaking", 1, level=-25, stereo=False)
LOOP("ambience/merry_go_round", "an old wooden merry-go-round turning steadily, wooden cogs creaking in a slow rhythm and tiny brass bells jingling, continuous for twenty seconds", 1, level=-27, stereo=False)
SPLIT("ambience/pick", "a miner's iron pick striking hard rock in a tunnel, separate blows, one blow every two seconds, small stones falling", 5, takes=3, per_take=3, cap=1.1, level=-22)
S("ambience/war_gong", "a huge bronze war gong struck once with a heavy padded beater, a deep swelling shimmering roar that slowly dies away", 2, cap=7.0, level=-19, end=TONE, tail_db=-50.0)
S("ui/water_rises", "a stone canal in a huge vaulted hall filling fast, deep water welling up and lapping over a long stone kerb, slow heavy surge, low rumble and echo, no voices, no music", 1, cap=6.5, level=-21, end=TONE, tail_db=-50.0)
S("ui/water_falls", "a flooded stone quay in a huge vaulted hall draining, water running back over a kerb in thin streams into a deep canal, dripping and echo, no voices, no music", 1, cap=6.0, level=-23, end=TONE, tail_db=-50.0)
S("ui/light_turns", "a huge old iron wheel far below the floor grinding slowly into place, then one very deep bronze stroke that swells and hums, dark and heavy, no music", 1, cap=5.5, level=-21, end=TONE, tail_db=-50.0)
S("ui/light_returns", "a huge old iron wheel far below the floor rolling back with a long sigh and settling with one soft low clank, relief, quiet, no music", 1, cap=4.0, level=-26, end=TONE, tail_db=-50.0)
S("ambience/steam_hiss", "a thin sharp hiss of steam starting to leak from an old iron valve, the valve rattling faster and faster, rising for two seconds", 2, cap=2.4, level=-24, end=TONE, tail_db=-46.0)
S("ambience/steam_blow", "a heavy iron safety valve blowing off, one loud dense roaring blast of white steam for two seconds, then it shuts with a clank and the last steam sighs away", 2, cap=3.6, level=-20, tail_db=-48.0)
S("ambience/puff_swell", "a huge mushroom puffball slowly swelling tight, a soft leathery stretching creak that rises in pitch for two and a half seconds, in a quiet cave", 2, cap=2.8, level=-23, end=TONE, tail_db=-46.0)
S("ambience/puff_burst", "a huge dry puffball mushroom bursting, one soft deep popping thud and then a long breathy puff of fine dust settling in a cave", 2, cap=3.2, level=-20, tail_db=-48.0)
S("ambience/gust_rises", "wind rising on a bare mountain ledge, dry grass beginning to hiss and rattle and a low whistle in the rocks climbing for three seconds", 2, cap=3.6, level=-24, end=TONE, tail_db=-46.0)
S("ambience/gust_blows", "one hard gust of wind tearing over a high cliff ledge, a loud rushing roar with dry grass lashing for three seconds, then it drops away", 2, cap=4.2, level=-20, tail_db=-48.0)
S("ambience/lurker_swells", "deep dark lake water in a huge cave slowly swelling and heaving up as something enormous rises from below, a low watery groan and streaming bubbles, growing for two and a half seconds", 2, cap=2.9, level=-23, end=TONE, tail_db=-46.0)
S("ambience/lurker_snatches", "an enormous beast bursting out of a dark cave lake, one huge heavy splash with a wet snap of great jaws, then water crashing back down and running off stone", 2, cap=3.4, level=-19, tail_db=-48.0)
S("ambience/stone_passes", "one huge heavy block of stone flying slowly past close by in a tall stone shaft, a deep whooshing rush of air that swells and falls away, with a faint grinding rumble and a low hum, two seconds", 3, cap=2.6, level=-22, tail_db=-48.0)
S("ambience/current_spit", "loose electric cable ends spitting and crackling, dry sharp sparks that come faster and faster, with a rising electric hum, for three seconds", 2, cap=3.2, level=-23, end=TONE, tail_db=-46.0)
S("ambience/current_run", "a powerful electric current running through water in a large stone hall, a deep loud buzzing hum with violent crackling arcs and hissing water for three seconds, then it cuts out with a thump", 2, cap=4.0, level=-20, tail_db=-48.0)
S("ambience/geyser", "a geyser erupting, a deep rumble and then a great roaring rush of water and steam into the air, dying down to pattering drops", 2, cap=9.0, level=-22, tail_db=-50.0)
S("ambience/birds_burst", "a dozen crows burst out of the treetops all at once: a sudden loud clatter of flapping wings and shaken leaves, two or three alarmed caws, the wingbeats fading away as they fly off, outdoors, no music", 3, cap=3.8, level=-20, tail_db=-46.0)
S("ambience/swoop_cry", "a drake high overhead between mountain peaks, one long rasping reptilian screech that echoes off the cliffs, then four huge leathery wingbeats coming closer", 2, cap=3.6, level=-19, tail_db=-46.0)
S("ambience/swoop_breath", "a dragon sweeping low overhead with a rush of air, breathing frost, one hard roaring hiss of freezing breath with ice crackling and tinkling over stone, dying away", 2, cap=3.8, level=-19, tail_db=-48.0)
S("ambience/cold_breath", "a sudden gust of icy mountain wind blowing out of a deep cave with one huge slow breath behind it and fine snow hissing over stone, swelling and dying away", 2, cap=7.5, level=-22, tail_db=-50.0)
LOOP("ambience/palace_works", "the works of a huge old tower clock heard from inside its quiet hall, large brass wheels ticking slowly and softly, one deep mellow tick each second, gentle and drowsy, no bell", 1, level=-29, stereo=False)
S("ambience/palace_swing", "a very large heavy clock pendulum sweeping slowly past once, one long soft low rush of air rising and falling, a faint creak of brass at the end", 2, cap=3.5, level=-27, tail_db=-50.0)
S("ambience/palace_hand", "the long iron hand of a tower clock slipping back, a short ratcheting rattle and then one mellow metal clang with a soft bronze ring dying away, heard from a distance", 2, cap=4.5, level=-25, end=TONE, tail_db=-50.0),
# The Palace of the Thirteenth Hour: walking pots, flying books, snapping roses.
S("ambience/palace_pot_earth", "dry potting soil crumbling and small roots pushing through earth in a clay flower pot, very close and soft", 3, cap=2.2, level=-27)
S("ambience/palace_pot_scrape", "a heavy glazed ceramic flower pot set down on a marble floor with a short dull scrape", 3, cap=1.2, level=-26)
S("ambience/palace_book_wings", "a heavy old leather book fluttering its pages like the wings of a pigeon taking off, five soft papery flaps", 3, cap=2.4, level=-26)
S("ambience/palace_rose_snap", "a crisp fresh flower bud snapping shut once, a tiny soft leafy snap", 3, cap=0.5, level=-26)
S("ambience/palace_sulk_thunder", "a very small sulky rumble of thunder far away behind a door, low and soft, dying away", 3, cap=4.0, level=-28, tail_db=-50.0)
S("ambience/palace_linen_fold", "a large linen bed sheet shaken out once and laid down softly, one soft whoosh of cloth", 3, cap=1.4, level=-28),
S("ambience/glass_rim", "one single long pure high note of a glass harmonica, a wet finger on a crystal rim, swelling very softly out of silence and slowly fading away, no other notes, no noise", 3, cap=4.5, level=-31, end=TONE, tail_db=-58.0)
S("ambience/well", "a wooden well winch cranked and a bucket splashing into water below", 2, cap=3.0, level=-23)
S("ambience/mugs", "two pewter mugs knocked together in a toast, a single dull clink", 3, cap=0.7, level=-24)
S("ambience/saw", "a hand saw cutting through a plank, three strokes", 2, cap=2.4, level=-24)
S("ambience/broom", "a broom sweeping a stone floor, two strokes", 2, cap=2.0, level=-27)

# ------------------------------------------------------------------ world events
S("event/star_falls", "a falling star tearing slowly across the night sky far away, a soft rising airy whistle with a faint glassy shimmer, fading away", 2, cap=6.0, level=-24, end=TONE, tail_db=-52.0)
S("event/star_lands", "a very distant heavy impact far across open country, one deep soft thud and a long low rolling rumble dying away", 2, cap=6.0, level=-22, tail_db=-52.0)
S("event/tide_leaves", "the sea drawing far back from a pebble beach, one very long receding hiss of water and rattling shingle, growing quieter, a lone gull far away", 2, cap=8.0, level=-24, tail_db=-52.0)
S("event/tide_returns", "the tide coming back in over sand flats, a low swelling rush of water spreading closer over wet sand, then a soft wash", 2, cap=8.0, level=-24, tail_db=-52.0)
S("event/herd_comes", "a great herd of cattle and horses on the move far away across open grassland, a low rumble of many hooves, distant lowing, one faint neigh", 2, cap=8.0, level=-24, tail_db=-52.0)
S("event/moons_meet", "a soft shimmering swell of tiny glass bells and a warm glowing hum rising gently in a still night, then fading into silence, no melody", 2, cap=7.0, level=-25, end=TONE, tail_db=-52.0)
S("event/stag_calls", "a single red deer stag calling once far off in a misty open wood, one low long bell-like call with a soft echo", 2, cap=5.0, level=-24, tail_db=-52.0)
S("event/stag_goes", "one deer bounding off through grass and dry leaves, a few light quick hoof beats going away", 3, cap=3.0, level=-25, tail_db=-52.0)
S("event/whales_pass", "great whales singing far off under the open sea, long low moaning calls that rise and fall, deep and gentle", 2, cap=9.0, level=-23, tail_db=-52.0)
S("event/whale_blows", "a great whale breathing out at the surface of the sea, one strong hollow burst of misty breath, then a short breath in", 3, cap=4.0, level=-22, tail_db=-50.0)
S("event/whale_dives", "a whale tail lifting out of the sea and slipping under, water pouring and dripping off it into the sea", 2, cap=5.0, level=-25, tail_db=-52.0)
S("event/whale_falls", "a huge whale falling back into the sea after a leap, one deep heavy crash of water and then spray raining down", 2, cap=6.0, level=-18, tail_db=-50.0)
S("event/ship_comes", "a wooden merchant ship coming in to anchor off a quiet beach, its bronze ship bell struck twice, canvas flapping softly, gulls far away", 2, cap=7.0, level=-24, tail_db=-52.0)
S("event/ship_goes", "an old wooden sailing ship getting under way off a beach, ropes creaking, a big sail filling with a soft thump, its bronze bell struck once", 2, cap=7.0, level=-24, tail_db=-52.0)
S("event/volcano_erupts", "a volcano breaking out, one huge deep blast and a long roaring rumble of fire and falling rock that slowly dies down", 2, cap=10.0, level=-20, tail_db=-52.0)
S("event/volcano_throws", "a single deep muffled volcanic blast some way off, a heavy thump of gas from a crater and a short patter of falling stones", 4, cap=4.0, level=-22, tail_db=-50.0)
# ------------------------------------------------------------------ doors of dungeons
S("door/gives_wood", "a heavy old oak door on rusty hinges dragged open in a stone cellar, one long low creak and a dull wooden knock at the end", 2, cap=2.6, level=-23, tail_db=-50.0)
S("door/gives_iron", "a heavy iron gate in a stone vault grinding open once, a short chain rattle, a deep scrape of metal, then a solid clank as it stops", 2, cap=2.8, level=-23, tail_db=-50.0)
S("door/gives_stone", "heavy stone blocks pushed aside underground, one long deep grating scrape of stone on stone, then a dull thud and a trickle of grit", 2, cap=3.0, level=-22, tail_db=-50.0)
S("door/gives_soft", "a big old rope net and dry vines let go and slither down to the ground, a soft creak, then a rustling slack flop", 2, cap=2.0, level=-24, tail_db=-50.0)

# What enemies come out of (data/mobs.json `sources`): a few seconds of warning, then it opens.
S("nest/stirs_nest", "dry twigs and bones rustling and crackling in a big animal nest as several creatures wake up and move about in it, close by, growing busier", 2, cap=3.0, level=-24, tail_db=-50.0)
S("nest/stirs_sac", "something alive squirming inside a big wet leathery egg sac, soft sticky stretching and faint clicking, growing stronger", 2, cap=3.4, level=-24, tail_db=-50.0)
S("nest/stirs_bones", "a heap of dry old bones starting to tremble and rattle on a stone floor, slowly at first, then faster", 2, cap=3.4, level=-24, tail_db=-50.0)
S("nest/stirs_wall", "loose stones trembling and rattling in a mine wall while something digs behind it, muffled scraping, grit and pebbles trickling down, growing stronger", 3, cap=4.0, level=-22, tail_db=-50.0)
S("nest/stirs_boat", "somebody knocking and pushing from inside a heavy closed wooden coffin in a stone tomb, three dull hollow thumps, the thick oak lid jumping and scraping", 2, cap=3.0, level=-22, tail_db=-50.0)
S("nest/stirs_panel", "in an old manor house somebody scratches and knocks behind the oak panelling of a wall, soft hurried footsteps inside the wall, three muffled knocks, a wooden latch rattling, growing nearer", 2, cap=3.6, level=-22, tail_db=-50.0)
S("nest/bell_winds", "a big clockwork spring in an iron box being wound up on its own, a fast ratchet clicking faster and faster, brass gears whirring, tension rising", 2, cap=4.0, level=-20, tail_db=-50.0)
S("nest/bell_rings", "a heavy brass alarm bell on a factory wall struck hard and fast by a mechanical hammer, urgent clanging for three seconds in a big stone hall, then the echo", 2, cap=4.5, level=-14, tail_db=-48.0)
S("nest/stirs_hatch", "a heavy round iron hatch in a wall being unscrewed from the inside, a big wheel squealing round in short jerks, a pressure valve ticking, metal legs tapping behind it", 2, cap=3.6, level=-20, tail_db=-50.0)
S("nest/opens_hatch", "a round bronze submarine hatch thrown open, one deep metal clang against stone, a short hard burst of steam, then quick small metal feet on an iron floor", 2, cap=3.0, level=-16, tail_db=-48.0)
S("nest/anvil_hums", "a huge iron anvil starting to hum on its own in a stone forge hall, one deep metallic resonance swelling louder and louder, small bits of iron on it beginning to rattle, tension rising", 2, cap=4.0, level=-19, tail_db=-50.0)
S("nest/anvil_rings", "one tremendous blow of a sledgehammer on a gigantic anvil, a deep bell-like clang that rings on for a long time through a vast stone hall and over open water", 2, cap=5.0, level=-13, tail_db=-48.0)
S("nest/opens_panel", "two hidden oak doors in a panelled wall flung open at once, one hard wooden bang, old hinges shrieking, the leaves thudding against stone", 3, cap=2.4, level=-17, tail_db=-48.0)
S("nest/stirs_glass", "a tall old mirror in a silent stone hall beginning to tremble in its metal frame, thin glass humming and ringing, fine cracks ticking across it, growing stronger", 2, cap=3.6, level=-22, tail_db=-50.0)
S("nest/opens_glass", "a tall old mirror bursting outward all at once, one bright crash of thick glass, the splinters raining and skidding over a stone floor", 2, cap=2.6, level=-17, tail_db=-48.0)
S("nest/stirs_water", "shallow water in a stone cellar beginning to bubble, froth and foam as something heavy turns over under the surface, wet gurgling growing stronger", 2, cap=3.4, level=-22, tail_db=-50.0)
S("nest/opens_water", "somebody rising out of shallow water all at once, one big wet splash and water streaming off soaked clothes in a stone vault", 2, cap=2.2, level=-19)
S("nest/opens_nest", "a big nest of dry twigs torn open from inside, one sharp crackling burst", 2, cap=1.6, level=-20)
S("nest/opens_sac", "a big wet egg sac bursting open once, a thick sticky tearing splat", 2, cap=1.6, level=-20)
S("nest/opens_bones", "a skeleton pulling itself up out of a heap of bones, bones clattering and snapping into place", 2, cap=2.0, level=-20)
S("nest/opens_wall", "a wall of loose rock bursting open in a mine, one hard crash, heavy stones tumbling over a stone floor, then grit trickling down", 3, cap=3.2, level=-16, tail_db=-48.0)
S("nest/stirs_rite", "three low hissing voices begin to chant together in a big stone temple, one long droning vowel that swells, a bronze bowl starting to hum and ring along with it, no words", 2, cap=5.5, level=-19, tail_db=-50.0)
S("nest/opens_rite", "the air tearing open with one long electric rip in a big stone temple, a deep bronze bowl struck once, then a cold breath rushing out", 2, cap=3.4, level=-16, tail_db=-48.0)
S("nest/opens_censer", "a heavy bronze censer on three legs knocked over on a stone floor, one deep metal clang, the lid rattling, hot coals scattering and hissing", 2, cap=2.6, level=-17, tail_db=-48.0)
S("nest/opens_boat", "a heavy oak coffin lid sliding off and falling against the wooden side with a hollow thud, wood grinding on wood", 2, cap=2.4, level=-18)

LOOP("ambience/lava", "molten lava creeping close by, thick slow glugging and the crackle and brittle tinkle of cooling crust", 1, level=-27.0)
LOOP("ambience/volcano", "the deep steady rumble and roaring breath of an open volcano crater", 2, level=-27.0)
S("event/herd_passes", "many cattle and horses walking slowly past through dry grass close by, soft heavy hoof steps, hides brushing, a snort", 3, cap=7.0, level=-26, tail_db=-52.0)

# ------------------------------------------------------------------ the kitchen of the Thirteenth Hour, its flying china, Ada's piano
SPLIT("cook/chop", "a kitchen knife chopping a carrot on a thick wooden board, separate crisp little chops, one chop every second", 5, takes=2, cap=0.5, level=-27)
S("cook/stir", "a wooden spoon drawn slowly once round the inside of a big copper pot of thick soup, soft scrape and slosh", 3, cap=1.8, level=-31)
SPLIT("cook/tap", "a wooden spoon tapped on the rim of a copper pot, separate light taps, one tap every second", 3, takes=2, cap=0.6, level=-27)
S("cook/lid", "a copper pot lid lifted by steam and settling back on its pot, a short light metal clatter and a puff", 3, cap=1.2, level=-28, tail_db=-48.0)
S("cook/roll", "a wooden rolling pin rolled once over soft dough on a wooden table, a low short wooden rumble", 3, cap=1.3, level=-31)
SPLIT("cook/plop", "small pieces of carrot dropped into a pot of soup, separate little plops, one plop every second", 4, takes=2, cap=0.5, level=-29)
S("cook/pancake", "a pancake landing flat in a hot buttered pan, one soft slap and a short sizzle", 3, cap=1.6, level=-27, tail_db=-48.0)
S("cook/sigh", "a big risen bread dough sinking in on itself, one long soft sigh of air", 2, cap=2.4, level=-31, tail_db=-48.0)
SPLIT("cook/knock", "a small fist knocking from inside a closed wooden cupboard, separate single muffled knocks, one knock every second", 5, takes=2, cap=0.5, level=-24)
SPLIT("cook/answer", "knuckles knocking on a wooden door close by, separate single clear knocks, one knock every second", 4, takes=2, cap=0.5, level=-26)
S("cook/hatch", "a small wooden cupboard door on a brass hinge opening a crack with a short squeak", 2, cap=1.0, level=-29)
SPLIT("cook/clink", "two fine china teacups touching very lightly, separate tiny clinks, one clink every two seconds", 5, takes=2, cap=0.9, level=-32)
S("cook/page", "one page of an old thick book turned slowly by hand", 2, cap=1.6, level=-32)
NOTES("cook/piano_low", "a single piano key pressed once in the low middle of an old upright piano, one soft tone ringing until it fades", {"f3": 174.61, "a3": 220.0, "c4": 261.63, "f4": 349.23, "g4": 392.0})
NOTES("cook/piano_high", "one single soft C note one octave above middle C struck once on an old felted upright piano and left ringing until it fades", {"a4": 440.0, "bb4": 466.16, "c5": 523.25, "d5": 587.33, "e5": 659.26, "f5": 698.46})

# ------------------------------------------------------------------ portals
S("portal/open_ley", "a magical gateway tearing open in the air, a rising crystalline shimmer, a deep resonant hum swelling and a soft whoosh of air", 2, cap=3.5, level=-20, end=TONE)
S("portal/open_grove", "a druid's living portal opening, wooden roots creaking and growing, leaves rustling, then gentle silvery chimes and a deep calm hum", 2, cap=4.0, level=-20, end=TONE)
S("portal/close", "a magical portal collapsing shut, a descending glassy shimmer, a soft implosion of air and a fading hum", 3, cap=2.2, level=-20, end=TONE)
S("portal/step", "someone stepping through a magical portal, a single quick deep whoosh ending in a glassy pop", 3, cap=1.2, level=-20, end=TONE)
S("portal/fizzle", "a portal spell collapsing before it opens, a sputtering falling shimmer and a soft thud", 2, cap=1.4, level=-21, end=TONE)
LOOP("portal/hum_ley", "an open magical gateway of ley energy, a deep steady resonant hum with a slow glassy shimmer", 2, level=-27, stereo=False, end=TONE)
LOOP("portal/hum_grove", "an open living portal of roots and leaves, a deep calm woody hum with soft rustling and faint chimes", 2, level=-27, stereo=False, end=TONE)
LOOP("portal/channel", "a portal being woven, a rising layered glass hum with a slow pulsing throb", 2, level=-26, stereo=False, end=TONE)
LOOP("portal/node", "an ancient standing stone humming with quiet power, a very low soft resonant drone", 1, level=-30, stereo=False, end=TONE)


# Sets whose take is one hard event: a short gap already parts two events.
TIGHT = ("combat/swing_", "combat/hit_", "combat/block", "combat/parry", "combat/immune", "combat/crit",
         "ui/click", "ui/hover", "ui/tab", "ui/target", "ui/not_ready", "ui/item_", "step/", "ambience/mugs")
# Sets whose take is used whole (several parts belong together).
WHOLE = {"ui/quest_accept", "ui/quest_complete", "ui/learn", "ui/death", "ui/coins", "ui/buy", "ui/equip_plate",
         "ui/equip_chain", "ui/equip_leather", "ui/loot_open", "ambience/well", "ambience/saw", "ambience/broom",
         "animal/hen", "animal/duck", "animal/crow", "animal/dog_bark", "animal/cuckoo", "animal/finch",
         "animal/sparrow", "animal/goose", "animal/woodpecker", "animal/wings", "animal/owl", "animal/donkey",
         "animal/rooster", "animal/blackbird", "animal/robin", "animal/lark", "animal/dove",
         "combat/knockback", "combat/charge", "combat/body_fall_armour", "combat/body_fall_bones", "combat/dodge",
         "voice/pheasant_call", "voice/pheasant_flush", "voice/gnoll_idle", "portal/open_ley", "portal/open_grove",
         "spell/root", "spell/summon", "spell/resurrect", "spell/stun"}


def sets():
    out = []
    for s in _sets:
        s = dict(s)
        s["takes"] = [dict(id="%s.t%d" % (s.get("take_id", s["id"]), k), prompt=s["prompt"]) for k in range(1, s["n_takes"] + 1)]
        s["gap_s"] = 0.12 if s["id"].startswith(TIGHT) else 0.35
        s["whole"] = s["id"] in WHOLE
        out.append(s)
    return out


def takes():
    # Notes of one instrument share their take.
    return list({t["id"]: t for s in sets() for t in s["takes"]}.values())
