// The pictures, all built into the game: today's fish, rocks and everything else, exported by tools/export-art.js.
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    platform::collections::HashMap,
    prelude::*,
};

use crate::game::Rules;

include!(concat!(env!("OUT_DIR"), "/art.rs"));

fn decode(images: &mut Assets<Image>, name: &str, bytes: &[u8]) -> Handle<Image> {
    let kind = ImageType::Extension(if name.ends_with(".webp") { "webp" } else { "png" });
    let image = Image::from_buffer(bytes, kind, CompressedImageFormats::NONE, true, ImageSampler::linear(), RenderAssetUsages::default());
    images.add(image.unwrap_or_else(|e| panic!("{name} is not a picture the game can read: {e}")))
}

/// Every picture by its path under assets/, without the ending. A PNG in my-art/ replaces the fish of that name.
#[derive(Resource)]
pub struct Pictures(HashMap<String, Handle<Image>>, Vec<String>);

impl Pictures {
    pub fn get(&self, name: &str) -> Handle<Image> {
        self.0.get(name).unwrap_or_else(|| panic!("no picture {name}")).clone()
    }
    /// Whether this fish is one of your own pictures (so it has no turning views).
    pub fn own(&self, key: &str) -> bool {
        self.1.iter().any(|k| k == key)
    }
}

pub fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut list = HashMap::default();
    for (name, bytes) in ART {
        list.insert(name.rsplit_once('.').map_or(*name, |n| n.0).to_string(), decode(&mut images, name, bytes));
    }
    let mut own = Vec::new();
    for (name, bytes) in MY_ART {
        if let Some(key) = name.strip_suffix(".png") {
            list.insert(format!("fish/{key}"), decode(&mut images, name, bytes));
            own.push(key.to_string());
        }
    }
    commands.insert_resource(Pictures(list, own));
}

/// A picture as a flat thing in the sea, the size today's game draws it, `scale` times over. `at` is where the
/// drawing's own zero point goes.
pub fn thing(rules: &Rules, pictures: &Pictures, name: &str, at: Vec3, scale: f32) -> (Sprite, Transform) {
    let [w, h, cx, cy] = *rules.0.sizes.get(name).unwrap_or_else(|| panic!("no size for {name}"));
    let sprite = Sprite { image: pictures.get(name), custom_size: Some(Vec2::new(w, h) * scale), ..default() };
    (sprite, Transform::from_translation(at + Vec3::new(cx, cy, 0.0) * scale))
}

/// Where the middle of a picture sits from its zero point.
pub fn middle(rules: &Rules, name: &str) -> Vec2 {
    let [_, _, cx, cy] = rules.0.sizes[name];
    Vec2::new(cx, cy)
}
