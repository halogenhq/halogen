import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';
import { describe, expect, it } from 'vitest';

// The port keeps the registry's slots and classes, which the React renderer's files hold as shadcn's CLI writes them. It
// has only the parts that the panel draws.
const registry = fileURLToPath(new URL('../../../../react/src/components/ui', import.meta.url));
const port = fileURLToPath(new URL('.', import.meta.url));
// shadcn-svelte's chart stands on LayerChart, so what React's says of Recharts has no part here.
const recharts = (text: string) => text.includes('recharts');
const files = readdirSync(registry).map((file) => file.replace(/\.tsx$/, ''));

// The declarations of the parts that the port's index doesn't export, and of what they alone use.
function leftOutOf(source: ts.SourceFile, index: string) {
    const named = source.statements.flatMap((node): [string, ts.Statement][] => {
        if (ts.isFunctionDeclaration(node) && node.name) return [[node.name.text, node]];
        if (!ts.isVariableStatement(node)) return [];
        return node.declarationList.declarations.map((variable) => [variable.name.getText(source), node]);
    });
    const names = (text: string, name: string) => new RegExp(`\\b${name}\\b`).test(text);
    const exported = source.statements.filter(ts.isExportDeclaration).map((node) => node.getText(source));
    const leftOut = new Set<ts.Node>();
    for (let size = -1; size !== leftOut.size;) {
        size = leftOut.size;
        for (const [name, node] of named) {
            const users = named.filter(([, user]) => user !== node && names(user.getText(source), name));
            const isExported = exported.some((text) => names(text, name));
            if (names(index, name) || (!isExported && users.length === 0)) continue;
            if (users.every(([, user]) => leftOut.has(user))) leftOut.add(node);
        }
    }
    return leftOut;
}

// The strings of the classes and the attributes of a registry's file, but those of the parts that the port leaves out.
function read(name: string) {
    const source = ts.createSourceFile(
        `${name}.tsx`,
        readFileSync(`${registry}/${name}.tsx`, 'utf8'),
        ts.ScriptTarget.Latest,
        true,
        ts.ScriptKind.TSX,
    );
    const leftOut = leftOutOf(source, readFileSync(`${port}/${name}/index.ts`, 'utf8'));
    const slots = new Set<string>();
    const classes = new Set<string>();
    const visit = (node: ts.Node) => {
        if (ts.isImportDeclaration(node)) return;
        if (leftOut.has(node)) return;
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
    return { slots: [...slots], classes: [...classes] };
}

function ported(name: string) {
    const text = readdirSync(`${port}/${name}`)
        .filter((file) => !file.endsWith('.test.ts'))
        .map((file) => readFileSync(`${port}/${name}/${file}`, 'utf8'))
        .join('\n');
    return text.replace(/\\'/g, "'").replace(/\s+/g, ' ');
}

describe.each(files)('%s', (name) => {
    const { slots, classes } = read(name);

    it("keeps the registry's slots and classes", () => {
        const text = ported(name);
        expect(slots.filter((slot) => !text.includes(slot))).toEqual([]);
        expect(classes.filter((value) => !recharts(value) && !text.includes(value))).toEqual([]);
    });
});
