// Written by `surface:types`. Don't edit.

export interface Components {
  hero: { heading: string; lead: string; tone: "plain" | "muted" | "accent"; show_button: boolean; button_label: string; button_link: string; };
  text: { body: string; tone: "plain" | "muted" | "accent"; };
  snippet: { code: string; };
  latest_posts: { heading: string; limit: number; };
}

export interface Collections {
  pages: { title: string; blocks: Block[]; };
  posts: { title: string; summary: string; body: string; };
}

export type Block = {
  [K in keyof Components]: { id: string; kind: K; settings: Components[K] };
}[keyof Components];
