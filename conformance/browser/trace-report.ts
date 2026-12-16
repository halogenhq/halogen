// Gathers what `trace.spec.ts` measured in `test-results/trace-{backend}.json`, for a comparison of two commits, and in
// a table, in the job's summary or on the terminal.
import { appendFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import type { Reporter, TestCase, TestResult } from '@playwright/test/reporter';

import { backend } from './backend';
import type { Interaction, PageLoad } from './trace';

const results = fileURLToPath(new URL('test-results/', import.meta.url));

const row = (cells: unknown[]) => `| ${cells.join(' | ')} |`;
const table = (headers: string[], rows: unknown[][]) =>
    [row(headers), row(headers.map(() => '---')), ...rows.map(row)].join('\n');

const within = (count: number, budget?: number) => {
    if (budget === undefined) return count;
    return count > budget ? `**${count} / ${budget}**` : `${count} / ${budget}`;
};

// Event Timing leaves out an event under 16 ms.
const duration = (milliseconds = 0) => (milliseconds ? Math.round(milliseconds) : 'under 16');
const sum = (numbers: number[]) => Math.round(numbers.reduce((sum, number) => sum + number, 0));

export default class TraceReport implements Reporter {
    private readonly loads: PageLoad[] = [];
    private readonly interactions: Interaction[] = [];

    onTestEnd(_test: TestCase, { attachments }: TestResult) {
        for (const { name, body } of attachments) {
            if (name === 'loads') this.loads.push(...JSON.parse(String(body)));
            if (name === 'interactions') this.interactions.push(...JSON.parse(String(body)));
        }
    }

    onEnd() {
        const { loads, interactions } = this;
        if (!loads.length && !interactions.length) return;
        const commit = process.env.GITHUB_SHA;
        mkdirSync(results, { recursive: true });
        writeFileSync(
            `${results}trace-${backend.name}.json`,
            `${JSON.stringify({ backend: backend.name, commit, loads, interactions }, null, 4)}\n`,
        );
        const summary = `## The Forge's trace (${backend.name})${commit ? ` at ${commit.slice(0, 9)}` : ''}

Each count beside its budget, one over it in bold. The milliseconds have no budget, nor do most counts of a page that
the server renders (\`INERTIA_SSR\`).

${table(
    ['Page', 'Load', 'Rendered by', 'Rounds until shown', 'Until usable', 'In all', 'Requests', 'kB'],
    loads.map(({ page, load, renderedBy, counts, budget }) => [
        page,
        load,
        `the ${renderedBy}`,
        within(counts.shown, budget.shown),
        within(counts.usable, budget.usable),
        within(counts.complete, budget.complete),
        within(counts.requests, budget.requests),
        within(counts.kB, budget.kB),
    ]),
)}

In milliseconds, on a processor four times slower than the machine's:

${table(
    [
        'Page',
        'Load',
        'Rendered by',
        'First paint',
        'Content shown',
        'Usable',
        'Last response',
        'Long tasks',
        'Their sum',
        'Longest',
        'Layout shift',
    ],
    loads.map(({ page, load, renderedBy, milliseconds, layoutShift }) => [
        page,
        load,
        `the ${renderedBy}`,
        milliseconds.firstPaint,
        milliseconds.shown,
        milliseconds.usable,
        milliseconds.lastResponse,
        milliseconds.longTasks.length,
        sum(milliseconds.longTasks),
        Math.round(Math.max(0, ...milliseconds.longTasks)),
        layoutShift,
    ]),
)}

In milliseconds, to the next paint and on the main thread:

${table(
    ['Interaction', 'Processor', 'Median', 'Longest', 'Main thread, each'],
    interactions.map(({ action, slowdown, times, durations, mainThread }) => {
        const slowest = durations?.toSorted((a, b) => b - a);
        return [
            action,
            slowdown === 1 ? "the machine's" : `${slowdown} times slower`,
            slowest ? duration(slowest[Math.floor(times / 2)]) : '',
            slowest ? duration(slowest[0]) : '',
            mainThread,
        ];
    }),
)}
`;
        if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, summary);
        else console.log(summary);
    }
}
