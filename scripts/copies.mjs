// The repository's copies, which `copies.json` lists: each source, its target in each language, and who commits it, CI
// (`ci`) or the change's author (`author`). A copy with `build` is written by that command rather than copied.
//
//   copy [source..]  Replace CI's copies, or those of the sources at or under the paths named, whoever commits them.
//   clean            Delete CI's copies.
//   check            Compare every copy with its source.
//   restore          Put CI's copies back as HEAD has them.
//   list [language]  Print the paths of CI's copies, or of those that one language builds with.
import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, readFileSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

process.chdir(fileURLToPath(new URL('..', import.meta.url)));

const copies = JSON.parse(readFileSync('scripts/copies.json', 'utf8'));
const byCi = copies.filter(({ writer }) => writer === 'ci');
const ciTargets = byCi.flatMap(({ targets }) => Object.values(targets));

const commands = {
    copy(...paths) {
        const under = ({ source }) => paths.some((path) => source === path || source.startsWith(`${path}/`));
        const chosen = (paths.length ? copies.filter(under) : byCi).filter(({ build }) => !build);
        if (!chosen.length) {
            throw new Error(`copies.json copies nothing from ${paths.join(', ')}`);
        }
        for (const { source, targets } of chosen) {
            for (const target of Object.values(targets)) {
                rmSync(target, { recursive: true, force: true });
                cpSync(source, target, { recursive: true });
            }
        }
    },
    clean() {
        for (const target of ciTargets) {
            rmSync(target, { recursive: true, force: true });
        }
    },
    check() {
        for (const { source, targets } of copies.filter(({ build }) => !build)) {
            for (const target of Object.values(targets)) {
                const { status } = spawnSync('git', ['diff', '--no-index', '--exit-code', source, target], {
                    stdio: 'inherit',
                });
                if (status !== 0) {
                    process.exitCode = 1;
                }
            }
        }
    },
    restore() {
        // git restore refuses a path that HEAD doesn't have, such as the copy of a source that a branch adds.
        const committed = ciTargets.filter((target) => execFileSync('git', ['ls-tree', 'HEAD', target]).length);
        execFileSync('git', ['restore', '--source=HEAD', '--staged', '--worktree', '--', ...committed]);
        execFileSync('git', ['clean', '-fdq', '--', ...ciTargets]);
    },
    list(language) {
        const paths = language ? byCi.flatMap(({ targets }) => targets[language] ?? targets.all ?? []) : ciTargets;
        console.log(paths.join('\n'));
    },
};

const [command, ...paths] = process.argv.slice(2);
if (!Object.hasOwn(commands, command ?? '')) {
    throw new Error(`Use one of ${Object.keys(commands).join(', ')}`);
}
commands[command](...paths);
