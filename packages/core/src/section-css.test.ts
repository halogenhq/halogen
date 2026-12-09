import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';

const css = readFileSync(new URL('../css/patterns/section.css', import.meta.url), 'utf8');

it("keeps a collapsed section's inset under its header, as its hidden body held it", () => {
    const closed =
        /&\[data-closed\] > \.section-header,\s*&\[data-closed\] > \.section-aside > \.section-header \{([^}]*)\}/;
    expect(closed.exec(css)?.[1]).toContain('padding-bottom: var(--section-inset);');
});
