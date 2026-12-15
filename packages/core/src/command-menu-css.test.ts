import { expect, it } from 'vitest';
import { declarations, stylesheet } from '../test/stylesheet';

it("highlights a command and draws its key hints on the menus' accent rather than the inset tone", async () => {
    const highlighted = "[data-slot='command-item'][data-highlighted]";
    const marks = declarations(
        await stylesheet(['command-menu']),
        `.command-menu ${highlighted}, .command-menu [data-slot='kbd']`,
    );
    expect(marks.get('background-color')).toBe('var(--accent)');
});
