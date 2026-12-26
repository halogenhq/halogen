// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '../lang/en.json';
import { wordsOf } from '../test/words';
import type { SharedProps } from './contract.gen';
import { denialParts, errorParts, waysOn } from './error-page';

const t = wordsOf(translations);

const products = { label: 'Products', url: '/admin/products', activePattern: '/admin/products*' };
const dashboard = { label: 'Dashboard', url: '/admin', activePattern: '/admin' };

function shared(panel: object = {}, user: object | null = { id: 1, name: 'Ada' }): Partial<SharedProps> {
    const navigation = user ? [{ items: [dashboard, products] }] : [];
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
        expect(ways(403, '/admin/orders')).toEqual(['Go to Dashboard /admin']);
        expect(ways(429, '/admin/products')).toEqual(['Go to Dashboard /admin', 'Try again']);
    });

    it('never leads to the page that failed', () => {
        expect(ways(500, '/admin')).toEqual(['Go to Products /admin/products', 'Try again']);
        expect(ways(500, '/admin/')).toEqual(['Go to Products /admin/products', 'Try again']);
        expect(ways(500, '/admin/products?sort=-price')).toEqual(['Go to Dashboard /admin', 'Try again']);
        expect(ways(500, '/admin/products/9/edit')).toEqual(['Go to Products /admin/products', 'Try again']);
        const alone = shared({ navigation: [{ items: [dashboard] }] });
        expect(ways(500, '/admin', alone)).toEqual(['Try again']);
        expect(ways(500, '/admin/login', shared({}, null))).toEqual(['Try again']);
    });

    it('leaves out a link of the menu that leaves the panel', () => {
        const links = [
            { label: 'Website', url: 'https://example.com', activePattern: 'https://example.com' },
            { label: 'Horizon', url: '/horizon', activePattern: '/horizon' },
            { ...products, openUrlInNewTab: true },
        ];
        expect(ways(500, '/admin', shared({ navigation: [{ items: [dashboard, ...links] }] }))).toEqual(['Try again']);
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

    it('names the policy that refused only where the server does', () => {
        const unexplained = 'This action is unauthorized.';
        expect(said(unexplained)).toBe('Ask an admin if you need this page');
        expect(said(unexplained, { label: 'Products', policyMethod: 'ProductPolicy::view_any' })).toBe(
            'Products is hidden from you. `ProductPolicy::view_any` refuses it.',
        );
        expect(said(unexplained, { policyMethod: 'ProductPolicy::update' })).toBe(
            'This page is hidden from you. `ProductPolicy::update` refuses it.',
        );
        expect(said(unexplained, { label: 'Products' })).toBe('Products is hidden from you. No policy allows it.');
        expect(said('Only editors publish', { policyMethod: 'PostPolicy::publish' })).toBe(
            'Only editors publish. `PostPolicy::publish` refuses it.',
        );
    });

    it('says of a resource outside its page what hides it', () => {
        expect(denialParts(t, { label: 'Products', policyMethod: 'ProductPolicy::view_any' })).toEqual([
            { text: 'Products is hidden from you. ', isCode: false },
            { text: 'ProductPolicy::view_any', isCode: true },
            { text: ' refuses it.', isCode: false },
        ]);
    });
});
