use super::*;
use harbour::cast::{RESIDENTS, SPOTS};
use harbour::play::{perform, Stage, Timeline};
use harbour::scenes;

fn play(index: usize) -> Timeline {
    let scene = &scenes()[index];
    let spot = scene.spot.unwrap_or(index % SPOTS.len());
    let placed: Vec<_> = scene.things.iter().map(|thing| (*thing, spot)).collect();
    let last = placed[placed.len() - 1].0;
    perform(scene, spot, last, Stage::morning(&placed, &[]), &placed).unwrap()
}

#[test]
fn everything_named_is_drawn() {
    for actor in Actor::all() {
        let mut being = Being([0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
        if actor == Actor::WHALE {
            being.0[Part::Lift as usize] = 1.0;
        }
        let mut pen = Pen::new();
        match actor.as_resident() {
            Some(who) => people::person(&mut pen, who, &being, 0.5, people::Mind::default()),
            None => one(&mut pen, actor, &being, 0.5, 0.0),
        }
        assert!(!pen.ops.is_empty(), "nothing draws {actor:?}");
    }
    assert_eq!(RESIDENTS.len(), 8);
}

/// Everybody can look five ways, those with a beard too.
#[test]
fn a_feeling_shows_on_every_face() {
    use harbour::play::Mood;
    let being = Being([0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let stage = Stage::morning(&[], &[]);
    let still = Timeline::still(stage);
    for (who, resident) in RESIDENTS.iter().enumerate() {
        let face = |mood: Option<Mood>| {
            let mut frame = still.at(0.0);
            let feels = mood.map(|mood| (Actor::resident(who), mood));
            frame.feelings.extend(feels);
            let mut pen = Pen::new();
            let mind = people::Mind::of(Actor::resident(who), &frame, 2.0);
            people::person(&mut pen, who, &being, 2.0, mind);
            format!("{:?}", pen.ops)
        };
        let moods = [Mood::Surprise, Mood::Wonder, Mood::Love, Mood::Cross].map(Some);
        let mut faces: Vec<_> = moods.into_iter().chain([None]).map(face).collect();
        faces.sort();
        faces.dedup();
        assert_eq!(faces.len(), 5, "{}", resident.id);
    }
}

/// Nobody in a photograph is cut off at the edge of what matters: whoever
/// speaks last before it, or feels something in it, is in it.
#[test]
fn a_photograph_has_what_it_is_of_in_it() {
    let mut wrong = Vec::new();
    for index in 0..scenes().len() {
        let timeline = play(index);
        let photo = &timeline.photo;
        let moment = timeline.at(photo.at);
        let half = (photo.width / 2.0, photo.width / 3.0);
        for mood in &moment.moods {
            let (x, y) = mouth(mood.what.0, moment.stage.get(mood.what.0));
            if (x - photo.x).abs() > half.0 || (y - 20.0 - photo.y).abs() > half.1 + 14.0 {
                wrong.push(format!(
                    "{}: {:?} is out of the picture",
                    scenes()[index].id,
                    mood.what
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_unseen_page_is_one_colour() {
    let shape = silhouette(&[0, 18], hex(0x808080), 150, 100);
    let mut solid = 0;
    for pixel in shape.pixels() {
        if pixel.alpha() == 255 {
            solid += 1;
            assert_eq!((pixel.red(), pixel.green()), (128, 128));
        }
    }
    assert!(solid > 1_500);
}

#[test]
fn a_photograph_is_the_same_every_time() {
    let timeline = play(0);
    let take = || {
        photograph(
            Season::Summer,
            &timeline.at(timeline.photo.at),
            &timeline.photo,
            120,
            80,
        )
    };
    assert_eq!(take().data(), take().data());
}
