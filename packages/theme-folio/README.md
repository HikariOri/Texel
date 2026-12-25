# @texel/theme-folio

Official Texel Theme API v2 package for the **Folio** Modern Swiss Editorial & Research Press theme. Use in `texel.config.ts` with `texel` 0.2.0-alpha.0.

```ts
import theme from "@texel/theme-folio";
export default { theme };
```

To customize accent color, reading measure, typography, code theme, line numbers, or home page layout, import from `texel/themes/folio`:

```ts
import folio from "texel/themes/folio";

export default {
  theme: folio.configure({
    colorScheme: "system",
    fontFamily: "sans", // 'sans' | 'serif'
    accent: "cobalt", // 'cobalt' | 'vermilion' | 'emerald' | 'carbon' | '#RRGGBB'
    measure: "standard", // 'compact' | 'standard' | 'wide'
    lineNumbers: false,
    codeTheme: { light: "github-light", dark: "github-dark" },
    home: {
      postCount: 6,
      showBooks: true,
      showAuthor: true,
    },
  }),
};
```

The bundled shorthand is `theme: "folio"`. This package provides the strictly scoped pure-white & obsidian-dark Swiss Editorial stylesheet paired with dedicated Folio home, filterable list toolbars, chapter mastheads, and 2-column blog post scrollspy outlines.
