import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { parseSync, Visitor, type ESTree } from 'vite';
import { describe, expect, it } from 'vitest';

// The registry's Button keeps shadcn's look, which Halogen's controls replace wherever the renderer composes one: a
// test of each place would miss the next one, so this reads every composition in the renderer's sources.
const src = fileURLToPath(new URL('..', import.meta.url));

// The registry's own buttons, by the variant each draws without one: an alert dialog's Cancel is an outline Button.
const BUTTONS: Record<string, { from: string; variant: string }> = {
    Button: { from: '@/components/ui/button', variant: 'default' },
    AlertDialogAction: { from: '@/components/ui/alert-dialog', variant: 'default' },
    AlertDialogCancel: { from: '@/components/ui/alert-dialog', variant: 'outline' },
};

type Composition = { at: string; variant: string; size: string; className: string };

function compositions(): Composition[] {
    const found: Composition[] = [];
    const files = readdirSync(src, { recursive: true, encoding: 'utf8' }).filter(
        (file) =>
            file.endsWith('.tsx') &&
            !file.startsWith('components/ui/') &&
            !file.endsWith('.test.tsx') &&
            !/^components\/patterns\/(alert-dialog|button)\.tsx$/.test(file),
    );
    for (const file of files) {
        const text = readFileSync(src + file, 'utf8');
        const imported = Object.keys(BUTTONS).filter((tag) => text.includes(`from '${BUTTONS[tag].from}'`));
        if (imported.length === 0) continue;
        const textOf = (node: ESTree.Span | null | undefined) => (node ? text.slice(node.start, node.end) : '');
        const at = (node: ESTree.Span) => `${file}:${text.slice(0, node.start).split('\n').length}`;
        const literal = (value: ESTree.Node | null) =>
            value?.type === 'Literal' && typeof value.value === 'string' ? value.value : '';
        new Visitor({
            JSXOpeningElement(node) {
                const tag = textOf(node.name);
                const attributes = node.attributes.filter((attribute) => attribute.type === 'JSXAttribute');
                // A spread is a trigger's, whose classes the action trigger's tests check.
                if (!imported.includes(tag) || attributes.length < node.attributes.length) return;
                const attribute = (name: string) => attributes.find((attribute) => textOf(attribute.name) === name);
                const variant = attribute('variant');
                const size = attribute('size');
                found.push({
                    at: at(node),
                    variant: variant ? literal(variant.value) : BUTTONS[tag].variant,
                    size: size ? literal(size.value) : 'default',
                    className: textOf(attribute('className')?.value),
                });
            },
            ObjectExpression(node) {
                if (!imported.includes('Button')) return;
                const properties = node.properties.filter((property) => property.type === 'Property');
                const property = (name: string) => properties.find(({ key }) => textOf(key) === name);
                const variant = property('variant');
                if (!variant || literal(variant.value) !== 'outline') return;
                const size = property('size');
                found.push({
                    at: at(node),
                    variant: 'outline',
                    size: size ? literal(size.value) : 'default',
                    className: textOf(property('className')?.value),
                });
            },
        }).visit(parseSync(file, text).program);
    }
    return found;
}

const all = compositions();

describe('every registry button that the renderer composes', () => {
    it('finds the compositions', () => {
        expect(all.length).toBeGreaterThan(50);
    });

    // P72: the registry's outline is the page's grey in light mode and a grey slab in dark mode.
    it('draws an outline button on the control surface', () => {
        const bare = all.filter(
            ({ variant, className }) =>
                variant === 'outline' && !/\b(controlSurface|fieldSurface|quietSurface|controlState)\b/.test(className),
        );
        expect(bare.map(({ at }) => at)).toEqual([]);
    });

    // P72: the registry's default fills the primary inside a transparent border, so it is 2 px shorter than an outline
    // button beside it.
    it('draws a default button as the primary solid', () => {
        const clipped = all.filter(
            ({ variant, className }) => variant === 'default' && !/colorClass\([^)]*'solid'\)/.test(className),
        );
        expect(clipped.map(({ at }) => at)).toEqual([]);
    });

    // P72: the registry's sizes are fixed, so a button would keep 28 px under a coarse pointer and 32 px in the compact
    // density beside controls that follow them.
    it("sizes an outline, a default and a destructive button by the density's token for its size", () => {
        const token = (name: string) => new RegExp(`(^|['"\\s])${name}(['"\\s]|$)`);
        const tokens: Record<string, RegExp> = {
            default: token('(min-)?h-control'),
            sm: token('h-control-sm'),
            lg: token('h-control-lg'),
            icon: token('size-control'),
            'icon-sm': token('size-control-sm'),
            'icon-lg': token('size-control-lg'),
        };
        const fixed = all.filter(
            ({ variant, size, className }) =>
                ['outline', 'default', 'destructive'].includes(variant) &&
                tokens[size] &&
                !tokens[size].test(className),
        );
        expect(fixed.map(({ at }) => at)).toEqual([]);
    });
});
