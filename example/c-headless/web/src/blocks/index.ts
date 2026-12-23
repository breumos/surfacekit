import type { Block } from "../surface.d";
import Hero from "./Hero.astro";
import LatestPosts from "./LatestPosts.astro";
import Snippet from "./Snippet.astro";
import Text from "./Text.astro";

// `astro check` fails here when a component is added in Rust and has no template yet.
export const components: Record<Block["kind"], (props: any) => any> = {
  hero: Hero,
  text: Text,
  snippet: Snippet,
  latest_posts: LatestPosts,
};
