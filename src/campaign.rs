use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Talk,
    Battle(u8),
    Descend,
    Rise,
    Pass,
    Recall,
    Wake,
}
use Action::*;
pub struct Step {
    pub x: f32,
    pub z: f32,
    pub line: &'static str,
    pub goal: &'static str,
    pub action: Action,
}
macro_rules! step {
    ($x:expr,$z:expr,$line:literal,$goal:literal,$action:expr) => {
        Step {
            x: $x,
            z: $z,
            line: $line,
            goal: $goal,
            action: $action,
        }
    };
}
pub const STEPS: &[Step] = &[
    step!(
        2.,
        44.,
        "A flash. A torn wing. Then nothing. A stranger calls you by a name you don't know.",
        "Speak to Brother Eno",
        Talk
    ),
    step!(
        23.,
        55.,
        "ENO   /   You fell from a sky full of fire. Will you help our miller?",
        "Find Mira by the windmill",
        Talk
    ),
    step!(
        -19.,
        0.,
        "MIRA   /   We can't dig another well. Even one spadeful brings the fever.",
        "Draw water at the old spring",
        Talk
    ),
    step!(
        23.,
        55.,
        "Warm water. Every few breaths, a click beneath the stones.",
        "Bring the flask back to Mira",
        Talk
    ),
    step!(
        0.,
        -13.,
        "MIRA   /   My pump could feed every field here. Tell Eno before the temple shuts.",
        "Ask Eno's order for grain",
        Talk
    ),
    step!(
        40.,
        53.,
        "ACOLYTE   /   No one stays inside at night. By dawn, there may be bread.",
        "Bring the tithe to the hungry family",
        Talk
    ),
    step!(
        2.,
        44.,
        "FARMER   /   No boats. No digging. No homes beyond the gate. Still we starve.",
        "Report a strange light to Eno",
        Talk
    ),
    step!(
        0.,
        9.,
        "ENO   /   Iron! The knights can't even scratch it. It's hunting Mira!",
        "Drive the sentinel back",
        Battle(4)
    ),
    step!(
        0.,
        -188.,
        "A metal rib breaks. It turns away, hiding the wires. Follow it around the temple.",
        "Enter the breach",
        Descend
    ),
    step!(
        0.,
        -203.,
        "A voice sounds inside your skull. No one else is here.",
        "Open the archive with your mind",
        Talk
    ),
    step!(
        -27.,
        -232.,
        "YEAR 10,000   /   Polar collapse. Refuge Seven sealed. Maintain a viable population.",
        "Read the nursery records",
        Talk
    ),
    step!(
        27.,
        -232.,
        "NURSERY   /   Below threshold, deliver infants at dawn. Above it, release predators.",
        "Recover medicine from the dispensary",
        Talk
    ),
    step!(
        0.,
        -190.,
        "The gifts are manufactured. Fever treatment and grain are routed to the temple.",
        "Ride the lift to the surface",
        Rise
    ),
    step!(
        23.,
        55.,
        "A dawn bell rings. The priests have found bread on the altar.",
        "Give Mira the medicine",
        Talk
    ),
    step!(
        0.,
        -13.,
        "MIRA   /   I know this mark. It's on the gates above the snowline.",
        "Join the knights at the temple",
        Pass
    ),
    step!(
        0.,
        -2431.,
        "CAPTAIN   /   Camp here and they come for you. See those doors in the cliff?",
        "Defend the mountain pass",
        Battle(5)
    ),
    step!(
        0.,
        -2433.,
        "Beneath the hide, a tag stamped with the number seven.",
        "Read the release log",
        Talk
    ),
    step!(
        0.,
        -2280.,
        "BREEDING UNIT   /   Night release confirmed. Drones flagged an unauthorized invention.",
        "Return with the gate patrol",
        Recall
    ),
    step!(
        0.,
        -188.,
        "MIRA   /   They punish us for learning. Can you stop the next release?",
        "Return through the breach",
        Descend
    ),
    step!(
        0.,
        -219.,
        "The machine recognizes your thoughts now. Something heavy moves ahead.",
        "Break the guardian's shield",
        Battle(6)
    ),
    step!(
        27.,
        -232.,
        "CONTROL   /   Preserve humanity. Suppress invention. Enforce the four laws.",
        "Sever the observation network",
        Talk
    ),
    step!(
        0.,
        -253.,
        "The drone feeds go black. Behind the glass a vast machine unfolds.",
        "Overload the core guardian",
        Battle(9)
    ),
    step!(
        0.,
        -269.,
        "CONTROL   /   Without me you cannot survive. Would you risk their future?",
        "Shut down the intelligence",
        Wake
    ),
    step!(
        2.,
        44.,
        "The wall. A flash. Your hands remember the controls of an aircraft.",
        "Tell Eno what you remember",
        Talk
    ),
    step!(
        23.,
        55.,
        "You were a pilot from another refuge. Your people changed themselves to speak to machines.",
        "Tell Mira about the flight",
        Talk
    ),
    step!(
        0.,
        -13.,
        "You crossed the forbidden sea. A drone struck your wing above this crater.",
        "Ring the first free morning bell",
        Talk
    ),
];
pub fn below(stage: usize) -> bool {
    matches!(stage,9..=12|19..=22)
}
pub fn chapter(stage: usize) -> &'static str {
    match stage {
        0..=6 => "I    THE FALL",
        7..=8 => "II   THE IRON HUNT",
        9..=12 => "III   GIFTS",
        13..=17 => "IV   THE PASS",
        18..=22 => "V   THE KEEPER",
        _ => "VI   OPEN SKY",
    }
}
pub fn arrival(action: Action) -> Option<Vec3> {
    match action {
        Descend => Some(Vec3::new(0., -80., -189.)),
        Rise => Some(Vec3::new(0., 9., -186.)),
        Pass => Some(Vec3::new(0., landscape::height(0., -2270.), -2270.)),
        Recall => Some(Vec3::new(0., 9., -47.)),
        Wake => Some(Vec3::new(0., 9., 55.)),
        _ => None,
    }
}
#[derive(Resource)]
pub struct Story {
    pub stage: usize,
    pub hp: u8,
    pub enemy_hp: u8,
    pub cooldown: f32,
    pub strike: f32,
    pub rest: f32,
    pub respawn: Vec3,
    pub message: String,
    pub message_time: f32,
    pub night: f32,
    pub hidden: bool,
}
impl Default for Story {
    fn default() -> Self {
        Self {
            stage: 0,
            hp: 6,
            enemy_hp: 0,
            cooldown: 0.,
            strike: 0.,
            rest: 0.,
            respawn: Vec3::new(0., 9., 55.),
            message: String::new(),
            message_time: 0.,
            night: 0.,
            hidden: false,
        }
    }
}
impl Story {
    pub fn reset_encounter(&mut self) {
        self.hp = 6;
        self.strike = 0.;
        self.cooldown = 0.;
        self.rest = 0.;
        self.enemy_hp = match STEPS.get(self.stage).map(|s| s.action) {
            Some(Battle(h)) => h,
            _ => 0,
        };
    }
    pub fn notice(&mut self, text: &str) {
        self.message = text.to_owned();
        self.message_time = 3.;
    }
    pub fn advance(&mut self, hero: &mut Transform) {
        if let Some(step) = STEPS.get(self.stage) {
            if let Some(p) = arrival(step.action) {
                hero.translation = p;
            }
            self.stage += 1;
            self.respawn = hero.translation;
            self.reset_encounter();
        }
    }
    pub fn encode(&self) -> String {
        let p = self.respawn;
        format!("H1 {} {} {} {}", self.stage, p.x, p.y, p.z)
    }
    pub fn decode(input: &str) -> Option<Self> {
        let mut data = input.split_whitespace();
        if data.next()? != "H1" {
            return None;
        }
        let stage: usize = data.next()?.parse().ok()?;
        let mut number = || data.next()?.parse::<f32>().ok();
        let mut p = Vec3::new(number()?, number()?, number()?);
        if stage > STEPS.len()
            || !p.is_finite()
            || below(stage) != (p.y < -40.)
            || !landscape::walkable(p)
        {
            return None;
        }
        p.y = landscape::floor(p);
        let mut s = Self {
            stage,
            respawn: p,
            ..default()
        };
        s.reset_encounter();
        Some(s)
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub fn save(s: &Story) -> bool {
    std::fs::write("halidom.sav", s.encode()).is_ok()
}
#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> Option<Story> {
    Story::decode(&std::fs::read_to_string("halidom.sav").ok()?)
}
#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}
#[cfg(target_arch = "wasm32")]
pub fn save(s: &Story) -> bool {
    storage().is_some_and(|db| db.set_item("halidom", &s.encode()).is_ok())
}
#[cfg(target_arch = "wasm32")]
pub fn load() -> Option<Story> {
    Story::decode(&storage()?.get_item("halidom").ok()??)
}
