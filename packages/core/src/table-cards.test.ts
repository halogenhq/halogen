import { describe, expect, it } from 'vitest';
import type { Column } from './contract.gen';
import { actsOnTitleLine, cardPlaces } from './table-cards';

const column = (name: string, rest: Partial<Column> = {}) =>
    ({ component: 'TextColumn', name, label: name, ...rest }) as Column;

describe('actsOnTitleLine', () => {
    const acts = (columns: Column[], record = {}) =>
        actsOnTitleLine(
            cardPlaces(columns, 'name', [], { name: 'Rust', posts: 4, email: 'rust@example.com', ...record }),
        );

    it('puts the main action beside the menu where no line parts the title from the facts', () => {
        expect(acts([column('name'), column('posts', { card: 'meta' })])).toBe(true);
        expect(acts([column('name'), column('email', { card: 'description' })])).toBe(false);
    });

    it("counts the title's own description, on the records that have one", () => {
        const columns = [column('name', { description: 'email' } as Partial<Column>)];
        expect(acts(columns)).toBe(false);
        expect(acts(columns, { email: null })).toBe(true);
    });
});
