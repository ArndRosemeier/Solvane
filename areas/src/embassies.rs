//! Survey once after town cuts. Map marks, both portal planes, paving and
//! the land beneath them all follow the same radial layout.
use crate::{continent::Continent, world::WorldMap};

pub const HUB: &str = "cinderwick";
const CENTRE: [f32;2] = [-1700.,3450.];
const RADIUS: f32 = 40.;
const APRON:f32 = 52.;
const HOUSE:f32 = 13.;
const SILL:f32 = 0.12;

// In procession order, leaving the gap between last and first open towards town.
// At the far ends the bearings look OUT, towards the approach (+Z is 0).
const CONSULATES:[(&str,&str,[f32;2],f32);9] = [
 ("valenport","Valenport",[-2380.,-220.],90.),
 ("brambleford","Brambleford",[420.,-1350.],90.),
 ("solkara","Solkara",[-1450.,4600.],0.),
 ("grom_vash","Grom-Vash",[3850.,-2650.],90.),
 ("kraghold","Kraghold",[1580.,-4950.],0.),
 ("khaz_durn","Khaz-Dûrn",[9190.,-1160.],90.),
 ("vael_root","Vael-Root",[7540.,-1110.],180.),
 ("sylvaris","Sylvaris",[6875.,950.],-90.),
 ("oakhaven","Oakhaven",[-150.,-2180.],180.),
];
pub const CITIES:[&str;CONSULATES.len()] = {
 let mut ids = ["";CONSULATES.len()];
 let mut i=0;
 while i<ids.len(){ids[i]=CONSULATES[i].0; i+=1;}
 ids
};

#[derive(Debug,Clone,Copy)]
pub struct Station {
 pub city: &'static str,
 pub name: &'static str,
 pub hub: bool,
 pub feet:[f32;3],
 pub yaw:f32,
}

impl Station {
 pub fn owner(self)->&'static str { if self.hub {HUB} else {self.city} }
 pub fn at(self)->[f32;2] { [self.feet[0],self.feet[2]] }
}

/// Chart coordinates are available even before loading terrain.
pub fn markers(map:&WorldMap)->impl Iterator<Item=Station> + '_ {
 let built=|id:&str|map.places.iter().any(|p|p.id==id && p.kind=="settlement");
 let open=map.id=="veridia" && built(HUB) && CITIES.iter().all(|id|built(id));
 CONSULATES.into_iter().enumerate().filter(move |_|open)
 .flat_map(|(i,(city,name,[x,z],yaw))|{
 let bearing=90.+(i as f32+0.5)*360./CITIES.len() as f32;
 let (s,c)=bearing.to_radians().sin_cos();
 [Station{city,name,hub:true,feet:[CENTRE[0]+s*RADIUS,0.,CENTRE[1]+c*RADIUS],yaw:(bearing+180.).rem_euclid(360.)},
 Station{city,name,hub:false,feet:[x,0.,z],yaw}]
 })
}

pub fn stations(land:&Continent)->Vec<Station>{
 markers(&land.map).map(|mut p|{let [x,z]=p.at();p.feet[1]=land.height(x,z)+SILL;p}).collect()
}

/// Mutate only via Foundations::survey. Horizontal rock pads never straddle roads.
#[derive(Default)]
pub(crate) struct Foundations(Vec<([f32;2],f32,f32)>);

impl Foundations {
 pub(crate) fn survey(land:&Continent)->Self{
 let mut pads=Vec::new();
 for station in markers(&land.map) {
 let (at,r)=if station.hub{
 if !pads.is_empty(){continue}
 (CENTRE,APRON)
 }else{ (station.at(),HOUSE) };
 pads.push((at,r,land.height(at[0],at[1])));
 }
 Self(pads)
 }
 pub(crate) fn grade(&self,x:f32,z:f32,h:f32)->f32{
 for &([a,b],r,y) in &self.0 {
 let d2=(x-a)*(x-a)+(z-b)*(z-b);
 let ease=0.5*r;
 if d2<(r+ease)*(r+ease) {
 let k=((d2.sqrt()-r)/ease).max(0.);
 return y+(h-y)*k*k*(3.-2.*k);
 }
 }
 h
 }
 pub(crate) fn clear(&self,x:f32,z:f32,extra:f32)->bool{
 self.0.iter().any(|&([a,b],r,_)|(x-a)*(x-a)+(z-b)*(z-b)<=(r+extra)*(r+extra))
 }
 pub(crate) fn centre(&self)->Option<[f32;3]>{self.0.first().map(|&([x,z],_,h)|[x,h,z])}
}
