use surfacekit::settings;

settings! {
    pub struct Post {
        "Title" title: String = String::new(),
    }
}

crate::collection!("posts", Post);
