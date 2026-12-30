//! Ids and lower-case words made ready for the player to read.

/// `word` with its first letter as a capital; the rest stays as it is.
pub fn capital(word: &str) -> String {
    let mut c = word.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// Puts the capital on a text one already holds.
pub fn capitalise(text: &mut String) {
    let Some(first) = text.chars().next().filter(|c| c.is_lowercase()) else {
        return;
    };
    let upper: String = first.to_uppercase().collect();
    text.replace_range(..first.len_utf8(), &upper);
}

/// "bone_spike" as "bone spike".
pub fn spaced(id: &str) -> String {
    id.replace('_', " ")
}

/// "beacon_hill" as "Beacon Hill".
pub fn title(id: &str) -> String {
    let words = id.split('_').filter(|w| !w.is_empty());
    words.map(capital).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_read_as_words_and_keep_their_own_capitals() {
        assert_eq!(capital("élan of the Vale"), "Élan of the Vale");
        assert_eq!(capital(&spaced("ash_choke")), "Ash choke");
        assert_eq!(title("beacon_hill"), "Beacon Hill");
        assert_eq!(title("_the__iron_road_"), "The Iron Road");
        assert_eq!((capital(""), title("")), (String::new(), String::new()));
        for (typed, want) in [("ysolde", "Ysolde"), ("élan", "Élan"), ("O'Neil", "O'Neil"), ("", ""), ("7", "7")] {
            let mut name = typed.to_owned();
            capitalise(&mut name);
            assert_eq!((name.as_str(), capital(typed).as_str()), (want, want));
        }
    }
}
