import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';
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
        (file) => file.endsWith('.tsx') && !file.startsWith('components/ui/') && !file.endsWith('.test.tsx'),
    );
    for (const file of files) {
        const text = readFileSync(src + file, 'utf8');
        const imported = Object.keys(BUTTONS).filter((tag) => text.includes(`from '${BUTTONS[tag].from}'`));
        if (imported.length === 0) continue;
        const source = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
        const at = (node: ts.Node) => `${file}:${source.getLineAndCharacterOfPosition(node.getStart()).line + 1}`;
        const visit = (node: ts.Node) => {
            if (
                (ts.isJsxSelfClosingElement(node) || ts.isJsxOpeningElement(node)) &&
                imported.includes(node.tagName.getText())
            ) {
                const tag = node.tagName.getText();
                const props = node.attributes.properties;
                const attribute = (name: string) =>
                    props.find(
                        (prop): prop is ts.JsxAttribute => ts.isJsxAttribute(prop) && prop.name.getText() === name,
                    );
                const literal = (name: string, fallback: string) => {
                    const value = attribute(name);
                    if (!value) return fallback;
                    return value.initializer && ts.isStringLiteral(value.initializer) ? value.initializer.text : '';
                };
                // A spread is a trigger's, whose classes the action trigger's tests check.
                if (!props.some(ts.isJsxSpreadAttribute))
                    found.push({
                        at: at(node),
                        variant: literal('variant', BUTTONS[tag].variant),
                        size: literal('size', 'default'),
                        className: attribute('className')?.initializer?.getText() ?? '',
                    });
            }
            if (imported.includes('Button') && ts.isObjectLiteralExpression(node)) {
                const property = (name: string) =>
                    node.properties.find(
                        (prop): prop is ts.PropertyAssignment =>
                            ts.isPropertyAssignment(prop) && prop.name.getText() === name,
                    );
                const variant = property('variant')?.initializer;
                const size = property('size')?.initializer;
                if (variant && ts.isStringLiteral(variant) && variant.text === 'outline')
                    found.push({
                        at: at(node),
                        variant: 'outline',
                        size: !size ? 'default' : ts.isStringLiteral(size) ? size.text : '',
                        className: property('className')?.initializer.getText() ?? '',
                    });
            }
            ts.forEachChild(node, visit);
        };
        visit(source);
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
                variant === 'outline' && !/\b(controlSurface|fieldSurface|controlState)\b/.test(className),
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
