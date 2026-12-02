//! Project links (shown in Help ▸, the About dialog, the start screen and the header's Feedback
//! button).
//!
//! ADD Effect is ADD Individual Solutions Ltd's modified version of EffectCraft. Its links point
//! only at this fork's public GitHub repository and issue tracker; the ArtCraft community, website
//! and sibling-app links of the original are not part of ADD Effect.

pub const APP_NAME: &str = "ADD Effect";
pub const APP_SLUG: &str = "add-effect";
pub const GITHUB: &str = "https://github.com/DanielPierre2023/add-effect";
pub const ISSUES: &str = "https://github.com/DanielPierre2023/add-effect/issues";
/// The app's web page: its repository (Help ▸ Online Tutorials opens it).
pub const APP_PAGE: &str = GITHUB;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_point_at_this_repository() {
        assert!(GITHUB.ends_with(&format!("/DanielPierre2023/{APP_SLUG}")));
        assert!(ISSUES.starts_with(GITHUB) && APP_PAGE.starts_with("https://"));
    }

    #[test]
    fn the_original_community_commands_are_not_offered() {
        for id in ["help.discord", "help.website", "help.appPage", "help.sibling"] {
            assert!(crate::cmd::find(id).is_none(), "{id}");
        }
    }
}
