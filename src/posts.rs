//! Public posts shown in the chat: which page describes the post behind a
//! link. Sites such as X and Instagram tell other apps nothing about a post,
//! so a helper site that does is asked in their place. Off unless the reader
//! turns it on (`Settings::post_previews`), and only for the links listed.

/// The sites previewed unless the reader edits the list, one `site = helper`
/// a line. Helpers come and go, which is why it can be edited.
pub const SITES: &str = "\
x.com = fixupx.com
twitter.com = fixupx.com
instagram.com = kkclip.com
tiktok.com = www.tnktok.com
vm.tiktok.com = vm.tnktok.com
vt.tiktok.com = vt.tnktok.com
reddit.com = www.vxreddit.com
bsky.app = fxbsky.app
pixiv.net = www.phixiv.net
youtube.com = www.youtube.com
youtu.be = youtu.be";

/// The address to read about the post at `link`, going by the list `sites`,
/// or `None` for a link to any other site. Only the path goes along, and
/// YouTube's video id: the rest of a shared link tells who shared it.
pub fn page_for(sites: &str, link: &str) -> Option<String> {
    let mut url = reqwest::Url::parse(link).ok()?;
    let host = url.host_str()?;
    let host = ["www.", "m.", "mobile."]
        .into_iter()
        .find_map(|prefix| host.strip_prefix(prefix))
        .unwrap_or(host);
    let helper = sites
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(site, _)| site.trim().eq_ignore_ascii_case(host))
        .map(|(_, helper)| helper.trim().to_owned())?;
    // The front page is no post.
    if url.path().len() < 2 {
        return None;
    }
    let video = url
        .query_pairs()
        .find(|(name, _)| name == "v")
        .map(|(_, id)| id.into_owned());
    let mut page = reqwest::Url::parse(&format!("https://{helper}/")).ok()?;
    page.set_path(url.path());
    if let Some(video) = video {
        page.query_pairs_mut().append_pair("v", &video);
    }
    url = page;
    Some(url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_post_is_read_through_its_helper_without_tracking() {
        let page = |link| page_for(SITES, link);
        assert_eq!(
            page("https://x.com/jack/status/20?s=20&t=abc#top").as_deref(),
            Some("https://fixupx.com/jack/status/20")
        );
        assert_eq!(
            page("https://www.instagram.com/p/CUbHf/?igsh=who").as_deref(),
            Some("https://kkclip.com/p/CUbHf/")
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
            assert_eq!(page_for(SITES, link), None, "{link}");
        }
        let own = "nonsense\nx.com =\nBsky.app = my.helper";
        assert_eq!(page_for(own, "https://x.com/jack/status/20"), None);
        assert_eq!(
            page_for(own, "https://bsky.app/profile/a").as_deref(),
            Some("https://my.helper/profile/a")
        );
    }
}
