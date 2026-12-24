use crate::framework::discover::Cx;
use surfacekit::settings;

settings! {
    pub struct LatestPosts {
        "How many" limit: u32 = 3,
    }
}

crate::component!("latest_posts", LatestPosts, |list: LatestPosts, cx: &Cx| {
    let posts = cx.entries("posts");
    format!("<ul>{}</ul>", "<li></li>".repeat(posts.len().min(list.limit as usize)))
});
