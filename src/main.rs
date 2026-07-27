use rand::rng;
use rant::*;
use std::collections::HashMap;

fn main() {
    let s: HashMap<String, Vec<Fragments>> = HashMap::from([
        (
            "fruit".into(),
            vec![
                Fragments::singleton_fixed("apple".into()),
                Fragments::singleton_fixed("banana".into()),
                Fragments::singleton_fixed("cranberry".into()),
            ],
        ),
        (
            "pie".into(),
            vec![Fragments::new(vec![
                Fragment::Key("fruit".into()),
                Fragment::Fixed(" pie".into()),
            ])],
        ),
        (
            "person".into(),
            vec![
                Fragments::singleton_fixed("i".into()),
                Fragments::singleton_fixed("you".into()),
            ],
        ),
        (
            "feeling".into(),
            vec![
                Fragments::singleton_fixed(" like ".into()),
                Fragments::singleton_fixed(" love ".into()),
                Fragments::singleton_fixed(" hate ".into()),
            ],
        ),
        (
            "origin".into(),
            vec![
                Fragments::new(vec![
                    Fragment::Key("person".into()),
                    Fragment::Key("feeling".into()),
                    Fragment::Key("pie".into()),
                    Fragment::Fixed(" and ".into()),
                    Fragment::Key("pie".into()),
                ]),
                Fragments::new(vec![
                    Fragment::Key("person".into()),
                    Fragment::Key("feeling".into()),
                    Fragment::Fixed("cake".into()),
                    Fragment::Fixed(" and ".into()),
                    Fragment::Key("pie".into()),
                ]),
            ],
        ),
    ]);
    let mut ctx: BasicSubContext<String, Fragments> = BasicSubContext::new(s);
    let mut r = rng();
    let start = Fragments::new(vec![Fragment::Key("origin".into())]);
    let subbed = sub_until_fixed(start, &mut r, &mut ctx);
    println!("{}", subbed.as_string());
}
