import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';

const css = readFileSync(new URL('../css/patterns/section.css', import.meta.url), 'utf8');

it("keeps a collapsed section's inset under its header, as its hidden body held it", () => {
    const closed =
        /&\[data-closed\] > \.section-header,\s*&\[data-closed\] > \.section-aside > \.section-header \{([^}]*)\}/;
    expect(closed.exec(css)?.[1]).toContain('padding-bottom: var(--section-inset);');
});

it("keeps a flat section's header, body and footer apart by the card's padding, which it has no inset for", () => {
    const flat = /&\[data-variant='flat'\] \{([^}]*)\}/;
    const rule = flat.exec(css)?.[1];
    expect(rule).toContain('--section-inset: 0px;');
    expect(rule).toContain('row-gap: var(--section-padding);');
    expect(css).toMatch(
        /& > \* > \.section-body \+ \*,\s*& > \.section-aside > \* > \.section-body \+ \* \{\s*padding-top: var\(--section-padding\);/,
    );
});
