//! Names, inscriptions, letters and tales.
use crate::noise::{hash, Rng};
use crate::people::{Event, Fate, Story, Trade};
use crate::world::{Kind, Region, World};

const FORM: [[&str; 5]; 12] = [
    ["Downs", "Hills", "Vale", "Common", "Wolds"], ["Fells", "Peaks", "Range", "Heights", "Horns"], ["Mesas", "Tables", "Steps", "Red Hills", "Buttes"], ["Sands", "Erg", "Dunes", "Drift", "Waste"],
    ["Coast", "Sound", "Skerries", "Bays", "Head"], ["Canyon", "Gorge", "Cuts", "Rim", "Deeps"], ["Towers", "Pinnacles", "Stacks", "Pillars", "Karst"], ["Levels", "Fen", "Marsh", "Broads", "Moss"],
    ["Cone", "Cinders", "Ashlands", "Mountain", "Caldera"], ["Moor", "Tors", "Top", "Heath", "Edge"], ["Badlands", "Breaks", "Rills", "Clays", "Furrows"], ["Trough", "Long Water", "Dale", "Glen", "Deep Valley"],
];
/// Place names worn down the way real ones are: something someone saw there once, or a word nobody remembers the meaning of.
pub fn region(r: &Region) -> String {
    let mut g = Rng::new(hash(r.seed, 1, 1, 61)); let b = FORM[r.form][g.n(5)];
    let a = match g.n(3) { 0 => syll(&mut g), 1 => { let x = *g.pick(&["Raven", "Ash", "Hart", "Stone", "Otter", "Crow", "Winter", "Salt", "Long", "Black", "White", "Thorn", "Elder", "Sheep", "Kestrel", "Iron", "Honey", "Wolf", "Bram", "Cold"]); let y = *g.pick(&["ford", "well", "mere", "stead", "gill", "wick", "barrow", "combe", "beck", "low", "ness", "holt"]); format!("{x}{y}") } _ => format!("{}{}", syll(&mut g), g.pick(&["ard", "en", "ick", "oss", "ay", "un", "eth"])) };
    if g.yes(0.25) && !b.contains(' ') { format!("The {b} of {a}") } else { format!("{a} {b}") }
}
pub fn syll(g: &mut Rng) -> String {
    let mut s = String::new();
    for i in 0..2 {
        s += g.pick(&["b", "br", "c", "d", "f", "g", "h", "l", "m", "n", "p", "r", "s", "sh", "t", "th", "v", "w"][..]);
        s += g.pick(&["a", "e", "i", "o", "u", "ea", "ou", "ai"][..]);
        if i == 1 { s += g.pick(&["l", "n", "r", "", "m", "", ""][..]); break; }
    }
    s[..1].to_uppercase() + &s[1..]
}

/// As people count: three quarters of a metre each, to the nearest twenty.
pub fn paces(dx: f64, dz: f64) -> i32 { ((dx.hypot(dz) / 0.75 / 20.).round() * 20.) as i32 }
pub fn bearing(dx: f64, dz: f64) -> &'static str {
    const D: [&str; 8] = ["east", "south-east", "south", "south-west", "west", "north-west", "north", "north-east"];
    D[((dz.atan2(dx) / std::f64::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize]
}

/// The great works a town may raise. The last is only for the shore.
pub const GREAT: [&str; 6] = ["the terraces", "the signal stair", "the keep", "the listening ground", "the arches", "the light"];
pub fn great(w: &mut World, i: i32, j: i32) -> usize { let s = w.site(i, j); let shore = w.ground(s.x, s.z).w[0].0.form == 4 || s.base < 14. && w.domain(i, j).story.trade == Trade::Harbour; if shore { 5 } else { s.sub % 5 } }
/// How many sides everything the Makers made has, in one world.
pub fn makers_fold(world: u32) -> usize { 3 + Rng::new(hash(world, 5, 5, 506)).n(5) }

/// What someone here would call a place, and one true thing about it. Only places worth walking to have names.
pub fn place(w: &mut World, i: i32, j: i32) -> Option<(String, String)> {
    let k = w.site(i, j).kind; let d = w.domain(i, j); let t = &d.story.town; Some(match k {
        Kind::Town => (t.clone(), match d.story.fate { Fate::Living => "They will feed you.", Fate::Fading => "Go before the last of them leaves.", _ => "Nobody lives there now. Mind the stairs." }.into()),
        Kind::Farm => (format!("a farm of {t}"), "They keep to themselves, but they keep a good well.".into()), Kind::Mill => (format!("the {t} mill"), "The gates have been wrong since the old miller died.".into()), Kind::Quarry => (format!("the {t} quarry"), "It is a good place to learn to climb.".into()),
        Kind::Beacon => (format!("the {t} beacon"), "Go up. You will see where everything is.".into()), Kind::Shrine => (format!("the spring shrine of {t}"), "People leave things there for other people.".into()), Kind::Graves => (format!("where {t} buries its dead"), "Read the dates.".into()),
        Kind::Sky => (format!("the sky-house of {t}"), "The door opens to light and nothing else.".into()), Kind::Vault => (format!("the barrow of {}", d.story.hero), "Bring patience.".into()), Kind::Landmark => (format!("{} of {t}", GREAT[great(w, i, j)]), "They were proud, and I think they were right to be.".into()),
        Kind::Table => ("a table with the land on it".into(), "Somebody marked a spot on it, and I never had a spade.".into()), Kind::Relic => (format!("something with {} sides", ["three", "four", "five", "six", "seven"][makers_fold(w.seed) - 3]), "I did not stay after dark.".into()), _ => return None }) }

/// A tale that ends in a true direction to a real place nearby.
pub fn tale(w: &mut World, i: i32, j: i32, x: f64, z: f64, g: &mut Rng) -> Vec<String> {
    let mut near = vec![];
    for a in -2..=2 { for b in -2..=2 { if (a, b) != (0, 0) { let s = w.site(i + a, j + b); if let Some(p) = place(w, i + a, j + b) { near.push((s, p)); } } } }
    g.shuffle(&mut near);
    let open = *g.pick(&[
        "Sit if you like. There is room, and the wood is dry.",
        "You came over the rock? I went round. It took me a day longer and I still have my knees.",
        "I carry letters. Nobody pays me until they arrive, so I do not hurry on the downhills.",
        "I was born in a town that is not there any more. It makes you look carefully at the ones that are.",
        "I mend roofs. You can tell everything about a place from its roofs.",
        "Three days since I spoke to anyone. Forgive me if I go on.",
        "I am walking to the sea. I have heard it described both ways.",
        "Good boots, those. The stone here eats them.",
    ]);
    let mut out = vec![open.to_string()];
    for (s, (n, hint)) in near.iter().take(2) {
        let (dx, dz) = (s.x - x, s.z - z);
        let d = paces(dx, dz);
        out.push(format!("About {d} paces {} of here you will come to {n}. {hint}", bearing(dx, dz)));
    }
    out.push(g.pick(&["If the sun is no use to you, remember that noon shadows point north.", "When birds go round and round, something has died under them. Or is about to.", "Follow the herds at dusk and they will take you to water.", "If the grazers all lift their heads at once, look where they are looking.", "Rain comes on the wind. Look upwind and you will know in good time.", "Rivers only do one thing, but they are very reliable about it.", "Mist in the morning means water underneath.", "Lightning likes the tallest thing about. Try not to be it.", "Anything round will roll, if the hill is steep enough. I have done some damage that way."]).to_string());
    out
}

fn letter(g: &mut Rng) -> String {
    let n = syll(g); let m = syll(g);
    match g.n(8) {
        0 => format!("{n}, the well is lower again. If you are coming, come before the heat. {m}"),
        1 => format!("Dear {n}, the roof held. I take back what I said about your brother. {m}"),
        2 => format!("{n}: owed, two sacks and a day's work. Paid, one sack. I am not worried. I am only writing it down."),
        3 => format!("{n}, they have closed the upper road. Go by the shrine and keep left of the scar."),
        4 => format!("To whoever finds this: I went on ahead. If you see {n}, say I waited until the fire was out."),
        5 => format!("Dear {n}, your sister has the blue room now. We kept your chair."),
        6 => format!("{n}, I have found another of those things, with the sides. It was warm. I have put it back."),
        _ => format!("{n}, nothing to report. The lambs are well. It rained. I thought you would like to know it is all still here. {m}"),
    }
}
/// Something written down and left in a house, by someone living through the town's story.
pub fn note(s: &Story, shut: bool, lived: bool, g: &mut Rng) -> String {
    if shut { return format!("They are bricking the door in the morning. We are not sick. I have told them we are not sick. {}", syll(g)); }
    if !lived { if let Some((y, _)) = s.events.last() { return match g.n(4) { 0 => format!("Year {y}. We have taken the beds and the good pans. The table would not go through the door. It never would. He built it in here."), 1 => format!("{}, if you come back and we are gone: we are only at {}'s, two valleys over. The key is where it always was.", syll(g), syll(g)), 2 => "Accounts. The last nine pages are blank, and then there is a drawing of a dog.".into(), _ => format!("Whoever has this house after us: the third stair is loose, and the chimney draws best with the door open. Be happy in it. Year {y}.") }; } }
    let (_, who, goods) = s.trade.words(); match g.n(5) { 0 => format!("A ledger, neatly kept. {} in, coin out. Someone has added the same column three times and got three answers.", cap(goods)), 1 => format!("Rules of the guild of {who}. One: nobody works on the founder's day. Two: nobody asks {} about the boat.", syll(g)), 2 => letter(g), 3 => format!("A child's writing. My town is {}. It is {} years old. I am seven.", s.town, s.now - s.born), _ => if let Some(y) = s.when(Event::Fire) { format!("Grandfather's list of what was lost in {y}. Four looms. The cat, who came back. All the books but one, which was this one.") } else { "A list. Nails. Lamp oil. Something nice for tomorrow.".into() } }
}
pub fn tomb(s: &Story, g: &mut Rng) -> String { format!("{} of {}, who came here in {} with {}, and said: here will do. {}", s.hero, s.town, s.born, g.pick(&["two carts and a sick ox", "eleven others, and buried four of them the first winter", "nothing but a rope", "a map of somewhere else"]), g.pick(&["Take what is on the stone. It was found, not made, and it was never ours.", "What you see was lent to us by whoever had the hill before.", "If you got this far you have the kind of mind we were always short of."])) }
pub fn stars(s: &Story, g: &mut Rng) -> String { let y = s.born + ((s.now - s.born) as f32 * g.r(0.4, 0.9)) as i32; format!("Year {y}. Clear. The {} rose an hour late, or we are an hour early. {} says the sky does not make mistakes. I have written to {} to ask whether theirs is late too.", g.pick(&["Plough", "Kettle", "Two Dogs", "Weaver", "Low Lamp", "Long Bridge"]), syll(g), syll(g)) }
pub fn prayer(s: &Story, g: &mut Rng) -> String { format!("{} Leave something if you can. Take something if you need it.", match s.events.iter().rev().find(|e| matches!(e.1, Event::Fire | Event::Flood | Event::Plague | Event::Quake | Event::Siege)) { Some((y, Event::Fire)) => format!("In thanks for rain, year {y}, which came a day late."), Some((y, Event::Flood)) => format!("The water stopped at this step in {y}. We put the shrine where it stopped."), Some((y, Event::Plague)) => format!("For those of {y}, who were not visited."), Some((y, Event::Quake)) => format!("This stood, in {y}, when nothing else did."), Some((y, _)) => format!("Sworn here in {y}: that we would not do that again."), None => (*g.pick(&["The spring was here first.", "Drink. It is why we stopped here."])).to_string() }) }
/// About the people who were here before the town, or on its edge.
pub fn before(s: &Story, g: &mut Rng) -> String { let y = s.born - 40 - g.n(400) as i32; match g.n(4) { 0 => format!("A date over the door, {y}. That is before there was a {}.", s.town), 1 => format!("Boundary of {}. The name has been cut out and {} put in.", syll(g), s.town), 2 => format!("{} built this, {y}, and {} years later somebody else built on it, and here we are.", syll(g), 30 + g.n(90)), _ => "The stone is worn in the middle, by people going in and out. Four hundred years, a mason would say.".into() } }

/// Something to carry, someone to carry it to, and what they will say. The place is real and the direction is true.
pub fn errand(w: &mut World, i: i32, j: i32, seed: u32, turn: usize) -> Option<String> {
    let mut g = Rng::new(seed ^ 0xE44A);
    let here = w.site(i, j);
    let mut all = vec![];
    for a in -4i32..=4 { for b in -4i32..=4 { let d = a.abs().max(b.abs()); if d < 2 { continue; } let s = w.site(i + a, j + b); if let Some(p) = place(w, i + a, j + b) { if p.0.len() < 60 { all.push((i + a, j + b, s, p.0)); } } } }
    if all.is_empty() { return None; }
    let k = (g.n(all.len()) + turn * all.len() / 2) % all.len(); // two offers point different ways
    let (ti, tj, s, name) = &all[k];
    let (dx, dz) = (s.x - here.x, s.z - here.z);
    let what = { let n = *g.pick(&["a jar", "a parcel", "a small box", "a crate", "half a sack", "a bundle", "a sealed letter", "a tin", "a basket"]); format!("{n} of {}", g.pick(&["seed corn", "lamp glass", "medicine", "salt", "pears", "old coins, for melting", "candles", "blue dye", "nails", "honey", "rennet", "letters", "chisels", "somebody's good plates"])).replace("letter of", "letter about") };
    let who = format!("{} {}", syll(&mut g), g.pick(&["the surveyor", "the elder", "the younger", "the midwife", "the smith", "who keeps bees", "the glazier", "who was a sailor", "the carrier", "the baker", "the mason", "the widow"]));
    let thanks: String = g.pick(&["At last. I had almost learned to do without it.", "You carried it all that way? Sit down. Sit down.", "Oh, thank goodness. That is the winter sorted, then.", "It is for my mother. She will ask what you looked like, so stand still a moment.", "I sent for this in the spring.", "Not even dented. The last one came in two halves and an apology."]).to_string();
    let d = paces(dx, dz); let dir = bearing(dx, dz);
    Some(format!("{{\"i\":{ti},\"j\":{tj},\"what\":{},\"who\":{},\"ask\":{},\"note\":{},\"thanks\":{}}}", q(&what), q(&who), q(&format!("{}, for {who}. They are waiting by {name}, about {d} paces {dir}.", cap(&what))), q(&format!("{} for {who}, by {name}, {dir}", cap(&what))), q(&thanks)))
}
/// Text as the page's JSON wants it.
pub fn q(s: &str) -> String { format!("\"{}\"", s.replace('"', "'")) }
pub fn cap(s: &str) -> String { s[..1].to_uppercase() + &s[1..] }

