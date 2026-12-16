// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { catalogAt, loadCatalog, registerCatalog } from './catalog';
import { translator } from './i18n';

const moduleOf = (messages: Record<string, string>) =>
    `data:text/javascript,${encodeURIComponent(`export default ${JSON.stringify(messages)};\n`)}`;

describe('the catalog of a page', () => {
    it('is the default export of its module', async () => {
        const url = moduleOf({ 'actions.save': 'Lưu' });
        expect(catalogAt(url)).toEqual({});
        await loadCatalog(url);
        expect(translator({ panel: { locale: 'vi', catalogUrl: url } })('actions.save')).toBe('Lưu');
    });

    it('loads once, however many pages name it', async () => {
        const url = moduleOf({ 'actions.save': 'Enregistrer' });
        const load = loadCatalog(url);
        expect(loadCatalog(url)).toBe(load);
        await load;
        const messages = catalogAt(url);
        await loadCatalog(url);
        expect(catalogAt(url)).toBe(messages);
    });

    it('is another at the URL of other messages', async () => {
        registerCatalog('/admin/lang/en.js?id=1', { 'actions.save': 'Save' });
        registerCatalog('/admin/lang/en.js?id=2', { 'actions.save': 'Keep' });
        expect(catalogAt('/admin/lang/en.js?id=1')['actions.save']).toBe('Save');
        expect(catalogAt('/admin/lang/en.js?id=2')['actions.save']).toBe('Keep');
    });

    it('fails the page whose module fails to load, and is asked for again by the next', async () => {
        const url = 'data:text/javascript,export default {';
        const first = loadCatalog(url);
        await expect(first).rejects.toThrow();
        const second = loadCatalog(url);
        expect(second).not.toBe(first);
        await expect(second).rejects.toThrow();
        expect(catalogAt(url)).toEqual({});
    });
});
