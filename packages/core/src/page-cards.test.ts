import { describe, expect, it } from 'vitest';
import type { AnyComponent, FieldComponent } from './components';
import { pageCards } from './page-cards';
import type { FieldBase } from './contract.gen';

const base: FieldBase = { name: 'field', label: 'Field', required: false };

function field(component: FieldComponent['component'], props: Partial<FieldComponent> = {}): FieldComponent {
    return { ...base, ...props, component } as FieldComponent;
}

describe('pageCards', () => {
    const title = field('TextInput', { name: 'title' });
    const slug = field('TextInput', { name: 'slug', hiddenOn: ['view'] } as Partial<FieldComponent>);
    const section = (heading: string, children: AnyComponent[] = []) =>
        ({ component: 'Section', heading, children }) as AnyComponent;

    it('puts each run of loose components in a card of its own between the components that draw theirs (U7)', () => {
        const publishing = section('Publishing');
        const body = field('Textarea', { name: 'body' });
        expect(pageCards([title, slug, publishing, body], 'edit')).toEqual([
            { framed: false, components: [title, slug] },
            { framed: true, components: [publishing] },
            { framed: false, components: [body] },
        ]);
        expect(pageCards([title, slug], 'view'), 'a component that the page hides joins no card').toEqual([
            { framed: false, components: [title] },
        ]);
    });

    it('leaves the AI access, which draws its own card, out of the card of the fields before it (UX-022)', () => {
        const access = { component: 'AiAccess' } as AnyComponent;
        expect(pageCards([title, access], 'edit')).toEqual([
            { framed: false, components: [title] },
            { framed: true, components: [access] },
        ]);
    });

    it('frames a main column of sections beside an aside, and tabs in their container', () => {
        const columns = {
            component: 'Flex',
            children: [{ component: 'Group', children: [section('Content'), section('Media')] }, section('Status')],
        } as AnyComponent;
        const tabs = { component: 'Tabs', children: [] } as AnyComponent;
        expect(pageCards([columns, tabs], 'edit').map(({ framed }) => framed)).toEqual([true, true]);
        const loose = { component: 'Flex', children: [section('Content'), title] } as AnyComponent;
        const bare = { component: 'Tabs', contained: false, children: [] } as AnyComponent;
        expect(pageCards([loose, bare], 'edit')).toEqual([{ framed: false, components: [loose, bare] }]);
    });
});
