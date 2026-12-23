import { describe, expect, it } from 'vitest';
import type { FieldComponent } from './components';
import { pageCards } from './page-cards';
import type { Component, FieldBase } from './contract.gen';

const base: FieldBase = { name: 'field', label: 'Field', required: false };

function field(component: FieldComponent['component'], props: Partial<FieldComponent> = {}): FieldComponent {
    return { ...base, ...props, component } as FieldComponent;
}

describe('pageCards', () => {
    const title = field('TextInput', { name: 'title' });
    const slug = field('TextInput', { name: 'slug', hiddenOn: ['view'] } as Partial<FieldComponent>);
    const section = (heading: string, children: Component[] = []) =>
        ({ component: 'Section', heading, children }) as Component;

    it('holds each card to a form’s width but one of lists and editors alone, and every card beside an aside', () => {
        const fills = (components: Component[]) => pageCards(components, 'edit').map((card) => card.fills);
        const speakers = { ...field('Repeater', { name: 'speakers' }), children: [] } as Component;
        const body = field('RichEditor', { name: 'body' });
        expect(
            fills([title, speakers, section('Speakers', [speakers, body]), section('Mixed', [title, body])]),
        ).toEqual([false, true, false]);
        const row = { component: 'Flex', children: [section('Content'), section('Status')] } as Component;
        expect(fills([title, row])).toEqual([true, true]);
        expect(fills([{ component: 'Tabs', children: [{ component: 'Tab', children: [row] }] } as Component])).toEqual([
            true,
        ]);
        expect(fills([{ ...section('Account'), aside: true } as Component])).toEqual([true]);
        const grid = { component: 'Grid', children: [section('Content'), section('Status')] };
        expect(fills([{ ...grid, columns: { default: 1 } } as Component])).toEqual([false]);
        expect(fills([{ ...grid, columns: { default: 1, lg: 3 } } as Component])).toEqual([true]);
        expect(fills([{ ...section('Content'), columnSpan: { lg: 2 } } as Component, section('Status')])).toEqual([
            true,
            true,
        ]);
    });

    it('puts each run of loose components in a card of its own between the components that draw theirs (U7)', () => {
        const publishing = section('Publishing');
        const body = field('Textarea', { name: 'body' });
        expect(pageCards([title, slug, publishing, body], 'edit')).toMatchObject([
            { framed: false, components: [title, slug] },
            { framed: true, components: [publishing] },
            { framed: false, components: [body] },
        ]);
        expect(pageCards([title, slug], 'view'), 'a component that the page hides joins no card').toMatchObject([
            { framed: false, components: [title] },
        ]);
    });

    it('leaves the AI access, which draws its own card, out of the card of the fields before it (UX-022)', () => {
        const access = { component: 'AiAccess' } as Component;
        expect(pageCards([title, access], 'edit')).toMatchObject([
            { framed: false, components: [title] },
            { framed: true, components: [access] },
        ]);
    });

    it('frames a main column of sections beside an aside, and tabs in their container', () => {
        const columns = {
            component: 'Flex',
            children: [{ component: 'Group', children: [section('Content'), section('Media')] }, section('Status')],
        } as Component;
        const tabs = { component: 'Tabs', children: [] } as Component;
        expect(pageCards([columns, tabs], 'edit').map(({ framed }) => framed)).toEqual([true, true]);
        const loose = { component: 'Flex', children: [section('Content'), title] } as Component;
        const bare = { component: 'Tabs', contained: false, children: [] } as Component;
        expect(pageCards([loose, bare], 'edit')).toMatchObject([{ framed: false, components: [loose, bare] }]);
    });
});
