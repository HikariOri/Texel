# @texel/theme-folio

Official Texel Theme API v2 package for the **Folio** academic monograph & editorial press theme. Use in `texel.config.ts` with `texel` 0.2.0-alpha.0.

```ts
import theme from "@texel/theme-folio";
export default { theme };
```

To customize accent ink, reading measure, typography, code theme, line numbers, or drop caps, import from `texel/themes/folio`:

```ts
import folio from "texel/themes/folio";

export default {
  theme: folio.configure({
    colorScheme: "system",
    fontFamily: "serif",
    accent: "prussian", // 'prussian' | 'burgundy' | 'forest' | 'slate' | '#RRGGBB'
    measure: "standard", // 'compact' | 'standard' | 'wide'
    lineNumbers: false,
    codeTheme: { light: "github-light", dark: "github-dark" },
    dropCap: false,
  }),
};
```

The bundled shorthand is `theme: "folio"`. This package provides the scoped archival-paper & observatory-dark stylesheet with Booktabs three-line tables, monograph theorem plates, hardcover bookshelf cards, and reduced-motion support.
