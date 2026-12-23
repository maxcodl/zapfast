//! Sticker search: by emoji, by words that name an emoji, and by pack name.
//!
//! Stickers carry the emojis they express in their metadata. Typing 😂 finds
//! stickers tagged 😂, typing "laugh" finds them through the emoji's name, and
//! typing part of a pack's name lists that pack. The tags people give a
//! sticker themselves, words and emojis, find it too.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use crate::model::StickerPack;

/// The same emoji with or without its presentation selector compares equal.
pub(crate) fn plain(emoji: &str) -> String {
    emoji.chars().filter(|c| *c != '\u{fe0f}').collect()
}

/// Emojis a search term names: the emoji itself, or every emoji with a word
/// starting like it in its name, a shortcode, or the everyday words the emoji
/// search knows, so "laugh" and "happy" find what they mean. Two letters must
/// be a whole word: "hi" is a greeting, not the start of "high".
fn named_emojis(word: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    if let Some(emoji) = emojis::get(word) {
        found.insert(plain(emoji.as_str()));
        return found;
    }
    let word = crate::util::search_key(word);
    if word.chars().count() < 2 {
        return found;
    }
    for emoji in emojis::iter() {
        let matches = |text: &str| {
            text.split(|c: char| !c.is_alphanumeric()).any(|known| {
                if word.chars().count() < 3 {
                    known == word
                } else {
                    known.starts_with(&word)
                        // "laughing", "cats": the known word with an ending.
                        || (known.len() > 2
                            && word
                                .strip_prefix(known)
                                .is_some_and(|end| ["s", "es", "ed", "ing"].contains(&end)))
                }
            })
        };
        let named = matches(&emoji.name().to_lowercase())
            || matches(crate::ui::picker::keywords(emoji))
            || emoji.shortcodes().any(|code| code == word || matches(code));
        if named {
            found.insert(plain(emoji.as_str()));
        }
    }
    found
}

/// Where a search looks: the picker's lists and each sticker's emojis.
pub struct Library<'a> {
    pub recent: &'a [PathBuf],
    pub favorites: &'a [PathBuf],
    pub packs: &'a [StickerPack],
    pub received: &'a [PathBuf],
    pub emojis: &'a HashMap<PathBuf, Vec<String>>,
    /// The reader's own tags, as typed.
    pub tags: &'a BTreeMap<PathBuf, String>,
}

/// Stickers matching `query`, favorites and recent ones first, received ones
/// last, each once.
pub fn search(library: &Library<'_>, query: &str) -> Vec<PathBuf> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    use unicode_segmentation::UnicodeSegmentation;
    // Every word or emoji in the query must be matched by the sticker.
    let terms: Vec<(String, HashSet<String>)> = query
        .split_whitespace()
        .flat_map(|word| {
            if emojis::get(word).is_some() || word.chars().all(|c| !c.is_alphanumeric()) {
                word.graphemes(true).collect::<Vec<_>>()
            } else {
                vec![word]
            }
        })
        .map(|word| (crate::util::search_key(word), named_emojis(word)))
        .collect();
    let tagged = |path: &PathBuf| {
        let own = library.tags.get(path).map_or("", String::as_str);
        let words = crate::util::search_key(own);
        let emojis: HashSet<String> = library
            .emojis
            .get(path)
            .into_iter()
            .flatten()
            .cloned()
            .chain(crate::sticker_meta::clean_emojis(own))
            .map(|emoji| plain(&emoji))
            .collect();
        !terms.is_empty()
            && terms.iter().all(|(word, named)| {
                named.iter().any(|emoji| emojis.contains(emoji))
                    || (!word.is_empty() && words.contains(word))
            })
    };
    let needle = crate::util::search_key(query);
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    let everything = library
        .favorites
        .iter()
        .chain(library.recent)
        .chain(library.packs.iter().flat_map(|pack| &pack.stickers))
        .chain(library.received);
    for path in everything {
        if tagged(path) && seen.insert(path.clone()) {
            found.push(path.clone());
        }
    }
    for pack in library.packs {
        if crate::util::search_key(&pack.name).contains(&needle) {
            for path in &pack.stickers {
                if seen.insert(path.clone()) {
                    found.push(path.clone());
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(name: &str, stickers: &[&str]) -> StickerPack {
        StickerPack {
            name: name.into(),
            dir: PathBuf::from(format!("/packs/{name}")),
            stickers: stickers.iter().map(PathBuf::from).collect(),
            local: false,
        }
    }

    fn library_search(query: &str) -> Vec<String> {
        let emojis: HashMap<PathBuf, Vec<String>> = [
            ("/fav/laugh.webp", vec!["😂"]),
            ("/fav/love.webp", vec!["❤️", "😍"]),
            ("/packs/Ducks/1.webp", vec!["🦆", "😂"]),
            ("/recent/frog.webp", vec!["🐸"]),
            ("/received/cat.webp", vec!["🐱"]),
        ]
        .into_iter()
        .map(|(path, emojis)| {
            (
                PathBuf::from(path),
                emojis.into_iter().map(str::to_owned).collect(),
            )
        })
        .collect();
        let favorites = [
            PathBuf::from("/fav/laugh.webp"),
            PathBuf::from("/fav/love.webp"),
        ];
        let recent = [
            PathBuf::from("/recent/frog.webp"),
            PathBuf::from("/fav/laugh.webp"),
        ];
        let packs = [
            pack("Ducks", &["/packs/Ducks/1.webp", "/packs/Ducks/2.webp"]),
            pack("Bom dia", &["/packs/Bom dia/1.webp"]),
            pack("Café", &["/packs/Café/1.webp"]),
        ];
        let received = [PathBuf::from("/received/cat.webp")];
        search(
            &Library {
                recent: &recent,
                favorites: &favorites,
                packs: &packs,
                received: &received,
                emojis: &emojis,
                tags: &[(
                    PathBuf::from("/packs/Bom dia/1.webp"),
                    "Paimon hungry 🍔".to_owned(),
                )]
                .into(),
            },
            query,
        )
        .into_iter()
        .map(|path| path.display().to_string())
        .collect()
    }

    #[test]
    fn an_emoji_finds_the_stickers_tagged_with_it_once() {
        assert_eq!(
            library_search("😂"),
            vec!["/fav/laugh.webp", "/packs/Ducks/1.webp"]
        );
        // The heart matches with or without its presentation selector.
        assert_eq!(library_search("❤"), vec!["/fav/love.webp"]);
    }

    #[test]
    fn a_word_finds_stickers_through_the_emoji_it_names() {
        assert_eq!(library_search("frog"), vec!["/recent/frog.webp"]);
        assert_eq!(
            library_search("DUCK"),
            vec!["/packs/Ducks/1.webp", "/packs/Ducks/2.webp"]
        );
    }

    /// 😂 is officially "face with tears of joy": none of these words are in
    /// its name, and all of them are what people type.
    #[test]
    fn everyday_words_find_a_sticker_and_parts_of_words_do_not() {
        for query in ["laugh", "Laughing", "lol", "funny", "happy"] {
            let found = library_search(query);
            assert!(
                found.contains(&"/fav/laugh.webp".to_owned()),
                "{query}: {found:?}"
            );
        }
        assert_eq!(library_search("love"), vec!["/fav/love.webp"]);
        assert!(library_search("yes").is_empty(), "not the eyes of 😍");
    }

    #[test]
    fn a_pack_name_lists_the_whole_pack() {
        assert_eq!(library_search("bom"), vec!["/packs/Bom dia/1.webp"]);
        assert!(library_search("   ").is_empty());
        assert!(library_search("zzzz").is_empty());
    }

    #[test]
    fn your_own_words_and_emojis_find_a_sticker() {
        for query in ["paimon", "HUNGRY paimon", "🍔", "burger"] {
            assert_eq!(
                library_search(query),
                vec!["/packs/Bom dia/1.webp"],
                "{query}"
            );
        }
        assert!(
            library_search("paimon frog").is_empty(),
            "every word counts"
        );
    }

    #[test]
    fn a_pack_name_ignores_accents() {
        assert_eq!(library_search("cafe"), vec!["/packs/Café/1.webp"]);
        assert_eq!(library_search("CAFÉ"), vec!["/packs/Café/1.webp"]);
    }

    #[test]
    fn a_sticker_only_in_received_is_found() {
        assert_eq!(library_search("🐱"), vec!["/received/cat.webp"]);
    }
}
