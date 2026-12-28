// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '../lang/en.json';
import { wordsOf } from '../test/words';
import type { SharedProps } from './contract.gen';
import { denialParts, errorParts, parentItem, waysOn } from './error-page';

const t = wordsOf(translations);

const products = { label: 'Products', url: '/admin/products', activePattern: '/admin/products*' };

function shared(panel: object = {}, user: object | null = { id: 1, name: 'Ada' }): Partial<SharedProps> {
    const navigation = user ? [{ items: [products] }] : [];
    return {
        panel: { path: '/admin', brandName: 'Acme', loginUrl: '/admin/login', navigation, ...panel },
        auth: { user },
    } as unknown as SharedProps;
}

function ways(status: number, path: string, props = shared()) {
    window.history.replaceState(null, '', path);
    return waysOn(props, t, { error: { status, message: '' } }).map((way) =>
        'url' in way ? `${way.label} ${way.url}` : way.label,
    );
}

afterEach(() => {
    vi.restoreAllMocks();
    window.history.replaceState(null, '', '/');
});

describe('waysOn', () => {
    it('leads first to a page of the panel, and back or again second', () => {
        vi.spyOn(window.history, 'length', 'get').mockReturnValue(2);
        expect(ways(404, '/admin/missing')).toEqual(['Go to Dashboard /admin', 'Go back']);
        expect(ways(404, '/admin/products/9')).toEqual(['Go to Products /admin/products', 'Go back']);
        expect(ways(403, '/admin/orders')).toEqual(['Go to Dashboard /admin', 'Go back']);
        expect(ways(403, '/admin/products/9/edit')).toEqual(['Go to Products /admin/products']);
        expect(ways(429, '/admin/products')).toEqual(['Go to Dashboard /admin', 'Try again']);
    });

    it('never leads to the page that failed', () => {
        expect(ways(500, '/admin')).toEqual(['Go to Products /admin/products', 'Try again']);
        expect(ways(500, '/admin/')).toEqual(['Go to Products /admin/products', 'Try again']);
        expect(ways(500, '/admin/products?sort=-price')).toEqual(['Go to Dashboard /admin', 'Try again']);
        expect(ways(500, '/admin/products/9/edit')).toEqual(['Go to Products /admin/products', 'Try again']);
        expect(ways(500, '/admin/login', shared({}, null))).toEqual(['Try again']);
    });

    it('leaves out a link of the menu that leaves the panel', () => {
        const links = [
            { label: 'Website', url: 'https://example.com', activePattern: 'https://example.com' },
            { label: 'Horizon', url: '/horizon', activePattern: '/horizon' },
            { ...products, openUrlInNewTab: true },
        ];
        expect(ways(500, '/admin', shared({ navigation: [{ items: links }] }))).toEqual(['Try again']);
    });

    it('leads to the home that the panel sets where the menu holds it, and to a page of the menu or back where not', () => {
        vi.spyOn(window.history, 'length', 'get').mockReturnValue(2);
        const orders = { label: 'Orders', url: '/admin/orders', activePattern: '/admin/orders*' };
        const elsewhere = shared({ homeUrl: '/admin/orders', navigation: [{ items: [products, orders] }] });
        expect(ways(403, '/admin/reports', elsewhere)).toEqual(['Go to Orders /admin/orders']);
        const outside = shared({ homeUrl: 'https://example.com', navigation: [{ items: [products] }] });
        expect(ways(404, '/admin/reports', outside)).toEqual(['Go to Products /admin/products', 'Go back']);
        expect(ways(403, '/admin/orders', shared({ homeUrl: null }))).toEqual(['Go to Products /admin/products']);
        const nowhere = shared({ homeUrl: '/admin/orders', navigation: [{ items: [] }] });
        expect(ways(403, '/admin/reports', nowhere)).toEqual(['Go back']);
    });

    it('never leads to a cluster that may open the page that failed', () => {
        const site = { label: 'Site', url: '/admin/site', activePattern: '/admin/site*', isCluster: true };
        const panel = { navigation: [{ items: [site, products] }] };
        expect(ways(500, '/admin/site/settings', shared(panel))).toEqual(['Go to Dashboard /admin', 'Try again']);
        expect(parentItem(shared(panel))).toBeUndefined();
        expect(ways(500, '/admin/site/pages/9/edit', shared(panel))).toEqual(['Go to Site /admin/site', 'Try again']);
        expect(ways(500, '/admin/products/desk-lamp', shared(panel))[0]).toBe('Go to Products /admin/products');
    });

    it('leads a user outside a tenant to their tenants, and keeps the way back', () => {
        vi.spyOn(window.history, 'length', 'get').mockReturnValue(2);
        const outside = shared({ navigation: undefined, tenant: null });
        expect(ways(403, '/admin/acme/orders', outside)).toEqual(['Go to Dashboard /admin', 'Go back']);
        expect(ways(403, '/admin', outside)).toEqual(['Go back']);
        expect(ways(403, '/admin/orders', shared({ navigation: undefined }))).toEqual(['Go back']);
    });

    it('offers a guest the login', () => {
        expect(ways(404, '/admin/missing', shared({}, null))).toEqual(['Log in /admin/login']);
    });
});

describe('errorParts', () => {
    const said = (message: string, denial?: object, description?: string) =>
        errorParts(t, { error: { status: 403, message }, denial, description })
            .map(({ text, isCode }) => (isCode ? `\`${text}\`` : text))
            .join('');

    it('names the policy to check only where the server does', () => {
        const unexplained = 'This action is unauthorized.';
        expect(said(unexplained)).toBe('Ask an admin if you need this page');
        expect(said(unexplained, { label: 'Products', policyMethod: 'ProductPolicy::view_any' })).toBe(
            'Products is hidden from you. Check `ProductPolicy::view_any`.',
        );
        expect(said(unexplained, { policyMethod: 'ProductPolicy::update' })).toBe(
            'This page is hidden from you. Check `ProductPolicy::update`.',
        );
        expect(said(unexplained, { label: 'Products' })).toBe('Products is hidden from you. No policy allows it.');
        expect(said('Only editors publish', { policyMethod: 'PostPolicy::publish' })).toBe(
            'Only editors publish. Check `PostPolicy::publish`.',
        );
    });

    it("gives the ID that the server's log has of a failure", () => {
        expect(errorParts(t, { error: { status: 500, message: 'Server Error' }, requestId: '4bf92f' })).toEqual([
            { text: 'Try again later. ', isCode: false },
            { text: 'Request ID: ', isCode: false },
            { text: '4bf92f', isCode: true },
        ]);
    });

    it('says of a resource outside its page what hides it', () => {
        expect(denialParts(t, { label: 'Products', policyMethod: 'ProductPolicy::view_any' })).toEqual([
            { text: 'Products is hidden from you. Check ', isCode: false },
            { text: 'ProductPolicy::view_any', isCode: true },
            { text: '.', isCode: false },
        ]);
    });
});
