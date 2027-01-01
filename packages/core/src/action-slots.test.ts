import { describe, expect, it } from 'vitest';
import { headerSlots, rowSlots, menusOf } from './action-slots';
import type { Action, ActionGroup } from './contract.gen';
import { menuPlacement, quietItem } from './action-look';

const action = (name: string, rest: Partial<Action> = {}): Action => ({
    name,
    label: name,
    requiresConfirmation: false,
    ...rest,
});
const edit = action('edit');
const archive = action('archive');
const destroy = action('delete', { color: 'danger' });

describe('headerSlots', () => {
    const publish = action('publish', { color: 'success' });
    const purge = action('purge', { color: 'danger' });
    const shown = () => true;

    it('fills one primary action, sets the destructive ones apart and keeps the others in order', () => {
        const items = [publish, destroy, archive, edit, purge];
        expect(headerSlots(items, shown, 'edit')).toEqual({
            primary: publish,
            rest: [archive, edit],
            folded: [],
            destructive: [destroy, purge],
        });
        expect(headerSlots(items, shown, 'auto').primary).toBe(publish);
        expect(headerSlots(items, shown, 'outlined').primary, 'one place on every page of the record').toBe(publish);
        expect(headerSlots(items, shown, 'none')).toEqual({
            primary: undefined,
            rest: [publish, archive, edit],
            folded: [],
            destructive: [destroy, purge],
        });
        expect(headerSlots(items, (action) => action !== publish, 'edit').primary).toBe(edit);
        expect(headerSlots([archive, { ...publish, outlined: true }], shown, 'auto').primary).toBeUndefined();
    });
});

describe('rowSlots', () => {
    const feature = action('feature');
    const view = action('view');

    it('shows the first action that is no danger and no page the row opens inline, and the rest in a menu', () => {
        expect(rowSlots([edit, feature, archive, destroy], true)).toEqual({
            primary: feature,
            menu: { group: [edit, archive, destroy] },
        });
        expect(rowSlots([destroy], true)).toEqual({ menu: { group: [destroy] } });
    });

    it('shows the built-in Edit inline in a table whose rows open nothing', () => {
        expect(rowSlots([edit, destroy], false).primary).toBe(edit);
        expect(rowSlots([view, edit], true).primary).toBeUndefined();
    });

    it('keeps a single group as the menu, and shows joined buttons inline', () => {
        const group = { group: [edit, destroy], label: 'More' };
        const joined = { group: [archive, feature], buttonGroup: true };
        expect(rowSlots([group], true)).toEqual({ menu: group });
        expect(rowSlots([joined, group], true)).toEqual({ primary: joined, menu: group });
    });
});

describe('a menu of actions', () => {
    it('is the group itself, or each section of a joined one', () => {
        const group = { group: [edit] } as ActionGroup;
        const joined = { buttonGroup: true, group: [archive, group] } as ActionGroup;
        expect(menusOf(edit)).toEqual([]);
        expect(menusOf(group)).toEqual([group]);
        expect(menusOf(joined)).toEqual([group]);
    });

    it('opens under the end of its trigger, or where the group says', () => {
        expect(menuPlacement(null)).toEqual({ side: 'bottom', align: 'end' });
        expect(menuPlacement('top-start')).toEqual({ side: 'top', align: 'start' });
        expect(menuPlacement('left')).toEqual({ side: 'left', align: 'center' });
    });
});

it("draws a row's one button as a link without a color, unless the action sets its view", () => {
    expect(quietItem({ ...edit, color: 'danger' })).toEqual({ ...edit, view: 'link', size: 'md', color: undefined });
    expect(quietItem({ ...edit, size: 'sm' })).toMatchObject({ size: 'sm' });
    const button = { ...edit, view: 'button' as const };
    expect(quietItem(button)).toBe(button);
});
