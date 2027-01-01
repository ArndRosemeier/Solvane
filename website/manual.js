"use strict";
// A plain script keeps all chapter links usable under file:// as well as HTTPS.
const $ = s => document.querySelector(s);
const $$ = s => [...document.querySelectorAll(s)];
const D = MANUAL;
const paths = {
  menu:"M3 5h18M3 12h18M3 19h18", close:"M5 5l14 14M5 19 19 5",
  bookmark:"M6 3h12v18l-6-4-6 4Z",search:"M17 17l5 5M19 11a8 8 0 1 1-16 0 8 8 0 1 1 16 0",
  return:"M20 12H4m7-7-7 7 7 7",right:"M8 5l7 7-7 7",left:"M16 5l-7 7 7 7",
  start:"M12 1l2.4 8.6L23 12l-8.6 2.4L12 23l-2.4-8.6L1 12l8.6-2.4ZM6 3l1 2m10 14 1 2M21 6l-2 1M5 17l-2 1",
  controls:"M2 5h20v14H2zM5 9h1m3 0h1m3 0h1m3 0h1M5 12h1m3 0h1m3 0h1m3 0h1M8 15h8",
  people:"M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M3 21c1-10 17-10 18 0M4 5l-2 1 3 6M20 5l2 1-3 6",
  classes:"M12 2c2 2 6 3 9 3 0 8-2 13-9 17C5 18 3 13 3 5c3 0 7-1 9-3Zm0 5 3 5-3 5-3-5Z",
  combat:"M3 2l4 1 12 13-3 3L3 6zM14 21l7-7m-3 4 4 4M14 8l4-5 4-1-1 4-5 5M9 14l-2 3M3 14l7 7m-4-3-4 4",
  augments:"M12 1l8 6v10l-8 6-8-6V7ZM4 7l8 4 8-4M12 11v12m-5-7 2 1m8-1-2 1",
  party:"M12 9a3 3 0 1 0 0-6 3 3 0 1 0 0 6M5 21c0-12 14-12 14 0M5 6a3 3 0 0 0 0 6m14-6a3 3 0 0 1 0 6M2 18q0-4 4-4m16 4q0-4-4-4",
  travel:"M2 5l7-3 6 3 7-3v17l-7 3-6-3-7 3ZM9 2v17M15 5v17",
  death:"M20 14l-2 2v5H6v-5l-2-2V9a8 8 0 1 1 16 0ZM8 10l2 2H8zm8 0-2 2h2zM10 18v3m4-3v3",
  towns:"M3 21V4h3v3h3V4h6v3h3V4h3v17H3ZM9 21v-6a3 3 0 0 1 6 0v6",
  challenge:"M2 20 10 5l4 8 3-5 5 12ZM7 11l3 2 2-3",
  saves:"M3 3h14l4 4v14H3ZM7 3v6h9V3M7 21v-8h10v8M10 17h4"
};
function icon(id){return '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="'+paths[id]+'"/></svg>'}
$$("[data-icon]").forEach(el => el.insertAdjacentHTML("afterbegin",icon(el.dataset.icon)));
const html = value => String(value).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const title = s => s.replaceAll("_"," ").replace(/\b\w/g,c=>c.toUpperCase());
const pct = n => +(n*100).toFixed(2)+"%";
const duration = n => n%60 ? n+" s" : n/60+" min";
const key = id => "<kbd>"+html(D.keys[id][1])+"</kbd>";
const levels = arr => [...new Set(arr)].join("–");
const prof = id => D.classes.find(c=>c.id===id);
const sigil = id => '<img alt="" width="58" height="58" src="media/sigil_'+id+'.webp">';
const link = (to,name) => '<a href="#'+to+'">'+html(name)+'</a>';
const calling = id => link("classes/"+id,prof(id).name);
const stats = values => '<div class="stats">'+values.map(([k,v])=>'<span>'+html(k)+'<strong>'+html(v)+'</strong></span>').join("")+'</div>';
const chips = pairs => '<div class="actions">'+pairs.map(([url,name])=>'<a class="chip" href="#'+url+'">'+html(name)+icon("right")+'</a>').join("")+'</div>';
const chipClasses = ids => chips(ids.map(id=>["classes/"+id,prof(id).name]));
const opt = (value,label,selected) => '<option value="'+html(value)+'"'+(selected?" selected":"")+'>'+html(label)+'</option>';
const picker = (id,name,values,current) => '<label>'+name+'<select id="'+id+'">'+values.map(([k,v])=>opt(k,v,k===current)).join("")+'</select></label>';
const rows = items => items.map(([name,detail,value])=>'<div class="listrow"><div><strong>'+name+'</strong><small>'+detail+'</small></div>'+value+'</div>').join("");
const steps = list => '<ol class="steps">'+list.map(x=>'<li>'+x+'</li>').join("")+'</ol>';
const note = text => '<p class="note">'+text+'</p>';
const range = (id,label,value) => '<label>'+label+' <output for="'+id+'">'+value+'</output><input type="range" min="'+D.start_level+'" max="'+D.level_cap+'" value="'+value+'" id="'+id+'"></label>';
const groups = ["Getting started","Your hero","Life in Veridia","Reference"];
const classes = D.classes.map(c=>[c.id,c.name]);
const races = D.races.map(r=>[r.id,r.name]);
const sites = [...new Set(D.sites.map(s=>s.town))];
const gap = D.party.companion_level_gap;
const first = D.start_level;
const debt = D.death.xp_debt;
const stone = D.death.recovery.walk_back;
const pages = [];
function page(id,group,name,heading,art,desc,sections) {
  pages.push({id,group,name,heading,art,desc,sections});
}
function quickLinks(){
  return '<div class="cards">'+[
    ["classes","paladin","Choose a class",D.classes.length+" callings"],
    ["combat","warrior","Learn combat","Targets & action bars"],
    ["party","ranger","Find a companion",D.companions.length+" recruits"]
  ].map(([to,id,name,desc])=>'<a class="tile" href="#'+to+'">'+sigil(id)+'<div><b>'+name+'</b><span>'+desc+'</span></div>'+icon("right")+'</a>').join("")+'</div>';
}
function origin(r) {
  const local = D.sites.filter(s=>s.town===r.start).sort((a,b)=>a.levels[0]-b.levels[0]);
  return `<h3>${html(r.start)}</h3>
  <p>Talk to Rissa Brass at the scales. Select <b>One Badge, Two Owners</b> from her quest list and choose <b>Take it</b>. Her first job takes you to Boro at the smithy. Choose fixed wages with the Cartel or a share of the catch with the night crew.</p>
  <p>At level 3, talk to Cora Cork about the missing cheese. At level 4, visit Tiz Flux at the workshop to hunt an escaped snail in the Underways. You can take either job on its own.</p>
  ${rows(local.map(s=>[link("travel/site-"+s.id,s.name),title(s.theme),"Level "+levels(s.levels)]))}
  <p class="muted">Local companions · ${D.companions.filter(p=>p.location===r.start).map(p=>link("party/recruit-"+p.name,p.name)).join(", ")}</p>`;
}
function ability(a){
  const reach = a.range ? a.range+" m" : (a.target==="enemy"?"Melee":"—");
  return `<details id="skill-${a.id}"><summary><span class="level">Lv ${a.level}</span><span><b>${html(a.name)}</b><small>${html(a.effects.join(" · "))}</small></span><small>${title(a.target)}</small></summary>
  <div>${stats([["Type",a.type],["Target",title(a.target)],["Base cost",a.cost],["Cast",a.cast?a.cast+" s":"Instant"],["Range",reach],...(a.cooldown?[["Cooldown",a.cooldown+" s"]]:[])])}
  ${a.description?"<p>"+html(a.description)+"</p>":""}
  ${a.lesson?"<p><strong>Trainer quest</strong> "+html(a.lesson)+"</p>":""}
  ${a.requires.map(r=>"<p><strong>Requires</strong> "+html(r)+"</p>").join("")}
  ${a.moving?"<p>You can cast this while moving.</p>":""}
  ${link("classes/"+selected.id+"/skill-"+a.id,"Link to this ability")}</div></details>`;
}
function spellbook(c) {
  return `<p>Use <strong>Show me</strong> in the game’s class overview to watch a demonstration. Open an ability for cast time, range and base cost. Your gear, level and augments can change what you see on the action bar.</p>
    <div class="actions"><label>Ability or effect<input type="search" id="spell" placeholder="Filter abilities"></label>
    ${picker("target","Target",[["","All targets"],...[...new Set(c.abilities.map(a=>a.target))].map(x=>[x,title(x)])])}
    ${range("cap","Through level",D.level_cap)}</div>
    <p class="muted" id="found" role="status"></p><div id="book">${c.abilities.map(ability).join("")}</div>`;
}
function augment(a){
  const p = a.price || {};
  const price = [p.cast_s?"+"+p.cast_s+" s cast":"",p.cost_pct?"+"+pct(p.cost_pct)+" cost":"",p.regen_pct?"−"+pct(p.regen_pct)+" regeneration":""].filter(Boolean).join(" · ");
  return `<div class="listrow" id="rune-${a.id}"><div><strong>${html(a.name)}</strong> · ${title(a.fits)}<small>${html(a.text)}</small></div><small>${price || "Neutral"}</small></div>`;
}
function roster() {
  const towns = [...new Set(D.companions.map(p=>p.location))];
  return `<p>Use your hero’s level to see who can join. These are starting levels. If you have parted ways, use the level your companion reached on your last journey together.</p>
    <div class="actions">${picker("town","Location",[["","All locations"],...towns.map(t=>[t,t])])}
    ${picker("job","Class",[["","All classes"],...classes])}${range("hero","Hero level",first)}</div>
    <label class="row"><input type="checkbox" id="eligible">Show eligible recruits only</label>
    <p role="status" class="muted" id="found"></p><div id="roster"></div>`;
}
function keyboard(){
  const groups = [
    ["Movement","forward back turn_left turn_right step_left step_right walk auto_run jump dive"],
    ["Combat","next_target auto_attack switch_bar action_bars sit"],
    ["World & menus","talk inventory bags journal wonders map augments lantern settings"]
  ];
  groups.push(["Ability slots",Object.keys(D.keys).filter(id=>id.startsWith("ability_")).join(" ")]);
  const grouped = new Set(groups.flatMap(([,ids])=>ids.split(" ")));
  const extra = Object.keys(D.keys).filter(id=>!grouped.has(id));
  if(extra.length) groups.push(["Other",extra.join(" ")]);
  return `<p>These are the default physical keys. To rebind one, open Settings → Controls, select the action and press the new key. If another action uses that key, the two swap.</p>
  <div class="actions"><label>Look up a key or action<input id="binding" type="search" placeholder="Try Tab, map or jump"></label></div>
  <div id="bindings">${groups.map(([group,ids])=>'<div><h3>'+group+'</h3>'+ids.split(" ").map(id=>'<div class="listrow"><span>'+html(D.keys[id][0])+'</span>'+key(id)+'</div>').join("")+'</div>').join("")}
</div><p id="found" role="status"></p>`;
}
page("start",0,"First steps","Welcome to Veridia","crown","A field guide to Solvane. Start with a new hero or look up a question from the road.",[
  ["arrival","Your first evening",()=>`<p>New heroes arrive at Cinderwick’s Brass Quays market in solo play and on dedicated servers. When you join a friend’s game, you arrive near your host.</p>
    ${steps([
    "<strong>Choose your hero.</strong> Select New character, then pick a people. The available classes change with that choice. The figure holds your starting weapon. Class overview shows how the calling develops with a simulated kit. Check Arrival &amp; factions before you press Begin.",
    "Find the inn on your minimap. Approach the innkeeper, press "+key("talk")+" and <strong>bind</strong>. If you fall, you can wake up here.",
    "Look for a gold <strong>!</strong> above someone’s head and talk to them. The quest list shows recommended levels and any unmet requirements. Pick a title to preview the rewards, then choose Take it. Choose Continue when a job needs a reply. Open "+key("journal")+" to check your quest and faction standing. Use "+key("map")+" to get your bearings.",
    "Take the road out. Find a lone enemy near your own level. Use "+key("next_target")+" to select it, then use an ability on your arc. Click the glinting body for loot.",
    "Move out of danger. Press "+key("sit")+" to meditate. Check your new gear with "+key("inventory")+" and return to your class trainer when a lesson becomes available."
  ])}`],
  ["hometown","Around the market",()=>`<div class="panel" id="origin-info">${origin(D.races[0])}</div>`],
  ["help","When you get stuck",()=>`<h3>My new skill is missing</h3><p>Your level unlocks a lesson. Visit a guild master or use a scroll from your bags to learn it. If the bars are full, open ${key("action_bars")} and place it yourself. ${link("classes","Find a trainer")}.</p>
  <h3>I can’t recruit anyone</h3><p>Meet the person in the world while your party is out of combat. They need a more experienced leader. The ${link("party/finder","companion finder")} shows each person’s minimum hero level.</p>
  <h3>I lost my coin</h3><p>Check for an Echo-Gravestone. An innkeeper or Grave-Keeper can help if the path back is dangerous, and a passage wizard if it is long. ${link("death","Compare recovery choices")}.</p>
  ${note("To return to this manual from play, close open windows and clear your target with <kbd>Esc</kbd>. Press <kbd>Esc</kbd> again and choose <strong>Player manual</strong>. In co-op the world keeps moving.")}`]
]);
page("controls",0,"Controls","Controls","pineward","Look up a keyboard action or learn how to move, aim and manage the camera.",[
  ["keys","Keyboard reference",keyboard],
  ["mouse","Mouse & camera",()=>rows([
    ["Right drag","Turn your hero and look up or down. While holding the button, the turn keys step sideways.",""],
    ["Left drag","Look around without changing the direction you are facing.",""],
    ["Both buttons","Run forward. Release to stop driving the movement with the mouse.",""],
    ["Wheel","Move the camera closer or farther away.",""],
    ["Left click","Pick a target by body or nameplate. Click a fallen enemy to inspect loot.",""]
  ])],
  ["fixed","Windows & display",()=>`<p><kbd>Esc</kbd> backs out of windows and clears your target. With no target it opens the game menu. <kbd>Ctrl</kbd> + <kbd>Enter</kbd> switches between full screen and a window.</p>
    <p>Use ${key("settings")} for mouse sensitivity, inverted look and the Controls page. The labels above your action bar follow your own key assignments.</p>`]
]);
page("challenge",0,"Difficulty","Difficulty & rest","frost","Compare enemy strength and your recovery between encounters.",[
  ["modes","Compare difficulties",()=>`<p>Choose a difficulty when creating your hero. To change it later, finish combat and open the game menu. In co-op the host decides.</p>
    <div class="actions" id="modes-list">${D.difficulty.map(m=>`<button class="chip" data-mode="${m.id}">${html(m.name)}</button>`).join("")}</div><div class="panel" id="mode-info" aria-live="polite"></div>
    <p>Compare the recovery and damage columns together. A second enemy costs more than its own health when you need a long rest between pulls.</p>`],
  ["rest","Make room to rest",()=>`<p>Sit with ${key("sit")} in a quiet spot after a fight. Meditation helps restore your reserves. Watch the route behind you, especially near roaming packs. Stand before you move on.</p>
    <p>Before a hard trip, buy a meal at an inn. Well-Fed lasts ${duration(D.meal)}. A room restores health and power and retrieves a lost gravestone.</p>`]
]);
page("people",1,"Peoples & origins","Peoples & origins","veridia","Compare senses, attributes and the classes open to each people.",[
  ["heritage","Choose a people",r=>`<div class="actions">${picker("race","People",races,r.id)}</div>
  <div class="panel"><h3>${html(r.name)}</h3><p>${html(r.lore)}</p>
  <p><strong>Homeland</strong> · ${r.homelands.map(html).join(" and ")}</p>
  ${stats([["Starting town",r.start],["Arrival",title(r.spot)],["Vision",title(r.vision)],["Size",title(r.size)]])}
  <p class="caption">Attribute adjustments</p>
  ${stats(Object.entries(r.attributes).map(([k,v])=>[{str:"Strength",dex:"Cunning",res:"Resonance"}[k]??k,v>0?"+"+v:String(v)]))}</div>
  <p>The numbers above are adjustments to the class profile. The character screen shows the combined result. Choose a calling below to see its equipment, teachers and abilities.</p>
  ${chipClasses(r.classes)}`],
  ["faith","Faith & appearance",()=>`<p>Choose a deity from those available to your people and calling. Select <strong>Arrival &amp; factions</strong> to see how each watch will react to your choice. After you arrive, check the journal for your current standing.</p>
    <p>Pick a body and use the close view to check your face in motion. Expressions are previews. You can try another hairstyle and return to native leaves or a crest using the same selector.</p>`]
]);
page("classes",1,"Classes & abilities","Classes & abilities","delve","Find a calling, see who teaches it and browse the abilities you can learn.",[
  ["calling","Choose a class",c=>`<div class="sigil">${D.classes.map(k=>`<a href="#classes/${k.id}" ${k===c?'aria-current="true"':""}>${sigil(k.id)}${html(k.name)}</a>`).join("")}</div>
    <div class="panel"><div class="line">${sigil(c.id)}<div><h3>${html(c.name)}</h3><p>${html(CALLINGS[c.name] || c.role)}</p></div></div>
    ${stats([["Armour",title(c.armor)],["Weapon",title(c.weapon)],["Resources",c.pools.map(title).join(", ") || "—"]])}
    ${c.traits.map(t=>`<div id="trait-${t.id}" class="listrow"><div><strong>${html(t.name)}</strong> · Passive · Lv ${t.level}<small>${html(t.text)}</small></div></div>`).join("")}
    <p class="caption">Available to</p><p>${D.races.filter(r=>r.classes.includes(c.id)).map(r=>link("people/"+r.id,r.name)).join(" · ")}</p></div>`],
  ["booklet","Ability book",spellbook],
  ["trainers","Find a trainer",c=>`<p>Seek the <strong>${html(c.hall)}</strong>. A guild master offers lessons when you reach the required level and have sufficient standing. For ordinary lessons you can buy a scroll early and click it in your bags once you qualify. Powers marked with a trainer quest are earned by completing that quest.</p>
  ${rows(c.teachers.map(t=>[html(t.name),html(t.town)+(t.post?" · "+title(t.post):""),icon("towns")]))}
  ${chips([["combat/bars","Arrange action bars"],["augments","Improve abilities"]])}`]
]);
page("combat",1,"Combat & bars","Combat & action bars","crags","Control the start of the fight. Know where your next action will land.",[
  ["pull","Pull a single enemy",()=>steps([
    "Watch a group before closing in. Pick a clearing behind you and wait for a straggler to move away from its neighbours.",
    "Click its nameplate or press "+key("next_target")+" to cycle nearby enemies in front. Check the name and level before attacking.",
    "Open with a ranged attack if you have one. Keep the target in sight. Let it come to your clearing before you commit to melee.",
    "Use "+key("auto_attack")+" to toggle ordinary attacks."+(D.keys.auto_attack[1]==="`"?" On a German keyboard this is the physical key left of the number row’s first digit.":""),
    "If another foe joins, stop hitting a target your party has put to sleep. Focus damage on the active enemy. Retreat while you still have room."
  ])],
  ["bars","Arrange your action bars",()=>`<p>You have <strong>${D.bars.bars} bars of ${D.bars.slots} slots</strong>. Press ${key("switch_bar")} or click the numeral beside the arc to switch during combat. The keys always use the visible bar.</p>
    ${steps(["Open "+key("action_bars")+" while alive and out of combat. Choose a bar.","Drag an ability onto a slot, or click the ability and then the slot. Drag one slot onto another to swap.","Right-click a slot to clear it. Undo restores the layout you had when you opened the editor."])}
    ${note("Newly learned abilities take free slots first. If you have more abilities than slots, move a situational ability out of the way. It stays learned.")}`],
  ["casting","Why an ability fails",()=>`<p>Check the target first. An attack needs an enemy, a rescue may need a fallen ally and a pet command needs a living pet. Next check range, line of sight and available resources. For a timed cast, stop moving until it finishes unless the ability allows movement.</p>
    <p>You can try to mesmerize or charm an enemy of any level. Stronger foes may break free every ${D.control.interval} seconds. Damage also wakes a sleeping enemy. Veterans, Bosses and Sovereigns are immune to Charm, including undead binding.</p>
    ${stats(D.control.examples.map(b=>["Enemy +"+b.delta+" levels",pct(b.charm_break)+" Charm · "+pct(b.mez_break)+" Mez"]))}
    <p>These are base break chances per check. Cunning and certain masteries help you hold a Charm. Charm is permanent on creatures up to ${D.control.permanent}% of your level. A permanent bond still ends on dismissal, death, logout or loss of control.</p>
    <p>Every pet costs power each second. Hover over the power gauge to see what you owe. Red means you are losing power, and the drain speeds up as your pool empties. When you cannot pay, the newest follower goes first. A freed charm attacks you.</p>
    <p>Your first major summon or charm costs a share of your class’s full natural recovery at your level. Each additional major pet adds ${pct(D.pet_upkeep.additional)}. A Magician can keep one elemental of each kind. Better equipment, sitting and recovery buffs help cover the cost.</p>
    ${stats([...Object.entries(D.pet_upkeep.first).map(([id,share])=>[prof(id).name,pct(share)]),["Other classes",pct(D.pet_upkeep.default_first)]])}
    <p>Minor followers defend you at ${D.minion_level_pct}% of your level. Necromancers, Druids and Shamans can call helpers in a fight. They leave by themselves, cost nothing to keep and need a long rest before they come again, which counts while you are offline too. Only the Magician’s helpers stay until sent away, at ${pct(D.pet_upkeep.minor)} of full natural recovery for each member. Use the counter on the pet panel to cycle through followers and dismiss one. Spells on your pet, such as Mend Elemental, go to the one shown. Orders apply to all major pets.</p>
    <p>A charmed creature keeps its level. When it breaks free or you dismiss it, it turns on you with the threat of ${D.control.hits} average weapon hits. Enemies it fought remember you too. As an Enchanter, use Mirror Shackles to hold it in place while you back away.</p>
    <p>Base costs and effects appear in the ${link("classes","ability book")}. Inspect the in-game tooltip for your current price after augments and level scaling.</p>`]
]);
page("augments",1,"Augments","Ability augments","reach","Adapt an ability to your play style and see what the extra effect costs.",[
  ["apply","Spend a point",()=>`<p>Every level without a new ability brings an augment point. The level 9 reserve leaves that point available unless your class learns another ability there. Neutral augments come with progression. For a priced augment, find its rune as loot or at a vendor and click it in your bags to set it into an ability. Taken out again, the rune returns to your bags.</p>
    <p>Veterans, Bosses and above all Sovereigns leave runes. Ordinary enemies rarely do. The higher the enemy, the higher the rune level, from 1 to 6, and the stronger the effect. You can use a rune of any level.</p>
    ${steps(["Out of combat, open "+key("augments")+" and choose a learned ability.","Check the compatible choices. Select a bonus and inspect the change to your ability. Repeating an augment raises its rank and price.","Allow "+duration(D.respec.apply_s)+" to apply a set. Removing augments from an ability takes "+duration(D.respec.refund_s)+". A fight interrupts the change."])}
    <p>Summons use pet augments. Their effects last while the pet is present. A regeneration penalty slows the summoner’s recovery for that time.</p>`],
  ["catalogue","Augment catalogue",()=>`<p>These are the base descriptions. The actual strength depends on the ability, rank and rune. Filter by the kind of ability you want to improve.</p>
    <div class="actions">${picker("fits","Applies to",[["","All types"],...[...new Set(D.augments.map(a=>a.fits))].map(s=>[s,title(s)])])}
    <label>Name or effect<input type="search" id="bonus" placeholder="Try shield"></label></div><p class="muted" id="found" role="status"></p><div id="catalogue-list"></div>`]
]);
page("party",2,"Companions & co-op","Travelling together","delve","Find a recruit in the world or share a journey with friends.",[
  ["join","Hire a companion",()=>`<p>In solo play, the host can recruit someone in person. Find them near their trainer or at an outpost market. Step close, press ${key("talk")} and choose Recruit while everyone is out of combat.</p>
    <p>Your hero must be at least ${gap} level${gap===1?"":"s"} above the recruit when hiring. You can level together afterwards. The party holds ${D.party.max_players} members including you. Use the <strong>…</strong> on a companion’s frame to give orders or part ways.</p>
    ${note("Parting preserves progress. Death costs a companion their earned XP. They return to their original post at their starting level with starting gear after "+duration(D.party.companion_return_s)+" of active play. Pausing or closing the game stops the timer.")}`],
  ["finder","Companion finder",roster],
  ["sharing","Share experience",()=>`<p>Stay within ${D.xp.range} m of the kill. The highest eligible member’s level affects the reward, so bringing a powerful ally to hunt trivial foes can leave very little XP. The group bonus is split evenly.</p>
    <div class="panel"><div class="actions">${picker("size","Nearby party members",Object.keys(D.xp.group_total).map(n=>[n,n]))}</div>
    <div id="share" aria-live="polite"></div><small>Relative to the same eligible kill alone, before debt or rounding.</small></div>`],
  ["friends","Play with friends",()=>`${steps(["In your world, press <kbd>Esc</kbd> and choose <strong>Host a game</strong>. Give your game a name and choose <strong>Host</strong>.","Your friend enters the world with the character they want to bring, presses <kbd>Esc</kbd>, chooses <strong>Join game</strong> and picks your game from the list.","Meet near the host. Agree on a target before pulling. The host sets difficulty and owns the state of this world. <strong>Leave game</strong> takes a guest home to their own world."])}
    ${note("Opening a menu or this guide does not pause a network game. Find shelter first. A local companion party uses the party system too, so plan your party before opening an invite.")}`]
]);
page("travel",2,"Maps & exploration","Beyond the gates","veridia","Read the map, find a nearby hollow and learn when to turn back.",[
  ["map","Read your map",()=>`<p>Open ${key("map")} or click the minimap. Ink marks public knowledge. Walking reveals terrain within ${D.sight} m. Uncharted land can hide entire camps.</p>
    <p>Enemies appear on the minimap once you notice them. <strong>Cunning</strong> decides from how far: a sharp-eyed character sees them from much farther than a dull one, and the best eyes in your group count for everyone. A red diamond is an enemy in sight. A red ? is something you only hear behind a wall. A fading mark shows where an enemy was last. A few creatures lie in wait and have no name until you notice them.</p>
    <p>Enemies notice you later in the dark when your lantern is out (${key("lantern")}). Some callings can sneak: walk quietly without a light.</p>
    <p><strong>Peril</strong> shows how tough the country is for your level, even before you visit. Look for blue for a promising hunt and deep wine for overwhelming odds. Hover over open ground to read the warning. A matching line below the minimap shows the peril where you stand.</p>
    <p>These are estimates for the surface. Patrols wander, and dungeons have dangers of their own. Click <strong>Peril</strong> in the legend to hide or restore the colours. Your choice carries across characters.</p>
    <p>Hover over town tokens for buildings. A ! means new work. It has the colour a creature of that level would: grey is far below you, white is your level and yellow to red is above it. The quest closest to your level counts. A blue ? marks someone to talk to and a gold ? means you can turn a quest in. Under Interface, you can hide overhead signs or show a dark ! for locked quests. Open ${key("wonders")} for discoveries. At night, toggle your belt lantern with ${key("lantern")}.</p>
    <p>In the journal ${key("journal")}, a job marked <strong>Next</strong> or <strong>From Lv</strong> is a suggestion. Select it and choose <strong>Dismiss lead</strong> to remove the reminder. For a quest you accepted, choose <strong>Give up</strong> and then <strong>Confirm abandon</strong>. You can ask the giver for the job again later.</p>
    <p>Brass pointers on the rim lead toward nearby places worth exploring. In mapped interiors the minimap switches to a floor plan. Gold outlines walls, ochre marks open ground and blue marks pools.</p>`],
  ["circle","Circle of Nations",()=>`<p>From the Brass Quays market, go northwest to the Circle of Nations. Its nine embassy gates are free from your first day. Face a gate to see where it leads. Watch for a warning if the local guards are hostile.</p>
    <p>Walk back through the same gate to return. Your bind stays where you set it. If you plan to stay abroad, ask an innkeeper to change it.</p>`],
  ["rings","Hunt near town",()=>`<p>Wandering groups grow tougher away from the starting settlements. Here are the bands used to place them. Patrols can cross these boundaries, so always check your target.</p>
    ${rows(D.bands.map(b=>["Level "+levels(b.levels),"Groups up to "+b.most+" · "+pct(b.singles)+" solo","To "+b.to_m+" m"]))}
    <h3>Veterans</h3><p>About ${pct(D.veterans.chance)} of the creatures in the wild camps come back as a veteran each time they return. A veteran has its own name, edged in silver, and stands a little taller. It roams around its camp alone. It is much tougher than its kin and worth more experience. It always carries a magic keepsake named after it, and its other loot is better too. Captains, guards and other foes of veteran rank always leave something magic as well.</p>`],
  ["atlas","Hollows & delves",()=>`<p>Use a town as your base. Each destination below is associated with that settlement. Follow your minimap to the entrance and note the route back. Levels describe the site, not an entry requirement.</p>
  <div class="actions">${picker("region","Near a settlement",[["","All settlements"],...sites.map(t=>[t,t])])}</div><div id="destinations"></div>`]
]);
page("towns",2,"Gear & services","Gear & town services","hill","Turn a first drop into an upgrade. Learn which possessions travel with you.",[
  ["loot","Loot & equip",()=>`<p>Move close to a glinting body and click it. The glint hints at the best item there. Choose individual items or Take all. If the window closes, step back within reach.</p>
    ${steps(["Open "+key("inventory")+" for your worn equipment or "+key("bags")+" for bags. Hover over gear to compare it. A triangle marks a suggested upgrade.","Double-click carried gear to wear it. Click an equipped slot to take the item off. Inspect the change to your character sheet.","Click a bag to open it. Drag gear to a particular cell or drop it onto a worn bag for the first free cell."])}`],
  ["treasure","Treasure & enchantments",()=>`<p>Look behind a ruined wall, under a cave roof or just beyond the fire in an occupied camp. Some chests have no guards. Every treasure chest holds something good: a masterwork or a magic item, and about one in five is enchanted. The reliquary at the end of a dungeon always is. Bosses can leave the same enchantments, and the greatest named items have one that no other item in the world has.</p>
    ${note("A chest opens once for the whole party in that world. The player who opens it takes the contents. If your pack is too full, the chest stays closed.")}
    <h3>Magic you wear</h3><p>Equip a find to gain its power. It works automatically while the item is worn and intact. Hover over Enchantments in your inventory to see which pieces are active. Inspect a piece for details. Temporary effects appear on the buff bar when they trigger. Take off a disguise ring to reveal your own face or a spell that is still in effect.</p>
    ${rows(D.treasure.map(a=>[html(a.name),html(a.description),"<small>"+html(a.gear.map(title).join(" · ")||"Any gear")+"</small>"]))}`],
  ["services","At the market",()=>`<p>Use ${key("talk")} beside a vendor or service provider. Your standing can affect prices. Check the faction page in the journal before travelling for an expensive lesson.</p>
    ${rows([
      ["Innkeeper","Bind at your current spot, buy a meal or rest in a room.",link("death","Recovery")],
      ["Guild master","Learn an unlocked ability or buy a scroll for later.",link("classes","Trainers")],
      ["Grave-Keeper","Pay to recover lost coin and lift the Echo penalty.",link("death/debt","XP debt")],
      ["Passage wizard","Open a gate to your gravestone, on credit if your purse is empty.",link("death","Recovery")],
      ["Banker","Move items into a personal vault or your local Heirloom Chest.",link("towns/bank","Storage")]
    ])}`],
  ["home","Home stone",()=>`${stats([["Doorway open",Math.round(D.home_stone.open_s/60)+" min"],["Rests after use",Math.round(D.home_stone.rest_s/60)+" min"]])}
    <p>Every character carries a home stone in its own slot beside the bags. It cannot be moved, sold or destroyed. Click it to open a doorway in front of you to your bind point. You and your friends can walk through it either way until it closes. The stone then rests, even while you are away. Bind with an innkeeper to choose where it leads.</p>`],
  ["dungeonometer","Dungeonometer",()=>`<p>Four round galleries lie under the Grand Athenaeum in Cinderwick. They hold a picture and a short history of every dungeon, with the most dangerous at the bottom. Tivik, the historian upstairs, lends a dungeonometer to anyone who helps with a small errand at level two or later. It gets its own slot beside the home stone.</p>
    <p>You never click it. While you carry it, the pictures wake as you come near: the paint moves and the flat canvas gains depth. Walk straight up to a picture and you walk into it, and come out at that dungeon’s entrance. Friends in your party can follow you in. There is no way back through the paint, so read the levels on the plaque first. Walking past or stopping to look does nothing. You cannot go in while you fight or cast.</p>
    <p>Tivik built it for dungeons. He would rather not discuss what the needle does near the paintings upstairs.</p>`],
  ["bank","Bank & heirlooms",()=>`${stats([["Vault slots",D.bank.slots],["Extra sanctum slots",D.bank.inner_sanctum_slots],["Heirloom slots",D.bank.shared_chest_slots]])}
    <p>Bankers access your character’s vault. Reach Warmly with the banker’s faction to use the inner sanctum. The Heirloom Chest is shared between your own characters on this computer. It stays home when you visit a friend.</p>`]
]);
page("death",2,"Death & recovery","Return from a fall","frost","Recover your purse, lift the Echo penalty and understand what happens to your experience.",[
  ["fallen","Release or wait",()=>`<p>Before level ${debt.from_level}, you keep your purse and take no XP debt. Falling still wears down equipped gear, but leaves no new gravestone or Echo penalty.</p>
    <p>From level ${debt.from_level}, falling leaves an Echo-Gravestone with your purse. While it stands, equipped items contribute ${pct(D.death.echo_penalty)} less to your stats. Another fall moves the coin to the new stone. The penalty does not stack.</p>
    <p>If an ally can resurrect you, give them time before releasing. Release wakes you at your bind point. If the entire group falls, expect to return there together.</p>`],
  ["recover","Recover your stone",()=>`${rows([
    ["Walk back","Approach within "+stone.reach+" m of the gravestone. Your coin returns and the gear penalty lifts automatically.",pct(stone.debt_removed)+" debt removed"],
    ["Stay at an inn","Pay for a room to recover your purse and restore your health and power. The coin in the stone can pay for it.",pct(D.death.recovery.inn_rest.debt_removed)+" debt removed"],
    ["Visit a Grave-Keeper","Pay the tithe if reaching the stone on foot is too risky. With an empty purse, it comes out of the coin in the stone.",pct(D.death.recovery.grave_keeper.debt_removed)+" debt removed"],
    ["Ask a passage wizard","The wizards beside the Way-Spires open a gate to your gravestone for a small fee, the same at every level. Walk through and recover it as if you had walked back. With an empty purse you get one on credit from each wizard and pay later. A friend can follow you.",pct(stone.debt_removed)+" debt removed"],
    ["Accept resurrection","A qualified ally revives you before release. The spell determines how much debt is cleared.",link("classes","Abilities")]
  ])}`],
  ["debt","Ashen XP debt",()=>`<p>From level ${debt.from_level}, each death adds ${pct(debt.per_death)} of the XP needed for that level to your debt, up to ${pct(debt.cap)}. While you owe XP, ${pct(debt.absorb)} of each gain pays it off until the balance clears. You keep your level.</p>
    ${note("If the road back is clear, walking to the stone can save both money and time. If the same pack is waiting there, a room may be cheaper than falling again.")}`]
]);
page("saves",3,"Saves & settings","Saves & settings","pineward","Keep a backup, adjust performance and find your way back to the world.",[
  ["savegame","Save your journey",()=>`<p>Solvane saves automatically every ${duration(D.autosave)} of active play, even during a fight. For a manual save, wait until combat ends. Open the game menu and choose Save, Save and quit to menu, or Save and quit game.</p>
    <p>On Windows, enter <strong>%APPDATA%\\Solvane</strong> in File Explorer. Close the game before copying the whole folder to a safe place. Keep your character, world and shared chest together when you make a backup.</p>
    <p>The host owns the world. You own your character’s progress. Return to your own world to use the local Heirloom Chest.</p>`],
  ["display","Performance & sound",()=>`<p>Open ${key("settings")} and check Display for frame rate and render size. In Graphics, pick a preset, enable temporal anti-aliasing for upscaling and set an automatic frame rate target. Lower the minimum render scale if busy towns run slowly.</p>
    <p>Choose Interface → Onboarding tips to turn automatic hints on or off for every hero on this computer. Each hint has the same switch. Use the <strong>?</strong> button to read the field guide even with tips off.</p>
    <p>Automatic quality can reduce resolution and distant detail. Turning it off leaves video memory management active. In Sound, use separate sliders for music, bard songs, effects and ambient sound.</p>`],
  ["reading","Use this manual",()=>`<p>Press <kbd>/</kbd> or <kbd>Ctrl</kbd> + <kbd>K</kbd> to search. Use the arrow keys to move through results and Enter to follow a link. Bookmark the current page with Save page. For a specific skill, open it and choose Link to this ability before saving. Choose <strong>Aa</strong> to enlarge text or increase contrast.</p>
    <p>Saved pages and reading preferences belong to this browser. They do not change game saves. The installed edition works offline and may differ from a newer website edition.</p>`]
]);

const byId = id => document.getElementById(id);
let current, selected, route, target;
const normalise = text => String(text).toLowerCase().normalize("NFKD").replace(/[’']/g,"").replace(/[-_]/g," ");
const matches = (text,q) => normalise(q).trim().split(/\s+/).every(t=>normalise(text).includes(t));
const status = (n,what) => {$("#found").textContent = n ? n+" "+what : "No matches. Try clearing a filter."};
function attach(ids,update){
  ids.split(" ").forEach(id=>byId(id).oninput=update);
  update();
}
function tools() {
  switch(current.id){
    case "people":
      $("#race").onchange = e=>location.hash="people/"+e.target.value;
      break;
    case "challenge": {
      function update(m){
        $$("#modes-list button").forEach(b=>b.setAttribute("aria-pressed",b.dataset.mode===m.id));
        $("#mode-info").innerHTML=`<h3>${html(m.name)}</h3>
        ${stats([["Enemy health",pct(m.hp)],["Enemy damage",pct(m.damage)],["Passive recovery",pct(m.recovery)]])}
        <small>Relative to base balance. Recovery includes meditation and passive pet regeneration.</small>`;
      }
      $$("#modes-list button").forEach((b,i)=>b.onclick=()=>update(D.difficulty[i]));
      update(D.difficulty.find(m=>m.id==="normal") || D.difficulty[0]);
      break;
    }
    case "classes":
      attach("spell target cap",()=>{
        const level=+$("#cap").value;
        $('output[for="cap"]').textContent=level;
        const aimed=$("#target").value;
        let found=0;
        for(const a of selected.abilities){
          const show=a.level<=level && (!aimed || a.target===aimed) && matches([a.name,a.type,a.lesson,a.description,...a.effects,...a.requires].join(" "),$("#spell").value);
          byId("skill-"+a.id).hidden=!show;
          if(show) found++;
        }
        status(found,"of "+selected.abilities.length+" abilities");
      });
      break;
    case "party":
      attach("town job hero eligible",()=>{
        const lv=+$("#hero").value;
        $('output[for="hero"]').textContent=lv;
        const place=$("#town").value,job=$("#job").value;
        const recruits=D.companions.filter(p=>(!place||p.location===place)&&(!job||p.class===job)&&(!$("#eligible").checked||lv>=p.level+gap));
        status(recruits.length,"of "+D.companions.length+" recruits");
        $("#roster").innerHTML=recruits.map(p=>`<div class="listrow" id="recruit-${p.name}">
          ${sigil(p.class)}<div><strong>${html(p.name)}</strong> · Lv ${p.level} ${calling(p.class)}
          <small>${html(p.location)} · ${p.trainer?"Near "+html(p.trainer):"At the market"}</small></div>
          <small>${lv>=p.level+gap?"Level met":"Reach level "+(p.level+gap)}</small></div>`).join("");
      });
      attach("size",()=>{
        const n=+$("#size").value, total=D.xp.group_total[n];
        $("#share").innerHTML=stats([["Total XP",pct(total)],["Each member",pct(total/n)]]);
      });
      break;
    case "augments":
      attach("fits bonus",()=>{
        const type=$("#fits").value;
        const result=D.augments.filter(a=>(!type||a.fits===type)&&matches(a.name+" "+a.text,$("#bonus").value));
        status(result.length,"of "+D.augments.length+" augments");
        $("#catalogue-list").innerHTML=result.map(augment).join("");
      });
      break;
    case "controls":
      attach("binding",()=>{
        let found=0;
        for(const group of $$("#bindings>div")){
          const items=[...group.querySelectorAll(".listrow")];
          for(const row of items){
            row.hidden=!matches(row.innerText || row.textContent,$("#binding").value);
            if(!row.hidden) found++;
          }
          group.hidden=items.every(item=>item.hidden);
        }
        $("#found").textContent=found?"":"No matching controls. Try an action name.";
      });
      break;
    case "travel":
      attach("region",()=>{
        const town=$("#region").value;
        $("#destinations").innerHTML=D.sites.filter(s=>!town||s.town===town).sort((a,b)=>a.levels[0]-b.levels[0])
          .map(s=>`<div class="listrow" id="site-${s.id}"><div><strong>${html(s.name)}</strong><small>${html(s.town)} · ${title(s.theme)}</small></div>Level ${levels(s.levels)}</div>`).join("");
      });
      break;
  }
}

// Route components come from a closed catalogue. Unknown fragments fall back
// to the chapter rather than becoming selectors or HTML from the address bar.
function parseRoute(hash) {
  const parts=hash.split("/");
  const page=pages.find(p=>p.id===parts[0]) || pages[0];
  const choices=page.id==="classes"?D.classes:page.id==="people"?D.races:null;
  const item=choices?.find(c=>c.id===parts[1]) || choices?.[0];
  const base=page.id+(item?"/"+item.id:"");
  const anchor=parts[item?2:1];
  return {page,item,base,anchor};
}
function turn(p,next){
  if(!p) return "";
  return `<a href="#${p.id}" class="${next?"next":"prev"}">${next?"":icon("left")}<span><small class="caption">${next?"Next":"Previous"}</small><br>${p.name}</span>${next?icon("right"):""}</a>`;
}
function updateProgress(){
  const h=document.documentElement.scrollHeight-innerHeight;
  $("#progress").style.width=(h>0?Math.min(100,100*scrollY/h):0)+"%";
  const heads=$$(".copy section");
  let active=heads.filter(el=>el.getBoundingClientRect().top<=146).pop() || heads[0];
  if(h>0 && scrollY>=h-3) active=heads.at(-1);
  for(const a of $$("aside a")){
    if(a.dataset.section===active?.id) a.setAttribute("aria-current","location");
    else a.removeAttribute("aria-current");
  }
}
function go(){
  const {page,item,base,anchor}=parseRoute(location.hash.slice(1));
  const index=pages.indexOf(page);
  const same=base===route;
  const within=current===page;
  current=page;
  selected=item;
  route=base;
  const chapter=page.name+(item?" · "+item.name:"");
  document.title=chapter+" · Solvane player manual";
  $("#current").textContent=chapter;
  for(const a of $$(".chapter")){
    if(a.hash==="#"+page.id) a.setAttribute("aria-current","page");
    else a.removeAttribute("aria-current");
  }
  if(!same || (anchor && !page.sections.some(([key])=>key===anchor))){
    $("#article").innerHTML=`<div class="hero" style="background-image:url(media/${page.art}.webp)">
      <div class="eyebrow">Chapter ${String(index+1).padStart(2,"0")} · ${groups[page.group]}</div>
      <h1>${page.heading}</h1><p>${page.desc}</p></div>
      ${page.id==="start"?quickLinks():""}
      <div class="body"><div class="copy">
      ${page.sections.map(([key,label,content])=>`<section id="${key}"><h2>${label}</h2>${content(item)}</section>`).join("")}</div>
      <aside><div class="label">In this chapter</div>
      ${page.sections.map(([key,label])=>`<a data-section="${key}" href="#${route}/${key}">${label}</a>`).join("")}
      <button id="up">↑ &nbsp; Back to top</button></aside></div>`;
    $("#up").onclick=()=>window.scrollTo(0,0);
    $("#turn").innerHTML=turn(pages[index-1],false)+turn(pages[index+1],true);
    tools();
  }
  $$(".flash").forEach(el=>el.classList.remove("flash"));
  const dest=anchor && [...$$(".copy [id]")].find(el=>el.id===anchor);
  target=route+(dest?"/"+dest.id:"");
  $("#article").focus({preventScroll:true});
  if(dest){
    if(dest.tagName==="DETAILS") dest.open=true;
    if(dest.tagName!=="SECTION")dest.classList.add("flash");
    dest.scrollIntoView();
  } else if(!within || same) window.scrollTo(0,0);
  else if(item) byId(page.sections[0][0]).scrollIntoView();
  updateSaved();
  updateProgress();
}
const index=[];
function entry(to,label,subtitle,terms=""){
  index.push({to,label,subtitle,terms:normalise([label,subtitle,terms].join(" "))});
}
function buildIndex(){
  for(const p of pages){
    entry(p.id,p.name,p.heading,p.desc);
    if(["classes","people"].includes(p.id))continue;
    for(const [key,label,content] of p.sections){
      const extract=document.createElement("div");
      extract.innerHTML=content();
      entry(p.id+"/"+key,label,p.name,extract.textContent);
    }
  }
  for(const r of D.races)entry("people/"+r.id,r.name,"People · "+r.start,[...r.homelands,r.lore].join(" "));
  for(const c of D.classes){
    entry("classes/"+c.id,c.name,"Class · "+c.hall,c.role);
    entry("classes/"+c.id+"/trainers",c.name+" trainers",c.hall,c.teachers.map(t=>t.name+" "+t.town).join(" "));
    for(const t of c.traits)entry("classes/"+c.id+"/trait-"+t.id,t.name,c.name+" · Passive · Level "+t.level,t.text);
    for(const a of c.abilities)entry("classes/"+c.id+"/skill-"+a.id,a.name,c.name+" · Level "+a.level,[a.type,a.lesson,a.description,...a.effects,...a.requires].join(" "));
  }
  for(const a of D.augments)entry("augments/rune-"+a.id,a.name,"Augment · "+title(a.fits),a.text);
  for(const p of D.companions)entry("party/recruit-"+p.name,p.name,"Companion · "+prof(p.class).name+" · "+p.location,p.trainer);
  D.sites.forEach(s=>entry("travel/site-"+s.id,s.name,s.town+" · Level "+levels(s.levels),s.theme));
  for(const [id,[label,k]] of Object.entries(D.keys))entry("controls/keys",label,"Default key · "+k,k);
}
function get(key,fallback){
  try{return JSON.parse(localStorage.getItem("solvane.manual."+key)) ?? fallback}catch{return fallback}
}
function set(key,value){
  try{localStorage.setItem("solvane.manual."+key,JSON.stringify(value));return true}catch{return false}
}
const saved=new Set((Array.isArray(get("saved",[]))?get("saved",[]):[]).filter(s=>typeof s==="string" && /^[\w/-]+$/.test(s)));
function updateSaved(){
  const active=saved.has(target);
  $("#save").innerHTML=icon("bookmark")+"<span>"+(active?"Saved":"Save page")+"</span>";
  $("#save").setAttribute("aria-label",active?"Remove saved page":"Save page");
  $("#save").setAttribute("aria-pressed",active);
  $("#saved b").textContent=saved.size;
  $("#saved b").hidden=!saved.size;
}
let timer;
function notify(msg){
  $("#notice").textContent=msg;
  clearTimeout(timer);
  timer=setTimeout(()=>$("#notice").textContent="",2800);
}
$("#save").onclick=()=>{
  const remove=saved.has(target);
  if(remove)saved.delete(target);else saved.add(target);
  const stored=set("saved",[...saved]);
  updateSaved();
  notify(!stored?"Browser storage is off. Changes last for this visit.":remove?"Removed from saved pages":"Page saved");
};
function savedPage(to){
  const found=index.find(i=>i.to===to);
  if(found)return found;
  const {page,item,anchor}=parseRoute(to);
  return {to,label:page.sections.find(([k])=>k===anchor)?.[1] || page.name,subtitle:item?.name || page.name};
}
const find=$("#find"), search=$("#query input");
function results(){
  const q=search.value.trim();
  const onlySaved=$("#query").hidden;
  const items=onlySaved?[...saved].map(savedPage):q?
    index.filter(i=>matches(i.terms,q)).sort((a,b)=>rank(a)-rank(b)):
    index.filter(i=>!i.to.includes("/"));
  function rank(i){
    const t=normalise(i.label),term=normalise(q);
    return t===term?0:t.startsWith(term)?1:t.includes(term)?2:3;
  }
  $("#matches").innerHTML=items.map(x=>`<a class="result" href="#${x.to}">${icon(x.to.split("/")[0])}<span>${html(x.label)}<small>${html(x.subtitle)}</small></span>${icon("right")}</a>`).join("") ||
    (onlySaved?"<p>Use Save page to keep a chapter, a class or a specific ability here.</p>":"<p>No results. Try a shorter name or an effect such as heal.</p>");
  $("#summary").textContent=items.length+(onlySaved?" saved":" results")+" · Esc to close";
  $("#matches").scrollTop=0;
}
function showFind(onlySaved){
  $("#query").hidden=onlySaved;
  $("#dialog-title").textContent=onlySaved?"Saved pages":"Search the manual";
  search.value="";
  results();
  find.showModal();
  if(!onlySaved)search.focus();
}
$("#search").onclick=()=>showFind(false);
$("#saved").onclick=()=>showFind(true);
search.oninput=results;
find.onkeydown=e=>{
  const links=$$(".result");
  if(!links.length)return;
  const i=links.indexOf(document.activeElement);
  if(e.key==="Enter" && e.target===search){e.preventDefault();links[0].click()}
  if(["ArrowDown","ArrowUp"].includes(e.key)){
    e.preventDefault();
    if(e.key==="ArrowUp" && i===0 && !$("#query").hidden)search.focus();
    else links[i<0?(e.key==="ArrowUp"?links.length-1:0):(i+(e.key==="ArrowUp"?-1:1)+links.length)%links.length].focus();
  }
};
for(const d of $$("dialog")){
  d.querySelector("button").onclick=()=>d.close();
  d.addEventListener("click",e=>{
    if(e.target===d){
      const rect=d.getBoundingClientRect();
      if(e.clientX<rect.left || e.clientX>rect.right || e.clientY<rect.top || e.clientY>rect.bottom)d.close();
    }
    if(e.target.closest("a")) d.close();
  });
}
function applyReading(){
  document.documentElement.style.setProperty("--scale",$("#scale").value/100);
  $("#settings output").textContent=$("#scale").value+"%";
  document.body.classList.toggle("high",$("#contrast").checked);
  updateProgress();
}
function adjust(){
  applyReading();
  if(!set("reading",[$("#scale").value,$("#contrast").checked]))notify("Reading preferences apply to this visit.");
}
const reading=get("reading",[]);
$("#scale").value=reading[0]||100;
$("#contrast").checked=!!reading[1];
$("#scale").oninput=$("#contrast").onchange=adjust;
$("#reset").onclick=()=>{$("#scale").value=100;$("#contrast").checked=false;adjust()};
$("#reading").onclick=()=>$("#settings").showModal();

$("#chapters").innerHTML=groups.map((g,n)=>'<div class="group">'+g+'</div>'+pages.filter(p=>p.group===n).map(p=>`<a class="chapter" href="#${p.id}">${icon(p.id)}${p.name}</a>`).join("")).join("")+
  '<div class="edition">Solvane · Alpha '+html(D.version || "")+'</div>';
function menu(open){
  document.body.classList.toggle("open",open);
  $("#menu").setAttribute("aria-expanded",open);
  $("#shade").hidden=!open;
  if(open)$("#chapters [aria-current]").focus();
}
$("#menu").onclick=()=>menu(!document.body.classList.contains("open"));
$("#shade").onclick=()=>menu(false);
document.addEventListener("keydown",e=>{
  if($("dialog[open]"))return;
  if(e.key==="Escape" && document.body.classList.contains("open")){menu(false);$("#menu").focus()}
  if((e.key==="/" && !e.target.closest("input,select,textarea")) || ((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==="k")){
    e.preventDefault();menu(false);showFind(false);
  }
});
document.addEventListener("click",e=>{
  const a=e.target.closest('a[href^="#"]');
  if(!a || e.ctrlKey || e.metaKey || e.shiftKey)return;
  menu(false);
  e.preventDefault();
  if(a.hash==="#article"){$("#article").focus();return}
  if(a.hash===location.hash)go();
  else location.hash=a.hash;
});
if("scrollRestoration" in history)history.scrollRestoration="manual";
addEventListener("hashchange",go);
addEventListener("scroll",updateProgress,{passive:true});
addEventListener("resize",updateProgress);
buildIndex();
applyReading();
go();
