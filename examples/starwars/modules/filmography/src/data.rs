//! Stands for a database.
use cortenql::prelude::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use crate::schema;
use crate::{invalid, now};

/// A character as the database has it.
#[derive(Clone, Default)]
pub struct Character {
    pub name: String,
    pub birth_year: Option<String>,
    pub eye_color: Option<String>,
    pub gender: Option<String>,
    pub hair_color: Option<String>,
    pub height: Option<i32>,
    pub mass: Option<f64>,
    pub homeworld_id: Option<String>,
    pub species_id: Option<String>,
    pub created: String,
}
impl Character {
    /// The character as the type of the schema, with the fields that have no resolver.
    pub fn to_character(&self, ctx: &Context, id: &str) -> Result<schema::Character> {
        schema::Character::builder(ctx)
            .id(ctx.global_id_for(id))
            .name(self.name.clone())
            .birth_year(self.birth_year.clone())
            .eye_color(self.eye_color.clone())
            .gender(self.gender.clone())
            .hair_color(self.hair_color.clone())
            .height(self.height)
            .mass(self.mass)
            .created(self.created.clone())
            .edited(self.created.clone())
            .build()
    }
}

/// All characters by ID.
#[provide]
pub struct Characters {
    by_id: Mutex<BTreeMap<u32, Character>>,
    /// The highest ID so far. A new character never gets the ID of a deleted one, which clients can still have.
    last_id: AtomicU32,
}
impl Default for Characters {
    fn default() -> Self {
        let character = |name: &str, birth_year: &str, looks: [&str; 3], height, mass, homeworld_id: &str| {
            let [eye_color, gender, hair_color] = looks.map(|text| Some(text.to_owned()));
            Character {
                name: name.into(),
                birth_year: Some(birth_year.into()),
                eye_color,
                gender,
                hair_color,
                height: Some(height),
                mass: Some(mass),
                homeworld_id: Some(homeworld_id.into()),
                species_id: Some("1".into()),
                created: now(),
            }
        };
        let characters = [
            character("Luke Skywalker", "19BBY", ["blue", "male", "blond"], 172, 77.0, "1"),
            character("Princess Leia", "19BBY", ["brown", "female", "brown"], 150, 49.0, "2"),
            character("Han Solo", "29BBY", ["brown", "male", "brown"], 180, 80.0, "3"),
            character("Darth Vader", "41.9BBY", ["yellow", "male", "none"], 202, 136.0, "1"),
            character("Obi-Wan Kenobi", "57BBY", ["blue-gray", "male", "auburn, white"], 182, 77.0, "4"),
        ];
        let last_id = AtomicU32::new(characters.len() as u32);
        Self { by_id: Mutex::new((1..).zip(characters).collect()), last_id }
    }
}
impl Characters {
    /// The character with this ID.
    pub fn get(&self, id: &str) -> Option<Character> {
        self.by_id.lock().unwrap().get(&parse(id)?).cloned()
    }
    /// Adds the character to the cast of a film, and gives it. Fails if there is no such character.
    pub fn add_to_film(&self, id: &str, cast: &Cast, film_id: &str) -> Result<Character> {
        // Locked until the end, so that another request cannot delete the character in between.
        let characters = self.by_id.lock().unwrap();
        let character = parse(id).and_then(|id| characters.get(&id)).ok_or_else(|| not_found(id))?;
        cast.add(film_id, id)?;
        Ok(character.clone())
    }
    /// All characters with their IDs, in the order of the IDs.
    pub fn all(&self) -> Vec<(String, Character)> {
        self.by_id.lock().unwrap().iter().map(|(id, character)| (id.to_string(), character.clone())).collect()
    }
    /// The first character that matches, with its ID.
    pub fn find(&self, matches: impl Fn(&Character) -> bool) -> Option<(String, Character)> {
        self.all().into_iter().find(|(_, character)| matches(character))
    }
    /// Gives the ID of the new character.
    pub fn add(&self, character: Character) -> String {
        let id = self.last_id.fetch_add(1, Ordering::Relaxed) + 1;
        self.by_id.lock().unwrap().insert(id, character);
        id.to_string()
    }
    /// Gives the changed character.
    pub fn rename(&self, id: &str, name: String) -> Result<Character> {
        let mut characters = self.by_id.lock().unwrap();
        let character = parse(id).and_then(|id| characters.get_mut(&id)).ok_or_else(|| not_found(id))?;
        character.name = name;
        Ok(character.clone())
    }
    /// Also takes the character out of all films. Fails if there is no such character.
    pub fn remove(&self, id: &str, cast: &Cast) -> Result<()> {
        let mut characters = self.by_id.lock().unwrap();
        parse(id).and_then(|id| characters.remove(&id)).ok_or_else(|| not_found(id))?;
        cast.remove_character(id);
        Ok(())
    }
}
/// The number in an ID. Nothing for another spelling, such as `01`: the cast of a film compares IDs as text, so it would
/// be another character there.
fn parse(id: &str) -> Option<u32> {
    id.parse().ok().filter(|number: &u32| number.to_string() == id)
}
/// The error for a character that does not exist.
fn not_found(id: &str) -> Throwable {
    invalid(format!("Character with ID {id} not found"))
}

/// Which characters are in which film, by ID.
#[provide]
pub struct Cast(Mutex<Vec<(String, String)>>);
impl Default for Cast {
    /// The first five characters are in all films.
    fn default() -> Self {
        let cast = ["1", "2", "3"].into_iter().flat_map(|film| (1..=5).map(move |id| (film.into(), id.to_string())));
        Self(Mutex::new(cast.collect()))
    }
}
impl Cast {
    /// The IDs of the characters of a film.
    pub fn characters_of(&self, film_id: &str) -> Vec<String> {
        let cast = self.0.lock().unwrap();
        cast.iter().filter(|(film, _)| film == film_id).map(|(_, character)| character.clone()).collect()
    }
    /// In how many films a character is.
    pub fn film_count(&self, character_id: &str) -> i32 {
        self.0.lock().unwrap().iter().filter(|(_, character)| character == character_id).count() as i32
    }
    /// Fails if the character is already in the film.
    fn add(&self, film_id: &str, character_id: &str) -> Result<()> {
        let mut cast = self.0.lock().unwrap();
        let entry = (film_id.to_owned(), character_id.to_owned());
        if cast.contains(&entry) {
            let message = format!("Character with ID {character_id} is already in film with ID {film_id}");
            return Err(invalid(message));
        }
        cast.push(entry);
        Ok(())
    }
    /// Takes a character out of all films.
    fn remove_character(&self, character_id: &str) {
        self.0.lock().unwrap().retain(|(_, character)| character != character_id);
    }
}

/// A film as the database has it.
pub struct Film {
    pub title: &'static str,
    pub episode_id: i32,
    pub opening_crawl: &'static str,
    pub director: &'static str,
    pub producers: &'static [&'static str],
    pub release_date: &'static str,
    pub created: String,
}
/// The films by ID, in the order of the IDs.
pub type FilmsById = BTreeMap<&'static str, Film>;

/// The data of all films.
#[provide]
pub fn films() -> FilmsById {
    [
        (
            "1",
            Film {
                title: "A New Hope",
                episode_id: 4,
                opening_crawl: "It is a period of civil war.\nRebel spaceships, striking\nfrom a hidden base, have \
                                won\ntheir first victory against\nthe evil Galactic Empire.",
                director: "George Lucas",
                producers: &["Gary Kurtz", "Rick McCallum"],
                release_date: "1977-05-25",
                created: now(),
            },
        ),
        (
            "2",
            Film {
                title: "The Empire Strikes Back",
                episode_id: 5,
                opening_crawl: "It is a dark time for the\nRebellion. Although the Death\nStar has been \
                                destroyed,\nImperial troops have driven the\nRebel forces from their hidden\nbase and \
                                pursued them across\nthe galaxy.",
                director: "Irvin Kershner",
                producers: &["Gary Kurtz"],
                release_date: "1980-05-17",
                created: now(),
            },
        ),
        (
            "3",
            Film {
                title: "Return of the Jedi",
                episode_id: 6,
                opening_crawl: "Luke Skywalker has returned to\nhis home planet of Tatooine in\nan attempt to rescue \
                                his\nfriend Han Solo from the\nclutches of the vile gangster\nJabba the Hutt.",
                director: "Richard Marquand",
                producers: &["Howard G. Kazanjian", "George Lucas", "Rick McCallum"],
                release_date: "1983-05-25",
                created: now(),
            },
        ),
    ]
    .into()
}
