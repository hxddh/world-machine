//! The address that shows a friend one morning and what was put down in it,
//! and lets them try the same.

use crate::text;
use harbour::{Harbour, Invite};

/// The address of today, once something is down.
pub fn address(harbour: &Harbour) -> Option<String> {
    let invite = harbour.invite()?;
    Some(format!("https://{}#{}", text::PAGE, invite.name()))
}

/// The morning an address, or only what is after its `#`, tells of,
/// whatever was said around it when it was sent.
pub fn read(address: &str) -> Option<Invite> {
    let name = |text: &str| {
        let ours = |letter: char| letter.is_ascii_alphanumeric() || letter == '.';
        let end = text.find(|letter| !ours(letter)).unwrap_or(text.len());
        let name = &text[..end];
        // A full stop after it is no part of it, unless it is.
        Invite::read(name).or_else(|| Invite::read(name.strip_suffix('.')?))
    };
    address.split('#').rev().find_map(|part| name(part.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_leads_to_the_morning_it_was_made_on() {
        let mut harbour = Harbour::new(3);
        assert_eq!(address(&harbour), None);
        harbour.put(harbour.offer()[1], 4).unwrap();
        let sent = address(&harbour).unwrap();
        assert!(sent.len() < 110, "{sent}");
        assert_eq!(read(&format!(" {sent}\n")), harbour.invite());
        for around in [
            "看 {} 呀",
            "{}。",
            "{}.",
            "({})",
            "{}?fbclid=x1#y",
            "{}\nTry it!",
        ] {
            let said = around.replace("{}", &sent);
            assert_eq!(read(&said), harbour.invite(), "{said}");
        }
        for other in ["", "https://example.com", "#", "hello"] {
            assert_eq!(read(other), None);
        }
    }
}
