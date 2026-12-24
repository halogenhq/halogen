// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import axe from 'axe-core';
import { afterEach, describe, expect, it } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { PresenceAvatars } from '@/components/presence-avatars';

afterEach(cleanup);

describe('PresenceAvatars', () => {
    it('names each avatar by its member, counts the rest, and passes axe', async () => {
        const members = ['Ann Le', 'Bob Tran', 'Chi Vo', 'Dung Ho'].map((name, id) => ({ id, name, avatarUrl: null }));
        await render(() => h(PresenceAvatars, { members, label: 'Also here' }));

        const group = screen.getByRole('group', { name: 'Also here' });
        expect(screen.getByRole('img', { name: 'Ann Le' })).toBeTruthy();
        expect(screen.getAllByRole('img')).toHaveLength(3);
        expect(group.textContent).toContain('+1');
        const { violations } = await axe.run(document.body, {
            runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'] },
            rules: { 'color-contrast': { enabled: false } },
        });
        expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual([]);
    });
});
