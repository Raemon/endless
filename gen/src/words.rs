//! Names, inscriptions, letters and tales.
use crate::noise::{hash, Rng};
use crate::monument;
use crate::world::{Kind, Region, Site, World, CELL};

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

pub fn bearing(dx: f64, dz: f64) -> &'static str {
    const D: [&str; 8] = ["east", "south-east", "south", "south-west", "west", "north-west", "north", "north-east"];
    D[((dz.atan2(dx) / std::f64::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize]
}

pub const MARK: [&str; 9] = ["the stair", "the ring", "the old tree", "the held island", "the sleeper", "the lighthouse", "the chair", "the bell", "the ribs"];

/// What someone would call a place, and one true thing about it.
pub fn place(s: &Site) -> Option<(String, String)> {
    let (k, sub) = (s.kind, s.sub);
    if k == Kind::Landmark && sub >= 9 { return Some(monument::describe(&monument::plan(s.seed))); }
    let (a, b) = match k {
        Kind::Landmark => (MARK[sub], ["It goes up and then it stops. Something is kept at the top.", "It frames whatever you walk towards.", "There are shelves of fungus all the way up. They hold a person.", "Someone has tied stepping stones to it.", "It is not dead. Stand in front of it and be polite.", "Nobody keeps it, but it will still show you something if you ask.", "Whoever it belongs to left their books beside it.", "It carries for miles. Everything with ears will look up.", "Walk the whole length of it, inside."][sub]),
        Kind::Doors => ("some doors", "Each one has a different sky in it. Look before you go through."),
        Kind::Gifts => ("a row of plinths", "Take one thing. Think about what you would rather not carry."),
        Kind::Figure => ("some broken lines in the air", "They are not broken. You are standing in the wrong place."),
        Kind::Riddle => ("three arches", "They do not all tell the truth, but they are fair about it."),
        Kind::Chimes => ("stones that ring", "The wind plays them. The tune they want is cut into the slab."),
        Kind::Odd => ("a crowd of little figures", "One of them is not like the rest."),
        Kind::Map => ("a table with the land on it", "Whoever made it buried something and marked the spot."),
        Kind::Sundial => ("a needle with a ring of slabs", "It wants a certain hour. You could sit and wait for it."),
        Kind::Hum => ("something buried and humming", "You will hear it before you see it."),
        Kind::Geyser => ("steam", "Stand on a vent and count. It throws harder than you would think."),
        Kind::Works => ("an old waterworks", "One of the channels still runs a wheel, if the gates are set right."),
        Kind::Ruin => (["a roofless house", "walls, mostly down", "what is left of a tower", "an abandoned farm"][sub % 4], ["Built from the hill it stands on, and going back to it.", "Somebody chose this spot for the view, or the well.", "The door faces away from the weather."][(s.seed >> 7) as usize % 3]),
        _ => return None,
    };
    Some((a.into(), b.into()))
}

/// A tale that ends in a true direction to a real place nearby.
pub fn tale(w: &mut World, i: i32, j: i32, x: f64, z: f64, g: &mut Rng) -> Vec<String> {
    let mut near = vec![];
    for a in -2..=2 { for b in -2..=2 { if (a, b) != (0, 0) { let s = w.site(i + a, j + b); if let Some(p) = place(&s) { near.push((s, p)); } } } }
    g.shuffle(&mut near);
    let open = *g.pick(&[
        "Sit if you like. The fire does not mind which side of it you are on.",
        "You are the second one today. The first was also you, I think, but going faster.",
        "I used to be in a hurry. I left it on a fence post somewhere and never went back for it.",
        "I am drawing a map of everywhere I have not been. It is going very well.",
        "I have walked nine years in a straight line. Yesterday I found my own hat.",
        "I was a surveyor. Then the hills started answering, so I stopped writing them down.",
        "I only came out to post a letter.",
        "People ask what is at the end. I tell them soup.",
    ]);
    let mut out = vec![open.to_string()];
    for (s, (n, hint)) in near.iter().take(2) {
        let (dx, dz) = (s.x - x, s.z - z);
        let d = ((dx.hypot(dz) / 0.75 / 20.).round() * 20.) as i32;
        out.push(format!("About {d} paces {} of here you will come to {n}. {hint}", bearing(dx, dz)));
    }
    out.push(g.pick(&["If the sun is no use to you, remember that noon shadows point north.", "When birds go round and round, something has died under them. Or is about to.", "Follow the herds at dusk and they will take you to water.", "If the grazers all lift their heads at once, look where they are looking.", "Rain comes on the wind. Look upwind and you will know in good time.", "Rivers only do one thing, but they are very reliable about it.", "Mist in the morning means water underneath.", "Lightning likes the tallest thing about. Try not to be it.", "Anything round will roll, if the hill is steep enough. I have done some damage that way."]).to_string());
    out
}

pub fn letter(g: &mut Rng) -> String {
    let n = syll(g);
    match g.n(12) {
        0 => format!("Dear {n}, I have moved the hill as you asked. Please check that it is the right one."),
        1 => format!("{n}, the lake was delivered on Tuesday. There were fish in it that we did not order. We are keeping them."),
        2 => format!("To whoever opens this: the weather on the other side is better. The company is better on this one. {n}"),
        3 => format!("Dear {n}, you were right about the moon. I owe you a sandwich."),
        4 => format!("{n}, stop writing to me. I live next door. Come round."),
        5 => format!("Notice: the horizon will be closed for repairs. Please walk towards it as usual. By order, {n}."),
        6 => format!("Dear {n}, I counted the trees again and there is one more than yesterday. It says it is a cousin."),
        7 => format!("{n}, I waited here until the shadow reached my boots, then until it reached my hat. Then I had lunch."),
        8 => format!("I have hidden it where the birds turn. Do not tell {n}."),
        9 => format!("Dear {n}, thank you for the stairs. We do not have an upstairs, but we are very pleased with them."),
        10 => format!("{n}: left at the big one, right at the other big one. You cannot miss it. I have missed it twice."),
        _ => format!("Dear {n}, nothing happened today. It was wonderful. I will tell you all about it."),
    }
}
/// Something to carry, someone to carry it to, and what they will say. The place is real and the direction is true.
pub fn errand(w: &mut World, i: i32, j: i32, seed: u32, turn: usize) -> Option<String> {
    let mut g = Rng::new(seed ^ 0xE44A);
    let here = w.site(i, j);
    let mut all = vec![];
    for a in -4i32..=4 { for b in -4i32..=4 { let d = a.abs().max(b.abs()); if d < 2 { continue; } let s = w.site(i + a, j + b); if s.kind == Kind::Riddle { continue; } if let Some(p) = place(&s) { if p.0.len() < 60 { all.push((i + a, j + b, s, p.0)); } } } }
    if all.is_empty() { return None; }
    let k = (g.n(all.len()) + turn * all.len() / 2) % all.len(); // two offers point different ways
    let (ti, tj, s, name) = &all[k];
    let (dx, dz) = (s.x - here.x, s.z - here.z);
    let what = { let of = g.yes(0.6); let n = *g.pick(&["a jar", "a parcel", "a small box", "a crate", "half a sack", "an envelope", "a hatbox", "a bottle", "a tin", "a basket"]); if of { format!("{n} of {}", g.pick(&["last Tuesday", "very good echoes", "spare corners", "somebody's patience", "unripe thunder", "borrowed buttons", "north", "quiet", "second thoughts", "tomorrow's bread", "the smell of rain", "lost gloves", "the sea, folded", "old applause", "unfinished knots", "warm stones"])) } else { format!("{n} that {}", g.pick(&["is humming", "keeps getting lighter", "must not be told where it is going", "has been here before", "is slightly warm", "smells of oranges", "rattles when you lie", "wants to be carried the right way up", "belongs to nobody", "is bigger on Sundays"])) } };
    let who = format!("{} {}", syll(&mut g), g.pick(&["the surveyor", "the elder", "the other one", "of the late post", "who counts", "the undecided", "the tuner", "who was a sailor", "the third", "the baker", "who mends hills", "the brief"]));
    let thanks = match g.n(8) { 0 => "At last. I had almost learned to do without it.".into(), 1 => format!("{}! And you carried it all that way? I only asked for the box.", cap(&what)), 2 => "Put it down anywhere. No, not there.".into(), 3 => "Oh, it is not for me. But I know who it is for.".into(), 4 => "I sent this. I wondered where it would end up.".into(), 5 => "You are exactly as late as I hoped.".into(), 6 => "Wonderful. Now I can go home. After this one other thing.".into(), _ => "I shall not open it. It is enough to know it came.".into() };
    let d = ((dx.hypot(dz) / 0.75 / 20.).round() * 20.) as i32; let dir = bearing(dx, dz);
    let q = |s: &str| format!("\"{}\"", s.replace('"', "'"));
    Some(format!("{{\"i\":{ti},\"j\":{tj},\"what\":{},\"who\":{},\"ask\":{},\"note\":{},\"thanks\":{}}}", q(&what), q(&who), q(&format!("{}, for {who}. They are waiting by {name}, about {d} paces {dir}.", cap(&what))), q(&format!("{} for {who}, by {name}, {dir}", cap(&what))), q(&thanks)))
}
fn cap(s: &str) -> String { s[..1].to_uppercase() + &s[1..] }

pub fn bench(g: &mut Rng) -> &'static str {
    g.pick(&["In memory of an afternoon.", "Sit here until you have changed your mind.", "She always said there was a view. There is.", "Reserved for the wind, but it is hardly ever in.", "For anyone who has come far enough.", "He preferred the other bench.", "Donated by the hill.", "This seat is facing the right way."])
}
pub fn sleeper(g: &mut Rng) -> &'static str {
    g.pick(&["Oh. It is only you. Good.", "Is it still the same hill?", "I was dreaming you. Keep going, I want to see how it ends.", "You are very quick. Everything is, lately.", "I will be up in a minute. I said that before there were trees.", "Do not worry about being late. I have checked."])
}
/// Gaze text for a site's own title: name, then what a longer look shows.
pub fn cell_of(x: f64) -> i32 { (x / CELL).round() as i32 }
