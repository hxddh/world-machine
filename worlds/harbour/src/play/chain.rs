//! How a chain looks: every link of it acted out, one after another, and
//! the scene it comes to. What happens was decided before ([`crate::chain`]).

use super::*;
use crate::chain::{food, Chain, Deed, Link, ROOF};
use crate::script::{small_talk, talk};

const LIGHT: usize = 5;
const LEO: usize = 2;
/// Seconds after the last link before everyone breathes out.
const REST: f32 = 0.9;

/// `made` as it plays from `start`, with `board` standing in it. `turn`
/// decides who says what of all they might.
pub fn act_out(start: Stage, board: &[(usize, usize)], made: &Chain, turn: usize) -> Timeline {
    let mut act = Act {
        hand: Hand::new(start, 0),
        board: board.to_vec(),
        links: &made.links,
        beside: [0; 7],
        dancing: Vec::new(),
        resting: Vec::new(),
        has: None,
        cocked: false,
        up: false,
        turn,
    };
    for index in 0..made.links.len() {
        act.link(index);
    }
    if let ([only], None) = (&made.links[..], made.scene) {
        act.shrug(only.thing, only.from);
    }
    act.hand.now = act.hand.over() + 0.3;
    match made.scene {
        Some((scene, spot, _)) => act.climax(&crate::scenes()[scene], spot),
        None => act.hand.now += REST,
    }
    act.quiet();
    let end = act.hand.over();
    act.hand.made.finish(end + 0.3)
}

struct Act<'a> {
    hand: Hand,
    board: Vec<(usize, usize)>,
    links: &'a [Link],
    /// How many have stepped aside at each spot.
    beside: [u8; 7],
    dancing: Vec<Actor>,
    /// Who has made themselves comfortable with what.
    resting: Vec<(Actor, usize)>,
    /// Who has just caught what.
    has: Option<(Actor, usize)>,
    /// Someone has jumped on the seesaw already.
    cocked: bool,
    /// What goes up together went up with the link before.
    up: bool,
    turn: usize,
}

fn id(thing: usize) -> &'static str {
    THINGS[thing].id
}

fn middle(spot: usize) -> (f32, f32) {
    let at = Spot::of(spot);
    (at.x, at.y)
}

fn colour(name: &str) -> usize {
    let at = COLOURS.iter().position(|colour| *colour == name);
    at.expect("a colour there is")
}

impl Act<'_> {
    fn link(&mut self, index: usize) {
        let link = self.links[index];
        self.hand.made.links.push(self.hand.now);
        match link.deed {
            Deed::Put => self.put(link),
            Deed::Carry => self.carry(link),
            Deed::Rest => self.rest(link),
            Deed::Play => self.play(index),
            Deed::Steal => self.steal(link),
            Deed::Fly => self.fly(index),
            Deed::Splat => self.splat(link),
            Deed::Rise => self.rise(index),
            Deed::Eat => self.eat(link),
            Deed::Run => self.run(link),
            Deed::Roll => self.roll(link),
            Deed::Ring => self.ring(link.thing),
            Deed::Sting => self.sting(link),
            Deed::Daub => self.daub(link),
            Deed::Shoo => self.shoo(link),
        }
    }

    // ---- what they all need ----

    fn pos(&self, who: Actor) -> (f32, f32) {
        (self.hand.stage.x(who), self.hand.stage.y(who))
    }

    fn other(&self, thing: usize, spot: usize) -> Option<usize> {
        let mut all = self.board.iter();
        all.find(|(other, at)| *at == spot && *other != thing)
            .map(|(other, _)| *other)
    }

    /// Says one of the things there are to say, without anyone waiting.
    fn say(&mut self, who: Actor, of: &str) {
        self.speak(who, talk(of));
    }

    fn speak(&mut self, who: Actor, all: &[Words]) {
        if all.is_empty() {
            return;
        }
        let words = all[(self.turn * 3 + self.hand.made.links.len()) % all.len()];
        let start = self.hand.now;
        // Nobody talks over what they said themselves.
        for line in &mut self.hand.made.lines {
            if line.what.0 == who && line.end > start {
                line.end = start;
            }
        }
        self.hand.say(who, words);
        self.hand.now = start;
    }

    /// Looks at everything between `from` and `to`.
    fn aim(&mut self, from: (f32, f32), to: (f32, f32)) {
        let (dx, dy) = ((to.0 - from.0).abs(), (to.1 - from.1).abs());
        self.hand.made.aims.push(Aim {
            at: self.hand.now,
            x: (to.0 + from.0) / 2.0,
            y: (to.1 + from.1) / 2.0,
            width: (dx + 520.0).max(dy * 1.6 + 560.0),
        });
    }

    fn wobble(&mut self, who: Actor, part: Part, amount: f32, speed: f32, seconds: f32) {
        self.hand.made.wobbles.push(Wobble {
            who,
            part,
            start: self.hand.now,
            end: self.hand.now + seconds,
            amount,
            speed,
        });
    }

    fn puff(&mut self, at: (f32, f32), up: f32, name: &str, many: u32) {
        self.hand.burst(at.0, at.1 - up, colour(name), many);
    }

    fn thud(&mut self, thing: usize) {
        let at = self.pos(Actor::thing(thing));
        self.hand.hear(Sound::Once("thud"));
        self.puff(at, 0.0, "dust", 10);
    }

    /// `thing` is no longer at `from`: what is left there moves up.
    fn leave(&mut self, thing: usize) {
        self.wake(thing);
        let from = self.board.iter().find(|(other, _)| *other == thing);
        let from = from.map(|(_, spot)| *spot);
        self.board.retain(|(other, _)| *other != thing);
        if let Some(from) = from {
            self.settle(from);
        }
    }

    fn arrive(&mut self, thing: usize, spot: usize) {
        self.board.push((thing, spot));
        self.settle(spot);
        self.hand.now += 0.24;
    }

    /// Everything at `spot` moves to where it stands. A third stands in the
    /// middle until the first has made way.
    fn settle(&mut self, spot: usize) {
        for (thing, at) in self.board.clone() {
            let who = Actor::thing(thing);
            let (x, y) = stands(thing, spot, &self.board);
            let three = self.board.iter().filter(|(_, at)| *at == spot).count() > 2;
            if at == spot && !three && (self.hand.stage.x(who) - x).abs() > 0.5 {
                self.hand.tween(who, Part::X, x, 0.22, Ease::Both);
                self.hand.set(who, Part::Y, y);
            }
        }
    }

    /// Whoever is comfortable with it when it goes is so no more.
    fn wake(&mut self, thing: usize) {
        let up: Vec<_> = self.resting.iter().filter(|it| it.1 == thing).collect();
        let up: Vec<Actor> = up.into_iter().map(|it| it.0).collect();
        self.resting.retain(|it| it.1 != thing);
        for who in up {
            let slept = self.hand.stage.get(who).pose() == Pose::Sleep;
            self.get_up(who);
            if slept {
                self.hand.mood(who, Mood::Surprise, 1.0);
                self.say(who, "evan wake");
            }
        }
    }

    fn get_up(&mut self, who: Actor) {
        let now = self.hand.now;
        for mood in &mut self.hand.made.moods {
            if mood.what.0 == who && mood.end > now {
                mood.end = now;
            }
        }
        self.hand.set(who, Part::Pose, 0.0);
        self.hand.set(who, Part::Near, 0.0);
    }

    /// Everybody starts at a bang.
    fn jump(&mut self) {
        let begun = self.hand.now;
        for who in (0..RESIDENTS.len()).map(Actor::resident) {
            let being = self.hand.stage.get(who);
            let up = being.get(Part::Lift).abs() > 0.5;
            if up || !matches!(being.pose(), Pose::Stand | Pose::Dance) {
                continue;
            }
            self.hand.tween(who, Part::Lift, 20.0, 0.11, Ease::Out);
            self.hand.now += 0.11;
            self.hand.tween(who, Part::Lift, 0.0, 0.13, Ease::In);
            self.hand.now = begun;
        }
    }

    /// Nobody plays, and nobody dances to it.
    fn quiet(&mut self) {
        self.hand.hear(Sound::Music(false));
        for who in std::mem::take(&mut self.dancing) {
            if self.hand.stage.get(who).pose() == Pose::Dance {
                self.hand.set(who, Part::Pose, 0.0);
            }
        }
    }

    fn nearest(&self, (x, y): (f32, f32)) -> Actor {
        let far = |who: &Actor| {
            let at = self.pos(*who);
            (at.0 - x).hypot((at.1 - y) * 1.6)
        };
        let all = (0..RESIDENTS.len()).map(Actor::resident);
        all.min_by(|a, b| far(a).total_cmp(&far(b)))
            .expect("somebody lives here")
    }

    fn hold(&mut self, who: Actor, what: Actor) {
        self.hand.made.carried.push(Shown {
            start: self.hand.now,
            end: f32::MAX,
            what: (who, what),
        });
    }

    /// `who` comes up to `thing`, on their own side of it.
    fn approach(&mut self, who: Actor, thing: usize, beside: f32) {
        let at = self.pos(Actor::thing(thing));
        let from = self.pos(who);
        self.aim(from, at);
        if let Some(place) = self.resting.iter().position(|it| it.0 == who) {
            self.resting.remove(place);
            self.get_up(who);
        }
        self.hand.now += 0.12;
        let side = if from.0 < at.0 { -beside } else { beside };
        self.hand.walk(who, at.0 + side, at.1 + 4.0, 620.0);
        self.hand.look(who, at.0);
    }

    /// Out of the way, but near enough to see.
    fn aside(&mut self, who: Actor, spot: usize) {
        let count = self.beside[spot];
        self.beside[spot] += 1;
        let at = middle(spot);
        let begun = self.hand.now;
        let left = count.is_multiple_of(2) == (self.hand.stage.x(who) < at.0);
        let far = 128.0 + 48.0 * f32::from(count / 2);
        self.hand.spot = spot;
        self.hand.at = Spot::of(spot);
        let x = self.hand.across(if left { -far } else { far });
        self.hand.walk(who, x, at.1 + 6.0, 300.0);
        self.hand.look(who, at.0);
        self.hand.now = begun;
    }

    // ---- things ----

    fn put(&mut self, link: Link) {
        let who = Actor::thing(link.thing);
        let to = middle(link.from);
        self.aim(to, to);
        let hand = &mut self.hand;
        for (part, value) in [
            (Part::X, to.0),
            (Part::Y, to.1),
            (Part::Show, 1.0),
            (Part::Lift, 70.0),
        ] {
            hand.set(who, part, value);
        }
        hand.tween(who, Part::Lift, 0.0, 0.26, Ease::In);
        hand.now += 0.26;
        self.thud(link.thing);
        self.arrive(link.thing, link.from);
    }

    /// It is nudged out and tumbles along, or is slid out from under.
    fn roll(&mut self, link: Link) {
        let Some(to) = link.to else { return };
        let who = Actor::thing(link.thing);
        let (from, goal) = (self.pos(who), middle(to));
        self.aim(from, goal);
        if link.by != who {
            self.wobble(link.by, Part::X, 7.0, 34.0, 0.4);
            self.hand.hear(Sound::Once("whoosh"));
            self.hand.now += 0.2;
        }
        self.leave(link.thing);
        self.hand.hear(Sound::Once("creak"));
        if id(link.thing) == "goat" {
            self.gallop(who, goal);
        } else {
            let long = 0.85;
            let turns = if goal.0 > from.0 { 1.0 } else { -1.0 } * std::f32::consts::TAU;
            let hand = &mut self.hand;
            hand.set(who, Part::Near, 40.0);
            hand.tween(who, Part::X, goal.0, long, Ease::Even);
            hand.tween(who, Part::Y, goal.1, long, Ease::Even);
            if link.by == who {
                hand.tween(who, Part::Tilt, turns, long, Ease::Even);
            }
            let begun = hand.now;
            for beat in 0..3 {
                let step = long / 3.0;
                hand.now = begun + step * beat as f32;
                hand.tween(who, Part::Lift, 34.0, step / 2.0, Ease::Out);
                hand.now += step / 2.0;
                hand.tween(who, Part::Lift, 0.0, step / 2.0, Ease::In);
            }
            hand.now = begun + long;
            hand.set(who, Part::Tilt, 0.0);
            hand.set(who, Part::Near, 0.0);
        }
        self.thud(link.thing);
        self.arrive(link.thing, to);
    }

    fn ring(&mut self, thing: usize) {
        let who = Actor::thing(thing);
        let at = self.pos(who);
        self.aim(at, at);
        match id(thing) {
            name @ ("gramophone" | "piano") => {
                if name == "gramophone" {
                    self.hand.set(who, Part::Mode, 1.0);
                    self.hand.hear(Sound::Music(true));
                } else {
                    self.hand.hear(Sound::Once("piano"));
                    self.wobble(who, Part::Lift, 3.0, 24.0, 0.6);
                }
                for who in (0..RESIDENTS.len()).map(Actor::resident) {
                    let (x, y) = self.pos(who);
                    let still = self.hand.stage.get(who).pose() == Pose::Stand;
                    let near = (x - at.0).hypot((y - at.1) * 1.4) < 430.0;
                    if who != Actor::resident(LEO) && still && near {
                        self.hand.set(who, Part::Pose, Pose::Dance as u8 as f32);
                        self.hand.mood(who, Mood::Note, 1.6);
                        self.dancing.push(who);
                    }
                }
                self.hand.now += 0.7;
            }
            name => {
                let sound = match name {
                    "bell" => "bell",
                    "clock" => "chime",
                    _ => "drum",
                };
                self.hand.hear(Sound::Once(sound));
                self.wobble(who, Part::Lift, 5.0, 40.0, 0.4);
                self.puff(at, 60.0, "dust", 8);
                self.jump();
                self.hand.now += 0.45;
            }
        }
    }

    /// It goes through the air, from whatever sent it to whoever has it.
    fn fly(&mut self, index: usize) {
        let link = self.links[index];
        let Some(to) = link.to else { return };
        let what = Actor::thing(link.thing);
        let sender = link.by.as_thing().map_or("", id);
        match sender {
            "cannon" => self.fire(link.by, what),
            "goat" => self.butt(link.by, what, to),
            "seesaw" if !std::mem::take(&mut self.cocked) => {
                self.hand.set(link.by, Part::Mode, 1.0);
                self.hand.hear(Sound::Once("creak"));
                self.hand.now += 0.22;
                self.hand.set(link.by, Part::Mode, 2.0);
                self.hand.hear(Sound::Once("whoosh"));
            }
            "seesaw" => {}
            _ => {
                // It bounces.
                self.wobble(link.by, Part::Lift, -7.0, 30.0, 0.4);
                self.hand.hear(Sound::Once("creak"));
                self.hand.now += 0.12;
                self.hand.hear(Sound::Once("whoosh"));
            }
        }
        self.leave(link.thing);
        let from = self.pos(what);
        let caught = link.whom == Some(Actor::GULL);
        let goal = middle(to);
        self.aim(from, goal);
        let far = (goal.0 - from.0).hypot(goal.1 - from.1);
        let long = (far / 620.0).clamp(0.75, 1.25);
        let high = 130.0 + far * 0.16;
        let top = ((from.0 + goal.0) / 2.0, (from.1 + goal.1) / 2.0);
        let begun = self.hand.now;
        // Everyone follows it with their eyes.
        for index in 0..RESIDENTS.len() {
            let who = Actor::resident(index);
            if self.hand.stage.get(who).get(Part::Walking) == 0.0 {
                self.hand.look(who, goal.0);
            }
        }
        let spin = if goal.0 > from.0 { 1.0 } else { -1.0 } * std::f32::consts::TAU;
        if caught {
            // The gull has been waiting for this.
            self.hand
                .fly((top.0 - 26.0, top.1 - high + 20.0), 900.0, true);
            let caught = self.hand.now.max(begun + long / 2.0);
            self.hand.now = caught - long / 2.0;
            self.lob(what, top, high, long, spin * 0.5);
            self.hand.now = caught;
            self.hand.set(what, Part::Tilt, 0.0);
            self.hold(Actor::GULL, what);
            self.hand.hear(Sound::Once("squawk"));
            self.say(Actor::GULL, "gull catch");
            return self.gull_home(link.thing);
        }
        self.lob(what, top, high, long, spin * 0.5);
        self.hand.now = begun + long / 2.0;
        self.hand
            .tween(what, Part::X, goal.0, long / 2.0, Ease::Even);
        self.hand
            .tween(what, Part::Y, goal.1, long / 2.0, Ease::Even);
        self.hand
            .tween(what, Part::Tilt, spin, long / 2.0, Ease::Even);
        if let Some(who) = link.whom {
            self.catch(who, link.thing, to, begun, long);
            return;
        }
        let next = self.links.get(index + 1);
        if next.is_some_and(|next| next.deed == Deed::Splat && next.thing == link.thing) {
            // It was somebody it was coming for all along.
            let whom = next.and_then(|next| next.whom);
            let at = self.pos(whom.unwrap_or_else(|| self.nearest(goal)));
            self.hand.tween(what, Part::X, at.0, long / 2.0, Ease::Even);
            self.hand.tween(what, Part::Y, at.1, long / 2.0, Ease::Even);
            self.hand
                .tween(what, Part::Lift, 84.0, long / 2.0, Ease::In);
            self.hand.now = begun + long;
            self.board.push((link.thing, to));
            return;
        }
        self.hand.tween(what, Part::Lift, 0.0, long / 2.0, Ease::In);
        self.hand.now = begun + long;
        self.hand.set(what, Part::Tilt, 0.0);
        self.hand.set(what, Part::Near, 0.0);
        self.thud(link.thing);
        self.hand.hear(Sound::Once("crash"));
        match id(link.thing) {
            "pot" => self.puff(goal, 40.0, "red", 26),
            "fishbowl" | "tub" => self.puff(goal, 40.0, "water", 26),
            "scarecrow" => self.puff(goal, 40.0, "straw", 20),
            "snowman" => self.puff(goal, 40.0, "snow", 26),
            "goat" => self.hand.hear(Sound::Once("bleat")),
            "piano" => self.hand.hear(Sound::Once("piano")),
            "bell" => self.hand.hear(Sound::Once("bell")),
            _ => {}
        }
        self.wobble(what, Part::Tilt, 0.12, 22.0, 0.5);
        self.arrive(link.thing, to);
    }

    /// The first half of the way through the air.
    fn lob(&mut self, what: Actor, top: (f32, f32), high: f32, long: f32, tilt: f32) {
        let hand = &mut self.hand;
        let half = long / 2.0;
        hand.set(what, Part::Near, 300.0);
        hand.tween(what, Part::X, top.0, half, Ease::Even);
        hand.tween(what, Part::Y, top.1, half, Ease::Even);
        hand.tween(what, Part::Lift, high, half, Ease::Out);
        hand.tween(what, Part::Tilt, tilt, half, Ease::Even);
    }

    /// Somebody runs to be under it. It takes as long to come down as they
    /// take to get there.
    fn catch(&mut self, who: Actor, thing: usize, to: usize, begun: f32, long: f32) {
        let what = Actor::thing(thing);
        let goal = middle(to);
        self.hand.now = begun + 0.1;
        self.hand.mood(who, Mood::Surprise, 0.8);
        self.hand.walk(who, goal.0 - 26.0, goal.1 + 4.0, 900.0);
        let there = self.hand.now.max(begun + long);
        self.hand.set(who, Part::Face, 1.0);
        self.hand.set(who, Part::Pose, Pose::Up as u8 as f32);
        self.hand.now = begun + long / 2.0;
        self.hand
            .tween(what, Part::Lift, 44.0, there - self.hand.now, Ease::In);
        self.hand.now = there;
        self.hand.set(what, Part::Tilt, 0.0);
        self.hand.set(what, Part::Near, 6.0);
        self.hand.hear(Sound::Once("pop"));
        let of = format!("{} catch", RESIDENTS[who.index()].id);
        self.say(who, &of);
        self.hand.mood(who, Mood::Love, 1.2);
        self.hand.now += 0.5;
        self.board.push((thing, to));
        self.has = Some((who, thing));
    }

    /// In it goes, whatever its size, and out again.
    fn fire(&mut self, gun: Actor, what: Actor) {
        let (x, y) = self.pos(gun);
        self.aim((x, y), (x, y));
        let hand = &mut self.hand;
        hand.tween(what, Part::X, x + 40.0, 0.22, Ease::In);
        hand.tween(what, Part::Lift, 50.0, 0.22, Ease::Out);
        hand.tween(what, Part::Scale, 0.2, 0.22, Ease::In);
        hand.now += 0.22;
        hand.hear(Sound::Once("pop"));
        self.wobble(gun, Part::Tilt, 0.05, 40.0, 0.4);
        self.hand.now += 0.42;
        self.bang(gun);
        self.hand.tween(what, Part::Scale, 1.0, 0.16, Ease::Out);
    }

    fn bang(&mut self, gun: Actor) {
        let (x, y) = self.pos(gun);
        self.hand.hear(Sound::Once("boom"));
        self.puff((x + 54.0, y), 60.0, "smoke", 34);
        self.puff((x + 74.0, y), 76.0, "gold", 16);
        self.wobble(gun, Part::X, 9.0, 30.0, 0.4);
        self.jump();
    }

    fn butt(&mut self, goat: Actor, what: Actor, to: usize) {
        let (x, y) = self.pos(what);
        let back = self.pos(goat).0;
        self.aim((x, y), (x, y));
        // It takes a run from the other side.
        let side = if middle(to).0 > x { -1.0 } else { 1.0 };
        let hand = &mut self.hand;
        hand.look(goat, x);
        hand.hear(Sound::Once("bleat"));
        hand.mood(goat, Mood::Cross, 0.9);
        self.say(goat, "goat butt");
        let hand = &mut self.hand;
        hand.tween(goat, Part::X, x + side * 128.0, 0.3, Ease::Both);
        hand.now += 0.32;
        hand.look(goat, x);
        hand.now += 0.2;
        hand.tween(goat, Part::X, x + side * 44.0, 0.16, Ease::In);
        hand.now += 0.16;
        hand.hear(Sound::Once("crash"));
        self.puff((x, y), 20.0, "dust", 16);
        self.hand.now += 0.02;
        self.hand.tween(goat, Part::X, back, 0.4, Ease::Both);
    }

    /// Whatever comes down on somebody comes down on their head.
    fn splat(&mut self, link: Link) {
        let what = Actor::thing(link.thing);
        self.hand.set(what, Part::Show, 0.0);
        self.leave(link.thing);
        let Some(who) = link.whom else { return };
        let at = self.pos(who);
        self.hand.hear(Sound::Once("crash"));
        let jam = id(link.thing) == "jam";
        self.puff(at, 80.0, if jam { "red" } else { "flour" }, 34);
        self.hand.set(who, Part::Mode, if jam { 1.0 } else { 11.0 });
        self.get_up(who);
        self.hand.now += 0.5;
        self.say(who, "splat");
        self.hand.now += 0.9;
    }

    /// Up to the roof by balloon or by kite, with whatever and whoever is
    /// tied to it.
    fn rise(&mut self, index: usize) {
        let link = self.links[index];
        let roof = middle(ROOF);
        if std::mem::take(&mut self.up) {
            self.arrive(link.thing, ROOF);
            return;
        }
        let up = link.by;
        let from = self.pos(up);
        self.aim(from, roof);
        let mut going = vec![(up, 0.0, 34.0)];
        let prey = (link.by != Actor::thing(link.thing)).then_some(link.thing);
        if let Some(prey) = prey {
            going.push((Actor::thing(prey), 0.0, 0.0));
            self.leave(prey);
        }
        self.leave(up.as_thing().expect("only things lift"));
        if let Some(rider) = link.whom {
            going.push((rider, -8.0, -6.0));
        }
        let hand = &mut self.hand;
        hand.hear(Sound::Once("whoosh"));
        for (who, dx, _) in &going {
            hand.tween(*who, Part::X, from.0 + dx, 0.2, Ease::Both);
        }
        hand.now += 0.2;
        for (who, dx, over) in &going {
            hand.set(*who, Part::Near, if *who == up { 301.0 } else { 302.0 });
            hand.tween(*who, Part::X, roof.0 + dx, 1.4, Ease::Both);
            hand.tween(*who, Part::Y, roof.1, 1.4, Ease::Both);
            hand.tween(*who, Part::Lift, 70.0 + over, 0.8, Ease::Out);
        }
        if let Some(rider) = link.whom {
            hand.set(rider, Part::Pose, Pose::Up as u8 as f32);
        }
        hand.now += 1.4;
        for (who, ..) in &going {
            hand.tween(*who, Part::Lift, 0.0, 0.4, Ease::In);
        }
        hand.now += 0.4;
        for (who, ..) in &going {
            hand.set(*who, Part::Near, 0.0);
        }
        if let Some(rider) = link.whom {
            hand.set(rider, Part::Pose, Pose::Cheer as u8 as f32);
            self.say(rider, "mia up");
        }
        self.thud(link.thing);
        self.up = prey.is_some();
        self.arrive(link.thing, ROOF);
    }

    /// The bees come out after somebody, who knows only one way.
    fn sting(&mut self, link: Link) {
        let Some(who) = link.whom else { return };
        let home = Actor::thing(link.thing);
        let (x, y) = self.pos(home);
        let bees = Actor::named("bees").expect("a prop");
        self.hand.hear(Sound::Once("buzz"));
        self.wobble(home, Part::Tilt, 0.06, 40.0, 0.5);
        let hand = &mut self.hand;
        for (part, value) in [
            (Part::X, x),
            (Part::Y, y),
            (Part::Lift, 66.0),
            (Part::Near, 305.0),
            (Part::Scale, 1.0),
            (Part::Show, 1.0),
        ] {
            hand.set(bees, part, value);
        }
        hand.mood(who, Mood::Surprise, 1.0);
        hand.now += 0.35;
        self.say(who, "sting");
        // Down to the water, the shortest way.
        let edge = (x + 90.0).clamp(330.0, 1000.0);
        self.aim(self.pos(who), (edge, 820.0));
        let hand = &mut self.hand;
        let begun = hand.now;
        hand.walk(who, edge, 800.0, 620.0);
        let there = hand.now;
        hand.now = begun + 0.12;
        hand.tween(bees, Part::X, edge, there - begun, Ease::Both);
        hand.tween(bees, Part::Y, 800.0, there - begun, Ease::Both);
        hand.hear(Sound::Once("buzz"));
        hand.now = there;
        hand.set(who, Part::Pose, Pose::Up as u8 as f32);
        hand.set(who, Part::Near, 200.0);
        hand.tween(who, Part::X, edge + 60.0, 0.5, Ease::Even);
        hand.tween(who, Part::Y, 884.0, 0.5, Ease::Even);
        hand.tween(who, Part::Lift, 70.0, 0.22, Ease::Out);
        hand.now += 0.22;
        hand.tween(who, Part::Lift, 0.0, 0.28, Ease::In);
        hand.now += 0.28;
        hand.set(who, Part::Show, 0.0);
        hand.hear(Sound::Once("splash"));
        self.puff((edge + 60.0, 884.0), 0.0, "water", 40);
        // And up again a little later, when they have gone.
        let hand = &mut self.hand;
        let sunk = hand.now;
        hand.tween(bees, Part::Lift, 420.0, 1.1, Ease::In);
        hand.now += 1.1;
        hand.set(bees, Part::Show, 0.0);
        for (part, value) in [
            (Part::X, edge + 20.0),
            (Part::Y, 804.0),
            (Part::Near, 0.0),
            (Part::Pose, 0.0),
            (Part::Show, 1.0),
        ] {
            hand.set(who, part, value);
        }
        self.puff((edge + 20.0, 804.0), 24.0, "water", 14);
        self.hand.mood(who, Mood::Cross, 1.4);
        self.hand.now = sunk + 0.35;
    }

    /// Water over the edge, paint off the palette, or something out of the
    /// trunk.
    fn daub(&mut self, link: Link) {
        let Some(who) = link.whom else { return };
        let what = Actor::thing(link.thing);
        let at = self.pos(what);
        let from = self.pos(who);
        self.aim(from, at);
        self.wobble(what, Part::Tilt, 0.08, 26.0, 0.5);
        let of = match id(link.thing) {
            "trunk" => {
                self.hand.set(what, Part::Mode, 1.0);
                self.hand.hear(Sound::Once("creak"));
                let looks = ["wig", "crown", "cap", "moustache", "goggles"];
                let look = looks[self.turn % looks.len()];
                let mode = LOOKS.iter().position(|known| *known == look);
                self.hand.now += 0.4;
                self.hand.hear(Sound::Once("pop"));
                self.puff(from, 90.0, "gold", 14);
                self.hand
                    .set(who, Part::Mode, mode.unwrap_or_default() as f32);
                "dress"
            }
            "easel" => {
                self.puff(at, 70.0, "red", 12);
                self.hand.now += 0.25;
                self.hand.hear(Sound::Once("splash"));
                self.puff(from, 70.0, "leaf", 16);
                self.puff(from, 90.0, "gold", 12);
                self.hand.set(who, Part::Mode, 7.0);
                "paint"
            }
            _ => {
                self.puff(at, 40.0, "water", 30);
                self.hand.now += 0.25;
                self.hand.hear(Sound::Once("splash"));
                self.puff(from, 80.0, "water", 34);
                "wet"
            }
        };
        self.hand.mood(who, Mood::Surprise, 0.9);
        self.hand.now += 0.3;
        self.say(who, of);
        self.hand.now += 0.9;
    }

    // ---- the goat and the gull ----

    fn eat(&mut self, link: Link) {
        let (who, what) = (link.by, Actor::thing(link.thing));
        let at = self.pos(what);
        self.aim(at, at);
        let hand = &mut self.hand;
        hand.look(who, at.0);
        let side = if hand.stage.x(who) < at.0 {
            -46.0
        } else {
            46.0
        };
        hand.tween(who, Part::X, at.0 + side, 0.25, Ease::Both);
        hand.set(who, Part::Near, 3.0);
        hand.now += 0.25;
        hand.set(who, Part::Pose, Pose::Peck as u8 as f32);
        let crumbs = match id(link.thing) {
            "cake" => "flour",
            "scarecrow" => "straw",
            _ => "red",
        };
        for mode in 1..=2 {
            self.hand.now += 0.35;
            self.hand.hear(Sound::Once("pop"));
            self.puff(at, 24.0, crumbs, 14);
            if id(link.thing) == "cake" {
                self.hand.set(what, Part::Mode, mode as f32);
            }
        }
        self.hand.now += 0.35;
        self.hand.set(what, Part::Show, 0.0);
        self.hand.set(who, Part::Pose, 0.0);
        self.hand.set(who, Part::Near, 0.0);
        self.hand.set(who, Part::Mode, 2.0);
        self.say(who, "goat eat");
        self.hand.hear(Sound::Once("bleat"));
        self.hand.now += 0.5;
        self.leave(link.thing);
    }

    fn run(&mut self, link: Link) {
        let Some(to) = link.to else { return };
        let from = self.pos(link.by);
        let goal = middle(to);
        self.aim(from, goal);
        self.hand.mood(link.by, Mood::Surprise, 0.7);
        self.hand.hear(Sound::Once("bleat"));
        self.hand.now += 0.3;
        self.leave(link.thing);
        let side = if from.0 < goal.0 { -80.0 } else { 80.0 };
        self.gallop(link.by, (goal.0 + side, goal.1));
        self.arrive(link.thing, to);
    }

    fn gallop(&mut self, who: Actor, to: (f32, f32)) {
        let from = self.pos(who);
        let long = ((to.0 - from.0).hypot(to.1 - from.1) / 640.0).clamp(0.4, 1.2);
        self.hand.look(who, to.0);
        self.hand.set(who, Part::Near, 6.0);
        self.hand.tween(who, Part::X, to.0, long, Ease::Even);
        self.hand.tween(who, Part::Y, to.1, long, Ease::Even);
        let begun = self.hand.now;
        let hops = (long / 0.22).ceil();
        for hop in 0..hops as usize {
            let step = long / hops;
            self.hand.now = begun + hop as f32 * step;
            self.hand
                .tween(who, Part::Lift, 20.0, step / 2.0, Ease::Out);
            self.hand.now += step / 2.0;
            self.hand.tween(who, Part::Lift, 0.0, step / 2.0, Ease::In);
        }
        self.hand.now = begun + long;
        self.hand.set(who, Part::Near, 0.0);
    }

    fn steal(&mut self, link: Link) {
        let what = Actor::thing(link.thing);
        let (x, y) = self.pos(what);
        self.aim((x, y), middle(LIGHT));
        self.hand.hear(Sound::Once("squawk"));
        self.hand.fly((x - 26.0, y - 40.0), 760.0, true);
        self.hold(Actor::GULL, what);
        self.hand.hear(Sound::Once("pop"));
        self.say(Actor::GULL, "gull steal");
        self.leave(link.thing);
        self.gull_home(link.thing);
    }

    fn gull_home(&mut self, prey: usize) {
        let light = middle(LIGHT);
        let what = Actor::thing(prey);
        self.aim(self.pos(Actor::GULL), light);
        self.hand.fly((light.0 - 26.0, light.1 - 60.0), 620.0, true);
        self.hand.release(what);
        for (part, value) in [
            (Part::X, light.0),
            (Part::Y, light.1),
            (Part::Lift, 40.0),
            (Part::Tilt, 0.0),
        ] {
            self.hand.set(what, part, value);
        }
        self.hand.tween(what, Part::Lift, 0.0, 0.16, Ease::In);
        self.hand.now += 0.16;
        // It has it to itself for a moment.
        let begun = self.hand.now;
        self.hand.fly((light.0 + 66.0, light.1 - 4.0), 520.0, false);
        self.hand.look(Actor::GULL, light.0);
        self.hand
            .set(Actor::GULL, Part::Pose, Pose::Peck as u8 as f32);
        self.hand.now = begun + 0.2;
        self.arrive(prey, LIGHT);
    }

    // ---- people ----

    /// What `link.by` says as they take it away, and how they feel.
    fn why(&self, link: Link) -> (String, Mood) {
        let who = RESIDENTS[link.by.index()].id;
        let cause = self.links[link.cause];
        let again = cause.deed == Deed::Carry && cause.by == link.by;
        let (does, mood) = match who {
            _ if again && cause.thing == link.thing => return ("sign".into(), Mood::Wonder),
            "mara" if link.from == LIGHT && food(link.thing) => ("back", Mood::Cross),
            "mara" => ("carry", Mood::Love),
            "leo" => ("hush", Mood::Cross),
            "noah" if id(link.thing) != "chess" => ("clear", Mood::Idea),
            "evan" if cause.deed == Deed::Fly => ("mend", Mood::Idea),
            "emma" if cause.thing != link.thing => ("save", Mood::Love),
            "sofia" | "emma" => ("carry", Mood::Love),
            _ => ("carry", Mood::Idea),
        };
        (format!("{who} {does}"), mood)
    }

    fn carry(&mut self, link: Link) {
        let Some(to) = link.to else { return };
        let who = link.by;
        let what = Actor::thing(link.thing);
        if self.has.take() != Some((who, link.thing)) {
            let (of, mood) = self.why(link);
            self.hand.mood(who, mood, 1.0);
            self.approach(who, link.thing, 34.0);
            self.say(who, &of);
            self.hand.now += 0.28;
        }
        if id(link.thing) == "gramophone" {
            self.hand.set(what, Part::Mode, 0.0);
            self.quiet();
        }
        let goal = middle(to);
        self.aim(self.pos(what), goal);
        self.hand.set(who, Part::Pose, 0.0);
        self.hold(who, what);
        self.hand.hear(Sound::Once("pop"));
        self.leave(link.thing);
        let side = if self.hand.stage.x(who) < goal.0 {
            -26.0
        } else {
            26.0
        };
        self.hand.walk(who, goal.0 + side, goal.1 + 4.0, 560.0);
        self.hand.set(who, Part::Face, -side.signum());
        self.hand.release(what);
        self.hand.set(what, Part::X, goal.0);
        self.hand.set(what, Part::Y, goal.1);
        self.hand.tween(what, Part::Lift, 0.0, 0.12, Ease::In);
        self.hand.now += 0.12;
        self.thud(link.thing);
        self.aside(who, to);
        self.arrive(link.thing, to);
    }

    fn rest(&mut self, link: Link) {
        let who = link.by;
        let (x, y) = self.pos(Actor::thing(link.thing));
        self.aim(self.pos(who), (x, y));
        self.hand.now += 0.1;
        let sleeps = id(link.thing) == "bed";
        let beside = match id(link.thing) {
            "chess" => 52.0,
            "tent" => 8.0,
            _ => 0.0,
        };
        self.hand.walk(who, x - beside, y + 1.0, 420.0);
        self.hand.set(who, Part::Face, 1.0);
        let pose = if sleeps { Pose::Sleep } else { Pose::Sit };
        self.hand.set(who, Part::Pose, pose as u8 as f32);
        self.hand.set(who, Part::Near, 4.0);
        self.say(who, &format!("{} rest", RESIDENTS[who.index()].id));
        if sleeps {
            self.hand.hear(Sound::Once("snore"));
            self.hand.mood(who, Mood::Asleep, 60.0);
        }
        self.resting.push((who, link.thing));
        self.hand.now += 0.8;
    }

    fn shoo(&mut self, link: Link) {
        let Some(to) = link.to else { return };
        let what = Actor::thing(link.thing);
        self.hand.mood(link.by, Mood::Cross, 1.2);
        self.approach(link.by, link.thing, 70.0);
        self.say(link.by, "mara shoo");
        self.hand.now += 0.4;
        self.hand.hear(Sound::Once("bleat"));
        self.aim(self.pos(what), middle(to));
        self.leave(link.thing);
        self.gallop(what, middle(to));
        self.arrive(link.thing, to);
    }

    fn play(&mut self, index: usize) {
        let link = self.links[index];
        let (who, what) = (link.by, Actor::thing(link.thing));
        let (x, y) = self.pos(what);
        self.hand.mood(who, Mood::Surprise, 0.8);
        let kind = id(link.thing);
        self.approach(who, link.thing, if kind == "seesaw" { 60.0 } else { 72.0 });
        self.say(
            who,
            match kind {
                "seesaw" => "mia play",
                "cannon" => "mia fire",
                "balloons" | "kite" => "mia ride",
                "trunk" => "mia dress",
                _ => "mia bang",
            },
        );
        self.hand.now += 0.45;
        let other = self.other(link.thing, link.from).is_some();
        match kind {
            "seesaw" => self.seesaw(link),
            // It is lit, and goes off with what is in it.
            "cannon" if other => {}
            "cannon" => {
                self.wobble(what, Part::Tilt, 0.05, 40.0, 0.5);
                self.hand.now += 0.5;
                self.bang(what);
                self.puff((x - 20.0, y), 40.0, "smoke", 24);
                self.hand.set(who, Part::Mode, 5.0);
                self.hand.now += 0.4;
            }
            "balloons" | "kite" => {}
            "trunk" => {
                self.hand.set(what, Part::Mode, 1.0);
                self.hand.hear(Sound::Once("creak"));
                self.puff((x, y), 60.0, "gold", 18);
                let look = ["cap", "crown", "wig"][self.turn % 3];
                let mode = LOOKS.iter().position(|known| *known == look);
                self.hand
                    .set(who, Part::Mode, mode.unwrap_or_default() as f32);
                self.hand.now += 0.8;
            }
            _ => {
                self.hand.set(who, Part::Pose, Pose::Reach as u8 as f32);
                for _ in 0..2 {
                    let sound = if kind == "piano" { "piano" } else { kind };
                    self.hand.hear(Sound::Once(sound));
                    self.wobble(what, Part::Lift, 5.0, 40.0, 0.25);
                    self.hand.now += 0.3;
                }
                self.hand.set(who, Part::Pose, 0.0);
                self.ring(link.thing);
            }
        }
    }

    fn seesaw(&mut self, link: Link) {
        let (who, what) = (link.by, Actor::thing(link.thing));
        self.hand.tween(who, Part::Lift, 120.0, 0.26, Ease::Out);
        self.hand.now += 0.26;
        self.hand.tween(who, Part::Lift, 40.0, 0.2, Ease::In);
        self.hand.set(who, Part::Near, 4.0);
        self.hand.now += 0.2;
        self.hand.hear(Sound::Once("thud"));
        self.hand.hear(Sound::Once("whoosh"));
        self.hand.set(what, Part::Mode, 2.0);
        self.hand.tween(who, Part::Lift, 0.0, 0.2, Ease::In);
        if link.whom.is_none() {
            self.cocked = true;
            return;
        }
        // Nobody on the other end: it is her that goes up.
        self.hand.set(what, Part::Mode, 1.0);
        let (from, roof) = (self.pos(who), middle(ROOF));
        self.aim(from, roof);
        if link.from != ROOF {
            let top = ((from.0 + roof.0 + 80.0) / 2.0, (from.1 + roof.1) / 2.0);
            self.hand.set(who, Part::Pose, Pose::Fly as u8 as f32);
            self.lob(who, top, 220.0, 1.2, 0.0);
            self.hand.now += 0.6;
            let hand = &mut self.hand;
            hand.tween(who, Part::X, roof.0 + 80.0, 0.6, Ease::Even);
            hand.tween(who, Part::Y, roof.1 + 4.0, 0.6, Ease::Even);
            hand.tween(who, Part::Lift, 0.0, 0.6, Ease::In);
            hand.now += 0.6;
            hand.hear(Sound::Once("thud"));
        }
        self.hand.set(who, Part::Near, 0.0);
        self.hand.set(who, Part::Pose, Pose::Cheer as u8 as f32);
        self.say(who, "mia up");
        self.hand.now += 0.9;
    }

    /// Nobody minds it. Somebody says so.
    fn shrug(&mut self, thing: usize, spot: usize) {
        let at = self.pos(Actor::thing(thing));
        let who = self.nearest(at);
        let side = if self.pos(who).0 < at.0 {
            -118.0
        } else {
            118.0
        };
        self.hand.spot = spot;
        self.hand.at = Spot::of(spot);
        let x = self.hand.across(side);
        self.hand.walk(who, x, at.1 + 6.0, 320.0);
        self.hand.look(who, at.0);
        self.hand.mood(who, Mood::Wonder, 1.0);
        self.hand.now += 0.5;
        self.speak(who, small_talk(thing));
        self.hand.now += 1.6;
    }

    /// The scene it has all come to.
    fn climax(&mut self, scene: &Scene, spot: usize) {
        self.quiet();
        let at = middle(spot);
        self.hand.made.begins = self.hand.now;
        self.hand.spot = spot;
        self.hand.at = Spot::of(spot);
        for index in 0..RESIDENTS.len() {
            let who = Actor::resident(index);
            self.get_up(who);
            // Whatever they have on their head, they have for good.
            if scene.moves.iter().any(|(_, line)| line.contains("mode")) {
                self.hand.set(who, Part::Mode, 0.0);
            }
        }
        for (place, thing) in scene.things.iter().enumerate() {
            let who = Actor::thing(*thing);
            let x = match (scene.things.len(), place) {
                (2, 0) => at.0 - GAP,
                (2, _) => at.0 + GAP,
                _ => stands(*thing, spot, &self.board).0,
            };
            self.hand.tween(who, Part::X, x, 0.35, Ease::Both);
            for part in [Part::Mode, Part::Tilt, Part::Lift, Part::Near] {
                self.hand.set(who, part, 0.0);
            }
        }
        self.hand.now += 0.35;
        self.hand.make_room(scene);
        for (_, line) in &scene.moves {
            self.hand.line(line).expect("every scene has been read");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::chain;

    /// Whatever happens in a chain, everything ends where the rules say it
    /// is, and everyone on their feet or somewhere to be seen.
    #[test]
    fn everything_ends_where_it_is_said_to_be() {
        let mut wrong = Vec::new();
        let (mut longest, mut links) = (0.0_f32, 0);
        let mut roll = 7_usize;
        let mut next = |many: usize| {
            roll = roll
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (roll >> 33) % many
        };
        let mut board: Vec<(usize, usize)> = Vec::new();
        for turn in 0..1500 {
            while board.len() > 7 {
                board.remove(0);
            }
            let thing = next(THINGS.len());
            let spot = next(SPOTS.len());
            if board.iter().any(|(other, _)| *other == thing) {
                continue;
            }
            // Now and then it comes to a scene.
            let open: Vec<usize> = (0..crate::scenes().len())
                .filter(|_| turn % 5 == 0)
                .collect();
            let made = chain(&board, thing, spot, &open);
            let told = act_out(Stage::morning(&board, &[]), &board, &made, turn);
            assert_eq!(told.links.len(), made.links.len());
            assert!(told.carried.iter().all(|it| it.end < f32::MAX));
            links += made.links.len() - 1;
            longest = longest.max(told.length);
            let end = told.at(told.length).stage;
            let of = format!(
                "{turn} {:?}",
                made.links
                    .iter()
                    .map(|it| (it.deed, it.by))
                    .collect::<Vec<_>>()
            );
            for (index, who) in RESIDENTS.iter().enumerate() {
                let it = end.get(Actor::resident(index));
                let x = it.get(Part::X);
                if it.get(Part::Show) < 0.99
                    || it.get(Part::Walking) > 0.0
                    || !(20.0..WIDE - 20.0).contains(&x)
                    || made.scene.is_none() && it.get(Part::Lift).abs() > 0.5
                {
                    wrong.push(format!("{} {it:?} {of}", who.id));
                }
            }
            if made.scene.is_none() {
                for index in 0..THINGS.len() {
                    let it = end.get(Actor::thing(index));
                    let there = made.board.iter().find(|(other, _)| *other == index);
                    let Some((_, spot)) = there else {
                        if it.get(Part::Show) > 0.0 {
                            wrong.push(format!("{} is still there {of}", id(index)));
                        }
                        continue;
                    };
                    let (x, y) = stands(index, *spot, &made.board);
                    let off = (it.get(Part::X) - x).abs() + (it.get(Part::Y) - y).abs();
                    let bent = it.get(Part::Tilt).abs() + (it.get(Part::Scale) - 1.0).abs();
                    if off + it.get(Part::Lift).abs() > 1.0
                        || bent > 0.01
                        || it.get(Part::Show) < 1.0
                    {
                        wrong.push(format!("{} is off by {off} {bent} {of}", id(index)));
                    }
                }
            }
            board = made.board;
        }
        assert!(
            wrong.is_empty(),
            "{}\n{}",
            wrong.len(),
            wrong[..wrong.len().min(6)].join("\n")
        );
        assert!(links > 3000 && longest < 90.0, "{links} {longest}");
    }
}
