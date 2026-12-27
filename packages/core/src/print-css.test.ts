import { expect, it } from 'vitest';
import { declarations, stylesheet } from '../test/stylesheet';

it('prints every column of a list whole, outside the layers so that no utility cuts it', async () => {
    const css = await stylesheet(['truncate', 'whitespace-nowrap']);
    const cell = declarations(css, '[data-halogen-table] table :is(th, td)', '@media print');
    expect(cell.get('white-space')).toBe('normal');
    expect(cell.get('width')).toBe('auto !important');
    expect(css, 'at the top of the stylesheet').toMatch(/^@media print \{$/m);
});
