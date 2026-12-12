import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { cn } from '@/lib/cn';

const preset = readFileSync(new URL('../../../core/css/preset.css', import.meta.url), 'utf8');
const roles = [...preset.matchAll(/^\s*--text-([a-z]+(?:-[a-z]+)*):/gm)].map(([, role]) => role);

describe('cn', () => {
    it("reads the type roles from the preset's theme", () => {
        expect(roles).toEqual(
            expect.arrayContaining(['count', 'small', 'label', 'section-title', 'page-title', 'stat']),
        );
    });

    it.each(roles)('keeps text-%s before a text color', (role) => {
        expect(cn(`text-${role}`, 'text-muted-foreground')).toBe(`text-${role} text-muted-foreground`);
        expect(cn(`text-${role} tabular-nums`, 'bg-primary-subtle text-primary-text')).toBe(
            `text-${role} tabular-nums bg-primary-subtle text-primary-text`,
        );
    });

    it("keeps the brand monogram's size before its text color", () => {
        expect(cn('rounded-lg bg-foreground text-small font-semibold text-card', undefined)).toBe(
            'rounded-lg bg-foreground text-small font-semibold text-card',
        );
    });

    it.each(roles)('merges text-%s with the font sizes it replaces or that replace it', (role) => {
        expect(cn('text-sm', `text-${role}`)).toBe(`text-${role}`);
        expect(cn(`text-${role}`, 'text-xs')).toBe('text-xs');
        expect(cn('sm:text-2xl', `sm:text-${role}`)).toBe(`sm:text-${role}`);
        expect(cn('text-small', `text-${role}`)).toBe(`text-${role}`);
    });
});
