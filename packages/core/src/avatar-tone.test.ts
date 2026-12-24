import { describe, expect, it } from 'vitest';
import { avatarClass, avatarTone } from './avatar-tone';

describe('the tone of an avatar', () => {
    it.each([
        ['Minh Nguyen', 0],
        ['Linh Tran', 1],
        ['Bao Le', 4],
    ])('is the same for %s everywhere', (name, tone) => {
        expect(avatarTone(name)).toBe(tone);
    });

    it('is one for a name however its case, its spaces and its marks are written', () => {
        expect(avatarTone('  BAO LE ')).toBe(avatarTone('Bao Le'));
        expect(avatarTone('Trần Hà'.normalize('NFD'))).toBe(avatarTone('Trần Hà'));
    });

    it("doesn't count a role that a panel names its user with", () => {
        expect(avatarTone('Linh Tran (Admin)')).toBe(avatarTone('Linh Tran'));
    });

    it('gives a name without letters a tone too', () => {
        expect(avatarClass('')).toContain('bg-');
    });
});
