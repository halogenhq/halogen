import { expect, it } from 'vitest';
import { declarations, stylesheet } from '../test/stylesheet';

it('prints every column of a list whole, outside the layers so that no utility cuts it', async () => {
    const css = await stylesheet(['truncate', 'whitespace-nowrap']);
    const cell = declarations(css, '[data-halogen-table] table :is(th, td)', '@media print');
    expect(cell.get('white-space')).toBe('normal');
    expect(cell.get('width')).toBe('auto !important');
    expect(css, 'at the top of the stylesheet').toMatch(/^@media print \{$/m);
});

it("prints the part of an element that prints alone at the sheet's own start", async () => {
    const css = await stylesheet();
    const around = declarations(css, ':is(html, body, body *):has(.halogen-prints-alone)', '@media print');
    expect(Object.fromEntries(around)).toMatchObject({
        display: 'block',
        position: 'static',
        inset: '0 0 auto',
        translate: 'none !important',
        transform: 'none',
    });
    const others = ':not(:has(.halogen-prints-alone), .halogen-prints-alone, .halogen-prints-alone *)';
    const rest = declarations(css, `body:has(.halogen-prints-alone) ${others}`, '@media print');
    expect(rest.get('display')).toBe('none !important');
});
