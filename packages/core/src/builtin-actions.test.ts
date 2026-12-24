import { describe, expect, it } from 'vitest';
import vi from '../lang/vi.json';
import { builtinLabel, hasOwnIcon } from './builtin-actions';
import { registerCatalog } from './catalog';
import type { Action } from './contract.gen';
import { translator } from './i18n';

const action = (name: string, rest: Partial<Action> = {}): Action => ({
    name,
    label: 'Delete',
    requiresConfirmation: false,
    ...rest,
});

describe('the words of a built-in action', () => {
    registerCatalog('/admin/lang/vi.js', vi);
    const t = translator({ panel: { locale: 'vi', catalogUrl: '/admin/lang/vi.js' } });

    it("are the panel's until the host sets them, whichever language the server sends", () => {
        expect(builtinLabel(action('delete'), t)).toBe('Xóa');
        expect(builtinLabel(action('delete', { label: 'Xóa' }), t)).toBe('Xóa');
        expect(builtinLabel(action('delete', { label: 'Thanh lý' }), t)).toBeUndefined();
        expect(builtinLabel(action('replicate', { label: 'Duplicate' }), t)).toBe('Nhân bản');
        expect(builtinLabel(action('replicate', { label: 'Copy to June' }), t)).toBeUndefined();
        expect(builtinLabel(action('publish'), t)).toBeUndefined();
        expect(builtinLabel(action('create', { label: 'New order' }), t, 'order')).toBe(
            t('resources.actions.new', { label: 'order' }),
        );
        expect(builtinLabel(action('create', { label: 'Take an order' }), t, 'order')).toBeUndefined();
    });

    it("draw the host's icon in place of the panel's", () => {
        expect(hasOwnIcon(action('delete', { icon: 'trash' }))).toBe(false);
        expect(hasOwnIcon(action('delete'))).toBe(false);
        expect(hasOwnIcon(action('delete', { icon: 'archive' }))).toBe(true);
        expect(hasOwnIcon(action('publish', { icon: 'trash' }))).toBe(true);
    });
});
