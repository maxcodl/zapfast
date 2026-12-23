//! Public posts shown in the chat: which page describes the post behind a
//! link. Most sites describe a post themselves; where one does not, or gives
//! its video to nobody, helper sites are asked in turn. Off unless the reader
//! turns it on (`Settings::post_previews`), and only for the links listed.

/// The sites previewed unless the reader edits the list, one
/// `site = first, second, ...` a line: each is asked only when those before it
/// had no answer. Helpers come and go, which is why it can be edited.
pub const SITES: &str = "\
x.com = x.com, fixupx.com, d.fixupx.com, xeezz.com, fxtwitter.com, twitterez.com
twitter.com = x.com, fixupx.com, d.fixupx.com, xeezz.com, fxtwitter.com, twitterez.com
instagram.com = www.instagram.com, oginstagram.com, fxinstagram.com, kkclip.com, toinstagram.com, eeinstagram.com
tiktok.com = www.tiktokez.com, www.tiktokfix.com, www.kktiktok.com, www.tnktok.com
vm.tiktok.com = vm.tnktok.com
vt.tiktok.com = vt.tnktok.com
reddit.com = www.reddit.com, www.vxreddit.com, www.redditez.com, fxreddit.seria.moe, rxddit.com
bsky.app = bsky.app, fxbsky.app, bskx.app, xbsky.app, vxbsky.app, bsyy.app
pixiv.net = www.pixiv.net, www.phixiv.net, www.ppxiv.net
youtube.com = www.youtube.com, koutu.be
youtu.be = youtu.be, koutu.be";

/// The list of 1.2, whose helpers were one a site.
const FIRST_SITES: &str = "\
x.com = fixupx.com
twitter.com = fixupx.com
instagram.com = kkclip.com
instagram.com = www.instagram.com
tiktok.com = www.tnktok.com
reddit.com = www.vxreddit.com
bsky.app = fxbsky.app
pixiv.net = www.phixiv.net
youtube.com = www.youtube.com
youtu.be = youtu.be";

/// Brings a list saved by 1.2 up to date: lines the reader left alone take
/// today's helpers, the others stay as they are.
pub fn update_first_sites(saved: &str) -> String {
    let site = |line: &str| line.split_once('=').map(|(site, _)| site.trim().to_owned());
    saved
        .lines()
        .map(|line| {
            FIRST_SITES
                .lines()
                .any(|first| first == line.trim())
                .then(|| SITES.lines().find(|now| site(now) == site(line)))
                .flatten()
                .unwrap_or(line)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `link`'s host as the lists name it.
fn site_of(link: &reqwest::Url) -> Option<&str> {
    let host = link.host_str()?;
    Some(
        ["www.", "m.", "mobile.", "old."]
            .into_iter()
            .find_map(|prefix| host.strip_prefix(prefix))
            .unwrap_or(host),
    )
}

/// The name of the site `link` leads to, when its posts get a large card.
pub fn site_name(link: &str) -> Option<&'static str> {
    Some(match site_of(&reqwest::Url::parse(link).ok()?)? {
        "x.com" | "twitter.com" => "X",
        "instagram.com" => "Instagram",
        "tiktok.com" | "vm.tiktok.com" | "vt.tiktok.com" => "TikTok",
        "reddit.com" => "Reddit",
        "bsky.app" => "Bluesky",
        "pixiv.net" => "pixiv",
        "youtube.com" | "youtu.be" => "YouTube",
        _ => return None,
    })
}

/// Whether `link` names a video by its address alone.
pub fn names_a_video(link: &str) -> bool {
    site_name(link) == Some("YouTube")
        || site_name(link) == Some("TikTok")
        || reqwest::Url::parse(link).is_ok_and(|url| {
            url.path_segments().is_some_and(|mut parts| {
                parts.any(|part| matches!(part, "reel" | "reels" | "tv" | "video"))
            })
        })
}

/// Whether a video at `link` can play in the chat: YouTube gives other apps
/// its player, never the video.
pub fn plays_here(link: &str) -> bool {
    site_name(link).is_some_and(|name| name != "YouTube")
}

/// The addresses to read about the post at `link`, in the order to ask them,
/// going by the list `sites`; none for a link to any other site. Only the
/// path goes along, and YouTube's video id: the rest of a shared link tells
/// who shared it.
pub fn pages_for(sites: &str, link: &str) -> Vec<String> {
    let Ok(url) = reqwest::Url::parse(link) else {
        return Vec::new();
    };
    // The front page is no post.
    if url.path().len() < 2 {
        return Vec::new();
    }
    let host = site_of(&url);
    let helpers = sites
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(site, _)| host.is_some_and(|host| site.trim().eq_ignore_ascii_case(host)))
        .map_or("", |(_, helpers)| helpers);
    let video = url
        .query_pairs()
        .find(|(name, _)| name == "v")
        .map(|(_, id)| id.into_owned());
    helpers
        .split(',')
        .map(str::trim)
        .filter(|helper| !helper.is_empty())
        .filter_map(|helper| {
            let mut page = reqwest::Url::parse(&format!("https://{helper}/")).ok()?;
            page.set_path(url.path());
            if let Some(video) = &video {
                page.query_pairs_mut().append_pair("v", video);
            }
            Some(page.to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_post_is_read_through_its_helper_without_tracking() {
        let page = |link| pages_for(SITES, link).into_iter().next();
        assert_eq!(
            page("https://x.com/jack/status/20?s=20&t=abc#top").as_deref(),
            Some("https://x.com/jack/status/20")
        );
        assert_eq!(
            page("https://www.instagram.com/p/CUbHf/?igsh=who").as_deref(),
            Some("https://www.instagram.com/p/CUbHf/")
        );
        assert_eq!(
            page("https://m.youtube.com/watch?v=dQw4&si=who").as_deref(),
            Some("https://www.youtube.com/watch?v=dQw4")
        );
        assert_eq!(
            page("https://vm.tiktok.com/ZM1/").as_deref(),
            Some("https://vm.tnktok.com/ZM1/")
        );
    }

    #[test]
    fn other_links_and_broken_lines_have_no_page() {
        for link in [
            "https://example.com/x.com/post",
            "https://notx.com/jack/status/20",
            "https://x.com/",
            "x.com/jack",
        ] {
            assert!(pages_for(SITES, link).is_empty(), "{link}");
        }
        let own = "nonsense\nx.com =\nBsky.app = my.helper, ,other.helper";
        assert!(pages_for(own, "https://x.com/jack/status/20").is_empty());
        assert_eq!(
            pages_for(own, "https://bsky.app/profile/a"),
            [
                "https://my.helper/profile/a",
                "https://other.helper/profile/a"
            ]
        );
    }

    #[test]
    fn a_link_that_names_a_video_is_known_by_its_address() {
        for (link, video, here) in [
            ("https://www.instagram.com/reel/abc/?igsh=who", true, true),
            ("https://www.instagram.com/p/abc/", false, true),
            ("https://www.tiktok.com/@a/video/1", true, true),
            ("https://youtu.be/dQw4", true, false),
            ("https://example.com/video/1", true, false),
        ] {
            assert_eq!(names_a_video(link), video, "{link}");
            assert_eq!(plays_here(link), here, "{link}");
        }
        assert_eq!(site_name("https://mobile.twitter.com/a"), Some("X"));
        assert_eq!(site_name("https://example.com/video/1"), None);
    }
}
