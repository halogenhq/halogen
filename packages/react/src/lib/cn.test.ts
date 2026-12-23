import { colorClass } from '@halogenhq/core';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { declarations, stylesheet } from '../../../core/test/stylesheet';

// The preset's theme variables, which the stylesheet declares whole when it is static.
const theme = [...declarations(await stylesheet([], 'static'), ':root, :host').keys()];
const names = (namespace: string) =>
    theme.flatMap((name) => new RegExp(`^--${namespace}-([a-z]+(?:-[a-z]+)*)$`).exec(name)?.[1] ?? []);
const roles = names('text');
const spacing = names('spacing');
const containers = names('container');

describe('cn', () => {
    it("merges the preset's names in the registry's components", () => {
        const html = renderToStaticMarkup(createElement(Button, { className: 'h-control' }));
        const classes = /class="([^"]*)"/.exec(html)?.[1]?.split(' ');
        expect(classes).toContain('h-control');
        expect(classes).not.toContain('h-8');
    });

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

    it.each(spacing)('merges the spacing %s with the values it replaces or that replace it', (name) => {
        expect(cn('gap-y-4', `gap-y-${name}`)).toBe(`gap-y-${name}`);
        expect(cn(`gap-y-${name}`, 'gap-y-0')).toBe('gap-y-0');
        expect(cn(`gap-x-${name} gap-y-${name}`, 'gap-3')).toBe('gap-3');
        expect(cn('h-8', `h-${name}`)).toBe(`h-${name}`);
    });

    it.each(containers)('merges the container %s with the widths it replaces or that replace it', (name) => {
        expect(cn('max-w-md', `max-w-${name}`)).toBe(`max-w-${name}`);
        expect(cn(`max-w-${name}`, 'max-w-none')).toBe('max-w-none');
    });

    it("keeps the last colour's tone alone, whatever its role", () => {
        expect(cn(colorClass('primary', 'solid'), colorClass('danger', 'solid'))).toBe(colorClass('danger', 'solid'));
        const custom = cn('h-control', colorClass('danger', 'text'), colorClass('custom:brand-2', 'solid')).split(' ');
        expect(custom).toContain('custom-color-brand-2');
        expect(custom).not.toContain('color-danger');
        expect(custom).not.toContain('text-(--tone-text)');
    });

    it("lets a grid's own gap replace GridLayout's field gaps", () => {
        expect(cn('grid gap-x-field-x gap-y-field', 'entry-rows gap-y-0')).toBe(
            'grid gap-x-field-x entry-rows gap-y-0',
        );
        expect(cn('grid gap-x-field-x gap-y-field', 'gap-3')).toBe('grid gap-3');
    });
});
