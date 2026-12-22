export const meta = {
  name: 'halogen-phase',
  description: 'Run Halogen roadmap phases: plan lanes, research each from primary sources, implement them in parallel worktrees, integrate, Codex review, fix and record',
  whenToUse: 'When asked to run roadmap phases, e.g. args { "phase": "P8" } or { "phase": ["P6", "P7"] }, optionally { "tasks": ["T8.1"], "base": "main", "notes": "extra rules for every agent", "fast": true }',
  phases: [
    { title: 'Plan', detail: 'read the specs, pack open tasks into balanced lanes, warm the build seed' },
    { title: 'Research', detail: 'one agent per lane: every API, version and design it relies on, checked in primary sources' },
    { title: 'Implement', detail: 'one agent per lane in its own worktree, on its research brief, targeted checks' },
    { title: 'Integrate', detail: 'merge the lanes, full checks once, E2E when the UI changed' },
    { title: 'Review', detail: 'Codex review and adversarial review, read-only' },
    { title: 'Fix', detail: 'verify and fix findings, full checks, record status' },
  ],
}

const ids = [].concat((args && args.phase) || [])
if (!ids.length) throw new Error('Pass args: { "phase": "P8" } or { "phase": ["P6", "P7"] }')
const P = ids.join('+')
const p = ids.map((id) => id.toLowerCase()).join('-')
// args.branch lets two runs of one phase work side by side on their own branches.
const branch = (args && args.branch) || `phase/${p}`
const slug = branch.replace(/\//g, '-')
const only = (args && args.tasks) || null
const base = (args && args.base) || 'main'
// Fast mode leaves the E2E and the demo's suites on MySQL, MariaDB and SQLite to one batched run after several
// phases. fastFromWave (0-based) applies it from a wave on, so a resumed run keeps its finished waves' cached calls.
const fast = Boolean(args && args.fast)
const fastFromWave = (args && args.fastFromWave) || 0
const isFast = (w) => fast && w >= fastFromWave
// Code-only mode runs no tests at all: lanes, integration and fixes check formatting, lints and types, and the
// maintainer's batched verify (once or twice a day) runs every suite on main.
const codeOnly = Boolean(args && args.codeOnly)
const CODE_ONLY = `
- Code-only mode: run no tests of any kind (no cargo test, doctests, trybuild, Vitest, npm test, Playwright or demo suites) and no builds of the bundle, the theme or the docs; this overrides every instruction in this prompt to run tests, targeted checks or the full checks. The only checks are \`cargo fmt --all --check\` and \`cargo clippy --workspace --all-targets -- -D warnings\` in rust/ (Go: go vet ./... in go/), plus \`npm run types:check\` at the root when files under packages/ changed. Still write every test a task asks for, so the batched verify runs them, and list them in notes. Report checksPassed on these checks.`
const FAST = `
- Fast mode: never run Playwright (no scenario, no visual project) and never regenerate screenshot baselines, and never run the demo's tests on MySQL, MariaDB or SQLite; this overrides any note that asks for them. They run later in one batched verify across several phases. Still write the E2E specs and tests a task asks for, so the batched run has them, and list in notes every one you wrote but did not run. Finish the code of every task first: completeness and speed come before polishing tests.`

const REPO = '/Users/ngoquocdat/Workspaces/halogen'
// Worktrees keep private target dirs under rust/ (trybuild deadlocks on a shared one) but start from an APFS
// copy-on-write clone of a warm seed, so nothing compiles the dependency tree from scratch.
const SEED = `${REPO}/.claude/target-seed`
const SETUP = `export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4 && export DATABASE_URL=\${HALOGEN_DATABASE_URL:-postgres://ngoquocdat@127.0.0.1/halogen_demo} && { [ -d rust/target ] || cp -c -R ${SEED} rust/target 2>/dev/null || true; }`
const CODEX = '~/.claude/plugins/marketplaces/openai-codex/plugins/codex/scripts/codex-companion.mjs'
// Cargo runs in rust/, the workspace's root, and npm at the repository's root.
const FULL_CHECKS = 'npm run build && npm --prefix rust/examples/demo run build:theme && npm --prefix rust/examples/demo run build:halogen; (cd rust && cargo fmt --all --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo machete; cargo check -p halogen --features laravel-rust/database-postgres; RUSTDOCFLAGS=\'-D warnings\' cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros -p halogen-react --features laravel-rust/database-postgres); npm run check; npm run types:check; npm test'
const CHECKS = codeOnly ? "(cd rust && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings); npm run types:check" : FULL_CHECKS
const OUTPUT = 'rust/halogen-react/dist rust/halogen-react/ssr rust/examples/demo/public/build'
const RULES_BASE = `
Follow AGENTS.md. In particular:
- Repository: ${REPO}. In your worktree root, before any cargo or npm command, run: ${SETUP}
- Keep the disk above 25 GB free (df -h /); never let rust/target grow past what a check needs, and run cargo clean in your worktree's rust/ when your last check is done.
- Never commit to main, push or publish. Never modify ~/Workspaces/laravel-rust, use port 8000 or the 'laravel' database; E2E servers use a free port >= 8001.
- Research before code, never from memory. Every external API, option, version, default and behaviour you rely on (laravel-rust, Laravel Go, Inertia, React, UI SDK, TanStack, Vite, any crate, npm package or Go module) is checked in a primary source first: the installed source and docs of the resolved version (in rust/: node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs and ~/.cargo/registry/src/index.crates.io-*/; in go/: .agents/skills/writing-laravel-go-apps/scripts/docs-path.sh and go list -m -f '{{.Dir}}' <module>; node_modules/<pkg>), the clones in .claude/references (Filament 5.x and 6.x, feat/inertia-pages, laravel-rust, laravel-go-framework, laravel-go, Inertia, shadcn, TanStack, Refine, React-Admin), registries and official docs. Halogen's own rules come from AGENTS.md, roadmap/decisions.md, the spec and the code as it is, read, not recalled. If no source confirms something, don't use it and don't guess: say so in notes. Never invent an API, a flag, a version, a file path, a behaviour or a test result.
- rust/examples/demo is the reference app (AGENTS.md): put a feature where it belongs in the demo's domain, update the coverage map, and never add a resource, column or field that exists only to exercise it.
- When the demo needs something Halogen (or laravel-rust) can't do yet, never fake it or work around it: leave that row unplaced and report it in gaps, with the place in the demo that needs it.
- Standard over custom (AGENTS.md): use documented framework and library APIs and established tooling; no hand-rolled build plugins, generated maps, homegrown scripts or other custom machinery, even to save bytes. Optimize only through standard mechanisms.
- When a change touches a user docs page or a skill (AGENTS.md, Docs and skills), rewrite that whole page as one coherent text for the current state, in the same change: plan it afresh and write the whole file with the Write tool. Never append or patch; a handful of edited lines is not a rewrite and will be redone. This holds for review fixes and merge conflicts on such pages too.
- If packages/core or packages/react changes, run npm ci at the root when node_modules is missing, then npm run build and the demo's build:theme and build:halogen to test the change (rebuild the demo, or run it with APP_DEBUG=true, which reads the renderer's dist from disk). Never commit the build output: before each commit, restore it with \`git restore --source=HEAD --staged --worktree -- ${OUTPUT} && git clean -fdq -- ${OUTPUT}\`. CI builds it and commits it to main each night.
- Finish with \`git switch --detach\` so your branch is free for the next agent, then delete your worktree's \`rust/target/\` (\`rm -rf rust/target\`): a lane's build grows to 30-50 GB and finished worktrees otherwise fill the disk.${args && args.notes ? `\n- ${args.notes}` : ''}`
const RULES = RULES_BASE + (codeOnly ? CODE_ONLY : '')

const LANE_PLAN = {
  type: 'object',
  properties: {
    id: { type: 'string', description: 'Lane id such as L1' },
    tasks: { type: 'array', items: { type: 'string' }, description: 'Bare task ids such as ["T6.2", "T6.6"]' },
    title: { type: 'string' },
    specs: { type: 'array', items: { type: 'string' } },
    owns: { type: 'array', items: { type: 'string' } },
    instructions: { type: 'string', description: 'The full text of every task in the lane, verbatim, in order' },
    hours: { type: 'number', description: "Estimated agent hours for the lane's tasks" },
  },
  required: ['id', 'tasks', 'title', 'specs', 'owns', 'instructions', 'hours'],
}
const PLAN = {
  type: 'object',
  properties: {
    specPaths: { type: 'array', items: { type: 'string' } },
    waves: { type: 'array', items: { type: 'array', items: LANE_PLAN } },
    acceptance: { type: 'string' },
    baseSha: { type: 'string', description: "The phase branch's commit before any lane of this run merges" },
    skipped: { type: 'array', items: { type: 'string' } },
    blockers: { type: 'array', items: { type: 'string' } },
  },
  required: ['specPaths', 'waves', 'acceptance', 'baseSha', 'skipped', 'blockers'],
}
const BRIEF = {
  type: 'object',
  properties: {
    facts: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          claim: { type: 'string', description: 'One API, option, version, default, behaviour or Halogen rule the lane will rely on' },
          source: { type: 'string', description: 'Where it was read: a file path with line numbers, or a URL, of the resolved version' },
        },
        required: ['claim', 'source'],
      },
    },
    design: { type: 'string', description: 'How each task should be built, grounded in the facts: the references\' designs worth taking (and why Halogen differs), the files to change, the names by the vocabulary, the tests and docs pages' },
    unverified: { type: 'array', items: { type: 'string' }, description: 'Anything the tasks need that no source confirmed: the implementer must not assume it' },
  },
  required: ['facts', 'design', 'unverified'],
}

const LANE_RESULT = {
  type: 'object',
  properties: {
    lane: { type: 'string' },
    branch: { type: 'string' },
    done: { type: 'boolean', description: 'True only if every task in the lane meets its acceptance criteria' },
    tasksDone: { type: 'array', items: { type: 'string' } },
    commits: { type: 'array', items: { type: 'string' } },
    outsideOwned: { type: 'array', items: { type: 'string' }, description: 'Files edited outside the owned paths, with why' },
    gaps: {
      type: 'array',
      items: { type: 'string' },
      description: 'Each thing the demo needs that Halogen or laravel-rust cannot do yet, or a Halogen bug found: what is missing, the place in the demo that needs it, and the file or API that falls short',
    },
    sources: { type: 'array', items: { type: 'string' }, description: 'The primary sources the code relies on beyond the brief: path:line or URL' },
    notes: { type: 'string' },
  },
  required: ['lane', 'branch', 'done', 'tasksDone', 'commits', 'outsideOwned', 'gaps', 'notes'],
}
const INTEGRATION = {
  type: 'object',
  properties: {
    merged: { type: 'array', items: { type: 'string' } },
    notMerged: { type: 'array', items: { type: 'string' } },
    checksPassed: { type: 'boolean' },
    e2e: { type: 'string', description: 'passed, failed or skipped, with a one-line reason' },
    failures: { type: 'array', items: { type: 'string' } },
    notes: { type: 'string' },
  },
  required: ['merged', 'notMerged', 'checksPassed', 'e2e', 'failures', 'notes'],
}
const FINDING = {
  type: 'object',
  properties: {
    file: { type: 'string' },
    line: { type: 'number' },
    severity: { type: 'string', enum: ['blocker', 'major', 'minor'] },
    problem: { type: 'string' },
    fix: { type: 'string' },
  },
  required: ['file', 'severity', 'problem', 'fix'],
}
const REVIEW = {
  type: 'object',
  properties: { ok: { type: 'boolean' }, error: { type: 'string' }, findings: { type: 'array', items: FINDING } },
  required: ['ok', 'findings'],
}
const FINISH = {
  type: 'object',
  properties: {
    fixed: { type: 'array', items: { type: 'string' } },
    rejected: { type: 'array', items: { type: 'string' }, description: 'Findings judged not real, with a one-line reason' },
    checksPassed: { type: 'boolean' },
    e2e: { type: 'string' },
    status: { type: 'string', description: 'Status recorded per phase' },
    notes: { type: 'string' },
  },
  required: ['fixed', 'rejected', 'checksPassed', 'e2e', 'status', 'notes'],
}

phase('Plan')
const plan = await agent(
  `Plan Halogen roadmap phase(s) ${P} on branch ${branch}.
${RULES}
1. Read AGENTS.md, roadmap/README.md and each spec: ${ids.map((id) => `${REPO}/roadmap/phases/${id.toLowerCase()}-*.md`).join(', ')}.
2. Check each phase's dependencies are done (README status column). If not, list blockers and stop.
3. If ${branch} is missing, create it from ${base} without checking it out (git branch ${branch} ${base}). Return its commit, git -C ${REPO} rev-parse ${branch}, as baseSha.
4. Collect every task not marked done${only ? ` whose id is in ${JSON.stringify(only)}` : ''}.
5. Order the tasks into as few waves as possible. Waves run one after another, so each extra wave adds its slowest lane to the phase's time:
   - when a task depends on another task's result, put both in one lane, in order, rather than in two waves;
   - start a new wave only when that would make the lane far heavier than the others in its wave, or when the dependent task must own a file that a lane of the earlier wave owns;
   - independent tasks of different phases share a wave.
   Then pack each wave into as few lanes as do the work in parallel, one agent each. Every agent pays a fixed cost to read context, build, run the checks and merge, so:
   - never give a small task (under about half a day) its own lane: add it to a lane that owns related files, or to the lightest lane of its wave;
   - group closely related tasks (same crate, module or component family) in one lane, up to about two days of work;
   - keep only a large or risky task alone;
   - use at most 4 lanes per wave; 1 or 2 is right for a small wave.
   A wave lasts as long as its heaviest lane, so balance them: estimate each lane's hours from its tasks (code, tests, docs pages to rewrite) and move or split tasks until no lane is more than about 1.5 times the lightest lane of its wave, unless one large task alone sets the floor.
   Don't let one heavy task run alone while it could run in parallel: when a task is far heavier than the rest of its wave, or a wave would hold a single lane of more than about a day, split that task across lanes by the files it owns. Until those lanes merge, type checks and tests may fail in files another lane owns; each lane fixes only its own files and lists the rest in its notes.
   Lanes in a wave must not own the same files. Copy each task's text verbatim into the lane's instructions.
6. Refresh the reference clones once for the lanes' research: for each directory in ${REPO}/.claude/references that is a git clone, git -C <dir> pull --depth 1 (a failure is not a blocker).
7. Warm the build seed (incremental): git -C ${REPO} worktree add --detach ${REPO}/.claude/worktrees/seed-${p} ${base}; in its rust/ directory run ${codeOnly ? '' : 'CARGO_TARGET_DIR=${SEED} cargo test --workspace --no-run and '}CARGO_TARGET_DIR=${SEED} cargo clippy --workspace --all-targets; then remove the worktree. A failure here is not a blocker.
Return the plan, with every phase's acceptance criteria in "acceptance". Implement nothing.`,
  { label: `plan:${P}`, phase: 'Plan', schema: PLAN, effort: 'medium' },
)
if (!plan) return { phase: P, error: 'planning failed' }
if (plan.blockers.length) return { phase: P, blocked: plan.blockers }
const laneCount = plan.waves.reduce((n, wave) => n + wave.length, 0)
const taskCount = plan.waves.reduce((n, wave) => n + wave.reduce((m, lane) => m + lane.tasks.length, 0), 0)
log(`${P}: ${taskCount} task(s) in ${laneCount} lane(s) over ${plan.waves.length} wave(s); ${plan.skipped.length} already done`)
plan.waves.forEach((wave, w) => log(`wave ${w + 1}: ${wave.map((lane) => `${lane.id} ~${lane.hours}h`).join(', ')}`))
if (laneCount === 0) return { phase: P, nothingToDo: true, skipped: plan.skipped }

const lanes = []
const integrations = []
for (let w = 0; w < plan.waves.length; w++) {
  const lastWave = w === plan.waves.length - 1

  phase('Implement')
  const results = await pipeline(plan.waves[w], (lane) => agent(
    `Research lane ${lane.id} (${lane.title}) of Halogen phase(s) ${P} before anyone writes its code: tasks ${lane.tasks.join(', ')}.
${RULES}
Read only; change no file and make no commit. Work from ${REPO} at the commit of ${branch} (git -C ${REPO} show ${branch}:<path>, or read the files where they are unchanged).
Read AGENTS.md, the relevant skills in .agents/skills, rust/.agents/skills and go/.agents/skills, ${lane.specs.join(', ')}, roadmap/decisions.md for the decisions the tasks cite, and the code the lane will change and its callers.
For every task, find out from primary sources, not memory:
- each external API, option, version, default and behaviour the task needs, in the resolved version's source and docs, the registries and the official docs;
- how the references in .claude/references build the same thing (Filament 5.x and 6.x and its feat/inertia-pages branch for coverage and names, Laravel Rust and Laravel Go for the framework's way, Inertia, shadcn, UI SDK, TanStack, Refine, React-Admin where they apply), and where Halogen's design should differ and why;
- Halogen's own rules that bind it: the vocabulary and setter grammar, the contract and its README, the conformance data, the demo's coverage map.
Record each fact with its exact source (path:line or URL). List anything no source confirms in unverified. Then write the design for each task from those facts.

Tasks:
${lane.instructions}`,
    { label: `research:${lane.id}`, phase: 'Research', schema: BRIEF, effort: 'high' },
  ), (brief, lane) => {
    // Lane ids repeat across waves, and a later wave's lane starts from the integrated branch, not an earlier lane's.
    const laneBranch = `${branch}-${w ? `w${w + 1}-` : ''}${lane.id.toLowerCase()}`
    const research = brief
      ? `\nResearch brief for this lane, checked in primary sources. Build on it; when the code needs something the brief doesn't cover, check it in a primary source the same way and list it in sources; never use what it lists as unverified until a source confirms it.\nFacts:\n${brief.facts.map((f) => `- ${f.claim} (${f.source})`).join('\n')}\nDesign:\n${brief.design}\nUnverified:\n${brief.unverified.map((u) => `- ${u}`).join('\n') || '- none'}\n`
      : '\nThe research step returned nothing: research each API and design in primary sources yourself before you write code.\n'
    return agent(
      `Implement lane ${lane.id} (${lane.title}) of Halogen phase(s) ${P}: tasks ${lane.tasks.join(', ')}, in order.
${RULES}${isFast(w) ? FAST : ''}
You are in a fresh git worktree. Run: git switch -c ${laneBranch} ${branch} (or git switch ${laneBranch} if it exists, and continue its work).
Read AGENTS.md, the relevant skills in .agents/skills, rust/.agents/skills and go/.agents/skills, and ${lane.specs.join(', ')} before coding.${research}
You own: ${lane.owns.join(', ')}. When you strictly need a small change elsewhere (a module or route line, one field on a shared schema struct, an append-only test or demo line), make it minimally and list it in outsideOwned.

Tasks:
${lane.instructions}

Run only the checks that cover your change, once your work is done (not after every edit), and fix failures:
- in rust/, the Cargo workspace's root: cargo fmt --all;
- cargo clippy -p <crates you touched> --all-targets -- -D warnings;
- the Rust tests you added or that exercise your files, filtered by crate, test binary and name (\`cargo test -p <crate> --test <binary> <name>\` or \`cargo test -p <crate> --lib <name>\`, never the whole workspace), plus \`cargo test -p <crate> --doc\` only if you changed doc samples;
- trybuild only if you touched rust/*/tests/ui;
- npm run check and types:check at the root, the Vitest files that cover your components, and npm run build if packages/core or packages/react changed.
Never run Playwright (neither a scenario nor a visual project) and never regenerate screenshot baselines in a lane: the E2E runs once on the merged phase at the last integration and again before the pull request, and a lane's run would test code that is not yet merged. Never run the whole workspace's tests in a lane: the integrator runs them once per wave.
Delete whatever your change supersedes: dead code, aliases, stale tests, docs and dependencies (D36).
Commit on ${laneBranch}. List each finished task in tasksDone.`,
      { label: `lane:${lane.id}`, phase: 'Implement', schema: LANE_RESULT, isolation: 'worktree' },
    )
  })
  const finished = results.filter(Boolean)
  lanes.push(...finished)
  log(`wave ${w + 1}: ${finished.filter((r) => r.done).length}/${plan.waves[w].length} lanes done`)

  phase('Integrate')
  const integration = await agent(
    `Integrate wave ${w + 1} of Halogen phase(s) ${P} into ${branch}.
${RULES}${isFast(w) ? FAST : ''}
You are in a fresh git worktree. Run: git switch ${branch}
Merge the lane branches with --no-ff. Merge a lane with commits even if done=false; skip only lanes without commits. Resolve conflicts keeping every lane's intent:
${finished.map((r) => `- ${r.branch} (done=${r.done}; outside owned: ${r.outsideOwned.join('; ') || 'none'}): ${r.notes}`).join('\n')}
Run the full checks once, which build rust/halogen-react/dist and the demo's theme and asset module to test them: ${CHECKS}
Keep that build in place while you test: the E2E below runs against it.
${isFast(w) ? 'Report e2e as skipped (fast mode): the E2E runs in the batched verify.' : lastWave ? 'If the phase changed packages/core, packages/react or rust/halogen/src/http, run the full E2E (the scenario and visual projects of every renderer) from the testing-halogen skill on a free port >= 8001 once, regenerate the screenshot baselines only for intended visual changes after viewing each changed image, and stop your server; otherwise report e2e as skipped.' : 'Report e2e as skipped (not the last wave): the E2E runs only at the last integration.'}
Fix integration breakage only. Once the checks and the E2E are done, and immediately before you commit, restore the build output (git restore --source=HEAD --staged --worktree -- ${OUTPUT} && git clean -fdq -- ${OUTPUT}) and never commit it: CI builds it and commits it to main each night. Commit on ${branch}.`,
    { label: `integrate:${P}:w${w + 1}`, phase: 'Integrate', schema: INTEGRATION, isolation: 'worktree' },
  )
  integrations.push(integration)
  if (integration && !integration.checksPassed && !lastWave) {
    // A wave may leave failures in files that a later wave's lane owns and rewrites, such as doc samples of an API
    // that the later docs lane rewrites. Those wait for that lane; the rest are repaired before the next wave starts.
    const later = plan.waves.slice(w + 1).flat()
    const triage = await agent(
      `The integration of wave ${w + 1} of Halogen phase(s) ${P} on ${branch} reported failing checks:
${integration.failures.map((f) => `- ${f}`).join('\n')}
The later waves' lanes own these files and tasks:
${later.map((lane) => `- ${lane.id} (${lane.tasks.join(', ')}): ${lane.owns.join(', ')}`).join('\n')}
Read the failures against the specs and the branch's current state. List in fixNow each failure that still fails on ${branch} and that no later lane's tasks fix as specified; a failure that a later lane owns and fixes waits for it. Change nothing.`,
      {
        label: `triage:${P}:w${w + 1}`,
        phase: 'Integrate',
        schema: {
          type: 'object',
          properties: { fixNow: { type: 'array', items: { type: 'string' } }, reason: { type: 'string' } },
          required: ['fixNow', 'reason'],
        },
      },
    )
    log(`wave ${w + 1}: ${triage ? `${triage.fixNow.length} failure(s) to repair now; ${triage.reason}` : 'triage failed'}`)
    if (triage && triage.fixNow.length === 0) continue
    if (triage) {
      const repair = await agent(
        `Repair wave ${w + 1}'s integration of Halogen phase(s) ${P} on ${branch}.
${RULES}
You are in a fresh git worktree. Run: git switch ${branch}
Fix only these failures, which no later lane fixes:
${triage.fixNow.map((f) => `- ${f}`).join('\n')}
Then run the full checks once: ${CHECKS}
Set checksPassed when nothing fails but failures in files that these later lanes own and fix: ${later.map((lane) => `${lane.id} (${lane.owns.join(', ')})`).join('; ')}. Report e2e as skipped. Commit on ${branch}.`,
        { label: `repair:${P}:w${w + 1}`, phase: 'Integrate', schema: INTEGRATION, isolation: 'worktree' },
      )
      integrations.push(repair)
      if (repair?.checksPassed) continue
    }
  }
  if (!integration || !integration.checksPassed) {
    log(`integration of wave ${w + 1} failed; stopping`)
    break
  }
}

phase('Review')
// Codex reviews through codex-plugin-cc so the review doesn't use Claude; the runner only shells out and parses.
const specs = plan.specPaths.map((s) => s.replace(`${REPO}/`, '')).join(', ')
// A run based on its own phase branch diffs against the branch's commit from before the lanes merged: the branch's
// name would review an empty diff.
const reviewBase = base === branch ? plan.baseSha : base
const focus = `Halogen phase(s) ${P}. Read AGENTS.md, ${specs} and roadmap/decisions.md. Challenge: any API, option, version or behaviour that the code or docs use and that the installed version's source or official docs don't confirm (check each against the source, never memory); correctness and edge cases; security (authorization on every write, input whitelisting, CSRF, mass assignment); data loss; weak or missing tests; AGENTS.md conventions; framework internals; dead, redundant, superseded or incorrect code, aliases or docs left behind (D36); unmet acceptance criteria: ${plan.acceptance}`
const review = await agent(
  `Run two Codex reviews of Halogen phase(s) ${P} and return their findings. Do not review the code yourself.
1. git -C ${REPO} worktree add --detach ${REPO}/.claude/worktrees/codex-review-${slug} ${branch}; cd into it.
2. Write the focus text below to a temp file outside the repo. Start both reviews in ONE Bash call with run_in_background: true; each command appends an exit marker:
   (node ${CODEX} review --wait --base ${reviewBase} > <out-a> 2>&1; echo "exit-a $?" >> <out-a>) &
   (node ${CODEX} adversarial-review --wait --base ${reviewBase} "$(cat <focus-file>)" > <out-b> 2>&1; echo "exit-b $?" >> <out-b>) &
   wait
   Focus text: ${focus}
   A review takes 20 to 60 minutes. You can't wait for a notification: ending your turn makes you return at once, and returning kills the reviews. So wait in the FOREGROUND: run Bash with timeout 600000 and the command
   for i in $(seq 1 54); do grep -q '^exit-a' <out-a> && grep -q '^exit-b' <out-b> && break; sleep 10; done; tail -c 300 <out-a> <out-b>
   and repeat that same call until both markers are present. Never end your turn, write a status message or return while either review is still running.
3. git -C ${REPO} worktree remove --force ${REPO}/.claude/worktrees/codex-review-${slug}
4. Each output ends with a markdown report: a "Findings:" list of "- [severity] title (file:lines)" items, or a no-findings verdict. Convert every finding verbatim, dropping only exact duplicates:
   - severity: critical → blocker, high → major, medium or low → minor;
   - line = the first line number;
   - problem = title plus details;
   - fix = the recommendation.
5. ok=true only if both commands exited 0 with a final report; otherwise ok=false, with the failing command's last 20 lines in error. Never invent or judge findings.`,
  { label: `review:${P}`, phase: 'Review', schema: REVIEW, model: 'sonnet', effort: 'low' },
)
if (!review || !review.ok) {
  log(`review failed: ${review ? review.error : 'no result'}`)
  return { phase: P, branch, lanes, integrations, reviewFailed: review ? review.error : 'no result' }
}
log(`review: ${review.findings.length} finding(s)`)

phase('Fix')
const doneTasks = lanes.flatMap((r) => r.tasksDone || [])
const gaps = lanes.filter((r) => !r.done).map((r) => `- ${r.lane}: ${r.notes}`).join('\n') || 'none'
const demoGaps = lanes.flatMap((r) => (r.gaps || []).map((g) => `- ${r.lane}: ${g}`)).join('\n') || 'none'
const finish = await agent(
  `Finish Halogen phase(s) ${P} on ${branch}: fix the review findings, run the full checks once, and record the status.
${RULES}${fast ? FAST : ''}
You are in a fresh git worktree. Run: git switch ${branch}
1. Findings. Verify each against the code; fix the real ones and reject the others with a one-line reason:
${review.findings.length ? JSON.stringify(review.findings, null, 2) : 'none'}
2. Remove any leftovers the phase superseded (D36). Lane gaps to close when they are part of the acceptance criteria:
${gaps}
3. Gaps the lanes found. Fix a Halogen bug here when it is small and in scope. Record every other gap, with its place in the demo, as AGENTS.md says: a task in the spec of the phase that owns the area, or a row under Backlog in roadmap/README.md when no phase owns it, plus a row in the Upstream table when laravel-rust is what's missing. Never record the same gap twice:
${demoGaps}
4. Run the full checks once, after all fixes: ${CHECKS}. Before that, run only the tests that cover each fix (filtered cargo test, the Vitest files).${fast ? '' : ' If your fixes touched packages/core, packages/react or rust/halogen/src/http, run only the E2E specs that cover them on a free port >= 8001; the orchestrator runs the full E2E before the pull request.'}
5. Record the status:
   - in each spec (${specs}), mark a task done when it is merged and the checks pass (lanes reported ${JSON.stringify(doneTasks)}), otherwise blocked with a one-line reason;
   - set each phase's status, in its spec header and in roadmap/README.md, to review when all its tasks are done, otherwise in progress.
Commit on ${branch}.`,
  { label: `fix:${P}`, phase: 'Fix', schema: FINISH, isolation: 'worktree' },
)

return { phase: P, branch, lanes, integrations, findings: review.findings, gaps: demoGaps, finish }
