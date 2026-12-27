import { describe, expect, it } from 'vitest';
import type { FieldComponent } from './components';
import {
    formPageWidth,
    hasTitlesBeside,
    isOneCard,
    listCount,
    mainColumn,
    pageCards,
    sharedZone,
    viewPageWidth,
} from './page-cards';
import type { Component, FieldBase, Form, Infolist } from './contract.gen';

const base: FieldBase = { name: 'field', label: 'Field', required: false };

function field(component: FieldComponent['component'], props: Partial<FieldComponent> = {}): FieldComponent {
    return { ...base, ...props, component } as FieldComponent;
}

const section = (props = {}) =>
    ({ component: 'Section', children: [field('TextInput')], ...props }) as unknown as Component;

describe('formPageWidth', () => {
    const form = (components: Component[], props = {}) => ({ components, columns: 1, ...props }) as Form;
    const plain = form([field('TextInput')]);

    it('is the form’s when nothing beside the form needs the page', () => {
        expect(formPageWidth(plain, 'edit', [[], undefined])).toBe('3xl');
        expect(formPageWidth(form(plain.components, { maxWidth: 'lg' }), 'edit', [])).toBe('lg');
        expect(formPageWidth(plain, 'edit', [[{ name: 'comments' }]])).toBeUndefined();
        expect(formPageWidth(form([field('RichEditor')]), 'edit', [])).toBeUndefined();
    });
});

describe('hasTitlesBeside', () => {
    it('puts titles beside the card for sections that take a row each', () => {
        const tabs = {
            component: 'Tabs',
            children: [{ component: 'Tab', children: [section()] }],
        } as unknown as Component;
        expect(hasTitlesBeside([section({ aside: true }), section(), field('TextInput')], 'edit')).toBe(true);
        expect(hasTitlesBeside([section({ columnSpan: 'full' })], 'edit')).toBe(true);
        expect(hasTitlesBeside([section({ columnSpan: 1 }), section()], 'edit')).toBe(false);
        expect(hasTitlesBeside([field('TextInput')], 'edit')).toBe(false);
        expect(hasTitlesBeside([tabs], 'edit')).toBe(false);
    });
});

describe('viewPageWidth', () => {
    const fact = field('TextInput', { name: 'email' });
    const entry = (component: string) => ({ component, name: 'fact', label: 'Fact' }) as unknown as Component;
    const page = { relationManagers: [], headerWidgets: [], footerWidgets: [], subNavigation: [] };
    const width = (infolist: Component[] | undefined, form = {}, beside = {}) =>
        viewPageWidth({
            resource: {
                form: { components: [fact], columns: 1, ...form } as Form,
                infolist: infolist && ({ components: infolist, columns: 2 } as Infolist),
            },
            ...page,
            ...beside,
        });

    it('is the edit page’s for facts, with an infolist or without', () => {
        expect(width(undefined)).toBe('3xl');
        expect(width([entry('TextEntry'), entry('RepeatableEntry')])).toBe('3xl');
        expect(width([entry('TextEntry')], { maxWidth: 'lg' })).toBe('lg');
    });

    it('is the panel’s for an aside, a list alone and what stands beside the facts', () => {
        const row = { component: 'Flex', children: [section(), section()] } as Component;
        expect(width([row], { maxWidth: 'lg' })).toBeUndefined();
        expect(width([entry('RepeatableEntry')])).toBeUndefined();
        expect(width([entry('TextEntry')], {}, { subNavigation: [{}] })).toBeUndefined();
        expect(width([entry('TextEntry')], {}, { relationManagers: [{}] })).toBeUndefined();
    });
});

describe('isOneCard', () => {
    const is = (components: Component[], props = {}) => isOneCard({ components, columns: 1, ...props } as Form, 'edit');

    it('holds for fields alone and for one section', () => {
        expect(is([field('TextInput'), field('Select')])).toBe(true);
        expect(is([section()])).toBe(true);
        expect(is([section({ hiddenOn: ['edit'] }), field('TextInput')])).toBe(true);
    });

    it("doesn't for more cards, a title beside its fields, a layout's own card or a table of contents", () => {
        expect(is([])).toBe(false);
        expect(is([section(), section()])).toBe(false);
        expect(is([section(), field('TextInput')])).toBe(false);
        expect(is([section({ aside: true })])).toBe(false);
        expect(is([{ component: 'Tabs', children: [] } as Component])).toBe(false);
        expect(is([{ component: 'Flex', children: [section(), section()] } as Component])).toBe(false);
        expect(is([section()], { tableOfContents: true })).toBe(false);
    });
});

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

describe('mainColumn', () => {
    const group = (props: object = {}) =>
        ({ component: 'Group', children: [field('TextInput')], ...props }) as Component;
    const flex = (...children: Component[]) => ({ component: 'Flex', children }) as Component;

    it('is the growing column beside a side column, when the row is all that the page shows', () => {
        const main = group();
        const aside = group({ grow: false });
        expect(mainColumn([flex(main, aside)], 'view')).toBe(main);
        expect(mainColumn([flex(aside, main)], 'view')).toBe(main);
        expect(mainColumn([flex(main, group())], 'view')).toBeUndefined();
        expect(mainColumn([flex(main, aside), group()], 'view')).toBeUndefined();
        expect(mainColumn([main], 'view')).toBeUndefined();
    });
});

describe('listCount', () => {
    const list = (props: object = {}) =>
        ({ component: 'RepeatableEntry', name: 'comments', label: 'Comments', children: [], ...props }) as Component;

    it('counts the only list of a section, unless it has a label of its own, is empty or hasn’t loaded', () => {
        const bare = list({ hiddenLabel: true });
        expect(listCount([bare], { comments: [{}, {}] })).toBe(2);
        expect(listCount([bare], { comments: [] })).toBeUndefined();
        expect(listCount([bare], {})).toBeUndefined();
        expect(listCount([list()], { comments: [{}] })).toBeUndefined();
        expect(listCount([bare, field('TextInput')], { comments: [{}] })).toBeUndefined();
    });
});

describe('sharedZone', () => {
    const picker = (name: string, props = {}) => field('DateTimePicker', { name, ...props });
    const range = { component: 'DateRangePicker', label: 'When', children: [picker('starts_at'), picker('ends_at')] };
    const names = (components: unknown[]) =>
        sharedZone(components as Component[], 'edit')?.inputs.map((input) => input.name);

    it('joins the inputs of several fields that pick in one zone, after the last of them', () => {
        const closes = picker('closes_at');
        expect(names([range, closes])).toEqual(['starts_at', 'ends_at', 'closes_at']);
        expect(sharedZone([closes, field('TextInput'), range as Component], 'edit')?.after).toBe(range);
    });

    it('leaves a lone range, another zone and a date without one to themselves', () => {
        expect(names([range])).toBeUndefined();
        expect(names([picker('a'), picker('b', { timezone: 'UTC' })])).toBeUndefined();
        expect(names([picker('a'), picker('b', { withoutTime: true }), picker('c', { withoutTimezone: true })])).toBe(
            undefined,
        );
        expect(names([picker('a'), picker('b', { hiddenOn: ['edit'] })])).toBeUndefined();
    });
});
