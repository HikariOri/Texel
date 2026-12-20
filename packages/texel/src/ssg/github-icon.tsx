import React from 'react';
import type { Icon } from '@primer/octicons-react';

// Remove Octicons' inline vertical-align so all alignment comes from the CSP-safe stylesheet.
const alignment = { style: { verticalAlign: undefined } } satisfies React.SVGProps<SVGSVGElement>;

export function GitHubIcon({icon: Glyph, size=16}: {icon: Icon; size?: number}) {
  return <Glyph {...alignment} className="tx-gh-only" size={size}/>;
}
