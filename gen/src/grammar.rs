//! Reads `world.grammar`, and makes its choices. The file says how to read it.
use crate::noise::{chance, hash, named, Rng};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;

/// Every tag is one bit.
pub type Tags = u128;
/// How a word is used: how many numbers follow it, and whether it then holds something else.
#[derive(Clone, Copy, PartialEq)]
pub enum Use { Split, Op(usize), Word(usize) }

pub enum Term { Rule(usize), Nothing, Group(Vec<Term>), /** one of several, chosen on the spot */ Either(usize), Split(&'static str, Vec<Part>), Op(&'static str, Vec<Num>, Box<Term>), Word(&'static str, Vec<Num>), Paint(usize), Tag(Tags) }
/// A piece of a split: a fixed size, or a share of what is left.
pub struct Part { pub size: Num, pub share: bool, pub body: Vec<Term> }
#[derive(Clone, Copy)]
pub enum Amount { Fixed(f32), Range(usize), Rule(usize) }
/// What a number written with % is a part of: the side of the space it is used along, or one that is named.
#[derive(Clone, Copy, PartialEq)]
pub enum Whole { No, Along, Of(usize) }
#[derive(Clone, Copy)]
pub struct Num { pub amount: Amount, pub part: Whole }

enum Cond { Tag(Tags, bool), Measure(usize, bool, f32) }
enum Body { Terms(Vec<Term>), Value(Num), Name(String) }
struct Alt { weight: f32, /** with a condition and no weight: whenever it fits, it is taken */ must: bool, conds: Vec<Cond>, body: Body, key: u32 }
struct Rule { name: String, line: usize, by: Option<usize>, /** goes by the weights in the file, whoever is building */ plain: bool, alts: Vec<usize>, valued: bool }
struct Level { name: String, bend: f32, leave: f32 }

pub struct Grammar { rules: Vec<Rule>, alts: Vec<Alt>, ranges: Vec<(f32, f32, u32)>, names: HashMap<String, usize>, tags: HashMap<String, Tags>, levels: Vec<Level> }

/// The words the file may use that are not rules in it, and the tags the generator sets.
pub struct Vocabulary { pub uses: &'static [(&'static str, Use)], pub paints: &'static [&'static str], pub tags: &'static [&'static str] }

/// 0..1, from a seed and a key.
fn lean(seed: u32, key: u32) -> f32 { chance(seed, key as i32, 17, 601) }

/// The grammar everything is built from.
pub fn world() -> &'static Grammar {
    static G: OnceLock<Grammar> = OnceLock::new();
    G.get_or_init(|| Grammar::parse(include_str!("world.grammar"), &crate::grow::VOCABULARY).unwrap_or_else(|e| panic!("{e}")))
}

// ---- reading

struct Token { text: String, line: usize }

fn tokens(line: &str, n: usize) -> Result<Vec<Token>, String> {
    let c: Vec<char> = line.chars().collect();
    let (mut v, mut i) = (vec![], 0);
    while i < c.len() {
        if c[i].is_whitespace() { i += 1; continue; }
        if c[i] == '#' { break; }
        let from = i;
        let digit = |k: usize| c.get(k).map_or(false, |x| x.is_ascii_digit());
        if digit(i) || (c[i] == '.' && digit(i + 1)) || (c[i] == '-' && (digit(i + 1) || c.get(i + 1) == Some(&'.') && digit(i + 2))) {
            i += 1;
            while digit(i) || (c.get(i) == Some(&'.') && digit(i + 1) && !c[from..i].contains(&'.')) { i += 1; }
        } else if c[i].is_ascii_lowercase() {
            while c.get(i).map_or(false, |x| x.is_ascii_alphanumeric() || *x == '_') { i += 1; }
        } else if c[i] == '.' && c.get(i + 1) == Some(&'.') { i += 2; }
        else if "{},|:=?!<>~*@+-%".contains(c[i]) { i += 1; }
        else { return Err(format!("line {n}: I cannot read '{}'", c[i])); }
        v.push(Token { text: c[from..i].iter().collect(), line: n });
    }
    Ok(v)
}

struct Reader<'a> { t: Vec<Token>, i: usize, g: &'a mut Grammar, v: &'a Vocabulary, rule: String }

const MEASURES: [&str; 3] = ["wide", "high", "deep"];

impl Reader<'_> {
    fn peek(&self) -> &str { self.t.get(self.i).map_or("", |t| &t.text) }
    fn next(&mut self) -> String { self.i += 1; self.t.get(self.i - 1).map_or(String::new(), |t| t.text.clone()) }
    fn eat(&mut self, s: &str) -> bool { if self.peek() == s { self.i += 1; true } else { false } }
    fn wrong<T>(&self, what: &str) -> Result<T, String> {
        let line = self.t.get(self.i).or(self.t.last()).map_or(0, |t| t.line);
        Err(format!("line {line}, in '{}': {what}", self.rule))
    }
    fn number(&mut self) -> Result<f32, String> {
        match self.peek().parse::<f32>() { Ok(x) => { self.i += 1; Ok(x) } _ => self.wrong(&format!("expected a number, found '{}'", self.peek())) }
    }
    fn is_number(&self) -> bool { self.peek().parse::<f32>().is_ok() }

    fn num(&mut self) -> Result<Num, String> {
        let amount = if self.is_number() {
            let a = self.number()?;
            if self.eat("..") {
                let b = self.number()?;
                if b < a { return self.wrong(&format!("{a}..{b} runs backwards")); }
                let key = named(&format!("{}{}", self.rule, self.g.ranges.len()));
                self.g.ranges.push((a, b, key));
                Amount::Range(self.g.ranges.len() - 1)
            } else { Amount::Fixed(a) }
        } else {
            let w = self.next();
            match self.g.names.get(&w) {
                Some(&r) if self.g.rules[r].valued => Amount::Rule(r),
                Some(_) => { self.i -= 1; return self.wrong(&format!("'{w}' is made with ':', so it is not a number")); }
                None => { self.i -= 1; if self.v.uses.iter().any(|u| u.0 == w) { return self.wrong(&format!("expected a number, found '{w}'")); } return self.unknown(&w, "number"); }
            }
        };
        if !self.eat("%") { return Ok(Num { amount, part: Whole::No }); }
        if !self.eat("of") { return Ok(Num { amount, part: Whole::Along }); }
        let w = self.next(); match MEASURES.iter().position(|m| *m == w) { Some(k) => Ok(Num { amount, part: Whole::Of(k) }), None => { self.i -= 1; self.wrong("after '% of' comes wide, high or deep") } }
    }
    fn unknown<T>(&self, w: &str, what: &str) -> Result<T, String> {
        if w.is_empty() { return self.wrong(&format!("the line ends where a {what} should be")); }
        let far = |a: &str| -> usize { // edits between two words
            let b: Vec<char> = w.chars().collect(); let mut row: Vec<usize> = (0..=b.len()).collect();
            for (i, x) in a.chars().enumerate() { let mut last = row[0]; row[0] = i + 1; for j in 0..b.len() { let q = row[j + 1]; row[j + 1] = (q + 1).min(row[j] + 1).min(last + (x != b[j]) as usize); last = q; } }
            row[b.len()]
        };
        let known = self.g.names.keys().map(|s| s.as_str()).chain(self.v.uses.iter().map(|u| u.0));
        let best = known.map(|k| (far(k), k)).min();
        self.wrong(&match best { Some((d, k)) if d < 3 => format!("I do not know '{w}'. Did you mean '{k}'?"), _ => format!("I do not know '{w}'. A {what} belongs here") })
    }
    fn tag(&mut self) -> Result<Tags, String> {
        let w = self.next();
        if !w.starts_with(|c: char| c.is_ascii_lowercase()) { return self.wrong("expected the name of a tag"); }
        let n = self.g.tags.len();
        if n >= 128 && !self.g.tags.contains_key(&w) { return self.wrong("there are more than 128 tags"); }
        Ok(*self.g.tags.entry(w).or_insert(1 << n.min(127)))
    }
    fn conds(&mut self) -> Result<Vec<Cond>, String> {
        let mut v = vec![];
        while self.eat("?") {
            if let Some(m) = MEASURES.iter().position(|m| *m == self.peek()).filter(|_| matches!(self.t.get(self.i + 1).map(|t| t.text.as_str()), Some("<" | ">"))) {
                self.i += 1; let more = self.next() == ">"; let x = self.number()?; v.push(Cond::Measure(m, more, x));
            } else { let want = !self.eat("!"); let t = self.tag()?; v.push(Cond::Tag(t, want)); }
        }
        Ok(v)
    }
    fn terms(&mut self, ends: &[&str]) -> Result<Vec<Term>, String> {
        let mut v = vec![];
        while !ends.contains(&self.peek()) {
            if self.i >= self.t.len() { return self.wrong("a '{' is never closed"); }
            v.push(self.term()?);
        }
        Ok(v)
    }
    fn term(&mut self) -> Result<Term, String> {
        let w = self.next();
        match w.as_str() {
            "-" => return Ok(Term::Nothing),
            "{" => {
                let mut alts = vec![self.alt(false, "}")?]; while self.eat("|") { alts.push(self.alt(false, "}")?); }
                self.i += 1; let line = self.t[self.i - 1].line;
                if alts.len() == 1 && self.g.alts[alts[0]].conds.is_empty() { if let Body::Terms(t) = std::mem::replace(&mut self.g.alts[alts[0]].body, Body::Terms(vec![])) { return Ok(Term::Group(t)); } }
                self.g.rules.push(Rule { name: self.rule.clone(), line, by: None, plain: false, alts, valued: false }); return Ok(Term::Either(self.g.rules.len() - 1));
            }
            "@" => { let p = self.next(); return match self.v.paints.iter().position(|q| *q == p) { Some(k) => Ok(Term::Paint(k)), None => { self.i -= 1; self.wrong(&format!("'{p}' is not something to build with. There are: {}", self.v.paints.join(", "))) } }; }
            "+" => return Ok(Term::Tag(self.tag()?)),
            _ => {}
        }
        if let Some(&r) = self.g.names.get(&w) {
            if self.g.rules[r].valued { self.i -= 1; return self.wrong(&format!("'{w}' is a number, and a piece belongs here")); }
            return Ok(Term::Rule(r));
        }
        let Some(&(word, how)) = self.v.uses.iter().find(|u| u.0 == w) else { self.i -= 1; return self.unknown(&w, "piece"); };
        Ok(match how {
            Use::Split => {
                if !self.eat("{") { return self.wrong(&format!("'{word}' needs a list in {{ }}")); }
                let mut parts = vec![];
                loop {
                    let share = self.eat("~");
                    let size = if share && !self.is_number() { Num { amount: Amount::Fixed(1.), part: Whole::No } } else { self.num()? };
                    let body = self.terms(&[",", "}"])?;
                    parts.push(Part { size, share, body });
                    if self.next() == "}" { break; }
                }
                Term::Split(word, parts)
            }
            Use::Op(n) => {
                let args = (0..n).map(|_| self.num()).collect::<Result<_, _>>()?;
                if ["", ",", "}", "|"].contains(&self.peek()) { return self.wrong(&format!("'{word}' needs something to work on")); }
                // `out 0.1 @wood block`: what it is made of goes with the piece it is written before
                let mut inner = vec![]; loop { let t = self.term()?; let done = !matches!(t, Term::Paint(_) | Term::Tag(_)); inner.push(t); if done { break; } }
                Term::Op(word, args, Box::new(if inner.len() == 1 { inner.pop().unwrap() } else { Term::Group(inner) }))
            }
            Use::Word(n) => Term::Word(word, (0..n).map(|_| self.num()).collect::<Result<_, _>>()?),
        })
    }
    /// One way a rule may go, up to the next `|` or the end. Gives its number.
    fn alt(&mut self, valued: bool, end: &str) -> Result<usize, String> {
        let from = self.i;
        let mut weight = 1.;
        let weighed = self.is_number() && if valued { self.t.get(self.i + 1).map_or(false, |t| t.text == "*") } else { true };
        if weighed { weight = self.number()?; self.eat("*"); if weight < 0. { return self.wrong("a weight cannot be less than nothing"); } }
        let after = self.i;
        let conds = self.conds()?;
        let body = if !valued { Body::Terms(self.terms(&["|", end])?) }
            else if self.is_number() || self.g.names.get(self.peek()).map_or(false, |r| self.g.rules[*r].valued) { Body::Value(self.num()?) }
            else { let w = self.next(); if !w.starts_with(|c: char| c.is_ascii_lowercase()) { self.i -= 1; return self.wrong("expected a number or a word"); } Body::Name(w) };
        if !["|", end].contains(&self.peek()) { return self.wrong(&format!("I did not expect '{}' here", self.peek())); }
        if from == self.i { return self.wrong("there is nothing between two '|'. Write '-' for nothing"); }
        // known by what it says, so that adding another beside it changes no other choice
        let key = self.t[after..self.i].iter().fold(named(&self.rule), |h, t| h.rotate_left(5) ^ named(&t.text));
        self.g.alts.push(Alt { weight, must: !weighed && !conds.is_empty(), conds, body, key });
        Ok(self.g.alts.len() - 1)
    }
}

impl Grammar {
    pub fn parse(text: &str, v: &Vocabulary) -> Result<Grammar, String> {
        let mut g = Grammar { rules: vec![], alts: vec![], ranges: vec![], names: HashMap::new(), tags: HashMap::new(), levels: vec![] };
        // a rule runs on over the lines that are set in
        let mut rules: Vec<Vec<Token>> = vec![];
        for (n, line) in text.lines().enumerate() {
            let t = tokens(line, n + 1)?; if t.is_empty() { continue; }
            if line.starts_with(char::is_whitespace) { match rules.last_mut() { Some(r) => r.extend(t), None => return Err(format!("line {}: this is set in, but there is no rule above it", n + 1)) } } else { rules.push(t); }
        }
        let mut bodies = vec![];
        for mut t in rules {
            let line = t[0].line; let say = |s: String| Err(format!("line {line}: {s}"));
            let word = |i: usize| t.get(i).map_or("", |t: &Token| t.text.as_str());
            if word(0) == "level" {
                let n = |i: usize| word(i).parse::<f32>().map_err(|_| format!("line {line}: a level is written 'level name bend leave', with two numbers"));
                g.levels.push(Level { name: word(1).into(), bend: n(2)?, leave: n(3)? }); continue;
            }
            let name = word(0).to_string();
            if !name.starts_with(|c: char| c.is_ascii_lowercase()) { return say(format!("a rule starts with its name, not '{name}'")); }
            let mut at = 1; let mut by = None; let plain = word(1) == "by" && word(2) == "nobody";
            if plain { at = 3; } else if word(1) == "by" { by = g.levels.iter().position(|l| l.name == word(2)); if by.is_none() { return say(format!("there is no level '{}'", word(2))); } at = 3; }
            let valued = match word(at) { ":" => false, "=" => true, w => return say(format!("after '{name}' I expected ':' or '=', and found '{w}'")) };
            if v.uses.iter().any(|u| u.0 == name) { return say(format!("'{name}' already means something")); }
            if let Some(&old) = g.names.get(&name) { return say(format!("'{name}' was already made at line {}", g.rules[old].line)); }
            g.names.insert(name.clone(), g.rules.len()); g.rules.push(Rule { name, line, by, plain, alts: vec![], valued });
            bodies.push(t.split_off(at + 1));
        }
        if g.levels.is_empty() { return Err("there are no levels".into()); }
        for w in v.tags { let n = g.tags.len(); g.tags.insert(w.to_string(), 1 << n); }
        for (i, t) in bodies.into_iter().enumerate() {
            let (rule, valued) = (g.rules[i].name.clone(), g.rules[i].valued);
            let mut r = Reader { t, i: 0, g: &mut g, v, rule };
            let mut alts = vec![r.alt(valued, "")?]; while r.eat("|") { alts.push(r.alt(valued, "")?); }
            g.rules[i].alts = alts;
        }
        g.check(v)?;
        Ok(g)
    }
    /// A condition nothing can ever meet is a slip of the pen.
    fn check(&self, v: &Vocabulary) -> Result<(), String> {
        let mut set: Tags = v.tags.iter().map(|t| self.tags[*t]).sum();
        fn find(t: &[Term], set: &mut Tags) { for t in t { match t { Term::Tag(b) => *set |= b, Term::Group(v) => find(v, set), Term::Split(_, p) => p.iter().for_each(|p| find(&p.body, set)), Term::Op(_, _, t) => find(std::slice::from_ref(t), set), _ => {} } } }
        for a in &self.alts { match &a.body { Body::Terms(t) => find(t, &mut set), Body::Name(w) => set |= self.tag(w), // a word a rule answers with is a tag too, if anyone asks for it
            _ => {} } }
        for r in &self.rules { for a in r.alts.iter().map(|i| &self.alts[*i]) { for c in &a.conds { if let Cond::Tag(t, _) = c { if set & t == 0 {
            let name = self.tags.iter().find(|q| q.1 == t).unwrap().0; return Err(format!("line {}, in '{}': nothing ever sets the tag '{name}'", r.line, r.name)); } } } } }
        Ok(())
    }

    /// The bit for a tag; none if the file never asks about it.
    pub fn tag(&self, name: &str) -> Tags { self.tags.get(name).copied().unwrap_or(0) }
    pub fn rule(&self, name: &str) -> usize { *self.names.get(name).unwrap_or_else(|| panic!("world.grammar has no rule '{name}'")) }
    pub fn name(&self, rule: usize) -> &str { &self.rules[rule].name }
    pub fn size(&self) -> (usize, usize) { (self.rules.len(), self.alts.len()) }
}

// ---- choosing

/// The leaning of someone who builds. Each level it passes through (world, people, town, building) bends every choice in the file and
/// narrows every range, from a seed of its own, so a people has its own way with every rule, those not yet written included.
#[derive(Clone)]
pub struct Custom { g: &'static Grammar, levels: Vec<Leaning>, pub tags: Tags }
#[derive(Clone)]
struct Leaning { seed: u32, weights: Rc<Vec<f32>>, ranges: Rc<Vec<(f32, f32)>> }

impl Custom {
    pub fn new(g: &'static Grammar) -> Custom { Custom { g, levels: vec![], tags: 0 } }
    /// Of a people in one place: `who` is 1 and up for the peoples of the world, 99 for the Makers.
    pub fn of(world: u32, who: i32, place: u32) -> Custom { Custom::new(self::world()).bent(hash(world, 0, 7, 504)).bent(hash(world, who, 7, 504)).bent(place) }
    /// This leaning, bent once more by the next level down.
    pub fn bent(&self, seed: u32) -> Custom {
        let l = &self.g.levels[self.levels.len()]; let last = self.levels.last();
        let weights = self.g.alts.iter().enumerate().map(|(i, a)| last.map_or(a.weight, |q| q.weights[i]) * ((lean(seed, a.key) * 2. - 1.) * l.bend).exp()).collect();
        let ranges = self.g.ranges.iter().enumerate().map(|(i, r)| { let (a, b) = last.map_or((r.0, r.1), |q| q.ranges[i]); let w = (b - a) * l.leave; let from = a + (b - a - w) * lean(seed, r.2); (from, from + w) }).collect();
        let mut h = self.clone(); h.levels.push(Leaning { seed, weights: Rc::new(weights), ranges: Rc::new(ranges) }); h
    }
    /// Every word a rule may answer with, whatever the conditions. For the tests, and for trying the others when one will not fit.
    pub fn words(&self, rule: &str) -> Vec<&'static str> { self.g.rules[self.g.rule(rule)].alts.iter().filter_map(|a| match &self.g.alts[*a].body { Body::Name(w) => Some(w.as_str()), _ => None }).collect() }
    pub fn also(&self, tag: &str) -> Custom { let mut h = self.clone(); h.tags |= self.g.tag(tag); h }

    /// Which way a rule goes. A rule that is settled `by` a level goes the same way every time within it, at each depth of nesting.
    fn choose(&self, rule: usize, tags: Tags, size: [f32; 3], deep: u32, g: &mut Rng) -> Option<usize> {
        let r = &self.g.rules[rule]; let level = r.by.unwrap_or(usize::MAX).min(self.levels.len() - 1); let bent = &self.levels[level].weights; let w = |i: usize| if r.plain { self.g.alts[i].weight } else { bent[i] };
        let fits = |a: &Alt| a.conds.iter().all(|c| match *c { Cond::Tag(t, want) => (tags & t != 0) == want, Cond::Measure(m, more, x) => (size[m] > x) == more });
        let mut own; let g = if r.by.is_some() { own = Rng::new(hash(self.levels[level].seed, rule as i32, deep as i32, 602) ^ named(&r.name)); &mut own } else { g };
        let must = r.alts.iter().any(|i| self.g.alts[*i].must && fits(&self.g.alts[*i]));
        let all = r.alts.iter().copied().filter(|i| self.g.alts[*i].must == must && fits(&self.g.alts[*i])); let sum: f32 = all.clone().map(|i| w(i)).sum();
        let mut t = g.f() * sum; let mut last = None;
        for i in all { if w(i) > 0. { last = Some(i); t -= w(i); if t <= 0. { break; } } }
        last
    }
    pub fn terms(&self, rule: usize, tags: Tags, size: [f32; 3], deep: u32, g: &mut Rng) -> &'static [Term] {
        match self.choose(rule, tags, size, deep, g).map(|a| &self.g.alts[a].body) { Some(Body::Terms(t)) => t, _ => &[] }
    }
    /// A number, given how much the whole is.
    pub fn amount(&self, n: &Num, tags: Tags, size: [f32; 3], whole: f32, g: &mut Rng) -> f32 { self.sized(n, tags, size, whole, None, g) }
    fn sized(&self, n: &Num, tags: Tags, size: [f32; 3], whole: f32, by: Option<usize>, g: &mut Rng) -> f32 {
        let v = match n.amount {
            Amount::Fixed(x) => x,
            Amount::Range(i) => { let l = &self.levels[by.unwrap_or(usize::MAX).min(self.levels.len() - 1)]; let (a, b) = l.ranges[i]; a + (b - a) * if by.is_some() { lean(l.seed ^ 77, self.g.ranges[i].2) } else { g.f() } }
            Amount::Rule(r) => match self.choose(r, tags, size, 0, g).map(|a| &self.g.alts[a].body) { Some(Body::Value(n)) => return self.sized(n, tags, size, whole, self.g.rules[r].by.or(by), g), _ => 0. },
        };
        match n.part { Whole::No => v, Whole::Along => v * 0.01 * whole, Whole::Of(k) => v * 0.01 * size[k] }
    }
    pub fn number(&self, rule: &str, tags: Tags, g: &mut Rng) -> f32 { self.amount(&Num { amount: Amount::Rule(self.g.rule(rule)), part: Whole::No }, tags | self.tags, [0.; 3], 1., g) }
    /// A rule whose choices are plain words.
    pub fn word(&self, rule: &str, tags: Tags, g: &mut Rng) -> &'static str {
        match self.choose(self.g.rule(rule), tags | self.tags, [0.; 3], 0, g).map(|a| &self.g.alts[a].body) { Some(Body::Name(w)) => w, _ => "" }
    }
}
