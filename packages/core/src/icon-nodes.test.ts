import { http } from '@inertiajs/core';
import { describe, expect, it, vi } from 'vitest';
import { iconLabel, iconNode, keepIconNodes, keepPageIconNodes } from './icon-nodes';
import { requestJson } from './writes';

const drawing = (d: string) => [['path', { d }]];

describe('the drawings of a response', () => {
    it('come from the page, each of its props and the parts of the panel', () => {
        keepPageIconNodes({
            iconNodes: { plus: drawing('plus') },
            recordIconNodes: { pin: drawing('pin') },
            resource: { icon: 'newspaper', iconNodes: { newspaper: drawing('newspaper') } },
            'widget:posts': {
                resource: { iconNodes: { star: drawing('star') } },
                recordIconNodes: { x: drawing('x') },
            },
            panel: {
                iconNodes: { house: drawing('house') },
                navigation: [{ items: [], iconNodes: { tag: drawing('tag') } }],
                userMenu: { groups: [], iconNodes: { user: drawing('user') } },
                tenant: { menu: { iconNodes: { building: drawing('building') } } },
            },
            records: { data: [{ id: 1 }] },
        });
        for (const name of ['plus', 'pin', 'newspaper', 'star', 'x', 'house', 'tag', 'user', 'building']) {
            expect(iconNode(name), name).toEqual(drawing(name));
        }
    });

    it("leave out the record's own columns, whatever their names", () => {
        keepPageIconNodes({
            record: { id: 1, iconNodes: { ship: drawing('ship') }, content: { iconNodes: { sun: drawing('sun') } } },
        });
        expect(iconNode('ship')).toBeUndefined();
        expect(iconNode('sun')).toBeUndefined();
    });

    it('stay for the next pages, whose kept props the server leaves out', () => {
        keepPageIconNodes({ panel: { navigation: [{ items: [], iconNodes: { folder: drawing('folder') } }] } });
        keepPageIconNodes({ panel: {}, iconNodes: {} });
        expect(iconNode('folder')).toEqual(drawing('folder'));
    });

    it("come with the icons that a record holds: its form's, its entries' and those of a lazy section", () => {
        keepPageIconNodes({
            optionLabels: {
                parent_id: 'News',
                author_id: [{ value: '1', label: 'Mia' }],
                icon: { mic: drawing('mic') },
            },
            lazyEntries: { venue: { values: {}, iconNodes: { map: drawing('map') } } },
            recordModal: { optionLabels: { icon: { radio: drawing('radio') } } },
            filterForms: { mood: { optionLabels: { icon: { smile: drawing('smile') } } } },
            'relationManager:issues': {
                filterForms: { mood: { optionLabels: { icon: { frown: drawing('frown') } } } },
            },
        });
        keepIconNodes({ content: { optionLabels: { icon: { cat: drawing('cat') } } } });
        keepIconNodes({ states: { values: {}, iconNodes: { dog: drawing('dog') } } });
        for (const name of ['mic', 'map', 'radio', 'smile', 'frown', 'cat', 'dog']) {
            expect(iconNode(name), name).toEqual(drawing(name));
        }
    });

    it("keep an icon set's drawing by its custom name", () => {
        keepPageIconNodes({ panel: { iconNodes: { 'custom:forge-icons-anvil': drawing('anvil') } } });
        expect(iconNode('custom:forge-icons-anvil')).toEqual(drawing('anvil'));
    });

    it('come from a flash and leave out a name that none covers', () => {
        keepIconNodes({ toasts: [{ icon: 'bell' }], iconNodes: { bell: drawing('bell') } });
        keepIconNodes(undefined);
        expect(iconNode('bell')).toEqual(drawing('bell'));
        expect(iconNode('anvil')).toBeUndefined();
    });

    it('come from a JSON answer before its caller reads it', async () => {
        const request = vi.fn(() =>
            Promise.resolve({ status: 200, headers: {}, data: JSON.stringify({ iconNodes: { map: drawing('map') } }) }),
        );
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await requestJson({ method: 'get', url: '/admin/posts/1/record-view' });
        expect(iconNode('map')).toEqual(drawing('map'));
        vi.restoreAllMocks();
    });
});

describe('iconLabel', () => {
    it.each([
        ['mic', 'Mic'],
        ['graduation-cap', 'Graduation cap'],
        ['custom:forge-icons-anvil', 'Forge icons anvil'],
    ])('names %s in words', (name, label) => {
        expect(iconLabel(name)).toBe(label);
    });
});
