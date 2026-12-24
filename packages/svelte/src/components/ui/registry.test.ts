import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';
import { describe, expect, it } from 'vitest';

// The port keeps the registry's names, slots and classes, which the React renderer's files hold as shadcn's CLI writes
// them.
const registry = fileURLToPath(new URL('../../../../react/src/components/ui', import.meta.url));
const port = fileURLToPath(new URL('.', import.meta.url));
// shadcn-svelte's chart stands on LayerChart, so what React's says of Recharts has no part here.
const recharts = (text: string) => text === 'ChartLegend' || text.includes('recharts');
const files = readdirSync(registry).map((file) => file.replace(/\.tsx$/, ''));

// What the registry's file exports, but its types, and the strings of its classes and its attributes.
function read(name: string) {
    const source = ts.createSourceFile(
        `${name}.tsx`,
        readFileSync(`${registry}/${name}.tsx`, 'utf8'),
        ts.ScriptTarget.Latest,
        true,
        ts.ScriptKind.TSX,
    );
    const exported: string[] = [];
    const slots = new Set<string>();
    const classes = new Set<string>();
    const visit = (node: ts.Node) => {
        if (ts.isImportDeclaration(node)) return;
        if (ts.isExportSpecifier(node) && !node.isTypeOnly && !node.parent.parent.isTypeOnly) {
            exported.push(node.name.text);
        }
        if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) {
            const text = node.text.trim().replace(/\s+/g, ' ');
            const isSlot =
                (ts.isJsxAttribute(node.parent) && node.parent.name.getText(source) === 'data-slot') ||
                (ts.isPropertyAssignment(node.parent) &&
                    /^["']?(data-)?slot["']?$/.test(node.parent.name.getText(source)));
            if (isSlot) slots.add(text);
            else if (/[ :[]/.test(text) && /-|:|flex|grid/.test(text)) classes.add(text);
        }
        ts.forEachChild(node, visit);
    };
    visit(source);
    return { exported, slots: [...slots], classes: [...classes] };
}

function ported(name: string) {
    const text = readdirSync(`${port}/${name}`)
        .filter((file) => !file.endsWith('.test.ts'))
        .map((file) => readFileSync(`${port}/${name}/${file}`, 'utf8'))
        .join('\n');
    return text.replace(/\\'/g, "'").replace(/\s+/g, ' ');
}

describe.each(files)('%s', (name) => {
    const { exported, slots, classes } = read(name);

    it('exports what the registry does', () => {
        const index = readFileSync(`${port}/${name}/index.ts`, 'utf8');
        expect(exported.filter((part) => !recharts(part) && !new RegExp(`\\b${part}\\b`).test(index))).toEqual([]);
    });

    it("keeps the registry's slots and classes", () => {
        const text = ported(name);
        expect(slots.filter((slot) => !text.includes(slot))).toEqual([]);
        expect(classes.filter((value) => !recharts(value) && !text.includes(value))).toEqual([]);
    });
});
