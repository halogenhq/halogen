export const meta = {
  name: 'halogen-phase',
  description: 'Run Halogen roadmap phases: plan lanes, implement them in parallel worktrees, integrate, Codex review, fix and record',
  whenToUse: 'When the maintainer asks to run roadmap phases, e.g. args { "phase": "P6" } or { "phase": ["P3", "P4"] }, optionally { "tasks": ["T6.1"], "base": "main" }',
  phases: [
    { title: 'Plan', detail: 'read the specs, order open tasks into waves, warm the build seed' },
    { title: 'Implement', detail: 'one agent per lane in its own worktree, targeted checks only' },
    { title: 'Integrate', detail: 'merge lane branches, full checks once, E2E when the UI changed' },
    { title: 'Review', detail: 'Codex review and adversarial review, read-only' },
    { title: 'Fix', detail: 'verify and fix findings, full checks, record status' },
  ],
}

const ids = [].concat((args && args.phase) || [])
if (!ids.length) throw new Error('Pass args: { "phase": "P6" } or { "phase": ["P3", "P4"] }')
const P = ids.join('+')
const p = ids.map((id) => id.toLowerCase()).join('-')
const only = (args && args.tasks) || null
const base = (args && args.base) || 'main'

const REPO = '/Users/ngoquocdat/Workspaces/halogen'
// Lanes keep private target dirs (trybuild deadlocks on a shared one) but start from an APFS
// copy-on-write clone of a warm seed, so no lane compiles the dependency tree from scratch.
const SEED = `${REPO}/.claude/target-seed`
const SETUP = [
  'export DATABASE_URL=${HALOGEN_DATABASE_URL:-postgres://ngoquocdat@127.0.0.1/halogen_demo}',
  `[ -d target ] || cp -c -R ${SEED} target 2>/dev/null || true`,
].join(' && ')
const RULES = `
Ground rules (also in AGENTS.md, which you must follow):
- Repository: ${REPO}. In your worktree root, before any cargo or npm command, run: ${SETUP}
- Never commit to main, never push, never merge into main.
- Never modify ~/Workspaces/laravel-rust (reading/copying is fine), never use port 8000 or the 'laravel' database. E2E servers use a free port >= 8001.
- Never guess laravel-rust APIs: read the docs (.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh) or the source under ~/.cargo/registry/src.
- If packages/react changes: npm ci (if node_modules is missing), npm run build, and commit crates/halogen/dist.
- In a worktree, finish with \`git switch --detach\` so the branch is free for the next agent.`
const FULL_CHECKS = `cargo fmt --all --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo check -p halogen; npm --prefix packages/react run check; npm --prefix packages/react run types:check; npm --prefix packages/react run build && git diff --exit-code crates/halogen/dist`

const TASK = {
  type: 'object',
  properties: {
    id: { type: 'string', description: 'Lane id such as L1' },
    tasks: { type: 'array', items: { type: 'string' }, description: 'Bare task ids in this lane, such as ["T6.2", "T6.6"]' },
    title: { type: 'string' },
    specs: { type: 'array', items: { type: 'string' }, description: 'Spec files the tasks come from' },
    owns: { type: 'array', items: { type: 'string' } },
    instructions: { type: 'string', description: 'The full text of every task in the lane, verbatim, one after another' },
  },
  required: ['id', 'tasks', 'title', 'specs', 'owns', 'instructions'],
}
const PLAN = {
  type: 'object',
  properties: {
    specPaths: { type: 'array', items: { type: 'string' } },
    waves: { type: 'array', items: { type: 'array', items: TASK } },
    acceptance: { type: 'string' },
    skipped: { type: 'array', items: { type: 'string' } },
    blockers: { type: 'array', items: { type: 'string' } },
  },
  required: ['specPaths', 'waves', 'acceptance', 'skipped', 'blockers'],
}
const LANE = {
  type: 'object',
  properties: {
    task: { type: 'string', description: 'Lane id' },
    branch: { type: 'string' },
    done: { type: 'boolean', description: 'True only if every task in the lane meets its acceptance criteria' },
    tasksDone: { type: 'array', items: { type: 'string' } },
    commits: { type: 'array', items: { type: 'string' } },
    outsideOwned: { type: 'array', items: { type: 'string' }, description: 'Files edited outside the owned paths, with why' },
    notes: { type: 'string' },
  },
  required: ['task', 'branch', 'done', 'tasksDone', 'commits', 'outsideOwned', 'notes'],
}
const INTEGRATION = {
  type: 'object',
  properties: {
    merged: { type: 'array', items: { type: 'string' } },
    notMerged: { type: 'array', items: { type: 'string' } },
    checksPassed: { type: 'boolean' },
    e2e: { type: 'string', description: 'passed, failed or skipped (no UI change), with a one-line reason' },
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
    status: { type: 'string', description: 'Status written for each phase: review, in progress or blocked' },
    notes: { type: 'string' },
  },
  required: ['fixed', 'rejected', 'checksPassed', 'e2e', 'status', 'notes'],
}

phase('Plan')
const plan = await agent(
  `Plan Halogen roadmap phase(s) ${P} on branch phase/${p}.
${RULES}
1. Read AGENTS.md, docs/roadmap/README.md, and the spec of each phase: ${ids.map((id) => `${REPO}/docs/roadmap/phases/${id.toLowerCase()}-*.md`).join(', ')}.
2. Check each phase's "Depends on" phases are done (README status column). If not, list blockers and stop.
3. Ensure branch phase/${p} exists: if missing, create it from ${base} WITHOUT checking it out (git branch phase/${p} ${base}).
4. Collect every task whose status is not done${only ? ` and whose id is in ${JSON.stringify(only)}` : ''}. Copy each task's text verbatim into "instructions", its owned paths into "owns", and its spec path into "spec".
5. Order tasks into waves as the specs say. Tasks of different phases with no dependency between them share a wave.
   Then pack each wave's tasks into lanes (one agent each). Every agent pays a fixed cost to read context, build and merge, so:
   - group small or closely related tasks (same crate, module or component family, roughly under a day of work) into one lane;
   - keep large or risky tasks alone;
   - balance lanes so they finish at about the same time;
   - aim for 3-5 lanes per wave, never more than 6.
   Lanes in one wave must not own the same files; move a task to the next wave if they would.
6. Warm the shared build seed (it persists between runs, so this is incremental): git -C ${REPO} worktree add --detach ${REPO}/.claude/worktrees/seed-${p} ${base}; in it run CARGO_TARGET_DIR=${SEED} cargo test --workspace --no-run and CARGO_TARGET_DIR=${SEED} cargo clippy --workspace --all-targets; then git -C ${REPO} worktree remove --force ${REPO}/.claude/worktrees/seed-${p}. A failure here is not a blocker; mention it.
Return the plan, with "acceptance" holding every phase's acceptance criteria. Do not implement anything.`,
  { label: `plan:${P}`, phase: 'Plan', schema: PLAN, effort: 'medium' },
)
if (!plan) return { phase: P, error: 'planning failed' }
if (plan.blockers.length) return { phase: P, blocked: plan.blockers }
const total = plan.waves.reduce((n, w) => n + w.length, 0)
log(`${P}: ${plan.waves.reduce((n, w) => n + w.reduce((m, l) => m + l.tasks.length, 0), 0)} task(s) packed into ${total} lane(s) over ${plan.waves.length} wave(s); skipped ${plan.skipped.length} already done`)
if (total === 0) return { phase: P, nothingToDo: true, skipped: plan.skipped }

const lanes = []
const integrations = []
for (let w = 0; w < plan.waves.length; w++) {
  phase('Implement')
  const results = await parallel(plan.waves[w].map((task) => () =>
    agent(
      `Implement lane ${task.id} (${task.title}: tasks ${task.tasks.join(', ')}) for Halogen phase(s) ${P}. Do the tasks in order; report each finished one in tasksDone.
${RULES}
You are in a fresh git worktree. First run: git switch -c phase/${p}-${task.id.toLowerCase()} phase/${p} (or git switch phase/${p}-${task.id.toLowerCase()} if it exists, and continue its work).
Read AGENTS.md, the relevant skills in .agents/skills, and ${task.specs.join(', ')} before coding.
Own these paths: ${task.owns.join(', ')}. If you strictly need a small change elsewhere (a module or route line, one field on a shared schema struct, an append-only test or demo line), make the minimal edit and list it in outsideOwned. Don't stop for that.

Tasks:
${task.instructions}

Checks: run only what covers your change, fixing failures until they pass:
- cargo fmt --all;
- cargo clippy -p <each crate you touched> --all-targets -- -D warnings;
- the tests you added or that exercise your files (cargo test -p <crate> <filter>, or the demo test file you touched);
- trybuild (cargo test -p <crate> --test ui) only if you touched crates/*/tests/ui;
- npm --prefix packages/react run check, types:check and build, if packages/react changed.
Do NOT run the full workspace suite or E2E: the integrator does, once.
Commit on phase/${p}-${task.id.toLowerCase()} with clear imperative messages. Report done=false only if acceptance criteria are unmet.`,
      { label: `lane:${task.id}`, phase: 'Implement', schema: LANE, isolation: 'worktree' },
    ),
  ))
  const finished = results.filter(Boolean)
  lanes.push(...finished)
  log(`wave ${w + 1}: ${finished.filter((r) => r.done).length}/${plan.waves[w].length} lanes done`)

  phase('Integrate')
  const integration = await agent(
    `Integrate wave ${w + 1} of Halogen phase(s) ${P} into branch phase/${p}.
${RULES}
You are in a fresh git worktree. Run: git switch phase/${p}
Merge these lane branches with --no-ff, in order. Merge a lane even if done=false when it has commits; skip only lanes with no commits. Resolve conflicts keeping every lane's intent (edits outside owned paths are listed per lane):
${finished.map((r) => `- ${r.branch} (done=${r.done}; outside owned: ${r.outsideOwned.join('; ') || 'none'}): ${r.notes}`).join('\n')}
Then rebuild crates/halogen/dist if packages/react changed, and run the full checks once: ${FULL_CHECKS}
If this is the last wave (${w === plan.waves.length - 1}) and the merge touched packages/react or crates/halogen/src/http, run the E2E from the testing-halogen skill on a free port >= 8001 and stop your server afterwards; otherwise report e2e as skipped with the reason.
Fix integration breakage only (not new features). Commit on phase/${p}.`,
    { label: `integrate:${P}:w${w + 1}`, phase: 'Integrate', schema: INTEGRATION, isolation: 'worktree' },
  )
  integrations.push(integration)
  if (!integration || !integration.checksPassed) {
    log(`integration of wave ${w + 1} failed; stopping before later waves`)
    break
  }
}

phase('Review')
// Codex reviews through the official codex-plugin-cc runtime, so the review doesn't use Claude.
// A thin Claude runner only shells out and parses. A failed review stops the run; it never counts as clean.
const CODEX = '~/.claude/plugins/marketplaces/openai-codex/plugins/codex/scripts/codex-companion.mjs'
const specs = plan.specPaths.map((s) => s.replace(REPO + '/', '')).join(', ')
const focus = `Halogen phase(s) ${P}. Read AGENTS.md, ${specs} and docs/roadmap/decisions.md. Challenge: correctness and edge cases; security (authorization on every write, input whitelisting, CSRF, mass assignment); data loss; weak or missing tests; AGENTS.md naming and layout; #[doc(hidden)] or __ framework APIs; unmet acceptance criteria: ${plan.acceptance}`
const review = await agent(
  `Run two independent Codex reviews of Halogen phase(s) ${P} with the codex plugin runtime and return their findings. Do not review the code yourself.
1. git -C ${REPO} worktree add --detach ${REPO}/.claude/worktrees/codex-review-${p} phase/${p}, then cd into it.
2. Write the focus text below to a temp file outside the repo, then run both in parallel and wait for both (allow up to 45 minutes):
   node ${CODEX} review --wait --base ${base} > <out-a> 2>&1 &
   node ${CODEX} adversarial-review --wait --base ${base} "$(cat <focus-file>)" > <out-b> 2>&1 &
   wait
   Focus text: ${focus}
3. git -C ${REPO} worktree remove --force ${REPO}/.claude/worktrees/codex-review-${p}
4. Each output ends with a markdown report ("Findings:" list of "- [severity] title (file:lines)" items with details and a recommendation, or a no-findings verdict).
   Convert every finding from both reports, verbatim, dropping only exact duplicates: severity critical→blocker, high→major, medium/low→minor; line = first line number; problem = title + details; fix = recommendation.
5. Set ok=true only if BOTH commands exited 0 and produced a final report. Otherwise ok=false and put the failing command's last 20 lines in error. Never invent or judge findings.`,
  { label: `review:codex:${P}`, phase: 'Review', schema: REVIEW, model: 'haiku', effort: 'low' },
)
if (!review || !review.ok) {
  log(`codex review failed: ${review ? review.error : 'runner returned nothing'}`)
  return { phase: P, branch: `phase/${p}`, lanes, integrations, reviewFailed: review ? review.error : 'runner returned nothing' }
}
log(`codex review: ${review.findings.length} finding(s)`)

phase('Fix')
const doneTasks = lanes.flatMap((r) => r.tasksDone || [])
const finish = await agent(
  `Finish Halogen phase(s) ${P} on branch phase/${p}: fix the Codex findings, run the full checks once, and record status.
${RULES}
You are in a fresh git worktree. Run: git switch phase/${p}
1. Findings (verify each against the code first; fix the real ones, reject the others with a one-line reason):
${review.findings.length ? JSON.stringify(review.findings, null, 2) : 'none'}
2. Lane gaps to close if they are part of the acceptance criteria:
${lanes.filter((r) => !r.done).map((r) => `- ${r.task}: ${r.notes}`).join('\n') || 'none'}
3. Run the full checks once: ${FULL_CHECKS}. If your changes touched packages/react or crates/halogen/src/http, run the E2E from the testing-halogen skill on a free port >= 8001.
4. Record: in each spec (${specs}) set a task "done" when it is merged on phase/${p} and the checks pass (tasks lanes reported done: ${JSON.stringify(doneTasks)}), else "blocked" with a one-line reason. Set each phase's status in its spec header and in docs/roadmap/README.md to "review" when all its tasks are done, else "in progress".
Commit everything on phase/${p}.`,
  { label: `fix:${P}`, phase: 'Fix', schema: FINISH, isolation: 'worktree' },
)

return { phase: P, branch: `phase/${p}`, lanes, integrations, findings: review.findings, finish }
