"""Writes classes/<class>.json: six seconds of every class at work, seen from the front and the side."""
import json
from pathlib import Path

# class: people, place, hour, foe, how many, (seconds, ability) ...
CAST = {
    "warrior": ("dwarf", "valenport_gate", 17.3, "blood_fang_raider", 2, [(0, "warlords_roar"), (1.2, "strike_of_iron"), (2.8, "sundering_cleave"), (4.4, "titan_breaker_flurry")]),
    "paladin": ("human", "solkara", 17.2, "obsidian_berserker", 1, [(0, "avatar_of_first_light"), (1.2, "sun_lance_smite"), (2.6, "consecrated_ground"), (4.2, "judgment_of_vaelor")]),
    "shadowknight": ("orc", "grom_vash_gate", 17.4, "vanguard_captain", 1, [(0, "sovereign_of_dusk"), (1.2, "harm_touch"), (2.6, "soul_rend_cleave"), (4.2, "grasp_of_the_hollow")]),
    "cleric": ("human", "saint_veyn_nave", 13, "blood_wraith", 1, [(-.8, "solar_bolt"), (1.2, "smite_the_wicked"), (2.2, "sanctuary_of_the_dawn"), (4.4, "solar_bolt")]),
    "druid": ("sylvan", "three_arches_toll_bridge", 8.2, "red_forest_spider", 1, [(-1, "gale_burst"), (1.2, "moonfire"), (2.2, "stinging_swarm"), (4.2, "gale_burst")]),
    "shaman": ("giantkin", "front_cold_clutch", 15.4, "frost_troll", 1, [(0, "wrath_of_the_storm_tusk"), (1, "thunder_totem_slam"), (2.2, "storm_spark"), (3.2, "frost_bite_lance")]),
    "ranger": ("elf", "vael_root", 17, "crystal_wyrm", 1, [(0, "sylvaras_gale_quiver"), (.6, "piercing_volley"), (2.6, "quick_shot"), (3.6, "flame_fletched_shot")]),
    "rogue": ("goblin", "cinderwick", 17.5, "red_sail_cutthroat", 1, [(0, "umbral_execution"), (1.6, "sinister_slash"), (3, "rupture"), (4.4, "umbral_execution")]),
    "monk": ("human", "kraghold", 15.6, "frost_giant", 1, [(0, "tempest_of_the_shattered_peak"), (1.6, "flying_kick"), (3, "dragon_punch"), (4.4, "crane_kick")]),
    "bard": ("halfling", "brambleford", 16.8, "grey_wolf", 2, [(0, "symphony_of_the_silver_concord"), (1.2, "discordant_strike"), (2.6, "resonant_thrust"), (4, "vexing_chord")]),
    "wizard": ("human", "outer_span", 17.5, "flame_elemental", 1, [(-1.6, "ice_comet"), (1.6, "ember_dart"), (2.4, "sunstrike"), (4.8, "ember_dart")]),
    "magician": ("drakeborn", "sylvaris_way_spire", 17.2, "frost_giant", 1, [(-1.2, "rain_of_molten_stone"), (1.2, "gale_snap"), (2.2, "elemental_bolt"), (4, "rain_of_molten_stone")]),
    "enchanter": ("umbral", "pale_conclave_astrolabe", 13, "conclave_archmage", 1, [(0, "prismatic_echo"), (.4, "mind_fracture"), (2.2, "psychic_lash"), (3, "color_flux"), (4, "mind_fracture")]),
    "necromancer": ("human", "barrow_hill_oak", 13, "bark_warden", 1, [(0, "ossuary_apotheosis"), (.4, "blood_boil"), (2.3, "bone_spike"), (3, "plague_of_morvath")]),
}
INDOORS = {"saint_veyn_nave", "pale_conclave_astrolabe", "barrow_hill_oak"}

out = Path(__file__).parent / "classes"
out.mkdir(exist_ok=True)
for name, (people, at, hour, foe, foes, uses) in CAST.items():
    act = [dict(t=-3.4 + .2 * i, intent={"Cheat": {"Spawn": {"creature": foe, "level": 60}}}) for i in range(foes)]
    act += [dict(t=-2.4, intent={"Cheat": {"AggroOff": False}}), dict(t=-2.2, intent="TabTarget"), dict(t=-2, intent={"Cheat": "Heal"})]
    act += [dict(t=t, intent={"UseAbility": a}) for t, a in uses]
    act.sort(key=lambda a: a["t"])
    # The one we look at stands right of the middle: the page writes on the left.
    keys = [dict(eye=[-3.4, 1.5, 4.4], look=[-.9, 1.35, .9], fov=44), dict(eye=[-4.4, 1.7, 2.6], look=[-.7, 1.35, 1.2], fov=42)]
    scene = dict(name="class-" + name, at=at, hour=hour, weather="clear", hero=True, follow=True, settle=5, seconds=6.5,
                 under_land=at in INDOORS, keys=keys, act=act)
    script = dict(hero={"class": name, "people": people, "level": 60}, scenes=[scene])
    (out / f"{name}.json").write_text(json.dumps(script, indent=1))
print(len(CAST), "classes")
